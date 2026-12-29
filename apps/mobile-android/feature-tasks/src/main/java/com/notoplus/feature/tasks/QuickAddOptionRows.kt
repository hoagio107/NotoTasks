package com.notoplus.feature.tasks

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Label
import androidx.compose.material.icons.rounded.Alarm
import androidx.compose.material.icons.rounded.CalendarMonth
import androidx.compose.material.icons.rounded.Checklist
import androidx.compose.material.icons.rounded.Flag
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.HourglassEmpty
import androidx.compose.material.icons.rounded.Notifications
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material.icons.rounded.WarningAmber
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoBanner
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoFormOptionRow
import com.notoplus.core.ui.components.NotoRemovableChip
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.core.ui.theme.parseHexColor
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.ParsedNaturalTaskDto
import uniffi.notoplus_mobile_ffi.ProjectDto
import uniffi.notoplus_mobile_ffi.TagDto

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun QuickAddHeroInputs(
    title: String,
    description: String,
    preview: ParsedNaturalTaskDto?,
    showPreview: Boolean,
    dateFormat: AppDateFormat,
    focusRequester: FocusRequester,
    onTitleChange: (String) -> Unit,
    onDescriptionChange: (String) -> Unit,
    onSubmit: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    Column(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 14.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        BasicTextField(
            value = title,
            onValueChange = onTitleChange,
            textStyle = TextStyle(color = c.textPrimary, fontSize = 20.sp, fontWeight = FontWeight.SemiBold, lineHeight = 26.sp),
            cursorBrush = SolidColor(c.primary),
            maxLines = 4,
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
            keyboardActions = KeyboardActions(onDone = { onSubmit() }),
            modifier = Modifier.fillMaxWidth().focusRequester(focusRequester),
            decorationBox = { inner ->
                if (title.isEmpty()) Text(s.titlePlaceholder, color = c.textMuted, fontSize = 20.sp, fontWeight = FontWeight.Medium)
                inner()
            },
        )
        BasicTextField(
            value = description,
            onValueChange = onDescriptionChange,
            textStyle = TextStyle(color = c.textPrimary, fontSize = 14.sp, lineHeight = 21.sp),
            cursorBrush = SolidColor(c.primary),
            maxLines = 5,
            modifier = Modifier.fillMaxWidth(),
            decorationBox = { inner ->
                if (description.isEmpty()) Text(s.descriptionPlaceholder, color = c.textMuted, fontSize = 14.sp)
                inner()
            },
        )
        preview?.takeIf { showPreview }?.let { p ->
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                p.scheduledDateMs?.let { ms ->
                    val lbl = if (p.hasTime) "${TaskDateHelpers.formatDate(ms, dateFormat)} ${TaskDateHelpers.formatTimeHm(ms)}" else TaskDateHelpers.formatDate(ms, dateFormat)
                    NotoBadge(lbl, c.info)
                }
                if (p.isAlarm) NotoBadge(s.alarmBadge, c.warning)
                if (p.priority != MobilePriority.NONE) NotoBadge(TaskDateHelpers.priorityLabel(p.priority, s), priorityToneColor(p.priority, c))
                p.projectName?.let { NotoBadge("@$it", c.success) }
                if (p.repeatSummary.isNotBlank()) NotoBadge(p.repeatSummary, c.primary)
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun QuickAddOptionRows(
    draft: QuickAddDraftState,
    selectedProj: ProjectDto?,
    allTags: List<TagDto>,
    dateFormat: AppDateFormat,
    needsReliability: Boolean,
    actions: QuickAddRowActions,
    selectedSectionName: String? = null,
    subtasksDoneCount: Int? = null,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val schedMs = draft.scheduledDateMs ?: draft.dueDateMs
    val hasAlarm = draft.reminders.any { it.isAlarm }
    val prioColor = priorityToneColor(draft.priority, c)
    val projColor = selectedProj?.colorHex?.let { parseHexColor(it, c.primary) } ?: c.primary
    val tagColors = remember(allTags, c.primary) { buildTagColorMap(allTags, c.primary) }

    NotoFormOptionRow(
        icon = Icons.Rounded.CalendarMonth,
        title = s.scheduleDateLabel,
        isActive = schedMs != null,
        onClick = { actions.onOpenSection(TaskFormSection.DATE) },
        onClear = if (schedMs != null) actions.onClearDate else null,
        valueContent = {
            val tapShape = RoundedCornerShape(6.dp)
            Row(verticalAlignment = Alignment.CenterVertically) {
                if (schedMs != null) {
                    val sMs = draft.scheduledDateMs
                    val dMs = draft.dueDateMs
                    val dateLbl = buildString {
                        append(TaskDateHelpers.formatDate(schedMs, dateFormat))
                        if (sMs != null && dMs != null && !TaskDateHelpers.isSameLocalDay(sMs, dMs)) {
                            append(" → "); append(TaskDateHelpers.formatDate(dMs, dateFormat))
                        }
                    }
                    if (draft.hasTime) {
                        Text(TaskDateHelpers.formatTime12hAmPm(schedMs), color = c.primary, fontSize = 15.sp, fontWeight = FontWeight.SemiBold, modifier = Modifier.clip(tapShape).clickable { actions.onOpenSection(TaskFormSection.TIME) }.padding(vertical = 2.dp))
                        Text(", ", color = c.textMuted, fontSize = 15.sp)
                    }
                    Text(dateLbl, color = c.textPrimary, fontSize = 15.sp, fontWeight = FontWeight.Medium, modifier = Modifier.clip(tapShape).clickable { actions.onOpenSection(TaskFormSection.DATE) }.padding(vertical = 2.dp))
                    if (!draft.hasTime) {
                        Text("  •  ", color = c.textMuted, fontSize = 14.sp)
                        Text(s.formAddTimeChip, color = c.primary, fontSize = 14.sp, fontWeight = FontWeight.Medium, modifier = Modifier.clip(tapShape).clickable { actions.onOpenSection(TaskFormSection.TIME) }.padding(vertical = 2.dp))
                    }
                } else {
                    Text(s.scheduleDateLabel, color = c.textMuted, fontSize = 15.sp, modifier = Modifier.clip(tapShape).clickable { actions.onOpenSection(TaskFormSection.DATE) }.padding(vertical = 2.dp))
                    Text("  •  ", color = c.textMuted, fontSize = 14.sp)
                    Text(s.formAddTimeChip, color = c.textMuted, fontSize = 14.sp, modifier = Modifier.clip(tapShape).clickable { actions.onOpenSection(TaskFormSection.TIME) }.padding(vertical = 2.dp))
                }
            }
        },
    )

    NotoFormOptionRow(
        icon = Icons.Rounded.HourglassEmpty,
        title = draft.durationMinutes?.takeIf { it > 0L }?.let { TaskDateHelpers.formatDurationHuman(it) } ?: s.formDurationOptional,
        isActive = (draft.durationMinutes ?: 0L) > 0L,
        onClick = { actions.onOpenSection(TaskFormSection.DURATION) },
        onClear = if ((draft.durationMinutes ?: 0L) > 0L) actions.onClearDuration else null,
    )

    NotoFormOptionRow(
        icon = Icons.Rounded.Repeat,
        title = s.repeatLabel,
        subtitle = draft.repeatSummary.ifBlank { s.repeatOff },
        subtitleColor = if (draft.repeatSummary.isNotBlank()) c.primary else c.textMuted,
        isActive = draft.repeatSummary.isNotBlank(),
        onClick = { actions.onOpenSection(TaskFormSection.REPEAT) },
        onClear = if (draft.repeatSummary.isNotBlank()) actions.onClearRepeat else null,
    )

    NotoFormOptionRow(
        icon = if (hasAlarm) Icons.Rounded.Alarm else Icons.Rounded.Notifications,
        title = s.addReminderLabel,
        isActive = draft.reminders.isNotEmpty(),
        activeTint = if (hasAlarm) c.warning else c.primary,
        onClick = { actions.onOpenSection(TaskFormSection.REMINDERS) },
        onClear = if (draft.reminders.isNotEmpty()) actions.onClearReminders else null,
        valueContent = if (draft.reminders.isNotEmpty()) {
            {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    for (rem in draft.reminders) {
                        val lbl = TaskDateHelpers.formatReminderLabel(rem, draft.hasTime, s) + if (rem.isAlarm) " • ${s.alarmBadge}" else ""
                        NotoRemovableChip(
                            label = lbl,
                            toneColor = if (rem.isAlarm) c.warning else c.primary,
                            onClick = { actions.onOpenSection(TaskFormSection.REMINDERS) },
                            onRemove = { actions.onRemoveReminder(rem.id) },
                        )
                    }
                }
            }
        } else {
            null
        },
    )

    if (needsReliability) {
        NotoBanner(
            text = s.formReminderBatteryWarning,
            toneColor = c.warning,
            icon = Icons.Rounded.WarningAmber,
            onAction = actions.onOpenReliability,
            modifier = Modifier.padding(start = 56.dp, end = 16.dp, bottom = 10.dp),
        )
    }

    NotoDivider(inset = 0.dp)

    val projTitle = when {
        selectedProj == null -> s.formSelectProject
        !selectedSectionName.isNullOrBlank() -> "${selectedProj.name} • $selectedSectionName"
        else -> selectedProj.name
    }
    NotoFormOptionRow(
        icon = selectedProj?.let { projectIconVector(it.icon) } ?: Icons.Rounded.Folder,
        title = projTitle,
        isActive = selectedProj != null,
        activeTint = projColor,
        onClick = { actions.onOpenSection(TaskFormSection.PROJECT) },
        onClear = if (selectedProj != null) actions.onClearProject else null,
    )

    NotoFormOptionRow(
        icon = Icons.Rounded.Flag,
        title = if (draft.priority != MobilePriority.NONE) TaskDateHelpers.priorityLabel(draft.priority, s) else s.formSetPriority,
        isActive = draft.priority != MobilePriority.NONE,
        activeTint = prioColor,
        onClick = { actions.onOpenSection(TaskFormSection.PRIORITY) },
        onClear = if (draft.priority != MobilePriority.NONE) actions.onClearPriority else null,
    )

    NotoFormOptionRow(
        icon = Icons.AutoMirrored.Rounded.Label,
        title = s.formAddTags,
        isActive = draft.tags.isNotEmpty(),
        onClick = { actions.onOpenSection(TaskFormSection.TAGS) },
        onClear = if (draft.tags.isNotEmpty()) actions.onClearTags else null,
        valueContent = if (draft.tags.isNotEmpty()) {
            {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    for (tag in draft.tags) {
                        val col = tagColors[tag.lowercase()] ?: c.primary
                        NotoRemovableChip(
                            label = "#$tag",
                            onClick = { actions.onOpenSection(TaskFormSection.TAGS) },
                            onRemove = { actions.onRemoveTag(tag) },
                            toneColor = col,
                            dotColor = col,
                        )
                    }
                }
            }
        } else {
            null
        },
    )

    NotoDivider(inset = 0.dp)

    val subtasksTitle = when {
        draft.draftSubtasks.isEmpty() -> s.formAddSubtasks
        subtasksDoneCount != null -> "${s.subtasksLabel} ($subtasksDoneCount/${draft.draftSubtasks.size})"
        else -> "${s.subtasksLabel} (${draft.draftSubtasks.size})"
    }
    NotoFormOptionRow(
        icon = Icons.Rounded.Checklist,
        title = subtasksTitle,
        isActive = draft.draftSubtasks.isNotEmpty(),
        showChevron = false,
        onClick = { actions.onOpenSection(TaskFormSection.SUBTASKS) },
        onClear = if (draft.draftSubtasks.isNotEmpty() && subtasksDoneCount == null) actions.onClearSubtasks else null,
    )
}
