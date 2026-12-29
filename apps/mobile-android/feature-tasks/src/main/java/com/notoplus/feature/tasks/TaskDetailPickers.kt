package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Alarm
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.Notifications
import androidx.compose.material.icons.rounded.NotificationsActive
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.Icon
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
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoIconBadge
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoPrimaryButton
import com.notoplus.core.ui.components.NotoRemovableChip
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import uniffi.notoplus_mobile_ffi.ReminderDto
import uniffi.notoplus_mobile_ffi.TagDto

@Composable
internal fun DetailPanelBox(content: @Composable ColumnScope.() -> Unit) {
    Column(modifier = Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(14.dp), content = content)
}

@Composable
internal fun TaskDatePickerPanel(
    scheduledDateMs: Long?,
    dueDateMs: Long?,
    hasTime: Boolean,
    dateFormat: AppDateFormat,
    onSetDates: (Long?, Long?) -> Unit,
) = TaskInlineCalendarPanel(scheduledDateMs, dueDateMs, hasTime, dateFormat, onSetDates)

/** 1:1 port of Desktop `render_reminder_popover`: multi-select vertical preset list + Custom + Notification/Alarm mode + Constant. */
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
    var customOpen by remember(key) { mutableStateOf(false) }
    var customValue by remember(key) { mutableStateOf("") }
    var customUnitIdx by remember(key) { mutableIntStateOf(0) }

    val presets = if (hasTime) {
        listOf(0L to s.reminderAtTime, -5L to s.pickerReminder5m, -15L to s.reminderBefore15m, -30L to s.reminderBefore30m, -60L to s.reminderBefore1h, -1440L to "-1d")
    } else {
        listOf(540L to s.reminderAllDay9am, -900L to "-1d 09:00", -2340L to "-2d 09:00", -9540L to "-1w 09:00")
    }

    Column(modifier = Modifier.fillMaxWidth()) {
        presets.forEachIndexed { idx, (offset, label) ->
            if (idx > 0) NotoDivider()
            val active = reminders.any { it.isRelative && it.offsetMinutes == offset }
            NotoListItem(
                title = label,
                leadingIcon = if (isAlarmMode) Icons.Rounded.Alarm else Icons.Rounded.Notifications,
                leadingTint = if (active) (if (isAlarmMode) c.warning else c.primary) else c.textMuted,
                selected = active,
                onClick = {
                    val toggled = TaskDateHelpers.toggleRelativeReminder(reminders, offset, isAlarmMode, snoozeMins.toLong(), isConstant, ringtoneUri)
                    onChangeReminders(toggled.map { it.copy(isAlarm = isAlarmMode, isConstant = isConstant, ringtonePath = ringtoneUri) })
                },
            )
        }
        NotoDivider()
        NotoListItem(title = s.reminderCustomTitle, leadingIcon = Icons.Rounded.Add, leadingTint = c.primary, onClick = { customOpen = !customOpen })
        if (customOpen) {
            Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                NotoInputField(customValue, { customValue = it.filter { ch -> ch.isDigit() }.take(3) }, "15", keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number), modifier = Modifier.weight(1f))
                val units = listOf("m" to 1L, "h" to 60L, "d" to 1440L)
                units.forEachIndexed { idx, (uLbl, _) -> NotoChip(uLbl, customUnitIdx == idx, { customUnitIdx = idx }) }
                NotoActionIconBtn(Icons.Rounded.Add, s.create, tone = c.onPrimary, containerColor = c.primary, onClick = {
                    val n = customValue.toLongOrNull()?.takeIf { it > 0L } ?: return@NotoActionIconBtn
                    val mins = n * units[customUnitIdx].second
                    val offset = if (hasTime) -mins else -(mins - 540L).coerceAtLeast(1L)
                    onChangeReminders(TaskDateHelpers.toggleRelativeReminder(reminders, offset, isAlarmMode, snoozeMins.toLong(), isConstant, ringtoneUri))
                    customValue = ""
                })
            }
        }

        NotoDivider(inset = 0.dp)
        Column(modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 14.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                val applyMode: (Boolean) -> Unit = { alarm ->
                    isAlarmMode = alarm
                    if (alarm && reminders.isEmpty()) {
                        val defOff = if (hasTime) 0L else 540L
                        onChangeReminders(TaskDateHelpers.toggleRelativeReminder(emptyList(), defOff, true, snoozeMins.toLong(), isConstant, ringtoneUri))
                    } else if (reminders.isNotEmpty()) {
                        onChangeReminders(reminders.map { it.copy(isAlarm = alarm, snoozeMinutes = snoozeMins.toLong(), ringtonePath = ringtoneUri) })
                    }
                }
                if (!isAlarmMode) NotoPrimaryButton(s.pickerNotificationMode, { applyMode(false) }, Modifier.weight(1f), icon = Icons.Rounded.Notifications)
                else NotoSecondaryButton(s.pickerNotificationMode, { applyMode(false) }, Modifier.weight(1f), icon = Icons.Rounded.Notifications)
                if (isAlarmMode) NotoPrimaryButton(s.pickerAlarmMode, { applyMode(true) }, Modifier.weight(1f), icon = Icons.Rounded.Alarm)
                else NotoSecondaryButton(s.pickerAlarmMode, { applyMode(true) }, Modifier.weight(1f), icon = Icons.Rounded.Alarm)
            }

            if (isAlarmMode) {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    for (sn in listOf(5, 10, 15, 30)) {
                        NotoChip("${s.snoozeMinutesLabel} ${sn}m", snoozeMins == sn, {
                            snoozeMins = sn
                            if (reminders.isNotEmpty()) onChangeReminders(reminders.map { it.copy(snoozeMinutes = sn.toLong()) })
                        })
                    }
                }
                NotoListItem(s.alarmRingtoneLabel, subtitle = ringtoneTitle ?: s.alarmRingtoneSystemDefault, leadingIcon = Icons.Rounded.MusicNote, leadingTint = c.warning, hasChevron = true, onClick = { ringtoneOpen = true })
                NotoSecondaryButton(s.alarmTestButton, { AlarmSyncCoordinator.triggerTestAlarm(context, s.alarmTestButton) }, Modifier.fillMaxWidth(), icon = Icons.Rounded.NotificationsActive)
            }

            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                NotoIconBadge(Icons.Rounded.NotificationsActive, if (isConstant) c.primary else c.textMuted)
                Text(s.constantReminderLabel, color = c.textPrimary, fontSize = 14.sp, modifier = Modifier.weight(1f))
                Switch(checked = isConstant, onCheckedChange = { next ->
                    isConstant = next
                    if (reminders.isNotEmpty()) onChangeReminders(reminders.map { it.copy(isConstant = next, snoozeMinutes = snoozeMins.toLong()) })
                })
            }

            val customReminders = reminders.filter { rem -> presets.none { it.first == rem.offsetMinutes } }
            if (customReminders.isNotEmpty()) {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    for (rem in customReminders) {
                        NotoRemovableChip(TaskDateHelpers.formatReminderLabel(rem, hasTime, s), {}, { onChangeReminders(reminders.filterNot { it.id == rem.id }) }, toneColor = if (rem.isAlarm) c.warning else c.primary)
                    }
                }
            }
        }
    }

    if (ringtoneOpen) {
        RingtonePickerSheet(ringtoneUri, { uri, title ->
            ringtoneUri = uri; ringtoneTitle = title
            if (reminders.isNotEmpty()) onChangeReminders(reminders.map { it.copy(ringtonePath = uri) })
            ringtoneOpen = false
        }, { ringtoneOpen = false })
    }
}

/** 1:1 port of Desktop `render_tags_popover`: Search + Inline Create + vertical colored-dot list. */
@Composable
internal fun TaskTagsPickerPanel(
    key: Any,
    selectedTags: List<String>,
    allTags: List<TagDto>,
    onChangeTags: (List<String>) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var query by remember(key) { mutableStateOf("") }
    val tagColors = remember(allTags, c.primary) { buildTagColorMap(allTags, c.primary) }
    val cleanQuery = query.trim().removePrefix("#")
    val qLow = cleanQuery.lowercase()
    val candidates = (selectedTags + allTags.map { it.name })
        .distinctBy { it.lowercase() }
        .sortedBy { it.lowercase() }
        .filter { qLow.isEmpty() || it.lowercase().contains(qLow) }
    val exactExists = cleanQuery.isNotEmpty() && candidates.any { it.equals(cleanQuery, ignoreCase = true) }

    Column(modifier = Modifier.fillMaxWidth()) {
        Box(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp)) {
            NotoInputField(
                value = query,
                onValueChange = { query = it },
                placeholder = s.pickerSearchOrCreateTagHint,
                showClearButton = true,
                leadingIcon = { Icon(Icons.Rounded.Search, contentDescription = null, tint = c.textMuted, modifier = Modifier.size(18.dp)) },
            )
        }
        if (cleanQuery.isNotEmpty() && !exactExists) {
            Box(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 4.dp)) {
                NotoPrimaryButton("${s.create} \"#$cleanQuery\"", { onChangeTags(selectedTags + cleanQuery); query = "" }, Modifier.fillMaxWidth(), icon = Icons.Rounded.Add)
            }
        }
        candidates.forEachIndexed { idx, tag ->
            if (idx > 0) NotoDivider()
            val active = selectedTags.any { it.equals(tag, ignoreCase = true) }
            val dotCol = tagColors[tag.lowercase()] ?: c.primary
            NotoListItem(
                title = "#$tag",
                leadingContent = { Box(Modifier.size(10.dp).clip(CircleShape).background(dotCol)) },
                selected = active,
                onClick = {
                    val next = if (active) selectedTags.filterNot { it.equals(tag, ignoreCase = true) } else selectedTags + tag
                    onChangeTags(next)
                },
            )
        }
    }
}
