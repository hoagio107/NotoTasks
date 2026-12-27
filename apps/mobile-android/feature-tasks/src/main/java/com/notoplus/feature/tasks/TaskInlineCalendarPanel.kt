package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ChevronLeft
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.NightsStay
import androidx.compose.material.icons.rounded.WbSunny
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoDayNumberBox
import com.notoplus.core.ui.components.NotoSegmentedControl
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.formatLunarBadgeForMs
import uniffi.notoplus_mobile_ffi.formatLunarFullForMs
import uniffi.notoplus_mobile_ffi.lunarToSolarMs
import uniffi.notoplus_mobile_ffi.solarMsToLunarYmd
import java.util.Calendar
import java.util.Locale

@Composable
internal fun TaskInlineCalendarPanel(
    scheduledDateMs: Long?,
    dueDateMs: Long?,
    hasTime: Boolean,
    dateFormat: AppDateFormat,
    onSetDates: (Long?, Long?) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val today = remember { TaskDateHelpers.localMidnightMs() }
    val schedMs = scheduledDateMs ?: dueDateMs
    var isLunarMode by remember { mutableStateOf(false) }
    var isMultiDay by remember(scheduledDateMs, dueDateMs) {
        mutableStateOf(scheduledDateMs != null && dueDateMs != null && !TaskDateHelpers.isSameLocalDay(scheduledDateMs, dueDateMs))
    }
    val initCal = remember(schedMs) { Calendar.getInstance().apply { timeInMillis = schedMs ?: today } }
    var displayYear by remember { mutableIntStateOf(initCal.get(Calendar.YEAR)) }
    var displayMonth by remember { mutableIntStateOf(initCal.get(Calendar.MONTH)) }

    val initLunar = remember(schedMs) { solarMsToLunarYmd(schedMs ?: today) }
    var lunarYear by remember { mutableIntStateOf(initLunar.year) }
    var lunarMonth by remember { mutableIntStateOf(initLunar.month) }
    var lunarDay by remember { mutableIntStateOf(initLunar.day) }

    val lunarFull = remember(schedMs) { schedMs?.let { formatLunarFullForMs(it) }.orEmpty() }
    val dateLabel = remember(schedMs, dateFormat) {
        if (schedMs == null) s.tabInbox else TaskDateHelpers.formatDate(schedMs, dateFormat)
    }
    val dueEndLabel = remember(scheduledDateMs, dueDateMs, dateFormat) {
        if (scheduledDateMs != null && dueDateMs != null && !TaskDateHelpers.isSameLocalDay(scheduledDateMs, dueDateMs)) {
            " → ${TaskDateHelpers.formatDate(dueDateMs, dateFormat)}"
        } else {
            ""
        }
    }

    fun pickDay(dayMidnightMs: Long) {
        val target = TaskDateHelpers.applyDatePreservingTime(schedMs, hasTime, dayMidnightMs)
        if (!isMultiDay || schedMs == null) {
            onSetDates(target, target)
            return
        }
        val startMid = TaskDateHelpers.localMidnightMs(schedMs)
        val endMid = dueDateMs?.let { TaskDateHelpers.localMidnightMs(it) } ?: startMid
        if (dayMidnightMs < startMid) {
            onSetDates(target, dueDateMs ?: target)
        } else if (dayMidnightMs == startMid || endMid > startMid) {
            onSetDates(target, target)
        } else {
            onSetDates(schedMs, dayMidnightMs)
        }
    }

    DetailPanelBox {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text("$dateLabel$dueEndLabel", color = c.textPrimary, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
            if (lunarFull.isNotBlank()) NotoBadge("$lunarFull (ÂL)", c.primary)
        }

        NotoSegmentedControl(
            labels = listOf(s.dateSolarMode, s.dateLunarMode),
            icons = listOf(Icons.Rounded.WbSunny, Icons.Rounded.NightsStay),
            selectedIndex = if (isLunarMode) 1 else 0,
            onSelect = { isLunarMode = it == 1 },
            modifier = Modifier.fillMaxWidth(),
        )

        Row(
            modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            val tomorrow = TaskDateHelpers.shiftLocalDaysMidnightMs(today, 1)
            val nextWeek = TaskDateHelpers.shiftLocalDaysMidnightMs(today, 7)
            val nextMonth = TaskDateHelpers.shiftLocalMonthsMidnightMs(today, 1)
            NotoChip(s.tabToday, schedMs != null && TaskDateHelpers.isSameLocalDay(schedMs, today), { pickDay(today) })
            NotoChip(s.tomorrowShort, schedMs != null && TaskDateHelpers.isSameLocalDay(schedMs, tomorrow), { pickDay(tomorrow) })
            NotoChip(s.nextWeekShort, schedMs != null && TaskDateHelpers.isSameLocalDay(schedMs, nextWeek), { pickDay(nextWeek) })
            NotoChip(s.dateNextMonth, schedMs != null && TaskDateHelpers.isSameLocalDay(schedMs, nextMonth), { pickDay(nextMonth) })
            if (schedMs != null) NotoChip(s.clear, false, { onSetDates(null, null) })
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(s.dateMultiDayToggle, color = c.textPrimary, fontSize = 13.sp, fontWeight = FontWeight.Medium)
            Switch(checked = isMultiDay, onCheckedChange = { next ->
                isMultiDay = next
                if (!next && schedMs != null) onSetDates(schedMs, schedMs)
            })
        }

        if (!isLunarMode) {
            SolarMonthPickerGrid(
                year = displayYear,
                monthZero = displayMonth,
                todayMs = today,
                startMs = scheduledDateMs?.let { TaskDateHelpers.localMidnightMs(it) },
                endMs = dueDateMs?.let { TaskDateHelpers.localMidnightMs(it) },
                weekdays = s.weekdaysShort,
                onShiftMonth = { delta ->
                    val cal = Calendar.getInstance().apply { set(displayYear, displayMonth, 1); add(Calendar.MONTH, delta) }
                    displayYear = cal.get(Calendar.YEAR)
                    displayMonth = cal.get(Calendar.MONTH)
                },
                onPickDay = { pickDay(it) },
            )
        } else {
            LunarInlinePicker(
                lunarYear = lunarYear,
                lunarMonth = lunarMonth,
                lunarDay = lunarDay,
                dateFormat = dateFormat,
                onChange = { y, m, d ->
                    lunarYear = y; lunarMonth = m; lunarDay = d
                    lunarToSolarMs(y, m, d, false)?.let { pickDay(it) }
                },
            )
        }
    }
}

@Composable
private fun SolarMonthPickerGrid(
    year: Int,
    monthZero: Int,
    todayMs: Long,
    startMs: Long?,
    endMs: Long?,
    weekdays: List<String>,
    onShiftMonth: (Int) -> Unit,
    onPickDay: (Long) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val first = Calendar.getInstance().apply { set(year, monthZero, 1, 0, 0, 0); set(Calendar.MILLISECOND, 0) }
    val dow = first.get(Calendar.DAY_OF_WEEK)
    val lead = if (dow == Calendar.SUNDAY) 6 else dow - Calendar.MONDAY
    val daysInMonth = first.getActualMaximum(Calendar.DAY_OF_MONTH)
    val rows = ((lead + daysInMonth) + 6) / 7

    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
        Text(String.format(Locale.US, "%02d / %04d", monthZero + 1, year), color = c.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
        Row {
            NotoActionIconBtn(Icons.Rounded.ChevronLeft, null, onClick = { onShiftMonth(-1) })
            NotoActionIconBtn(Icons.Rounded.ChevronRight, null, onClick = { onShiftMonth(1) })
        }
    }
    Row(Modifier.fillMaxWidth()) {
        for (wd in weekdays.take(7)) {
            Text(wd.uppercase(), color = c.textMuted, fontSize = 10.sp, textAlign = TextAlign.Center, modifier = Modifier.weight(1f))
        }
    }
    for (r in 0 until rows) {
        Row(Modifier.fillMaxWidth()) {
            for (col in 0 until 7) {
                val day = (r * 7 + col) - lead + 1
                if (day < 1 || day > daysInMonth) {
                    Box(Modifier.weight(1f))
                } else {
                    val ms = Calendar.getInstance().apply { set(year, monthZero, day, 0, 0, 0); set(Calendar.MILLISECOND, 0) }.timeInMillis
                    val isStart = startMs != null && ms == startMs
                    val isEnd = endMs != null && ms == endMs
                    val inRange = startMs != null && endMs != null && ms > startMs && ms < endMs
                    val lunar = formatLunarBadgeForMs(ms)
                    val isSpecial = lunar.startsWith("1/") || lunar.startsWith("15/")
                    Column(
                        modifier = Modifier
                            .weight(1f)
                            .clip(RoundedCornerShape(6.dp))
                            .background(if (inRange) c.primarySoft else Color.Transparent)
                            .clickable { onPickDay(ms) }
                            .padding(vertical = 3.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        NotoDayNumberBox(day = day, isSelected = isStart || isEnd, isToday = ms == todayMs)
                        Text(lunar, color = if (isSpecial) c.destructive else c.textMuted, fontSize = 9.sp, maxLines = 1)
                    }
                }
            }
        }
    }
}

@Composable
private fun LunarInlinePicker(
    lunarYear: Int,
    lunarMonth: Int,
    lunarDay: Int,
    dateFormat: AppDateFormat,
    onChange: (Int, Int, Int) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val maxDay = remember(lunarYear, lunarMonth) {
        if (lunarToSolarMs(lunarYear, lunarMonth, 30, false) != null) 30 else 29
    }
    val safeDay = lunarDay.coerceIn(1, maxDay)
    val solarPreview = remember(lunarYear, lunarMonth, safeDay, dateFormat) {
        lunarToSolarMs(lunarYear, lunarMonth, safeDay, false)?.let { TaskDateHelpers.formatDate(it, dateFormat) }.orEmpty()
    }

    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
        NotoActionIconBtn(Icons.Rounded.ChevronLeft, null, onClick = {
            if (lunarMonth > 1) onChange(lunarYear, lunarMonth - 1, safeDay) else onChange(lunarYear - 1, 12, safeDay)
        })
        Text("ÂL $lunarMonth/$lunarYear  •  $solarPreview", color = c.primary, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
        NotoActionIconBtn(Icons.Rounded.ChevronRight, null, onClick = {
            if (lunarMonth < 12) onChange(lunarYear, lunarMonth + 1, safeDay) else onChange(lunarYear + 1, 1, safeDay)
        })
    }
    val rows = (maxDay + 6) / 7
    for (r in 0 until rows) {
        Row(Modifier.fillMaxWidth()) {
            for (col in 0 until 7) {
                val d = r * 7 + col + 1
                if (d > maxDay) {
                    Box(Modifier.weight(1f))
                } else {
                    Box(
                        modifier = Modifier.weight(1f).clickable { onChange(lunarYear, lunarMonth, d) }.padding(vertical = 3.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        NotoDayNumberBox(day = d, isSelected = d == safeDay, isToday = d == 1 || d == 15)
                    }
                }
            }
        }
    }
}
