package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ChevronLeft
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.ExpandLess
import androidx.compose.material.icons.rounded.ExpandMore
import androidx.compose.material.icons.rounded.NightsStay
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoDayNumberBox
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.WeekDayCellDto
import uniffi.notoplus_mobile_ffi.formatLunarFullForMs
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

@Composable
internal fun CalendarScheduleStrip(
    state: TasksUiState,
    vm: TasksViewModel,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val anchorMs = if (state.isMonthCalendarExpanded) state.calendarMonthMs else state.selectedDateMs
    val fmtLocale = remember(state.locale) {
        if (state.locale == AppLocale.EN) Locale.US else Locale.forLanguageTag("vi-VN")
    }
    val monthTitle = remember(anchorMs, state.locale) {
        val pattern = if (state.locale == AppLocale.EN) "MMMM yyyy" else "'Tháng' M, yyyy"
        SimpleDateFormat(pattern, fmtLocale).format(Date(anchorMs))
    }
    val selectedDayHeading = remember(state.selectedDateMs, state.dateFormat, state.locale) {
        val pat = if (state.locale == AppLocale.EN) "EEE, d MMM" else "EEE, dd 'Tháng' M"
        SimpleDateFormat(pat, fmtLocale).format(Date(state.selectedDateMs))
    }
    val lunarSelected = remember(state.selectedDateMs, state.showLunar) {
        if (state.showLunar) formatLunarFullForMs(state.selectedDateMs) else ""
    }
    val isToday = TaskDateHelpers.isSameLocalDay(state.selectedDateMs, TaskDateHelpers.localMidnightMs())
    var dragAccum by remember { mutableFloatStateOf(0f) }

    Column(modifier = Modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(start = 16.dp, end = 8.dp, top = 2.dp, bottom = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Row(
                modifier = Modifier
                    .weight(1f)
                    .clip(RoundedCornerShape(8.dp))
                    .clickable { vm.selectDate(TaskDateHelpers.localMidnightMs()) }
                    .padding(vertical = 4.dp, horizontal = 2.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Text(
                    text = monthTitle,
                    color = c.textPrimary,
                    fontSize = 16.sp,
                    fontWeight = FontWeight.SemiBold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                if (!isToday) Box(Modifier.size(6.dp).clip(CircleShape).background(c.primary))
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                NotoActionIconBtn(
                    icon = if (state.isMonthCalendarExpanded) Icons.Rounded.ExpandLess else Icons.Rounded.ExpandMore,
                    contentDescription = if (state.isMonthCalendarExpanded) s.calendarWeekMode else s.calendarMonthMode,
                    selected = state.isMonthCalendarExpanded,
                    onClick = { vm.setMonthCalendarExpanded(!state.isMonthCalendarExpanded) },
                )
                NotoActionIconBtn(
                    icon = Icons.Rounded.ChevronLeft,
                    contentDescription = null,
                    onClick = { if (state.isMonthCalendarExpanded) vm.shiftCalendarMonth(-1) else vm.shiftWeek(-1) },
                )
                NotoActionIconBtn(
                    icon = Icons.Rounded.ChevronRight,
                    contentDescription = null,
                    onClick = { if (state.isMonthCalendarExpanded) vm.shiftCalendarMonth(1) else vm.shiftWeek(1) },
                )
            }
        }

        Column(
            modifier = Modifier
                .fillMaxWidth()
                .pointerInput(state.isMonthCalendarExpanded) {
                    detectHorizontalDragGestures(
                        onDragStart = { dragAccum = 0f },
                        onHorizontalDrag = { _, delta -> dragAccum += delta },
                        onDragEnd = {
                            if (dragAccum < -60f) {
                                if (state.isMonthCalendarExpanded) vm.shiftCalendarMonth(1) else vm.shiftWeek(1)
                            } else if (dragAccum > 60f) {
                                if (state.isMonthCalendarExpanded) vm.shiftCalendarMonth(-1) else vm.shiftWeek(-1)
                            }
                            dragAccum = 0f
                        },
                    )
                }
                .padding(horizontal = 8.dp),
        ) {
            Row(modifier = Modifier.fillMaxWidth().padding(bottom = 4.dp)) {
                for (wd in s.weekdaysShort) {
                    Text(
                        text = wd.uppercase(),
                        color = c.textMuted,
                        fontSize = 11.sp,
                        fontWeight = FontWeight.SemiBold,
                        textAlign = TextAlign.Center,
                        modifier = Modifier.weight(1f),
                    )
                }
            }
            val rows = if (state.isMonthCalendarExpanded) state.monthGrid.chunked(7) else listOf(state.weekStrip)
            for (weekRow in rows) {
                Row(modifier = Modifier.fillMaxWidth()) {
                    for (cell in weekRow) {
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

        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(selectedDayHeading, color = c.textPrimary, fontSize = 16.sp, fontWeight = FontWeight.SemiBold)
            if (lunarSelected.isNotBlank()) {
                val lunarSuffix = if (state.locale == AppLocale.EN) "(Lunar)" else "(ÂL)"
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                    Icon(Icons.Rounded.NightsStay, contentDescription = null, tint = c.primary, modifier = Modifier.size(13.dp))
                    Text("$lunarSelected $lunarSuffix", color = c.primary, fontSize = 13.sp, fontWeight = FontWeight.Medium)
                }
            }
        }
    }
}

@Composable
internal fun CalendarDayCellV1(
    cell: WeekDayCellDto,
    showLunar: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val c = NotoThemeTokens.colors
    val isLunarHighlight = cell.lunarLabel.startsWith("1/") || cell.lunarLabel.startsWith("Mùng 1") ||
        cell.lunarLabel.startsWith("15/") || cell.lunarLabel == "15"
    val lunarColor = when {
        cell.isSelected -> c.primary
        isLunarHighlight && cell.isCurrentMonth -> c.destructive
        else -> c.textMuted
    }
    Column(
        modifier = modifier
            .clip(RoundedCornerShape(8.dp))
            .clickable(onClick = onClick)
            .padding(vertical = 4.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        NotoDayNumberBox(
            day = cell.solarDay,
            isSelected = cell.isSelected,
            isToday = cell.isToday,
            isCurrentMonth = cell.isCurrentMonth,
        )
        if (showLunar) {
            Text(
                text = cell.lunarLabel,
                color = lunarColor,
                fontSize = 10.sp,
                maxLines = 1,
                modifier = Modifier.alpha(if (cell.isCurrentMonth || cell.isSelected) 1f else 0.45f),
            )
        }
        Box(
            modifier = Modifier
                .size(6.dp)
                .alpha(if (cell.hasTasks || cell.taskCount > 0) 1f else 0f)
                .clip(CircleShape)
                .background(if (cell.isSelected) c.primary else c.info),
        )
    }
}
