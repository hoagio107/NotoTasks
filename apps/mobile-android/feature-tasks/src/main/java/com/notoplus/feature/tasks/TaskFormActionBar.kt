package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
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
import androidx.compose.material.icons.automirrored.rounded.Label
import androidx.compose.material.icons.rounded.Alarm
import androidx.compose.material.icons.rounded.CalendarMonth
import androidx.compose.material.icons.rounded.Checklist
import androidx.compose.material.icons.rounded.Flag
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.HourglassEmpty
import androidx.compose.material.icons.rounded.Inbox
import androidx.compose.material.icons.rounded.Notifications
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material3.Icon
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
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoFormIconBtn
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoPrimaryButton
import com.notoplus.core.ui.components.NotoRemovableChip
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.core.ui.theme.parseHexColor
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.ReminderDto

internal enum class TaskFormSection {
    DATE,
    TIME,
    DURATION,
    PRIORITY,
    REMINDERS,
    TAGS,
    REPEAT,
    SUBTASKS,
    PROJECT,
}

internal data class TaskFormSummary(
    val scheduledDateMs: Long?,
    val dueDateMs: Long?,
    val hasTime: Boolean,
    val durationMinutes: Long?,
    val priority: MobilePriority,
    val reminders: List<ReminderDto>,
    val tags: List<String>,
    val repeatSummary: String,
    val subtasksCount: Int,
    val projectName: String?,
    val projectColorHex: String?,
)

internal data class TaskFormClearHandlers(
    val onClearDate: () -> Unit,
    val onClearTime: () -> Unit,
    val onClearDuration: () -> Unit,
    val onClearPriority: () -> Unit,
    val onClearReminders: () -> Unit,
    val onClearTags: () -> Unit,
    val onClearRepeat: () -> Unit,
    val onClearProject: () -> Unit,
)

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun TaskFormActionBar(
    summary: TaskFormSummary,
    activeSection: TaskFormSection?,
    dateFormat: AppDateFormat,
    onSelectSection: (TaskFormSection) -> Unit,
    clear: TaskFormClearHandlers,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val schedMs = summary.scheduledDateMs ?: summary.dueDateMs
    val hasAlarm = summary.reminders.any { it.isAlarm }
    val prioColor = if (summary.priority != MobilePriority.NONE) priorityToneColor(summary.priority, c) else c.primary

    Column(modifier = Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(4.dp),
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            NotoFormIconBtn(Icons.Rounded.CalendarMonth, s.scheduleDateLabel, schedMs != null, activeSection == TaskFormSection.DATE, { onSelectSection(TaskFormSection.DATE) })
            NotoFormIconBtn(Icons.Rounded.Schedule, s.timeLabel, summary.hasTime && schedMs != null, activeSection == TaskFormSection.TIME, { onSelectSection(TaskFormSection.TIME) })
            NotoFormIconBtn(Icons.Rounded.HourglassEmpty, s.durationLabel, (summary.durationMinutes ?: 0L) > 0L, activeSection == TaskFormSection.DURATION, { onSelectSection(TaskFormSection.DURATION) })
            NotoFormIconBtn(Icons.Rounded.Flag, s.priorityLabel, summary.priority != MobilePriority.NONE, activeSection == TaskFormSection.PRIORITY, { onSelectSection(TaskFormSection.PRIORITY) }, activeTint = prioColor)
            NotoFormIconBtn(
                icon = if (hasAlarm) Icons.Rounded.Alarm else Icons.Rounded.Notifications,
                contentDescription = s.remindersLabel,
                isActive = summary.reminders.isNotEmpty(),
                isOpen = activeSection == TaskFormSection.REMINDERS,
                onClick = { onSelectSection(TaskFormSection.REMINDERS) },
                activeTint = if (hasAlarm) c.warning else c.primary,
            )
            NotoFormIconBtn(Icons.AutoMirrored.Rounded.Label, s.tagsLabel, summary.tags.isNotEmpty(), activeSection == TaskFormSection.TAGS, { onSelectSection(TaskFormSection.TAGS) })
            NotoFormIconBtn(Icons.Rounded.Repeat, s.repeatLabel, summary.repeatSummary.isNotBlank(), activeSection == TaskFormSection.REPEAT, { onSelectSection(TaskFormSection.REPEAT) })
            NotoFormIconBtn(Icons.Rounded.Checklist, s.subtasksLabel, summary.subtasksCount > 0, activeSection == TaskFormSection.SUBTASKS, { onSelectSection(TaskFormSection.SUBTASKS) })
            NotoFormIconBtn(
                icon = if (summary.projectName != null) Icons.Rounded.Folder else Icons.Rounded.Inbox,
                contentDescription = summary.projectName ?: s.tabInbox,
                isActive = summary.projectName != null,
                isOpen = activeSection == TaskFormSection.PROJECT,
                onClick = { onSelectSection(TaskFormSection.PROJECT) },
                activeTint = summary.projectColorHex?.let { parseHexColor(it, c.primary) } ?: c.primary,
            )
        }

        val hasAnyChip = schedMs != null || (summary.durationMinutes ?: 0L) > 0L ||
            summary.priority != MobilePriority.NONE || summary.reminders.isNotEmpty() ||
            summary.repeatSummary.isNotBlank() || summary.tags.isNotEmpty() || summary.projectName != null
        if (hasAnyChip) {
            Row(
                modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                if (schedMs != null) {
                    val dateChipLabel = buildString {
                        append(TaskDateHelpers.formatDate(schedMs, dateFormat))
                        if (summary.scheduledDateMs != null && summary.dueDateMs != null && !TaskDateHelpers.isSameLocalDay(summary.scheduledDateMs, summary.dueDateMs)) {
                            append(" → ")
                            append(TaskDateHelpers.formatDate(summary.dueDateMs, dateFormat))
                        }
                    }
                    NotoRemovableChip(dateChipLabel, { onSelectSection(TaskFormSection.DATE) }, clear.onClearDate, icon = Icons.Rounded.CalendarMonth)
                }
                if (summary.hasTime && schedMs != null) {
                    NotoRemovableChip(TaskDateHelpers.formatTimeHm(schedMs), { onSelectSection(TaskFormSection.TIME) }, clear.onClearTime, icon = Icons.Rounded.Schedule)
                }
                summary.durationMinutes?.takeIf { it > 0L }?.let { mins ->
                    NotoRemovableChip(TaskDateHelpers.formatDurationHuman(mins), { onSelectSection(TaskFormSection.DURATION) }, clear.onClearDuration, icon = Icons.Rounded.HourglassEmpty)
                }
                if (summary.priority != MobilePriority.NONE) {
                    NotoRemovableChip(TaskDateHelpers.priorityLabel(summary.priority, s), { onSelectSection(TaskFormSection.PRIORITY) }, clear.onClearPriority, toneColor = prioColor, icon = Icons.Rounded.Flag)
                }
                if (summary.reminders.isNotEmpty()) {
                    val remLabel = if (hasAlarm) "${s.alarmBadge} (${summary.reminders.size})" else "${s.remindersLabel} (${summary.reminders.size})"
                    NotoRemovableChip(remLabel, { onSelectSection(TaskFormSection.REMINDERS) }, clear.onClearReminders, toneColor = if (hasAlarm) c.warning else c.primary, icon = if (hasAlarm) Icons.Rounded.Alarm else Icons.Rounded.Notifications)
                }
                if (summary.repeatSummary.isNotBlank()) {
                    NotoRemovableChip(summary.repeatSummary, { onSelectSection(TaskFormSection.REPEAT) }, clear.onClearRepeat, icon = Icons.Rounded.Repeat)
                }
                if (summary.tags.isNotEmpty()) {
                    val tagText = summary.tags.take(2).joinToString(" ") { "#$it" } + if (summary.tags.size > 2) " +${summary.tags.size - 2}" else ""
                    NotoRemovableChip(tagText, { onSelectSection(TaskFormSection.TAGS) }, clear.onClearTags, icon = Icons.AutoMirrored.Rounded.Label)
                }
                summary.projectName?.let { pName ->
                    val pCol = parseHexColor(summary.projectColorHex, c.primary)
                    NotoRemovableChip(pName, { onSelectSection(TaskFormSection.PROJECT) }, clear.onClearProject, toneColor = pCol, dotColor = pCol)
                }
            }
        }
    }
}

@Composable
internal fun TaskPriorityPickerPanel(
    selected: MobilePriority,
    onSelect: (MobilePriority) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val ordered = listOf(MobilePriority.NONE, MobilePriority.LOW, MobilePriority.MEDIUM, MobilePriority.HIGH, MobilePriority.URGENT)
    DetailPanelBox {
        Text(s.priorityLabel, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceEvenly) {
            for (p in ordered) {
                val active = selected == p
                val tone = priorityToneColor(p, c)
                val shape = RoundedCornerShape(12.dp)
                Box(
                    modifier = Modifier
                        .size(48.dp)
                        .clip(shape)
                        .background(if (active) tone else tone.copy(alpha = 0.14f))
                        .border(1.5.dp, if (active) tone else Color.Transparent, shape)
                        .clickable { onSelect(p) },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        Icons.Rounded.Flag,
                        contentDescription = TaskDateHelpers.priorityLabel(p, s),
                        tint = if (active) c.onPrimary else tone,
                        modifier = Modifier.size(22.dp),
                    )
                }
            }
        }
    }
}

@Composable
internal fun TaskDurationPickerPanel(
    durationMinutes: Long?,
    onSelect: (Long?) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var customInput by remember { mutableStateOf("") }
    var unitIdx by remember { mutableIntStateOf(0) }
    val units = listOf("m" to 1L, "h" to 60L, "d" to 1440L, "w" to 10080L)
    val row1 = listOf<Pair<Long?, String>>(15L to "15m", 30L to "30m", 45L to "45m", 60L to "1h")
    val row2 = listOf<Pair<Long?, String>>(90L to "1h 30m", 120L to "2h", 180L to "3h", null to s.pickerDurationNone)

    DetailPanelBox {
        for (presetRow in listOf(row1, row2)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                for ((mins, lbl) in presetRow) {
                    val active = durationMinutes == mins
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .clip(RoundedCornerShape(10.dp))
                            .background(if (active) c.primary else c.surface)
                            .border(1.dp, if (active) c.primary else c.border.copy(alpha = 0.6f), RoundedCornerShape(10.dp))
                            .clickable { onSelect(mins) }
                            .padding(vertical = 12.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(lbl, color = if (active) c.onPrimary else c.textPrimary, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, maxLines = 1)
                    }
                }
            }
        }
        NotoDivider(inset = 0.dp)
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            NotoInputField(
                value = customInput,
                onValueChange = { customInput = it.filter { ch -> ch.isDigit() }.take(4) },
                placeholder = s.repeatCustomLabel,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                modifier = Modifier.weight(1f),
            )
            units.forEachIndexed { idx, (uLbl, _) ->
                NotoChip(uLbl, unitIdx == idx, { unitIdx = idx })
            }
        }
        NotoPrimaryButton(
            text = s.pickerCustomSetAction,
            enabled = (customInput.toLongOrNull() ?: 0L) > 0L,
            onClick = {
                val n = customInput.toLongOrNull()?.takeIf { it > 0L } ?: return@NotoPrimaryButton
                onSelect(n * units[unitIdx].second)
                customInput = ""
            },
            modifier = Modifier.fillMaxWidth(),
        )
    }
}
