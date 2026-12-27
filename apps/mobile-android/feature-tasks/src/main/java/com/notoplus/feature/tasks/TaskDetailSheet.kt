package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Block
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Restore
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoFooterSquareIconBtn
import com.notoplus.core.ui.components.NotoModalActionFooter
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.ProjectDto
import uniffi.notoplus_mobile_ffi.ProjectSectionDto
import uniffi.notoplus_mobile_ffi.SubtaskDto
import uniffi.notoplus_mobile_ffi.TagDto
import uniffi.notoplus_mobile_ffi.TaskDetailDto
import uniffi.notoplus_mobile_ffi.TaskUpdatePatchDto

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TaskDetailSheet(
    detail: TaskDetailDto,
    projects: List<ProjectDto>,
    projectSections: List<ProjectSectionDto>,
    allTags: List<TagDto>,
    locale: AppLocale,
    dateFormat: AppDateFormat,
    onSavePatch: (TaskUpdatePatchDto, Boolean) -> Unit,
    onToggleDone: () -> Unit,
    onToggleCancel: (String?, String?) -> Unit,
    onSplitRecurring: (String?, String?) -> Unit,
    onDuplicate: (String?, String?) -> Unit,
    onDelete: (Boolean) -> Unit,
    onAddSubtask: (String) -> Unit,
    onRenameSubtask: (String, String) -> Unit,
    onToggleSubtask: (String) -> Unit,
    onDeleteSubtask: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var title by remember(detail.id) { mutableStateOf(detail.title) }
    var description by remember(detail.id) { mutableStateOf(detail.description) }
    var activeSection by remember(detail.id) {
        mutableStateOf<TaskFormSection?>(if (detail.subtasks.isNotEmpty()) TaskFormSection.SUBTASKS else null)
    }
    var confirmDelete by remember { mutableStateOf(false) }
    var renamingSubtask by remember { mutableStateOf<SubtaskDto?>(null) }
    var deletingSubtask by remember { mutableStateOf<SubtaskDto?>(null) }

    val activeProj = remember(projects, detail.projectId) { projects.firstOrNull { it.id == detail.projectId } }

    fun saveAndDismiss() {
        val trimmed = title.trim()
        if (trimmed.isNotEmpty() && (trimmed != detail.title || description != detail.description)) {
            onSavePatch(TaskDateHelpers.emptyPatch(title = trimmed, description = description), true)
        } else {
            onDismiss()
        }
    }

    fun toggleSection(sec: TaskFormSection) {
        activeSection = if (activeSection == sec) null else sec
    }

    ModalBottomSheet(
        onDismissRequest = { saveAndDismiss() },
        containerColor = c.popover,
        shape = RoundedCornerShape(topStart = 24.dp, topEnd = 24.dp),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 18.dp)
                .padding(bottom = 24.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                val cbBorder = if (detail.priority != MobilePriority.NONE) priorityToneColor(detail.priority, c) else c.textMuted
                Box(
                    modifier = Modifier.size(44.dp).clip(RoundedCornerShape(12.dp)).clickable(onClick = onToggleDone),
                    contentAlignment = Alignment.Center,
                ) {
                    Box(
                        modifier = Modifier
                            .size(22.dp)
                            .clip(RoundedCornerShape(6.dp))
                            .background(if (detail.completed) c.primary else Color.Transparent)
                            .border(if (detail.completed) 0.dp else 2.dp, if (detail.completed) Color.Transparent else cbBorder, RoundedCornerShape(6.dp)),
                        contentAlignment = Alignment.Center,
                    ) {
                        if (detail.completed) Icon(Icons.Rounded.Check, contentDescription = null, tint = c.onPrimary, modifier = Modifier.size(15.dp))
                    }
                }
                BasicTextField(
                    value = title,
                    onValueChange = { title = it },
                    textStyle = TextStyle(
                        color = if (detail.completed) c.textMuted else c.textPrimary,
                        fontSize = 18.sp,
                        fontWeight = FontWeight.SemiBold,
                        textDecoration = if (detail.completed) TextDecoration.LineThrough else TextDecoration.None,
                    ),
                    cursorBrush = SolidColor(c.primary),
                    modifier = Modifier.weight(1f),
                    decorationBox = { inner ->
                        if (title.isEmpty()) Text(s.titlePlaceholder, color = c.textMuted, fontSize = 18.sp)
                        inner()
                    },
                )
                NotoActionIconBtn(Icons.Rounded.ContentCopy, s.duplicate, onClick = { onDuplicate(title, description) })
            }

            BasicTextField(
                value = description,
                onValueChange = { description = it },
                textStyle = TextStyle(color = c.textPrimary, fontSize = 14.sp, lineHeight = 20.sp),
                cursorBrush = SolidColor(c.primary),
                maxLines = 4,
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(12.dp))
                    .background(c.muted.copy(alpha = 0.65f))
                    .padding(horizontal = 12.dp, vertical = 10.dp),
                decorationBox = { inner ->
                    if (description.isEmpty()) Text(s.descriptionPlaceholder, color = c.textMuted, fontSize = 14.sp)
                    inner()
                },
            )

            TaskFormActionBar(
                summary = TaskFormSummary(
                    scheduledDateMs = detail.scheduledDateMs,
                    dueDateMs = detail.dueDateMs,
                    hasTime = detail.hasTime,
                    durationMinutes = detail.durationMinutes,
                    priority = detail.priority,
                    reminders = detail.reminders,
                    tags = detail.tags,
                    repeatSummary = detail.repeatSummary,
                    subtasksCount = detail.subtasks.size,
                    projectName = activeProj?.name,
                    projectColorHex = activeProj?.colorHex,
                ),
                activeSection = activeSection,
                dateFormat = dateFormat,
                onSelectSection = { toggleSection(it) },
                clear = TaskFormClearHandlers(
                    onClearDate = { onSavePatch(TaskDateHelpers.emptyPatch(clearScheduledDate = true, clearDueDate = true, hasTime = false), false) },
                    onClearTime = {
                        val base = detail.scheduledDateMs ?: detail.dueDateMs ?: return@TaskFormClearHandlers
                        val mid = TaskDateHelpers.localMidnightMs(base)
                        onSavePatch(TaskDateHelpers.emptyPatch(scheduledDateMs = mid, dueDateMs = mid, hasTime = false), false)
                    },
                    onClearDuration = { onSavePatch(TaskDateHelpers.emptyPatch(clearDuration = true), false) },
                    onClearPriority = { onSavePatch(TaskDateHelpers.emptyPatch(priority = MobilePriority.NONE), false) },
                    onClearReminders = { onSavePatch(TaskDateHelpers.emptyPatch(reminders = emptyList()), false) },
                    onClearTags = { onSavePatch(TaskDateHelpers.emptyPatch(tags = emptyList()), false) },
                    onClearRepeat = { onSavePatch(TaskDateHelpers.emptyPatch(clearRepeatConfig = true), false) },
                    onClearProject = { onSavePatch(TaskDateHelpers.emptyPatch(clearProject = true), false) },
                ),
            )

            when (activeSection) {
                TaskFormSection.DATE -> TaskDatePickerPanel(detail.scheduledDateMs, detail.dueDateMs, detail.hasTime, dateFormat) { sMs, dMs ->
                    if (sMs == null) {
                        onSavePatch(TaskDateHelpers.emptyPatch(clearScheduledDate = true, clearDueDate = true, hasTime = false), false)
                    } else {
                        onSavePatch(TaskDateHelpers.emptyPatch(scheduledDateMs = sMs, dueDateMs = dMs ?: sMs), false)
                    }
                }
                TaskFormSection.TIME -> TaskTimePickerPanel(detail.scheduledDateMs ?: detail.dueDateMs, detail.hasTime) { timed, isSet ->
                    onSavePatch(TaskDateHelpers.emptyPatch(scheduledDateMs = timed, dueDateMs = timed, hasTime = isSet), false)
                }
                TaskFormSection.DURATION -> TaskDurationPickerPanel(detail.durationMinutes) { mins ->
                    onSavePatch(TaskDateHelpers.emptyPatch(durationMinutes = mins, clearDuration = mins == null), false)
                }
                TaskFormSection.PRIORITY -> TaskPriorityPickerPanel(detail.priority) { p ->
                    onSavePatch(TaskDateHelpers.emptyPatch(priority = p), false)
                }
                TaskFormSection.REMINDERS -> TaskRemindersPickerPanel(detail.id, detail.reminders, detail.hasTime) { next ->
                    onSavePatch(TaskDateHelpers.emptyPatch(reminders = next), false)
                }
                TaskFormSection.TAGS -> TaskTagsPickerPanel(detail.id, detail.tags, allTags) { next ->
                    onSavePatch(TaskDateHelpers.emptyPatch(tags = next), false)
                }
                TaskFormSection.REPEAT -> TaskRepeatPickerPanel(detail.repeatConfigJson, detail.repeatSummary, locale, dateFormat, { json ->
                    if (json == null) {
                        onSavePatch(TaskDateHelpers.emptyPatch(clearRepeatConfig = true), false)
                    } else {
                        val anchor = detail.scheduledDateMs ?: detail.dueDateMs ?: TaskDateHelpers.localMidnightMs()
                        onSavePatch(TaskDateHelpers.emptyPatch(scheduledDateMs = anchor, dueDateMs = detail.dueDateMs ?: anchor, repeatConfigJson = json), false)
                    }
                }, { onSplitRecurring(title, description) })
                TaskFormSection.PROJECT -> TaskProjectPickerPanel(
                    detail.projectId, detail.sectionId, projects, projectSections,
                    onSelectProject = { pid -> onSavePatch(TaskDateHelpers.emptyPatch(projectId = pid, clearProject = pid == null), false) },
                    onSelectSection = { sid -> onSavePatch(TaskDateHelpers.emptyPatch(sectionId = sid, clearSection = sid == null), false) },
                )
                TaskFormSection.SUBTASKS -> TaskSubtasksSection(detail, onAddSubtask, onToggleSubtask, { renamingSubtask = it }, { deletingSubtask = it })
                null -> Unit
            }

            NotoDivider(inset = 0.dp)
            NotoModalActionFooter(
                cancelDesc = s.cancel,
                confirmDesc = s.save,
                confirmEnabled = title.isNotBlank(),
                onCancel = onDismiss,
                onConfirm = { saveAndDismiss() },
                leftContent = {
                    NotoFooterSquareIconBtn(
                        icon = if (detail.cancelled) Icons.Rounded.Restore else Icons.Rounded.Block,
                        contentDescription = if (detail.cancelled) s.restore else s.wontDo,
                        tint = c.textPrimary,
                        containerColor = c.surfaceSecondary,
                        onClick = { onToggleCancel(title, description) },
                    )
                    NotoFooterSquareIconBtn(
                        icon = Icons.Rounded.Delete,
                        contentDescription = s.delete,
                        tint = c.destructive,
                        containerColor = c.destructive.copy(alpha = 0.12f),
                        onClick = { confirmDelete = true },
                    )
                },
            )
        }
    }

    TaskDetailDialogs(
        detail = detail,
        confirmDelete = confirmDelete,
        renamingSubtask = renamingSubtask,
        deletingSubtask = deletingSubtask,
        onRenameSubtask = onRenameSubtask,
        onDeleteSubtask = onDeleteSubtask,
        onDeleteTask = onDelete,
        onDismissDeleteTask = { confirmDelete = false },
        onDismissSubtaskDialogs = { renamingSubtask = null; deletingSubtask = null },
    )
}
