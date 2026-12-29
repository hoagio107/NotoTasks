package com.notoplus.feature.tasks

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.rounded.Block
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Restore
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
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
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.alarm.AlarmReliabilityHelper
import uniffi.notoplus_mobile_ffi.AttachmentDto
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.ProjectDto
import uniffi.notoplus_mobile_ffi.ProjectSectionDto
import uniffi.notoplus_mobile_ffi.SubtaskDto
import uniffi.notoplus_mobile_ffi.TagDto
import uniffi.notoplus_mobile_ffi.TaskDetailDto
import uniffi.notoplus_mobile_ffi.TaskUpdatePatchDto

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
    onAddAttachment: (DraftAttachment) -> Unit = {},
    onOpenAttachment: (AttachmentDto) -> Unit = {},
    onRemoveAttachment: (String) -> Unit = {},
    onToastError: (String) -> Unit = {},
    onOpenReliability: () -> Unit = {},
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var title by remember(detail.id) { mutableStateOf(detail.title) }
    var description by remember(detail.id) { mutableStateOf(detail.description) }
    var activeModal by remember(detail.id) { mutableStateOf<TaskFormSection?>(null) }
    var showSubtasksInline by remember(detail.id) { mutableStateOf(false) }
    var subtaskFocusTrigger by remember(detail.id) { mutableIntStateOf(0) }
    var confirmDelete by remember { mutableStateOf(false) }
    var renamingSubtask by remember { mutableStateOf<SubtaskDto?>(null) }
    var deletingSubtask by remember { mutableStateOf<SubtaskDto?>(null) }
    val pickAttachment = rememberAttachmentPicker(onAddAttachment, onToastError)

    val activeProj = remember(projects, detail.projectId) { projects.firstOrNull { it.id == detail.projectId } }
    val activeSec = remember(projectSections, detail.sectionId) { projectSections.firstOrNull { it.id == detail.sectionId } }
    val needsReliability = remember(detail.reminders.size) {
        detail.reminders.isNotEmpty() && AlarmReliabilityHelper.needsReliabilityAttention(context)
    }

    fun saveAndDismiss() {
        val trimmed = title.trim()
        if (trimmed.isNotEmpty() && (trimmed != detail.title || description != detail.description)) {
            onSavePatch(TaskDateHelpers.emptyPatch(title = trimmed, description = description), true)
        } else {
            onDismiss()
        }
    }

    BackHandler { if (activeModal != null) activeModal = null else saveAndDismiss() }

    val draft = QuickAddDraftState(
        detail.scheduledDateMs, detail.dueDateMs, detail.hasTime, detail.durationMinutes,
        detail.priority, detail.reminders, detail.tags, detail.subtasks.map { it.title },
        "", detail.repeatConfigJson, detail.repeatSummary, detail.projectId,
    )

    Box(modifier = Modifier.fillMaxSize()) {
        Surface(color = c.background, modifier = Modifier.fillMaxSize()) {
            Column(modifier = Modifier.fillMaxSize()) {
                Row(
                    modifier = Modifier.fillMaxWidth().statusBarsPadding().padding(start = 6.dp, end = 8.dp, top = 8.dp, bottom = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    NotoActionIconBtn(Icons.AutoMirrored.Rounded.ArrowBack, s.close, onClick = { saveAndDismiss() }, tone = c.textPrimary)
                    Text(
                        text = s.edit,
                        color = c.textPrimary,
                        fontSize = 19.sp,
                        fontWeight = FontWeight.Bold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f).padding(start = 4.dp),
                    )
                    NotoActionIconBtn(Icons.Rounded.ContentCopy, s.duplicate, onClick = { onDuplicate(title, description) }, tone = c.textPrimary)
                    NotoActionIconBtn(
                        icon = if (detail.cancelled) Icons.Rounded.Restore else Icons.Rounded.Block,
                        contentDescription = if (detail.cancelled) s.restore else s.wontDo,
                        onClick = { onToggleCancel(title, description) },
                        tone = c.textPrimary,
                    )
                    NotoActionIconBtn(Icons.Rounded.Delete, s.delete, onClick = { confirmDelete = true }, tone = c.destructive)
                }

                Column(
                    modifier = Modifier.fillMaxWidth().weight(1f).verticalScroll(rememberScrollState()).imePadding().navigationBarsPadding(),
                ) {
                    Column(
                        modifier = Modifier.fillMaxWidth().padding(start = 10.dp, end = 20.dp, top = 10.dp, bottom = 14.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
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
                                    fontSize = 20.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    lineHeight = 26.sp,
                                    textDecoration = if (detail.completed) TextDecoration.LineThrough else TextDecoration.None,
                                ),
                                cursorBrush = SolidColor(c.primary),
                                maxLines = 4,
                                modifier = Modifier.weight(1f),
                                decorationBox = { inner ->
                                    if (title.isEmpty()) Text(s.titlePlaceholder, color = c.textMuted, fontSize = 20.sp, fontWeight = FontWeight.Medium)
                                    inner()
                                },
                            )
                        }
                        BasicTextField(
                            value = description,
                            onValueChange = { description = it },
                            textStyle = TextStyle(color = c.textPrimary, fontSize = 14.sp, lineHeight = 21.sp),
                            cursorBrush = SolidColor(c.primary),
                            maxLines = 6,
                            modifier = Modifier.fillMaxWidth().padding(start = 10.dp),
                            decorationBox = { inner ->
                                if (description.isEmpty()) Text(s.descriptionPlaceholder, color = c.textMuted, fontSize = 14.sp)
                                inner()
                            },
                        )
                    }

                    NotoDivider(inset = 0.dp)

                    QuickAddOptionRows(
                        draft = draft,
                        selectedProj = activeProj,
                        allTags = allTags,
                        dateFormat = dateFormat,
                        needsReliability = needsReliability,
                        selectedSectionName = activeSec?.name,
                        subtasksDoneCount = detail.subtasks.count { it.completed },
                        actions = QuickAddRowActions(
                            onOpenSection = { sec ->
                                if (sec == TaskFormSection.SUBTASKS) {
                                    showSubtasksInline = true
                                    subtaskFocusTrigger += 1
                                } else {
                                    activeModal = sec
                                }
                            },
                            onClearDate = { onSavePatch(TaskDateHelpers.emptyPatch(clearScheduledDate = true, clearDueDate = true, hasTime = false), false) },
                            onClearTime = {
                                val base = detail.scheduledDateMs ?: detail.dueDateMs ?: return@QuickAddRowActions
                                val mid = TaskDateHelpers.localMidnightMs(base)
                                onSavePatch(TaskDateHelpers.emptyPatch(scheduledDateMs = mid, dueDateMs = mid, hasTime = false), false)
                            },
                            onClearDuration = { onSavePatch(TaskDateHelpers.emptyPatch(clearDuration = true), false) },
                            onClearRepeat = { onSavePatch(TaskDateHelpers.emptyPatch(clearRepeatConfig = true), false) },
                            onClearReminders = { onSavePatch(TaskDateHelpers.emptyPatch(reminders = emptyList()), false) },
                            onRemoveReminder = { id -> onSavePatch(TaskDateHelpers.emptyPatch(reminders = detail.reminders.filterNot { it.id == id }), false) },
                            onClearProject = { onSavePatch(TaskDateHelpers.emptyPatch(clearProject = true, clearSection = true), false) },
                            onClearPriority = { onSavePatch(TaskDateHelpers.emptyPatch(priority = MobilePriority.NONE), false) },
                            onClearTags = { onSavePatch(TaskDateHelpers.emptyPatch(tags = emptyList()), false) },
                            onRemoveTag = { tag -> onSavePatch(TaskDateHelpers.emptyPatch(tags = detail.tags.filterNot { it.equals(tag, ignoreCase = true) }), false) },
                            onClearSubtasks = {},
                            onOpenReliability = onOpenReliability,
                        ),
                    )
                    InlineDetailSubtasksSection(
                        subtasks = detail.subtasks,
                        showInput = showSubtasksInline,
                        focusTrigger = subtaskFocusTrigger,
                        onAddSubtask = onAddSubtask,
                        onToggleSubtask = onToggleSubtask,
                        onStartRename = { renamingSubtask = it },
                        onStartDelete = { deletingSubtask = it },
                        onBlurEmpty = { showSubtasksInline = false },
                    )
                    NotoDivider(inset = 0.dp)
                    InlineDetailAttachmentsSection(
                        attachments = detail.attachments,
                        onPickAttachment = pickAttachment,
                        onOpenAttachment = onOpenAttachment,
                        onRemoveAttachment = onRemoveAttachment,
                    )
                    Spacer(Modifier.height(92.dp))
                }
            }
        }

        val canSave = title.isNotBlank()
        Surface(
            onClick = { if (canSave) saveAndDismiss() },
            enabled = canSave,
            shape = RoundedCornerShape(16.dp),
            color = c.primary,
            shadowElevation = if (canSave) 6.dp else 0.dp,
            modifier = Modifier.align(Alignment.BottomEnd).imePadding().navigationBarsPadding()
                .padding(end = 18.dp, bottom = 18.dp).size(56.dp).alpha(if (canSave) 1f else 0.45f),
        ) {
            Box(contentAlignment = Alignment.Center) {
                Icon(Icons.Rounded.Check, contentDescription = s.save, tint = c.onPrimary, modifier = Modifier.size(24.dp))
            }
        }

        activeModal?.let { sec ->
            TaskDetailOptionModal(
                sec, detail, projects, projectSections, allTags, locale, dateFormat,
                onSavePatch, { onSplitRecurring(title, description) },
                onAddSubtask, onToggleSubtask, { renamingSubtask = it }, { deletingSubtask = it },
                onDismiss = { activeModal = null },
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
