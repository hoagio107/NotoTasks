package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.MenuBook
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Alarm
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.ChevronLeft
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.Lightbulb
import androidx.compose.material.icons.rounded.LocalFireDepartment
import androidx.compose.material.icons.rounded.NightsStay
import androidx.compose.material.icons.rounded.NotificationsNone
import androidx.compose.material.icons.rounded.Remove
import androidx.compose.material.icons.rounded.RocketLaunch
import androidx.compose.material.icons.rounded.Star
import androidx.compose.material.icons.rounded.TrackChanges
import androidx.compose.material.icons.rounded.WbSunny
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoDayNumberBox
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.core.ui.theme.parseHexColor
import uniffi.notoplus_mobile_ffi.HabitHeatmapCellDto
import uniffi.notoplus_mobile_ffi.HabitRowDto
import uniffi.notoplus_mobile_ffi.MobileHabitGoalType
import java.util.Calendar
import java.util.Locale

internal fun habitIconVector(icon: String): ImageVector = when (icon) {
    "heart" -> Icons.Rounded.Favorite
    "book" -> Icons.AutoMirrored.Rounded.MenuBook
    "sun" -> Icons.Rounded.WbSunny
    "moon" -> Icons.Rounded.NightsStay
    "target" -> Icons.Rounded.TrackChanges
    "rocket" -> Icons.Rounded.RocketLaunch
    "star" -> Icons.Rounded.Star
    "zap" -> Icons.Rounded.Bolt
    "bulb" -> Icons.Rounded.Lightbulb
    else -> Icons.Rounded.LocalFireDepartment
}

@Composable
internal fun HabitWeekStrip(
    selectedMs: Long,
    todayMs: Long,
    weekdays: List<String>,
    onSelectDay: (Long) -> Unit,
    onPrevWeek: () -> Unit,
    onNextWeek: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val days = remember(selectedMs) {
        val cal = Calendar.getInstance().apply { timeInMillis = selectedMs }
        val dow = cal.get(Calendar.DAY_OF_WEEK)
        val deltaMon = if (dow == Calendar.SUNDAY) -6 else Calendar.MONDAY - dow
        cal.add(Calendar.DAY_OF_MONTH, deltaMon)
        (0..6).map { offset ->
            val d = Calendar.getInstance().apply {
                timeInMillis = cal.timeInMillis
                add(Calendar.DAY_OF_MONTH, offset)
            }
            TaskDateHelpers.localMidnightMs(d.timeInMillis) to d.get(Calendar.DAY_OF_MONTH)
        }
    }
    Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp, vertical = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        NotoActionIconBtn(Icons.Rounded.ChevronLeft, null, onPrevWeek)
        Row(Modifier.weight(1f), horizontalArrangement = Arrangement.spacedBy(2.dp)) {
            days.forEachIndexed { idx, (dayMs, dom) ->
                val isSel = TaskDateHelpers.isSameLocalDay(dayMs, selectedMs)
                val isToday = TaskDateHelpers.isSameLocalDay(dayMs, todayMs)
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .clip(RoundedCornerShape(8.dp))
                        .clickable { onSelectDay(dayMs) }
                        .padding(vertical = 4.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(3.dp),
                ) {
                    Text(weekdays.getOrElse(idx) { "" }, color = if (isSel) c.primary else c.textMuted, fontSize = 11.sp, fontWeight = FontWeight.Medium)
                    NotoDayNumberBox(day = dom, isSelected = isSel, isToday = isToday)
                }
            }
        }
        NotoActionIconBtn(Icons.Rounded.ChevronRight, null, onNextWeek)
    }
}

@Composable
internal fun HabitListRow(
    row: HabitRowDto,
    onOpen: () -> Unit,
    onToggleCheck: () -> Unit,
    onIncrement: (Int) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val accent = parseHexColor(row.color, c.primary)

    Row(
        modifier = Modifier.fillMaxWidth().clickable(onClick = onOpen).padding(start = 16.dp, end = 8.dp, top = 8.dp, bottom = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Box(
            modifier = Modifier.size(36.dp).clip(RoundedCornerShape(10.dp)).background(accent.copy(alpha = 0.14f)),
            contentAlignment = Alignment.Center,
        ) {
            Icon(habitIconVector(row.icon), contentDescription = null, tint = accent, modifier = Modifier.size(19.dp))
        }
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
            Text(
                row.name,
                color = if (row.isDone || row.isSkipped) c.textMuted else c.textPrimary,
                fontSize = 15.sp,
                fontWeight = FontWeight.Medium,
                textDecoration = if (row.isDone) TextDecoration.LineThrough else TextDecoration.None,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (row.currentStreak > 0) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(2.dp)) {
                        Icon(Icons.Rounded.LocalFireDepartment, contentDescription = null, tint = c.warning, modifier = Modifier.size(13.dp))
                        Text("${row.currentStreak}", color = c.warning, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                    }
                }
                if (row.reminderEnabled) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(2.dp)) {
                        Icon(
                            if (row.reminderIsAlarm) Icons.Rounded.Alarm else Icons.Rounded.NotificationsNone,
                            contentDescription = null,
                            tint = c.textMuted,
                            modifier = Modifier.size(13.dp),
                        )
                        Text(row.reminderHhmm, color = c.textMuted, fontSize = 12.sp)
                    }
                }
                if (row.isSkipped) Text(s.habitSkippedBadge, color = c.textMuted, fontSize = 11.sp)
            }
        }
        if (row.goalType == MobileHabitGoalType.COUNT) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(2.dp)) {
                NotoActionIconBtn(Icons.Rounded.Remove, null, onClick = { onIncrement(-1) }, tone = c.textMuted, containerColor = c.surfaceSecondary)
                Text("${row.value}/${row.target.coerceAtLeast(1)}", color = if (row.isDone) accent else c.textPrimary, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                NotoActionIconBtn(Icons.Rounded.Add, null, onClick = { onIncrement(1) }, tone = accent, containerColor = accent.copy(alpha = 0.16f))
            }
        } else {
            Box(
                modifier = Modifier.size(44.dp).clip(CircleShape).clickable(onClick = onToggleCheck),
                contentAlignment = Alignment.Center,
            ) {
                Box(
                    modifier = Modifier
                        .size(30.dp)
                        .clip(CircleShape)
                        .background(if (row.isDone) accent else if (row.isSkipped) c.surfaceSecondary else Color.Transparent)
                        .border(2.dp, if (row.isDone) accent else if (row.isSkipped) c.textMuted else accent.copy(alpha = 0.65f), CircleShape),
                    contentAlignment = Alignment.Center,
                ) {
                    if (row.isDone) Icon(Icons.Rounded.Check, contentDescription = null, tint = c.onPrimary, modifier = Modifier.size(18.dp))
                    else if (row.isSkipped) Icon(Icons.Rounded.Remove, contentDescription = null, tint = c.textMuted, modifier = Modifier.size(16.dp))
                }
            }
        }
    }
}

@Composable
internal fun HabitMonthCalendarGrid(
    year: Int,
    monthZeroBased: Int,
    weekdays: List<String>,
    completedDates: Set<String>,
    skippedDates: Set<String>,
    accent: Color,
    onShiftMonth: (Int) -> Unit,
    onToggleDayMs: (Long) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val first = Calendar.getInstance().apply { set(year, monthZeroBased, 1) }
    val dow = first.get(Calendar.DAY_OF_WEEK)
    val lead = if (dow == Calendar.SUNDAY) 6 else dow - Calendar.MONDAY
    val daysInMonth = first.getActualMaximum(Calendar.DAY_OF_MONTH)
    val rows = ((lead + daysInMonth) + 6) / 7

    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
            Text(String.format(Locale.US, "%02d/%04d", monthZeroBased + 1, year), color = c.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
            Row {
                NotoActionIconBtn(Icons.Rounded.ChevronLeft, null, onClick = { onShiftMonth(-1) })
                NotoActionIconBtn(Icons.Rounded.ChevronRight, null, onClick = { onShiftMonth(1) })
            }
        }
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            weekdays.take(7).forEach { wd ->
                Box(Modifier.weight(1f), contentAlignment = Alignment.Center) { Text(wd, color = c.textMuted, fontSize = 11.sp) }
            }
        }
        for (r in 0 until rows) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                for (col in 0 until 7) {
                    val dayNum = (r * 7 + col) - lead + 1
                    if (dayNum < 1 || dayNum > daysInMonth) {
                        Box(Modifier.weight(1f).height(32.dp))
                    } else {
                        val ymd = String.format(Locale.US, "%04d-%02d-%02d", year, monthZeroBased + 1, dayNum)
                        val done = ymd in completedDates
                        val skipped = ymd in skippedDates
                        val dayMs = Calendar.getInstance().apply { set(year, monthZeroBased, dayNum) }.let { TaskDateHelpers.localMidnightMs(it.timeInMillis) }
                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .height(32.dp)
                                .clip(RoundedCornerShape(8.dp))
                                .background(if (done) accent else if (skipped) c.surfaceSecondary else Color.Transparent)
                                .border(1.dp, if (done || skipped) Color.Transparent else c.border.copy(alpha = 0.4f), RoundedCornerShape(8.dp))
                                .clickable { onToggleDayMs(dayMs) },
                            contentAlignment = Alignment.Center,
                        ) {
                            Text("$dayNum", color = if (done) c.onPrimary else c.textPrimary, fontSize = 12.sp, fontWeight = if (done) FontWeight.Bold else FontWeight.Normal)
                        }
                    }
                }
            }
        }
    }
}

@Composable
internal fun HabitHeatmapSection(title: String, cells: List<HabitHeatmapCellDto>, accent: Color) {
    val c = NotoThemeTokens.colors
    val weeks = remember(cells) { cells.chunked(7) }
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(title, color = c.textPrimary, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
        Row(
            modifier = Modifier.fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(c.surfaceSecondary).horizontalScroll(rememberScrollState()).padding(10.dp),
            horizontalArrangement = Arrangement.spacedBy(3.dp),
        ) {
            weeks.forEach { wk ->
                Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                    wk.forEach { cell ->
                        val bg = when (cell.level) {
                            0 -> c.border.copy(alpha = 0.55f)
                            1 -> accent.copy(alpha = 0.28f)
                            2 -> accent.copy(alpha = 0.52f)
                            3 -> accent.copy(alpha = 0.78f)
                            else -> accent
                        }
                        Box(Modifier.size(12.dp).clip(RoundedCornerShape(3.dp)).background(bg))
                    }
                }
            }
        }
    }
}
