package com.notoplus.feature.tasks

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Label
import androidx.compose.material.icons.rounded.Alarm
import androidx.compose.material.icons.rounded.CalendarMonth
import androidx.compose.material.icons.rounded.Checklist
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Flag
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.HourglassEmpty
import androidx.compose.material.icons.rounded.Notifications
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.unit.dp
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoFullScreenModal
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.ProjectDto
import uniffi.notoplus_mobile_ffi.ProjectSectionDto
import uniffi.notoplus_mobile_ffi.ReminderDto
import uniffi.notoplus_mobile_ffi.SubtaskDto
import uniffi.notoplus_mobile_ffi.TagDto
import uniffi.notoplus_mobile_ffi.TaskDetailDto
import uniffi.notoplus_mobile_ffi.TaskUpdatePatchDto

internal data class QuickAddDraftState(
    val scheduledDateMs: Long?,
    val dueDateMs: Long?,
    val hasTime: Boolean,
    val durationMinutes: Long?,
    val priority: MobilePriority,
    val reminders: List<ReminderDto>,
    val tags: List<String>,
    val draftSubtasks: List<String>,
    val newDraftSubtask: String,
    val repeatConfigJson: String?,
    val repeatSummary: String,
    val projectId: String?,
)

internal data class QuickAddRowActions(
    val onOpenSection: (TaskFormSection) -> Unit,
    val onClearDate: () -> Unit,
    val onClearTime: () -> Unit,
    val onClearDuration: () -> Unit,
    val onClearRepeat: () -> Unit,
    val onClearReminders: () -> Unit,
    val onRemoveReminder: (String) -> Unit,
    val onClearProject: () -> Unit,
    val onClearPriority: () -> Unit,
    val onClearTags: () -> Unit,
    val onRemoveTag: (String) -> Unit,
    val onClearSubtasks: () -> Unit,
    val onOpenReliability: () -> Unit,
)

@Composable
internal fun TaskDetailOptionModal(
    section: TaskFormSection,
    detail: TaskDetailDto,
    projects: List<ProjectDto>,
    projectSections: List<ProjectSectionDto>,
    allTags: List<TagDto>,
    locale: AppLocale,
    dateFormat: AppDateFormat,
    onSavePatch: (TaskUpdatePatchDto, Boolean) -> Unit,
    onSplitRecurring: () -> Unit,
    onAddSubtask: (String) -> Unit,
    onToggleSubtask: (String) -> Unit,
    onStartRenameSubtask: (SubtaskDto) -> Unit,
    onStartDeleteSubtask: (SubtaskDto) -> Unit,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    BackHandler(onBack = onDismiss)

    val schedMs = detail.scheduledDateMs ?: detail.dueDateMs
    val (title, icon, tint, canClear) = when (section) {
        TaskFormSection.DATE -> ModalHeaderMeta(s.scheduleDateLabel, Icons.Rounded.CalendarMonth, c.primary, schedMs != null)
        TaskFormSection.TIME -> ModalHeaderMeta(s.timeLabel, Icons.Rounded.Schedule, c.primary, detail.hasTime && schedMs != null)
        TaskFormSection.DURATION -> ModalHeaderMeta(s.durationLabel, Icons.Rounded.HourglassEmpty, c.primary, (detail.durationMinutes ?: 0L) > 0L)
        TaskFormSection.REPEAT -> ModalHeaderMeta(s.repeatLabel, Icons.Rounded.Repeat, c.primary, !detail.repeatConfigJson.isNullOrBlank())
        TaskFormSection.REMINDERS -> ModalHeaderMeta(
            s.remindersLabel,
            if (detail.reminders.any { it.isAlarm }) Icons.Rounded.Alarm else Icons.Rounded.Notifications,
            if (detail.reminders.any { it.isAlarm }) c.warning else c.primary,
            detail.reminders.isNotEmpty(),
        )
        TaskFormSection.PROJECT -> ModalHeaderMeta(s.formSelectProject, Icons.Rounded.Folder, c.primary, detail.projectId != null)
        TaskFormSection.PRIORITY -> ModalHeaderMeta(
            s.formSetPriority,
            Icons.Rounded.Flag,
            if (detail.priority != MobilePriority.NONE) priorityToneColor(detail.priority, c) else c.primary,
            detail.priority != MobilePriority.NONE,
        )
        TaskFormSection.TAGS -> ModalHeaderMeta(s.formAddTags, Icons.AutoMirrored.Rounded.Label, c.primary, detail.tags.isNotEmpty())
        TaskFormSection.SUBTASKS -> ModalHeaderMeta(s.subtasksLabel, Icons.Rounded.Checklist, c.primary, false)
    }

    val initialDetail = remember(section, detail.id) { detail }
    fun cancelAndRevert() {
        when (section) {
            TaskFormSection.DATE -> if (detail.scheduledDateMs != initialDetail.scheduledDateMs || detail.dueDateMs != initialDetail.dueDateMs) {
                onSavePatch(TaskDateHelpers.emptyPatch(scheduledDateMs = initialDetail.scheduledDateMs, clearScheduledDate = initialDetail.scheduledDateMs == null, dueDateMs = initialDetail.dueDateMs, clearDueDate = initialDetail.dueDateMs == null, hasTime = initialDetail.hasTime), false)
            }
            TaskFormSection.TIME -> if (detail.hasTime != initialDetail.hasTime || detail.scheduledDateMs != initialDetail.scheduledDateMs) {
                onSavePatch(TaskDateHelpers.emptyPatch(scheduledDateMs = initialDetail.scheduledDateMs, clearScheduledDate = initialDetail.scheduledDateMs == null, dueDateMs = initialDetail.dueDateMs, clearDueDate = initialDetail.dueDateMs == null, hasTime = initialDetail.hasTime), false)
            }
            TaskFormSection.DURATION -> if (detail.durationMinutes != initialDetail.durationMinutes) {
                onSavePatch(TaskDateHelpers.emptyPatch(durationMinutes = initialDetail.durationMinutes, clearDuration = initialDetail.durationMinutes == null), false)
            }
            TaskFormSection.REPEAT -> if (detail.repeatConfigJson != initialDetail.repeatConfigJson) {
                onSavePatch(TaskDateHelpers.emptyPatch(repeatConfigJson = initialDetail.repeatConfigJson, clearRepeatConfig = initialDetail.repeatConfigJson == null), false)
            }
            TaskFormSection.REMINDERS -> if (detail.reminders != initialDetail.reminders) {
                onSavePatch(TaskDateHelpers.emptyPatch(reminders = initialDetail.reminders), false)
            }
            TaskFormSection.PROJECT -> if (detail.projectId != initialDetail.projectId || detail.sectionId != initialDetail.sectionId) {
                onSavePatch(TaskDateHelpers.emptyPatch(projectId = initialDetail.projectId, clearProject = initialDetail.projectId == null, sectionId = initialDetail.sectionId, clearSection = initialDetail.sectionId == null), false)
            }
            TaskFormSection.PRIORITY -> if (detail.priority != initialDetail.priority) {
                onSavePatch(TaskDateHelpers.emptyPatch(priority = initialDetail.priority), false)
            }
            TaskFormSection.TAGS -> if (detail.tags != initialDetail.tags) {
                onSavePatch(TaskDateHelpers.emptyPatch(tags = initialDetail.tags), false)
            }
            TaskFormSection.SUBTASKS -> Unit
        }
        onDismiss()
    }

    val isFullBleed = section in setOf(TaskFormSection.PROJECT, TaskFormSection.PRIORITY, TaskFormSection.REPEAT, TaskFormSection.TAGS, TaskFormSection.REMINDERS)
    NotoFullScreenModal(
        title = title,
        leadingIcon = icon,
        leadingTint = tint,
        onDismiss = ::cancelAndRevert,
        onConfirm = onDismiss,
        confirmDesc = s.confirm,
        contentPadding = if (isFullBleed) PaddingValues(vertical = 6.dp) else PaddingValues(horizontal = 18.dp, vertical = 16.dp),
        verticalSpacing = if (isFullBleed) 0.dp else 14.dp,
        trailingActions = if (canClear) {
            {
                NotoActionIconBtn(
                    icon = Icons.Rounded.DeleteOutline,
                    contentDescription = s.clear,
                    tone = c.destructive,
                    onClick = {
                        when (section) {
                            TaskFormSection.DATE -> onSavePatch(TaskDateHelpers.emptyPatch(clearScheduledDate = true, clearDueDate = true, hasTime = false), false)
                            TaskFormSection.TIME -> schedMs?.let { base ->
                                val mid = TaskDateHelpers.localMidnightMs(base)
                                onSavePatch(TaskDateHelpers.emptyPatch(scheduledDateMs = mid, dueDateMs = mid, hasTime = false), false)
                            }
                            TaskFormSection.DURATION -> onSavePatch(TaskDateHelpers.emptyPatch(clearDuration = true), false)
                            TaskFormSection.REPEAT -> onSavePatch(TaskDateHelpers.emptyPatch(clearRepeatConfig = true), false)
                            TaskFormSection.REMINDERS -> onSavePatch(TaskDateHelpers.emptyPatch(reminders = emptyList()), false)
                            TaskFormSection.PROJECT -> onSavePatch(TaskDateHelpers.emptyPatch(clearProject = true, clearSection = true), false)
                            TaskFormSection.PRIORITY -> onSavePatch(TaskDateHelpers.emptyPatch(priority = MobilePriority.NONE), false)
                            TaskFormSection.TAGS -> onSavePatch(TaskDateHelpers.emptyPatch(tags = emptyList()), false)
                            TaskFormSection.SUBTASKS -> Unit
                        }
                    },
                )
            }
        } else {
            null
        },
    ) {
        when (section) {
            TaskFormSection.DATE -> TaskDatePickerPanel(detail.scheduledDateMs, detail.dueDateMs, detail.hasTime, dateFormat) { sMs, dMs ->
                if (sMs == null) {
                    onSavePatch(TaskDateHelpers.emptyPatch(clearScheduledDate = true, clearDueDate = true, hasTime = false), false)
                } else {
                    onSavePatch(TaskDateHelpers.emptyPatch(scheduledDateMs = sMs, dueDateMs = dMs ?: sMs), false)
                }
            }
            TaskFormSection.TIME -> TaskTimePickerPanel(schedMs, detail.hasTime) { timed, isSet ->
                onSavePatch(TaskDateHelpers.emptyPatch(scheduledDateMs = timed, dueDateMs = timed, hasTime = isSet), false)
            }
            TaskFormSection.DURATION -> TaskDurationPickerPanel(detail.durationMinutes) { mins ->
                onSavePatch(TaskDateHelpers.emptyPatch(durationMinutes = mins, clearDuration = mins == null), false)
            }
            TaskFormSection.REPEAT -> TaskRepeatPickerPanel(detail.repeatConfigJson, detail.repeatSummary, locale, dateFormat, { json ->
                if (json == null) {
                    onSavePatch(TaskDateHelpers.emptyPatch(clearRepeatConfig = true), false)
                } else {
                    val anchor = schedMs ?: TaskDateHelpers.localMidnightMs()
                    onSavePatch(TaskDateHelpers.emptyPatch(scheduledDateMs = anchor, dueDateMs = detail.dueDateMs ?: anchor, repeatConfigJson = json), false)
                }
            }, onSplitRecurring, anchorDateMs = schedMs)
            TaskFormSection.REMINDERS -> TaskRemindersPickerPanel(detail.id, detail.reminders, detail.hasTime) { next ->
                onSavePatch(TaskDateHelpers.emptyPatch(reminders = next), false)
            }
            TaskFormSection.PROJECT -> FullScreenProjectPicker(
                selectedProjectId = detail.projectId,
                projects = projects,
                selectedSectionId = detail.sectionId,
                projectSections = projectSections,
                onSelectSection = { sid ->
                    onSavePatch(TaskDateHelpers.emptyPatch(sectionId = sid, clearSection = sid == null), false)
                    onDismiss()
                },
                onSelect = { pid ->
                    onSavePatch(TaskDateHelpers.emptyPatch(projectId = pid, clearProject = pid == null), false)
                    if (pid == null) onDismiss()
                },
            )
            TaskFormSection.PRIORITY -> FullScreenPriorityPicker(detail.priority) { p ->
                onSavePatch(TaskDateHelpers.emptyPatch(priority = p), false)
                onDismiss()
            }
            TaskFormSection.TAGS -> TaskTagsPickerPanel(detail.id, detail.tags, allTags) { next ->
                onSavePatch(TaskDateHelpers.emptyPatch(tags = next), false)
            }
            TaskFormSection.SUBTASKS -> TaskSubtasksSection(
                detail = detail,
                onAddSubtask = onAddSubtask,
                onToggleSubtask = onToggleSubtask,
                onStartRename = onStartRenameSubtask,
                onStartDelete = onStartDeleteSubtask,
            )
        }
    }
}
