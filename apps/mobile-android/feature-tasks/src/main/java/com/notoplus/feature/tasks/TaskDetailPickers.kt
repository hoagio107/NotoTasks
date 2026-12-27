package com.notoplus.feature.tasks

import android.app.TimePickerDialog
import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Alarm
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.NotificationsActive
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import uniffi.notoplus_mobile_ffi.ReminderDto

@Composable
internal fun DetailPanelBox(content: @Composable ColumnScope.() -> Unit) {
    val c = NotoThemeTokens.colors
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(c.surfaceSecondary.copy(alpha = 0.5f))
            .padding(12.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
        content = content,
    )
}

@Composable
internal fun TaskDatePickerPanel(
    scheduledDateMs: Long?,
    dueDateMs: Long?,
    hasTime: Boolean,
    dateFormat: AppDateFormat,
    onSetDates: (Long?, Long?) -> Unit,
) = TaskInlineCalendarPanel(scheduledDateMs, dueDateMs, hasTime, dateFormat, onSetDates)

@Composable
internal fun TaskTimePickerPanel(
    scheduledDateMs: Long?,
    hasTime: Boolean,
    onSetTime: (Long, Boolean) -> Unit,
) {
    val context = LocalContext.current
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val baseMs = scheduledDateMs ?: TaskDateHelpers.localMidnightMs()

    DetailPanelBox {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(s.timeLabel, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
            if (hasTime && scheduledDateMs != null) {
                NotoBadge(TaskDateHelpers.formatTimeHm(scheduledDateMs), c.primary)
            }
        }
        Row(
            modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            for ((h, m) in listOf(8 to 0, 9 to 0, 14 to 0, 18 to 0, 20 to 0)) {
                val lbl = "%02d:%02d".format(h, m)
                val active = hasTime && scheduledDateMs != null && TaskDateHelpers.formatTimeHm(scheduledDateMs) == lbl
                NotoChip(lbl, active, { onSetTime(TaskDateHelpers.applyTimeOnDate(baseMs, h, m), true) })
            }
            NotoChip(s.timeLabel, false, {
                val (h, m) = TaskDateHelpers.extractHourMinute(baseMs)
                TimePickerDialog(context, { _, pickedH, pickedM ->
                    onSetTime(TaskDateHelpers.applyTimeOnDate(baseMs, pickedH, pickedM), true)
                }, h, m, true).show()
            })
            if (hasTime && scheduledDateMs != null) {
                NotoChip(s.clearTime, false, { onSetTime(TaskDateHelpers.localMidnightMs(scheduledDateMs), false) })
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun TaskRemindersPickerPanel(
    key: Any,
    reminders: List<ReminderDto>,
    hasTime: Boolean,
    onChangeReminders: (List<ReminderDto>) -> Unit,
) {
    val context = LocalContext.current
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var isAlarmMode by remember(key) {
        mutableStateOf(if (reminders.isNotEmpty()) reminders.any { it.isAlarm } else AlarmSyncCoordinator.readDefaultAlarmEnabled(context))
    }
    var isConstant by remember(key) { mutableStateOf(reminders.any { it.isConstant }) }
    var snoozeMins by remember(key) {
        mutableIntStateOf((reminders.firstOrNull()?.snoozeMinutes ?: AlarmSyncCoordinator.readDefaultSnoozeMinutes(context).toLong()).toInt())
    }
    var ringtoneUri by remember(key) { mutableStateOf(reminders.firstOrNull()?.ringtonePath ?: AlarmSyncCoordinator.readDefaultRingtoneUri(context)) }
    var ringtoneTitle by remember(key) { mutableStateOf(AlarmSyncCoordinator.readDefaultRingtoneTitle(context)) }
    var ringtoneOpen by remember { mutableStateOf(false) }
    var customValue by remember(key) { mutableStateOf("") }
    var customUnitIdx by remember(key) { mutableIntStateOf(0) }

    DetailPanelBox {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Icon(Icons.Rounded.Alarm, contentDescription = null, tint = if (isAlarmMode) c.warning else c.textMuted, modifier = Modifier.size(20.dp))
            Column(Modifier.weight(1f)) {
                Text(s.alarmModeTitle, color = c.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.Medium)
                Text(s.alarmModeDesc, color = c.textMuted, fontSize = 12.sp)
            }
            Switch(checked = isAlarmMode, onCheckedChange = { next ->
                isAlarmMode = next
                if (next && reminders.isEmpty()) {
                    val defOffset = if (hasTime) 0L else 540L
                    onChangeReminders(
                        TaskDateHelpers.toggleRelativeReminder(emptyList(), defOffset, true, snoozeMins.toLong(), isConstant, ringtoneUri),
                    )
                } else if (reminders.isNotEmpty()) {
                    onChangeReminders(reminders.map { it.copy(isAlarm = next, snoozeMinutes = snoozeMins.toLong(), ringtonePath = ringtoneUri) })
                }
            })
        }

        if (isAlarmMode) {
            Row(modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                for (sn in listOf(5, 10, 15, 30)) {
                    NotoChip("${s.snoozeMinutesLabel} ${sn}m", snoozeMins == sn, {
                        snoozeMins = sn
                        if (reminders.isNotEmpty()) onChangeReminders(reminders.map { it.copy(snoozeMinutes = sn.toLong()) })
                    })
                }
            }
            NotoListItem(
                title = s.alarmRingtoneLabel,
                subtitle = ringtoneTitle ?: s.alarmRingtoneSystemDefault,
                leadingIcon = Icons.Rounded.MusicNote,
                leadingTint = c.warning,
                hasChevron = true,
                onClick = { ringtoneOpen = true },
            )
            NotoSecondaryButton(
                text = s.alarmTestButton,
                icon = Icons.Rounded.NotificationsActive,
                onClick = { AlarmSyncCoordinator.triggerTestAlarm(context, s.alarmTestButton) },
                modifier = Modifier.fillMaxWidth(),
            )
        }

        NotoDivider(inset = 0.dp)
        val presets = if (hasTime) {
            listOf(
                0L to s.reminderAtTime,
                -15L to s.reminderBefore15m,
                -30L to s.reminderBefore30m,
                -60L to s.reminderBefore1h,
                -1440L to "-1d",
                -2880L to "-2d",
                -10080L to "-1w",
            )
        } else {
            listOf(480L to "08:00", 540L to s.reminderAllDay9am, 1080L to "18:00", -900L to "-1d 09:00", -2340L to "-2d 09:00", -9540L to "-1w 09:00")
        }
        Row(modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            for ((offset, label) in presets) {
                val active = reminders.any { it.isRelative && it.offsetMinutes == offset }
                NotoChip(label, active, {
                    val toggled = TaskDateHelpers.toggleRelativeReminder(reminders, offset, isAlarmMode, snoozeMins.toLong(), isConstant, ringtoneUri)
                    onChangeReminders(toggled.map { it.copy(isAlarm = isAlarmMode, isConstant = isConstant, ringtonePath = ringtoneUri) })
                })
            }
        }

        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            NotoInputField(
                value = customValue,
                onValueChange = { customValue = it.filter { ch -> ch.isDigit() }.take(3) },
                placeholder = s.reminderCustomTitle,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                modifier = Modifier.weight(1f),
            )
            val units = listOf(s.reminderUnitMinute to 1L, s.reminderUnitHour to 60L, s.reminderUnitDay to 1440L, s.reminderUnitWeek to 10080L)
            NotoChip(units[customUnitIdx].first, true, { customUnitIdx = (customUnitIdx + 1) % units.size })
            NotoActionIconBtn(Icons.Rounded.Add, s.create, tone = c.primary, containerColor = c.primarySoft, onClick = {
                val n = customValue.toLongOrNull()?.takeIf { it > 0L } ?: return@NotoActionIconBtn
                val mins = n * units[customUnitIdx].second
                val offset = if (hasTime) -mins else -(mins - 540L).coerceAtLeast(1L)
                onChangeReminders(TaskDateHelpers.toggleRelativeReminder(reminders, offset, isAlarmMode, snoozeMins.toLong(), isConstant, ringtoneUri))
                customValue = ""
            })
        }

        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
            Text(s.constantReminderLabel, color = c.textMuted, fontSize = 13.sp)
            Switch(checked = isConstant, onCheckedChange = { next ->
                isConstant = next
                if (reminders.isNotEmpty()) onChangeReminders(reminders.map { it.copy(isConstant = next, snoozeMinutes = snoozeMins.toLong()) })
            })
        }

        if (reminders.isNotEmpty()) {
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                for (rem in reminders) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        NotoBadge(
                            text = TaskDateHelpers.formatReminderLabel(rem, hasTime, s) + if (rem.isAlarm) " • ${s.alarmBadge}" else "",
                            toneColor = if (rem.isAlarm) c.warning else c.info,
                        )
                        IconButton(onClick = { onChangeReminders(reminders.filterNot { it.id == rem.id }) }) {
                            Icon(Icons.Rounded.Close, contentDescription = s.delete, tint = c.textMuted, modifier = Modifier.size(16.dp))
                        }
                    }
                }
            }
        }
    }

    if (ringtoneOpen) {
        RingtonePickerSheet(
            selectedUri = ringtoneUri,
            onSelect = { uri, title ->
                ringtoneUri = uri
                ringtoneTitle = title
                if (reminders.isNotEmpty()) onChangeReminders(reminders.map { it.copy(ringtonePath = uri) })
                ringtoneOpen = false
            },
            onDismiss = { ringtoneOpen = false },
        )
    }
}
