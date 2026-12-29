package com.notoplus.feature.tasks

import android.app.DatePickerDialog
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.NightsStay
import androidx.compose.material.icons.rounded.Remove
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoBanner
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoModalActionFooter
import com.notoplus.core.ui.components.NotoRemovableChip
import com.notoplus.core.ui.components.NotoSegmentedControl
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.formatRepeatSummaryFromJson
import java.util.Calendar

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun CustomRepeatSheet(
    initialJson: String?,
    locale: AppLocale,
    dateFormat: AppDateFormat,
    onApply: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    val ctx = LocalContext.current
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var draft by remember(initialJson) { mutableStateOf(CustomRepeatCodec.parse(initialJson)) }
    var addYearMonth by remember { mutableIntStateOf(1) }
    var addYearDay by remember { mutableIntStateOf(1) }

    val encoded = remember(draft) { CustomRepeatCodec.encode(draft) }
    val liveSummary = remember(encoded, locale) { formatRepeatSummaryFromJson(encoded, locale.wire) }
    val units = listOf("Day" to s.repeatUnitDay, "Week" to s.repeatUnitWeek, "Month" to s.repeatUnitMonth, "Year" to s.repeatUnitYear)
    val jsOrder = listOf(1, 2, 3, 4, 5, 6, 0)
    val positions = listOf(1 to s.repeatPosFirst, 2 to s.repeatPosSecond, 3 to s.repeatPosThird, 4 to s.repeatPosFourth, -1 to s.repeatPosLast)

    V1OptionSheet(title = s.repeatCustomLabel, onDismiss = onDismiss, scrollable = true) {
        Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            if (liveSummary.isNotBlank()) NotoBanner(text = liveSummary, toneColor = c.primary)

            NotoSegmentedControl(
                labels = units.map { it.second },
                selectedIndex = units.indexOfFirst { it.first == draft.unit }.coerceAtLeast(0),
                onSelect = { idx -> draft = draft.copy(unit = units[idx].first) },
                modifier = Modifier.fillMaxWidth(),
            )

            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                Text(s.repeatEveryLabel, color = c.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.Medium)
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    NotoActionIconBtn(Icons.Rounded.Remove, null, tone = c.textPrimary, containerColor = c.surfaceSecondary, onClick = {
                        draft = draft.copy(interval = (draft.interval - 1).coerceAtLeast(1))
                    })
                    Text("${draft.interval}", color = c.primary, fontSize = 16.sp, fontWeight = FontWeight.Bold)
                    NotoActionIconBtn(Icons.Rounded.Add, null, tone = c.primary, containerColor = c.primarySoft, onClick = {
                        draft = draft.copy(interval = (draft.interval + 1).coerceAtMost(99))
                    })
                }
            }

            if (draft.unit == "Month" || draft.unit == "Year") {
                NotoSegmentedControl(
                    labels = listOf(s.dateSolarMode, s.dateLunarMode),
                    icons = listOf(Icons.Rounded.WbSunny, Icons.Rounded.NightsStay),
                    selectedIndex = if (draft.isLunar) 1 else 0,
                    onSelect = { draft = draft.copy(isLunar = it == 1) },
                    modifier = Modifier.fillMaxWidth(),
                )
            }

            if (draft.unit == "Day") {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                    Text(s.repeatSkipWeekends, color = c.textPrimary, fontSize = 14.sp)
                    Switch(checked = draft.skipWeekends, onCheckedChange = { draft = draft.copy(skipWeekends = it) })
                }
            }

            if (draft.unit == "Week") {
                Text(s.repeatWeekDaysLabel, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    jsOrder.forEachIndexed { i, jsDay ->
                        val active = jsDay in draft.weekDays
                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .clip(RoundedCornerShape(10.dp))
                                .background(if (active) c.primary else c.surfaceSecondary)
                                .clickable {
                                    val next = if (active && draft.weekDays.size > 1) draft.weekDays - jsDay else draft.weekDays + jsDay
                                    draft = draft.copy(weekDays = next)
                                }
                                .padding(vertical = 10.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(s.weekdaysShort.getOrElse(i) { "" }, color = if (active) c.onPrimary else c.textPrimary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                        }
                    }
                }
            }

            if (draft.unit == "Month") {
                NotoSegmentedControl(
                    labels = listOf(s.repeatMonthModeEach, s.repeatMonthModeOnThe),
                    selectedIndex = if (draft.monthMode == "on_the") 1 else 0,
                    onSelect = { draft = draft.copy(monthMode = if (it == 1) "on_the" else "each") },
                    modifier = Modifier.fillMaxWidth(),
                )
                if (draft.monthMode == "each") {
                    val maxD = if (draft.isLunar) 30 else 31
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        for (d in 1..maxD) {
                            val active = d in draft.monthDays
                            Box(
                                modifier = Modifier
                                    .size(36.dp)
                                    .clip(RoundedCornerShape(8.dp))
                                    .background(if (active) c.primary else c.surfaceSecondary)
                                    .border(1.dp, if (active) c.primary else Color.Transparent, RoundedCornerShape(8.dp))
                                    .clickable {
                                        val next = if (active && draft.monthDays.size > 1) draft.monthDays - d else draft.monthDays + d
                                        draft = draft.copy(monthDays = next)
                                    },
                                contentAlignment = Alignment.Center,
                            ) {
                                Text("$d", color = if (active) c.onPrimary else c.textPrimary, fontSize = 12.sp, fontWeight = FontWeight.Medium)
                            }
                        }
                    }
                } else {
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        for ((pos, lbl) in positions) {
                            NotoChip(lbl, draft.monthPos == pos, { draft = draft.copy(monthPos = pos) })
                        }
                    }
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        jsOrder.forEachIndexed { idx, jsDay ->
                            NotoChip(s.weekdaysShort.getOrElse(idx) { "" }, draft.monthPosDay == jsDay, { draft = draft.copy(monthPosDay = jsDay) })
                        }
                    }
                }
            }

            if (draft.unit == "Year") {
                NotoSegmentedControl(
                    labels = listOf(s.repeatMonthModeEach, s.repeatMonthModeOnThe),
                    selectedIndex = if (draft.yearMode == "on_the") 1 else 0,
                    onSelect = { draft = draft.copy(yearMode = if (it == 1) "on_the" else "each") },
                    modifier = Modifier.fillMaxWidth(),
                )
                if (draft.yearMode == "on_the") {
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        for (m in 1..12) NotoChip("T$m", draft.yearOnTheMonth == m, { draft = draft.copy(yearOnTheMonth = m) })
                    }
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        for ((pos, lbl) in positions) NotoChip(lbl, draft.yearOnThePos == pos, { draft = draft.copy(yearOnThePos = pos) })
                    }
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        jsOrder.forEachIndexed { idx, jsDay ->
                            NotoChip(s.weekdaysShort.getOrElse(idx) { "" }, draft.yearOnTheDay == jsDay, { draft = draft.copy(yearOnTheDay = jsDay) })
                        }
                    }
                } else {
                    Text(s.repeatYearDatesLabel, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        for ((m, d) in draft.yearDates) {
                            NotoRemovableChip(
                                label = "$d/$m",
                                onClick = {},
                                onRemove = if (draft.yearDates.size > 1) ({ draft = draft.copy(yearDates = draft.yearDates - (m to d)) }) else null,
                            )
                        }
                    }
                    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        NotoChip("${s.repeatUnitMonth}: $addYearMonth", true, { addYearMonth = if (addYearMonth >= 12) 1 else addYearMonth + 1 })
                        val maxD = if (draft.isLunar) 30 else 31
                        NotoChip("${s.repeatUnitDay}: ${addYearDay.coerceAtMost(maxD)}", true, { addYearDay = if (addYearDay >= maxD) 1 else addYearDay + 1 })
                        NotoActionIconBtn(Icons.Rounded.Add, s.repeatAddDateLabel, tone = c.primary, containerColor = c.primarySoft, onClick = {
                            val pair = addYearMonth to addYearDay.coerceAtMost(maxD)
                            if (pair !in draft.yearDates) draft = draft.copy(yearDates = draft.yearDates + pair)
                        })
                    }
                }
            }

            NotoDivider(inset = 0.dp)
            Text(s.repeatEndLabel, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
            val endModes = listOf("never" to s.repeatEndNever, "date" to s.repeatEndOnDate, "occurrences" to s.repeatEndAfter)
            NotoSegmentedControl(
                labels = endModes.map { it.second },
                selectedIndex = endModes.indexOfFirst { it.first == draft.endMode }.coerceAtLeast(0),
                onSelect = { idx ->
                    val mode = endModes[idx].first
                    val defEnd = draft.endDateMs ?: TaskDateHelpers.shiftLocalMonthsMidnightMs(TaskDateHelpers.localMidnightMs(), 3)
                    draft = draft.copy(endMode = mode, endDateMs = if (mode == "date") defEnd else draft.endDateMs)
                },
                modifier = Modifier.fillMaxWidth(),
            )

            if (draft.endMode == "date") {
                val endMs = draft.endDateMs ?: TaskDateHelpers.localMidnightMs()
                NotoChip(
                    label = TaskDateHelpers.formatDate(endMs, dateFormat),
                    selected = true,
                    onClick = {
                        val cal = Calendar.getInstance().apply { timeInMillis = endMs }
                        DatePickerDialog(ctx, { _, y, m, d ->
                            val picked = Calendar.getInstance().apply { set(y, m, d, 0, 0, 0); set(Calendar.MILLISECOND, 0) }
                            draft = draft.copy(endDateMs = picked.timeInMillis)
                        }, cal.get(Calendar.YEAR), cal.get(Calendar.MONTH), cal.get(Calendar.DAY_OF_MONTH)).show()
                    },
                )
            } else if (draft.endMode == "occurrences") {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    NotoActionIconBtn(Icons.Rounded.Remove, null, tone = c.textPrimary, containerColor = c.surfaceSecondary, onClick = {
                        draft = draft.copy(endOccurrences = (draft.endOccurrences - 1).coerceAtLeast(1))
                    })
                    Text("${draft.endOccurrences} ${s.repeatTimesSuffix}", color = c.primary, fontSize = 15.sp, fontWeight = FontWeight.SemiBold)
                    NotoActionIconBtn(Icons.Rounded.Add, null, tone = c.primary, containerColor = c.primarySoft, onClick = {
                        draft = draft.copy(endOccurrences = (draft.endOccurrences + 1).coerceAtMost(999))
                    })
                }
            }

            NotoModalActionFooter(
                cancelDesc = s.cancel,
                confirmDesc = s.confirm,
                confirmEnabled = true,
                onCancel = onDismiss,
                onConfirm = { onApply(encoded) },
            )
        }
    }
}
