package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Archive
import androidx.compose.material.icons.rounded.LocalFireDepartment
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoEmptyState
import com.notoplus.core.ui.components.NotoFab
import com.notoplus.core.ui.components.NotoProgressBar
import com.notoplus.core.ui.components.NotoV1SectionHeader
import com.notoplus.core.ui.components.NotoV1SubHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.i18n.NotoStrings
import com.notoplus.core.ui.theme.NotoExtendedColors
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.MobileHabitTimeOfDay

private fun habitTodTitle(tod: MobileHabitTimeOfDay, s: NotoStrings): String = when (tod) {
    MobileHabitTimeOfDay.MORNING -> s.habitTimeMorning
    MobileHabitTimeOfDay.AFTERNOON -> s.habitTimeAfternoon
    MobileHabitTimeOfDay.EVENING -> s.habitTimeEvening
    MobileHabitTimeOfDay.ANYTIME -> s.habitTimeAnytime
}

private fun habitTodColor(tod: MobileHabitTimeOfDay, c: NotoExtendedColors) = when (tod) {
    MobileHabitTimeOfDay.MORNING -> c.warning
    MobileHabitTimeOfDay.AFTERNOON -> c.info
    MobileHabitTimeOfDay.EVENING -> c.accent
    MobileHabitTimeOfDay.ANYTIME -> c.success
}

@Composable
internal fun HabitsScreen(state: TasksUiState, vm: TasksViewModel) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val todayMs = remember { TaskDateHelpers.localMidnightMs() }
    val activeRows = remember(state.habits) { state.habits.filterNot { it.archived } }
    val archivedRows = remember(state.habits) { state.habits.filter { it.archived } }
    val schedTotal = activeRows.count { it.scheduledToday }
    val schedDone = activeRows.count { it.scheduledToday && it.isDone }

    Box(Modifier.fillMaxSize()) {
        Column(Modifier.fillMaxSize()) {
            NotoV1SubHeader(
                title = s.tabHabits,
                subtitle = TaskDateHelpers.formatDate(state.habitDateMs, state.dateFormat),
                trailing = {
                    if (!TaskDateHelpers.isSameLocalDay(state.habitDateMs, todayMs)) {
                        Box(
                            modifier = Modifier
                                .clip(RoundedCornerShape(8.dp))
                                .background(c.primarySoft)
                                .clickable { vm.habits.selectDate(todayMs) }
                                .padding(horizontal = 10.dp, vertical = 6.dp),
                        ) {
                            Text(s.jumpToday, color = c.primary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                        }
                    }
                    NotoActionIconBtn(
                        icon = Icons.Rounded.Archive,
                        contentDescription = s.habitShowArchived,
                        selected = state.showArchivedHabits,
                        onClick = { vm.habits.toggleShowArchived() },
                    )
                },
            )

            HabitWeekStrip(
                selectedMs = state.habitDateMs,
                todayMs = todayMs,
                weekdays = s.weekdaysShort,
                onSelectDay = { vm.habits.selectDate(it) },
                onPrevWeek = { vm.habits.shiftWeek(-1) },
                onNextWeek = { vm.habits.shiftWeek(1) },
            )

            if (schedTotal > 0) {
                Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 6.dp), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                        Text(s.tabHabits, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.Medium)
                        Text("$schedDone/$schedTotal", color = c.primary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                    }
                    NotoProgressBar(
                        progress = schedDone.toFloat() / schedTotal.coerceAtLeast(1).toFloat(),
                        color = if (schedDone == schedTotal) c.success else c.primary,
                    )
                }
            }

            if (state.habits.isEmpty()) {
                NotoEmptyState(
                    icon = Icons.Rounded.LocalFireDepartment,
                    title = s.habitEmptyTitle,
                    subtitle = s.habitEmptyDesc,
                    actionLabel = s.habitNewTitle,
                    onAction = { vm.habits.openCreateEditor() },
                    modifier = Modifier.weight(1f),
                )
            } else {
                LazyColumn(
                    modifier = Modifier.weight(1f),
                    contentPadding = PaddingValues(top = 4.dp, bottom = 96.dp),
                ) {
                    val groups = listOf(
                        MobileHabitTimeOfDay.MORNING,
                        MobileHabitTimeOfDay.AFTERNOON,
                        MobileHabitTimeOfDay.EVENING,
                        MobileHabitTimeOfDay.ANYTIME,
                    )
                    groups.forEach { tod ->
                        val itemsInGroup = activeRows.filter { it.timeOfDay == tod }
                        if (itemsInGroup.isNotEmpty()) {
                            item(key = "hdr-$tod") {
                                NotoV1SectionHeader(
                                    title = habitTodTitle(tod, s),
                                    count = itemsInGroup.size,
                                    dotColor = habitTodColor(tod, c),
                                )
                            }
                            itemsIndexed(itemsInGroup, key = { _, it -> it.id }) { idx, row ->
                                HabitListRow(
                                    row = row,
                                    onOpen = { vm.habits.openDetail(row.id) },
                                    onToggleCheck = { vm.habits.toggleCheckin(row.id) },
                                    onIncrement = { delta -> vm.habits.incrementLog(row.id, delta) },
                                )
                                if (idx < itemsInGroup.lastIndex) NotoDivider(inset = 16.dp)
                            }
                        }
                    }
                    if (archivedRows.isNotEmpty()) {
                        item(key = "hdr-archived") {
                            NotoV1SectionHeader(s.archivedLabel, count = archivedRows.size, dotColor = c.textMuted)
                        }
                        itemsIndexed(archivedRows, key = { _, it -> "arch-${it.id}" }) { idx, row ->
                            HabitListRow(
                                row = row,
                                onOpen = { vm.habits.openDetail(row.id) },
                                onToggleCheck = { vm.habits.toggleCheckin(row.id) },
                                onIncrement = { delta -> vm.habits.incrementLog(row.id, delta) },
                            )
                            if (idx < archivedRows.lastIndex) NotoDivider(inset = 16.dp)
                        }
                    }
                }
            }
        }

        NotoFab(
            contentDescription = s.habitNewTitle,
            onClick = { vm.habits.openCreateEditor() },
            modifier = Modifier.align(Alignment.BottomEnd).padding(end = 16.dp, bottom = 16.dp),
        )
    }
}
