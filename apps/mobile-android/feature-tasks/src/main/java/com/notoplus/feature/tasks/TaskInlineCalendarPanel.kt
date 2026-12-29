package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.DateRange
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
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoIconBadge
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.formatLunarBadgeForMs
import java.util.Calendar

@Composable
internal fun TaskInlineCalendarPanel(
    scheduledDateMs: Long?,
    dueDateMs: Long?,
    hasTime: Boolean,
    @Suppress("UNUSED_PARAMETER") dateFormat: AppDateFormat,
    onSetDates: (Long?, Long?) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val today = remember { TaskDateHelpers.localMidnightMs() }
    val schedMs = scheduledDateMs ?: dueDateMs
    var subView by remember { mutableStateOf(CalSubView.DATE) }
    var isMultiDay by remember {
        mutableStateOf(scheduledDateMs != null && dueDateMs != null && !TaskDateHelpers.isSameLocalDay(scheduledDateMs, dueDateMs))
    }
    val initCal = remember(schedMs) { Calendar.getInstance().apply { timeInMillis = schedMs ?: today } }
    var displayYear by remember { mutableIntStateOf(initCal.get(Calendar.YEAR)) }
    var displayMonth by remember { mutableIntStateOf(initCal.get(Calendar.MONTH)) }

    fun pickDay(dayMidnightMs: Long) {
        val target = TaskDateHelpers.applyDatePreservingTime(schedMs, hasTime, dayMidnightMs)
        if (!isMultiDay || schedMs == null) {
            onSetDates(target, target)
            return
        }
        val startMid = TaskDateHelpers.localMidnightMs(schedMs)
        val endMid = dueDateMs?.let { TaskDateHelpers.localMidnightMs(it) } ?: startMid
        when {
            endMid > startMid || dayMidnightMs == startMid -> onSetDates(target, target)
            dayMidnightMs < startMid -> onSetDates(target, startMid)
            else -> onSetDates(schedMs, dayMidnightMs)
        }
    }

    fun toggleMultiDay(next: Boolean) {
        isMultiDay = next
        if (!next && schedMs != null) onSetDates(schedMs, schedMs)
    }

    DetailPanelBox {
        CalNavBar(
            year = displayYear,
            monthZero = displayMonth,
            subView = subView,
            onShift = { delta ->
                if (subView == CalSubView.YEAR) {
                    displayYear += delta * 12
                } else {
                    val cal = Calendar.getInstance().apply { set(displayYear, displayMonth, 1); add(Calendar.MONTH, delta) }
                    displayYear = cal.get(Calendar.YEAR)
                    displayMonth = cal.get(Calendar.MONTH)
                }
            },
            onToggleSubView = { target -> subView = if (subView == target) CalSubView.DATE else target },
        )

        when (subView) {
            CalSubView.DATE -> Solar42CalendarGrid(
                year = displayYear,
                monthZero = displayMonth,
                todayMs = today,
                startMs = scheduledDateMs?.let { TaskDateHelpers.localMidnightMs(it) },
                endMs = dueDateMs?.let { TaskDateHelpers.localMidnightMs(it) },
                weekdays = s.weekdaysShort,
                onPickDay = { ms ->
                    val cal = Calendar.getInstance().apply { timeInMillis = ms }
                    displayYear = cal.get(Calendar.YEAR)
                    displayMonth = cal.get(Calendar.MONTH)
                    pickDay(ms)
                },
            )
            CalSubView.MONTH -> CalMonthGrid(displayMonth) { m -> displayMonth = m; subView = CalSubView.DATE }
            CalSubView.YEAR -> CalYearGrid(displayYear) { y -> displayYear = y; subView = CalSubView.DATE }
        }

        NotoDivider(inset = 0.dp)

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(10.dp))
                .clickable { toggleMultiDay(!isMultiDay) }
                .padding(vertical = 2.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            NotoIconBadge(Icons.Rounded.DateRange, if (isMultiDay) c.primary else c.textMuted)
            Text(s.dateMultiDayToggle, color = c.textPrimary, fontSize = 15.sp, fontWeight = FontWeight.Medium, modifier = Modifier.weight(1f))
            Switch(checked = isMultiDay, onCheckedChange = ::toggleMultiDay)
        }
    }
}

@Composable
private fun Solar42CalendarGrid(
    year: Int,
    monthZero: Int,
    todayMs: Long,
    startMs: Long?,
    endMs: Long?,
    weekdays: List<String>,
    onPickDay: (Long) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val first = Calendar.getInstance().apply { set(year, monthZero, 1, 0, 0, 0); set(Calendar.MILLISECOND, 0) }
    val dow = first.get(Calendar.DAY_OF_WEEK)
    val lead = if (dow == Calendar.SUNDAY) 6 else dow - Calendar.MONDAY
    val gridStart = (first.clone() as Calendar).apply { add(Calendar.DAY_OF_MONTH, -lead) }
    val hasRange = startMs != null && endMs != null && endMs > startMs
    val cellH = 46.dp

    Column(modifier = Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Row(Modifier.fillMaxWidth().padding(bottom = 4.dp)) {
            weekdays.take(7).forEachIndexed { i, wd ->
                Text(wd.uppercase(), color = if (i == 6) c.destructive else c.textMuted, fontSize = 11.sp, fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center, modifier = Modifier.weight(1f))
            }
        }
        for (r in 0 until 6) {
            Row(Modifier.fillMaxWidth()) {
                for (col in 0 until 7) {
                    val cellCal = (gridStart.clone() as Calendar).apply { add(Calendar.DAY_OF_MONTH, r * 7 + col) }
                    val ms = cellCal.timeInMillis
                    val inMonth = cellCal.get(Calendar.MONTH) == monthZero
                    val dayNum = cellCal.get(Calendar.DAY_OF_MONTH)
                    val isStart = startMs != null && ms == startMs
                    val isEnd = endMs != null && ms == endMs
                    val isEndpoint = isStart || isEnd
                    val inMidRange = hasRange && ms > (startMs ?: 0L) && ms < (endMs ?: 0L)
                    val isToday = ms == todayMs
                    val isSun = col == 6

                    Box(modifier = Modifier.weight(1f).height(cellH).clickable { onPickDay(ms) }, contentAlignment = Alignment.Center) {
                        if (hasRange && (inMidRange || isStart || isEnd)) {
                            Row(Modifier.fillMaxSize().padding(vertical = 2.dp)) {
                                val leftFill = if (inMidRange || isEnd) c.primarySoft else Color.Transparent
                                val rightFill = if (inMidRange || isStart) c.primarySoft else Color.Transparent
                                val leftRad = if (col == 0 && !isEnd) 10.dp else 0.dp
                                val rightRad = if (col == 6 && !isStart) 10.dp else 0.dp
                                Box(Modifier.weight(1f).fillMaxHeight().clip(RoundedCornerShape(topStart = leftRad, bottomStart = leftRad)).background(leftFill))
                                Box(Modifier.weight(1f).fillMaxHeight().clip(RoundedCornerShape(topEnd = rightRad, bottomEnd = rightRad)).background(rightFill))
                            }
                        }

                        val pillShape = RoundedCornerShape(10.dp)
                        Column(
                            modifier = Modifier
                                .fillMaxSize()
                                .padding(horizontal = if (isEndpoint) 2.dp else 0.dp, vertical = 2.dp)
                                .clip(pillShape)
                                .background(if (isEndpoint) c.primary else Color.Transparent)
                                .border(if (isToday && !isEndpoint) 1.5.dp else 0.dp, if (isToday && !isEndpoint) c.primary else Color.Transparent, pillShape)
                                .alpha(if (inMonth || isEndpoint) 1f else 0.4f),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.Center,
                        ) {
                            val numFg = when {
                                isEndpoint -> c.onPrimary
                                isToday -> c.primary
                                isSun -> c.destructive
                                else -> c.textPrimary
                            }
                            Text("$dayNum", color = numFg, fontSize = 14.sp, fontWeight = if (isEndpoint || isToday) FontWeight.Bold else FontWeight.Medium)
                            val lunar = formatLunarBadgeForMs(ms)
                            val special = lunar.startsWith("1/") || lunar.startsWith("15/") || lunar == "15"
                            val lunFg = when {
                                isEndpoint -> c.onPrimary.copy(alpha = 0.85f)
                                special -> c.destructive
                                else -> c.textMuted
                            }
                            Text(lunar, color = lunFg, fontSize = 9.sp, maxLines = 1)
                        }
                    }
                }
            }
        }
    }
}
