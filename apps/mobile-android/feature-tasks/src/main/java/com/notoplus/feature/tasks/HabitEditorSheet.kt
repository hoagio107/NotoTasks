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
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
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
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoModalActionFooter
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoPaletteSwatches
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.core.ui.theme.parseHexColor
import uniffi.notoplus_mobile_ffi.HabitRowDto
import uniffi.notoplus_mobile_ffi.HabitUpsertInputDto
import uniffi.notoplus_mobile_ffi.MobileHabitFrequencyKind
import uniffi.notoplus_mobile_ffi.MobileHabitGoalType
import uniffi.notoplus_mobile_ffi.MobileHabitTimeOfDay

private val HABIT_ICON_KEYS = listOf("flame", "heart", "book", "sun", "moon", "target", "rocket", "star", "zap", "bulb")

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun HabitEditorSheet(
    editing: HabitRowDto?,
    onSave: (HabitUpsertInputDto, String?) -> Unit,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var name by remember(editing?.id) { mutableStateOf(editing?.name.orEmpty()) }
    var desc by remember(editing?.id) { mutableStateOf(editing?.description.orEmpty()) }
    var colorHex by remember(editing?.id) { mutableStateOf(editing?.color ?: NotoPaletteSwatches.first()) }
    var iconKey by remember(editing?.id) { mutableStateOf(editing?.icon ?: "flame") }
    var goalType by remember(editing?.id) { mutableStateOf(editing?.goalType ?: MobileHabitGoalType.CHECK) }
    var targetText by remember(editing?.id) { mutableStateOf((editing?.targetValue ?: 8).toString()) }
    var unit by remember(editing?.id) { mutableStateOf(editing?.unit.orEmpty()) }
    var freqKind by remember(editing?.id) { mutableStateOf(editing?.frequencyKind ?: MobileHabitFrequencyKind.DAILY) }
    var specificDays by remember(editing?.id) { mutableStateOf(editing?.specificDays?.toSet() ?: setOf(1, 2, 3, 4, 5)) }
    var weeklyTarget by remember(editing?.id) { mutableIntStateOf((editing?.weeklyTarget ?: 3).coerceIn(1, 7)) }
    var timeOfDay by remember(editing?.id) { mutableStateOf(editing?.timeOfDay ?: MobileHabitTimeOfDay.ANYTIME) }
    var remEnabled by remember(editing?.id) { mutableStateOf(editing?.reminderEnabled ?: false) }
    var remHhmm by remember(editing?.id) { mutableStateOf(editing?.reminderHhmm?.ifBlank { "09:00" } ?: "09:00") }
    var remIsAlarm by remember(editing?.id) { mutableStateOf(editing?.reminderIsAlarm ?: false) }

    val accent = parseHexColor(colorHex, c.primary)

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        containerColor = c.popover,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(start = 18.dp, end = 18.dp, bottom = 24.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(
                if (editing == null) s.habitNewTitle else s.habitEditTitle,
                color = c.textPrimary,
                fontSize = 18.sp,
                fontWeight = FontWeight.Bold,
            )
            NotoInputField(value = name, onValueChange = { name = it }, placeholder = s.habitNameHint)
            NotoInputField(value = desc, onValueChange = { desc = it }, placeholder = s.habitDescHint)

            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                NotoPaletteSwatches.forEach { hex ->
                    val swatch = parseHexColor(hex, c.primary)
                    val active = colorHex.equals(hex, ignoreCase = true)
                    Box(
                        modifier = Modifier
                            .size(28.dp)
                            .clip(CircleShape)
                            .background(swatch)
                            .border(2.dp, if (active) c.textPrimary else Color.Transparent, CircleShape)
                            .clickable { colorHex = hex },
                    )
                }
            }

            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                HABIT_ICON_KEYS.forEach { key ->
                    val active = iconKey == key
                    Box(
                        modifier = Modifier
                            .size(36.dp)
                            .clip(RoundedCornerShape(10.dp))
                            .background(if (active) accent.copy(alpha = 0.16f) else c.surfaceSecondary)
                            .border(1.dp, if (active) accent else Color.Transparent, RoundedCornerShape(10.dp))
                            .clickable { iconKey = key },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(habitIconVector(key), contentDescription = key, tint = if (active) accent else c.textMuted, modifier = Modifier.size(18.dp))
                    }
                }
            }

            Text(s.habitGoalLabel, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                NotoChip(label = s.habitGoalCheck, selected = goalType == MobileHabitGoalType.CHECK, onClick = { goalType = MobileHabitGoalType.CHECK })
                NotoChip(label = s.habitGoalCount, selected = goalType == MobileHabitGoalType.COUNT, onClick = { goalType = MobileHabitGoalType.COUNT })
            }
            if (goalType == MobileHabitGoalType.COUNT) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    NotoInputField(value = targetText, onValueChange = { targetText = it.filter(Char::isDigit) }, placeholder = s.habitTargetLabel, modifier = Modifier.width(110.dp))
                    NotoInputField(value = unit, onValueChange = { unit = it }, placeholder = s.habitUnitHint, modifier = Modifier.weight(1f))
                }
            }

            Text(s.habitFreqLabel, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                NotoChip(label = s.habitFreqDaily, selected = freqKind == MobileHabitFrequencyKind.DAILY, onClick = { freqKind = MobileHabitFrequencyKind.DAILY })
                NotoChip(label = s.habitFreqSpecific, selected = freqKind == MobileHabitFrequencyKind.SPECIFIC_DAYS, onClick = { freqKind = MobileHabitFrequencyKind.SPECIFIC_DAYS })
                NotoChip(label = s.habitFreqWeekly, selected = freqKind == MobileHabitFrequencyKind.TIMES_PER_WEEK, onClick = { freqKind = MobileHabitFrequencyKind.TIMES_PER_WEEK })
            }

            if (freqKind == MobileHabitFrequencyKind.SPECIFIC_DAYS) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    s.weekdaysShort.take(7).forEachIndexed { idx, lbl ->
                        val dayCode = if (idx == 6) 0 else idx + 1
                        val active = dayCode in specificDays
                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .clip(RoundedCornerShape(8.dp))
                                .background(if (active) c.primary else c.surfaceSecondary)
                                .clickable {
                                    specificDays = if (active && specificDays.size > 1) specificDays - dayCode else specificDays + dayCode
                                }
                                .padding(vertical = 8.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(lbl, color = if (active) c.onPrimary else c.textPrimary, fontSize = 12.sp, fontWeight = FontWeight.Medium)
                        }
                    }
                }
            } else if (freqKind == MobileHabitFrequencyKind.TIMES_PER_WEEK) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    (1..7).forEach { n ->
                        val active = weeklyTarget == n
                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .clip(RoundedCornerShape(8.dp))
                                .background(if (active) c.primary else c.surfaceSecondary)
                                .clickable { weeklyTarget = n }
                                .padding(vertical = 8.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text("$n", color = if (active) c.onPrimary else c.textPrimary, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                        }
                    }
                }
            }

            Text(s.habitTimeOfDayLabel, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                NotoChip(label = s.habitTimeAnytime, selected = timeOfDay == MobileHabitTimeOfDay.ANYTIME, onClick = { timeOfDay = MobileHabitTimeOfDay.ANYTIME })
                NotoChip(label = s.habitTimeMorning, selected = timeOfDay == MobileHabitTimeOfDay.MORNING, onClick = { timeOfDay = MobileHabitTimeOfDay.MORNING })
                NotoChip(label = s.habitTimeAfternoon, selected = timeOfDay == MobileHabitTimeOfDay.AFTERNOON, onClick = { timeOfDay = MobileHabitTimeOfDay.AFTERNOON })
                NotoChip(label = s.habitTimeEvening, selected = timeOfDay == MobileHabitTimeOfDay.EVENING, onClick = { timeOfDay = MobileHabitTimeOfDay.EVENING })
            }

            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                Text(s.habitReminderLabel, color = c.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.Medium)
                Switch(checked = remEnabled, onCheckedChange = { remEnabled = it })
            }
            if (remEnabled) {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    NotoInputField(value = remHhmm, onValueChange = { remHhmm = it }, placeholder = "09:00", modifier = Modifier.width(120.dp))
                    Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                        Text(s.alarmModeTitle, color = c.textPrimary, fontSize = 13.sp)
                        Switch(checked = remIsAlarm, onCheckedChange = { remIsAlarm = it })
                    }
                }
            }

            NotoModalActionFooter(
                cancelDesc = s.cancel,
                confirmDesc = s.save,
                confirmEnabled = name.trim().isNotEmpty(),
                onCancel = onDismiss,
                onConfirm = {
                    val trimmedName = name.trim()
                    if (trimmedName.isEmpty()) return@NotoModalActionFooter
                    val dto = HabitUpsertInputDto(
                        name = trimmedName,
                        description = desc.trim().ifEmpty { null },
                        icon = iconKey,
                        color = colorHex,
                        goalType = goalType,
                        targetValue = (targetText.toIntOrNull() ?: 1).coerceAtLeast(1),
                        stepValue = 1,
                        unit = unit.trim(),
                        frequencyKind = freqKind,
                        specificDays = specificDays.sorted(),
                        weeklyTarget = weeklyTarget.coerceIn(1, 7),
                        timeOfDay = timeOfDay,
                        reminderEnabled = remEnabled,
                        reminderHhmm = remHhmm.trim().ifEmpty { "09:00" },
                        reminderIsAlarm = remIsAlarm,
                    )
                    onSave(dto, editing?.id)
                },
            )
        }
    }
}
