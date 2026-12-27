package com.notoplus.feature.tasks

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.CalendarMonth
import androidx.compose.material.icons.rounded.ChevronLeft
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Today
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoEmptyState
import com.notoplus.core.ui.components.NotoV1SectionHeader
import com.notoplus.core.ui.components.NotoV1SubHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.formatLunarBadgeForMs
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

@Composable
fun CalendarMonthScreen(state: TasksUiState, vm: TasksViewModel) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val tagColors = remember(state.tags, c.primary) { buildTagColorMap(state.tags, c.primary) }
    val monthTitle = remember(state.calendarMonthMs, state.locale) {
        val fmtLocale = if (state.locale == AppLocale.EN) Locale.US else Locale.forLanguageTag("vi-VN")
        val pattern = if (state.locale == AppLocale.EN) "MMMM yyyy" else "'Tháng' M, yyyy"
        SimpleDateFormat(pattern, fmtLocale).format(Date(state.calendarMonthMs))
    }
    val selectedDateText = remember(state.selectedDateMs, state.dateFormat) {
        TaskDateHelpers.formatDate(state.selectedDateMs, state.dateFormat)
    }
    val lunarSelected = remember(state.selectedDateMs, state.showLunar) {
        if (state.showLunar) formatLunarBadgeForMs(state.selectedDateMs) else ""
    }

    Column(Modifier.fillMaxSize()) {
        NotoV1SubHeader(
            title = monthTitle,
            onBack = { vm.selectTab(TasksTab.WORKSPACE) },
            trailing = {
                NotoActionIconBtn(Icons.Rounded.Today, s.jumpToday, tone = c.primary, onClick = {
                    vm.selectDate(TaskDateHelpers.localMidnightMs())
                })
                NotoActionIconBtn(Icons.Rounded.ChevronLeft, null, onClick = { vm.shiftCalendarMonth(-1) })
                NotoActionIconBtn(Icons.Rounded.ChevronRight, null, onClick = { vm.shiftCalendarMonth(1) })
            },
        )

        Column(modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 4.dp)) {
            Row(modifier = Modifier.fillMaxWidth().padding(bottom = 4.dp)) {
                for (dayLabel in s.weekdaysShort) {
                    Text(
                        text = dayLabel.uppercase(),
                        color = c.textMuted,
                        fontSize = 11.sp,
                        fontWeight = FontWeight.SemiBold,
                        textAlign = TextAlign.Center,
                        modifier = Modifier.weight(1f),
                    )
                }
            }
            for (rowCells in state.monthGrid.chunked(7)) {
                Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                    for (cell in rowCells) {
                        CalendarDayCellV1(
                            cell = cell,
                            showLunar = state.showLunar,
                            onClick = { vm.selectDate(cell.dateMs) },
                            modifier = Modifier.weight(1f),
                        )
                    }
                }
            }
        }
        NotoDivider(inset = 0.dp)

        LazyColumn(
            modifier = Modifier.weight(1f).fillMaxWidth(),
            contentPadding = PaddingValues(top = 6.dp, bottom = 104.dp),
            verticalArrangement = Arrangement.spacedBy(0.dp),
        ) {
            item(key = "cal-day-hdr") {
                NotoV1SectionHeader(
                    title = selectedDateText,
                    count = state.activeTasks.size,
                    dotColor = c.primary,
                    rightText = lunarSelected.ifBlank { null },
                )
            }
            if (state.activeTasks.isEmpty()) {
                item { NotoEmptyState(Icons.Rounded.CalendarMonth, s.noTasksEmpty) }
            } else {
                itemsIndexed(state.activeTasks, key = { _, it -> "cal-${it.id}" }) { idx, row ->
                    BoundTaskRow(row, state, tagColors, vm, showDivider = idx < state.activeTasks.lastIndex)
                }
            }
        }
    }
}
