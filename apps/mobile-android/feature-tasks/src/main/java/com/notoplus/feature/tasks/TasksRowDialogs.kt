package com.notoplus.feature.tasks

import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import com.notoplus.core.ui.components.NotoConfirmDialog
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.feature.alarm.PomodoroEngine
import uniffi.notoplus_mobile_ffi.TaskRowDto

@Composable
internal fun TaskRowActionDialogs(
    state: TasksUiState,
    vm: TasksViewModel,
    contextRow: TaskRowDto?,
    deletingRow: TaskRowDto?,
    movingProjectRow: TaskRowDto?,
    editingTagsRow: TaskRowDto?,
    onSetContextRow: (TaskRowDto?) -> Unit,
    onSetDeletingRow: (TaskRowDto?) -> Unit,
    onSetMovingProjectRow: (TaskRowDto?) -> Unit,
    onSetEditingTagsRow: (TaskRowDto?) -> Unit,
) {
    val context = LocalContext.current
    val s = LocalNotoStrings.current
    contextRow?.let { row ->
        TaskContextMenuSheet(
            row = row,
            onEdit = { vm.openTaskDetail(row.sourceTaskId) },
            onFocusPomodoro = {
                PomodoroEngine.attachTask(context, row.sourceTaskId, row.title)
                vm.selectTab(TasksTab.POMODORO)
            },
            onSelectMultiple = { vm.toggleSelectTask(row.id) },
            onMoveProject = { onSetMovingProjectRow(row) },
            onEditTags = { onSetEditingTagsRow(row) },
            onDuplicate = { vm.saveAndDuplicateTask(row.sourceTaskId, null, null) },
            onToggleCancel = { vm.toggleCancelTask(row.sourceTaskId) },
            onDelete = { onSetDeletingRow(row) },
            onDismiss = { onSetContextRow(null) },
        )
    }
    deletingRow?.let { row ->
        if (row.hasRepeat || row.isVirtual) {
            RecurringDeleteSheet(
                onDeleteThis = { vm.deleteTask(row.sourceTaskId, false) },
                onDeleteSeries = { vm.deleteTask(row.sourceTaskId, true) },
                onDismiss = { onSetDeletingRow(null) },
            )
        } else {
            NotoConfirmDialog(
                title = s.deleteTaskTitle,
                message = s.deleteTaskMsg,
                confirmText = s.delete,
                cancelText = s.cancel,
                onConfirm = { onSetDeletingRow(null); vm.deleteTask(row.sourceTaskId, false) },
                onDismiss = { onSetDeletingRow(null) },
            )
        }
    }
    movingProjectRow?.let { row ->
        BulkMoveProjectDialog(
            projects = state.projects.filterNot { it.isArchived },
            onSelect = { pid ->
                onSetMovingProjectRow(null)
                vm.updateTask(row.sourceTaskId, TaskDateHelpers.emptyPatch(projectId = pid, clearProject = pid == null))
            },
            onDismiss = { onSetMovingProjectRow(null) },
        )
    }
    editingTagsRow?.let { row ->
        QuickEditTagsSheet(
            initialTags = row.tags,
            allTags = state.tags,
            onSave = { nextTags ->
                onSetEditingTagsRow(null)
                vm.updateTask(row.sourceTaskId, TaskDateHelpers.emptyPatch(tags = nextTags))
            },
            onDismiss = { onSetEditingTagsRow(null) },
        )
    }
}

@Composable
internal fun BoundTaskRow(
    row: TaskRowDto,
    state: TasksUiState,
    tagColors: Map<String, Color>,
    vm: TasksViewModel,
    showDateLabel: Boolean = false,
    showDivider: Boolean = true,
    onOpenContextMenu: (() -> Unit)? = null,
) {
    val selActive = state.isSelectionMode || state.selectedIds.isNotEmpty()
    TaskRowCard(
        row = row,
        tagColorMap = tagColors,
        expandedSubtasks = state.expandedTaskSubtasks[row.sourceTaskId],
        isSelected = row.id in state.selectedIds,
        selectionActive = selActive,
        onToggle = { vm.toggleTask(row.id) },
        onClick = { vm.openTaskDetail(row.sourceTaskId) },
        onLongClick = {
            if (selActive || onOpenContextMenu == null) {
                if (!row.isVirtual) vm.toggleSelectTask(row.id)
            } else {
                onOpenContextMenu()
            }
        },
        onToggleExpandSubtasks = { vm.toggleExpandSubtasks(row.sourceTaskId) },
        onToggleSubtask = { vm.toggleTask(it) },
        showDescriptions = state.showDescriptions,
        showTags = state.showTags,
        showProjects = state.showProjects,
        showDateLabel = showDateLabel,
        showDivider = showDivider,
    )
}
