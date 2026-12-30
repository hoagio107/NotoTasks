package com.notoplus.feature.tasks

import android.content.Context
import android.util.Log
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.components.NotoToastTone
import com.notoplus.core.ui.i18n.NotoStrings
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import com.notoplus.feature.widget.WidgetStatePrefs
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import uniffi.notoplus_mobile_ffi.AttachmentDto
import uniffi.notoplus_mobile_ffi.MobileMatrixQuadrant
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.TaskCreateInputDto
import uniffi.notoplus_mobile_ffi.TaskUpdatePatchDto

internal class TasksMutationDelegate(
    private val appCtx: Context,
    private val scope: CoroutineScope,
    private val state: MutableStateFlow<TasksUiState>,
    private val queryDelegate: TasksQueryDelegate,
    private val onScheduleDebouncedSync: () -> Unit = {},
) {
    private val mutationMutex = Mutex()

    fun submitQuickAddNatural(rawText: String, fallbackDateMs: Long?) {
        if (rawText.isBlank()) return
        val normalizedFallback = fallbackDateMs?.let { TaskDateHelpers.localMidnightMs(it) }
        runMutation {
            NotoCoreRuntime.tasksEngine(appCtx).quickCreateFromNaturalText(rawText, normalizedFallback)
            state.update { it.copy(quickAddOpen = false, quickAddPreview = null) }
        }
    }

    fun createTask(
        input: TaskCreateInputDto,
        draftSubtasks: List<String> = emptyList(),
        draftAttachments: List<DraftAttachment> = emptyList(),
    ) = runMutation {
        val eng = NotoCoreRuntime.tasksEngine(appCtx)
        val createdId = eng.createTask(input)
        for (sub in draftSubtasks) {
            if (sub.isNotBlank()) eng.addSubtask(createdId, sub.trim())
        }
        for (att in draftAttachments) {
            eng.addTaskAttachment(createdId, att.name, att.mimeType, att.bytes)
        }
        state.update {
            it.copy(
                quickAddOpen = false,
                quickAddDefaultDateMs = null,
                quickAddForceInbox = false,
                quickAddDefaultPriority = MobilePriority.NONE,
                quickAddPreview = null,
            )
        }
    }

    fun addTaskAttachment(taskId: String, draft: DraftAttachment) = runMutation {
        NotoCoreRuntime.tasksEngine(appCtx)
            .addTaskAttachment(taskId, draft.name, draft.mimeType, draft.bytes)
        queryDelegate.refreshEditingIfStillOpen(taskId)
        val msg = NotoStrings.forLocale(state.value.locale).attachmentAddedToast
        state.update { it.copy(snackbarMessage = msg, snackbarTone = NotoToastTone.SUCCESS) }
    }

    fun removeTaskAttachment(taskId: String, attachmentId: String) = runMutation {
        NotoCoreRuntime.tasksEngine(appCtx).removeTaskAttachment(taskId, attachmentId)
        queryDelegate.refreshEditingIfStillOpen(taskId)
    }

    fun openTaskAttachment(taskId: String, att: AttachmentDto) {
        scope.launch {
            val s = NotoStrings.forLocale(state.value.locale)
            if (att.localPath.isNullOrBlank()) {
                state.update { it.copy(snackbarMessage = s.attachmentDownloadingToast, snackbarTone = NotoToastTone.INFO) }
            }
            val res = NotoCoreRuntime.onIo {
                runCatching { NotoCoreRuntime.tasksEngine(appCtx).ensureAttachmentLocalPath(taskId, att.id) }
            }
            res.onSuccess { localPath ->
                queryDelegate.refreshEditingIfStillOpen(taskId)
                val opened = TasksAttachmentHelper.openLocalAttachment(appCtx, localPath, att.mimeType)
                if (!opened) {
                    state.update { it.copy(snackbarMessage = s.attachmentOpenFailedToast, snackbarTone = NotoToastTone.WARNING) }
                }
            }.onFailure { err ->
                state.update { it.copy(snackbarMessage = "${s.errorPrefix}: ${err.message}", snackbarTone = NotoToastTone.ERROR) }
            }
        }
    }

    fun toggleTask(taskId: String) = runMutation {
        NotoCoreRuntime.tasksEngine(appCtx).toggleTask(taskId)
        AlarmSyncCoordinator.cancelAlarmsForTask(appCtx, taskId)
        queryDelegate.refreshEditingIfStillOpen(taskId)
    }

    fun updateTask(taskId: String, patch: TaskUpdatePatchDto, closeAfter: Boolean) = runMutation {
        NotoCoreRuntime.tasksEngine(appCtx).updateTask(taskId, patch)
        if (closeAfter) {
            state.update { st -> if (st.editingTask?.id == taskId) st.copy(editingTask = null) else st }
        } else {
            queryDelegate.refreshEditingIfStillOpen(taskId)
        }
    }

    fun toggleCancelTask(taskId: String, pendingTitle: String?, pendingDesc: String?) = runMutation {
        val eng = NotoCoreRuntime.tasksEngine(appCtx)
        if (!pendingTitle.isNullOrBlank()) {
            eng.updateTask(taskId, TaskDateHelpers.emptyPatch(title = pendingTitle.trim(), description = pendingDesc))
        }
        eng.toggleCancelTask(taskId)
        AlarmSyncCoordinator.cancelAlarmsForTask(appCtx, taskId)
        state.update { st -> if (st.editingTask?.id == taskId) st.copy(editingTask = null) else st }
    }

    fun splitRecurring(taskId: String, pendingTitle: String?, pendingDesc: String?) = runMutation {
        val eng = NotoCoreRuntime.tasksEngine(appCtx)
        if (!pendingTitle.isNullOrBlank()) {
            eng.updateTask(taskId, TaskDateHelpers.emptyPatch(title = pendingTitle.trim(), description = pendingDesc))
        }
        eng.splitRecurringOccurrence(taskId)
        queryDelegate.refreshEditingIfStillOpen(taskId)
    }

    fun saveAndDuplicateTask(taskId: String, pendingTitle: String?, pendingDesc: String?) = runMutation {
        val eng = NotoCoreRuntime.tasksEngine(appCtx)
        if (!pendingTitle.isNullOrBlank()) {
            eng.updateTask(taskId, TaskDateHelpers.emptyPatch(title = pendingTitle.trim(), description = pendingDesc))
        }
        eng.duplicateTask(taskId)
        state.update { st -> if (st.editingTask?.id == taskId) st.copy(editingTask = null) else st }
    }

    fun deleteTask(taskId: String, deleteSeries: Boolean) = runMutation {
        NotoCoreRuntime.tasksEngine(appCtx).softDeleteTask(taskId, deleteSeries)
        AlarmSyncCoordinator.cancelAlarmsForTask(appCtx, taskId)
        val toast = NotoStrings.forLocale(state.value.locale).trashMovedToast
        state.update { st ->
            st.copy(
                editingTask = if (st.editingTask?.id == taskId) null else st.editingTask,
                snackbarMessage = toast,
                snackbarTone = NotoToastTone.INFO,
            )
        }
    }

    fun restoreTrashedTask(taskId: String) = runMutation {
        NotoCoreRuntime.tasksEngine(appCtx).restoreTrashedTask(taskId)
        val toast = NotoStrings.forLocale(state.value.locale).trashRestoredToast
        state.update { it.copy(snackbarMessage = toast, snackbarTone = NotoToastTone.SUCCESS) }
    }

    fun purgeTaskPermanently(taskId: String) = runMutation {
        NotoCoreRuntime.tasksEngine(appCtx).purgeTaskPermanently(taskId)
    }

    fun emptyTrash() = runMutation {
        NotoCoreRuntime.tasksEngine(appCtx).emptyTrash()
    }

    fun createProjectSection(projectId: String, name: String) = runMutation {
        if (name.isBlank()) return@runMutation
        NotoCoreRuntime.tasksEngine(appCtx).createProjectSection(projectId, name.trim())
    }

    fun renameProjectSection(sectionId: String, name: String) = runMutation {
        if (name.isBlank()) return@runMutation
        NotoCoreRuntime.tasksEngine(appCtx).renameProjectSection(sectionId, name.trim())
    }

    fun deleteProjectSection(sectionId: String) = runMutation {
        NotoCoreRuntime.tasksEngine(appCtx).deleteProjectSection(sectionId)
    }

    fun moveTaskToSection(taskId: String, sectionId: String?) = runMutation {
        NotoCoreRuntime.tasksEngine(appCtx).moveTaskToSection(taskId, sectionId)
        queryDelegate.refreshEditingIfStillOpen(taskId)
    }

    fun moveTaskToMatrixQuadrant(taskId: String, quadrant: MobileMatrixQuadrant) = runMutation {
        NotoCoreRuntime.tasksEngine(appCtx).moveTaskToMatrixQuadrant(taskId, quadrant)
    }

    fun addSubtask(parentId: String, title: String) = runMutation {
        if (title.isBlank()) return@runMutation
        NotoCoreRuntime.tasksEngine(appCtx).addSubtask(parentId, title.trim())
        queryDelegate.refreshEditingIfStillOpen(parentId)
    }

    fun renameSubtask(subtaskId: String, parentId: String, title: String) = runMutation {
        if (title.isBlank()) return@runMutation
        NotoCoreRuntime.tasksEngine(appCtx).renameSubtask(subtaskId, title.trim())
        queryDelegate.refreshEditingIfStillOpen(parentId)
    }

    fun deleteSubtask(subtaskId: String, parentId: String) = runMutation {
        NotoCoreRuntime.tasksEngine(appCtx).deleteTask(subtaskId, false)
        queryDelegate.refreshEditingIfStillOpen(parentId)
    }

    fun createProject(name: String, colorHex: String, icon: String?) = runMutation {
        NotoCoreRuntime.tasksEngine(appCtx).createProject(name, colorHex, icon)
    }

    fun updateProject(id: String, name: String, colorHex: String, icon: String?) = runMutation {
        NotoCoreRuntime.tasksEngine(appCtx).updateProject(id, name, colorHex, icon)
    }

    fun toggleArchiveProject(id: String) = runMutation { NotoCoreRuntime.tasksEngine(appCtx).toggleArchiveProject(id) }
    fun archiveProjectWithTasks(id: String, completePending: Boolean) = runMutation {
        NotoCoreRuntime.tasksEngine(appCtx).archiveProjectWithTasks(id, completePending)
    }
    fun reorderProjects(orderedIds: List<String>) = runMutation { NotoCoreRuntime.tasksEngine(appCtx).reorderProjects(orderedIds) }
    fun deleteProject(id: String) = runMutation { NotoCoreRuntime.tasksEngine(appCtx).deleteProject(id) }
    fun createTag(name: String, colorHex: String) = runMutation { NotoCoreRuntime.tasksEngine(appCtx).createTag(name, colorHex) }
    fun renameTag(oldName: String, newName: String) = runMutation { NotoCoreRuntime.tasksEngine(appCtx).renameTag(oldName, newName) }
    fun updateTagColor(name: String, colorHex: String) = runMutation { NotoCoreRuntime.tasksEngine(appCtx).updateTagColor(name, colorHex) }
    fun deleteTag(name: String) = runMutation { NotoCoreRuntime.tasksEngine(appCtx).deleteTag(name) }

    fun bulkDeleteSelected() = runMutation {
        val ids = state.value.selectedIds.toList()
        val eng = NotoCoreRuntime.tasksEngine(appCtx)
        for (id in ids) eng.softDeleteTask(id, false)
        val toast = NotoStrings.forLocale(state.value.locale).trashMovedToast
        state.update { it.copy(isSelectionMode = false, selectedIds = emptySet(), snackbarMessage = toast, snackbarTone = NotoToastTone.INFO) }
    }

    fun bulkCompleteSelected() = runMutation {
        val ids = state.value.selectedIds.toList()
        val eng = NotoCoreRuntime.tasksEngine(appCtx)
        for (id in ids) eng.toggleTask(id)
        state.update { it.copy(isSelectionMode = false, selectedIds = emptySet()) }
    }

    fun bulkMoveToProject(projectId: String?) = runMutation {
        val ids = state.value.selectedIds.toList()
        val eng = NotoCoreRuntime.tasksEngine(appCtx)
        val patch = TaskDateHelpers.emptyPatch(projectId = projectId, clearProject = projectId == null)
        for (id in ids) eng.updateTask(id, patch)
        state.update { it.copy(isSelectionMode = false, selectedIds = emptySet()) }
    }

    fun bulkSetPriority(priority: MobilePriority) = runMutation {
        val ids = state.value.selectedIds.toList()
        val eng = NotoCoreRuntime.tasksEngine(appCtx)
        val patch = TaskDateHelpers.emptyPatch(priority = priority)
        for (id in ids) eng.updateTask(id, patch)
        state.update { it.copy(isSelectionMode = false, selectedIds = emptySet()) }
    }

    private fun runMutation(block: () -> Unit) {
        scope.launch {
            val result = mutationMutex.withLock {
                NotoCoreRuntime.onIo {
                    runCatching {
                        block()
                        AlarmSyncCoordinator.syncFromRust(appCtx)
                        WidgetStatePrefs.refreshAll(appCtx)
                    }
                }
            }
            result.onSuccess {
                TasksSyncWorker.enqueueDebouncedSync(appCtx)
                onScheduleDebouncedSync()
                queryDelegate.refreshAll(syncAlarms = false)
            }.onFailure { err ->
                Log.e(TAG, "Task mutation failed", err)
                state.update { it.copy(snackbarMessage = err.message ?: "Operation failed", snackbarTone = NotoToastTone.ERROR) }
            }
        }
    }

    private companion object {
        const val TAG = "TasksMutations"
    }
}
