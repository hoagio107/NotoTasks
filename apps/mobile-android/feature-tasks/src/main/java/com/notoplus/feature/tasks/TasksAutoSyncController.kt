package com.notoplus.feature.tasks

import com.notoplus.core.ui.components.NotoToastTone
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import uniffi.notoplus_mobile_ffi.GoogleTasksConfigDto
import uniffi.notoplus_mobile_ffi.MatrixViewDto
import uniffi.notoplus_mobile_ffi.MobileCloudProvider
import uniffi.notoplus_mobile_ffi.RecurringOverviewDto

/**
 * Coordinates debounced post-edit pushes and foreground resume pulls without bloating [TasksSyncDelegate].
 */
internal class TasksAutoSyncController(
    private val scope: CoroutineScope,
    private val canAutoSync: () -> Boolean,
    private val runSilentSync: suspend () -> Unit,
) {
    private var debounceJob: Job? = null
    private var lastAutoAttemptMs: Long = 0L

    fun cancelPending() {
        debounceJob?.cancel()
        debounceJob = null
    }

    fun scheduleDebounced(delayMs: Long = 3_500L) {
        debounceJob?.cancel()
        debounceJob = scope.launch {
            delay(delayMs)
            triggerIfDue(minIntervalMs = 0L)
        }
    }

    fun triggerIfDue(minIntervalMs: Long = 15_000L) {
        if (!canAutoSync()) return
        val now = System.currentTimeMillis()
        if (minIntervalMs > 0L && now - lastAutoAttemptMs < minIntervalMs) return
        lastAutoAttemptMs = now
        scope.launch { runSilentSync() }
    }
}

internal fun clearTasksCrossAccountUiState(
    state: MutableStateFlow<TasksUiState>,
    cloudProvider: MobileCloudProvider? = null,
    googleConfig: GoogleTasksConfigDto? = null,
    clearPCloud: Boolean = false,
    clearGoogle: Boolean = false,
    toast: String? = null,
) {
    state.update { st ->
        st.copy(
            cloudProvider = cloudProvider ?: st.cloudProvider,
            pcloudAccount = if (clearPCloud) null else st.pcloudAccount,
            googleAccount = if (clearGoogle) null else st.googleAccount,
            googleConfig = googleConfig ?: st.googleConfig,
            pendingAccountTransition = null,
            selectedProjectId = null,
            selectedTagName = null,
            filterProjectIds = emptySet(),
            filterTags = emptySet(),
            isSelectionMode = false,
            selectedIds = emptySet(),
            monthGrid = emptyList(),
            recurring = RecurringOverviewDto(emptyList(), emptyList()),
            trashedTasks = emptyList(),
            matrix = MatrixViewDto(emptyList(), emptyList(), emptyList(), emptyList()),
            statistics = null,
            expandedTaskSubtasks = emptyMap(),
            editingTask = null,
            editingProjectSections = emptyList(),
            selectedHabitDetail = null,
            habitEditorOpen = false,
            editingHabitRow = null,
            lastSyncedAtMs = 0L,
            isSyncing = false,
            syncStatusMessage = null,
            isSyncError = false,
            snackbarMessage = toast ?: st.snackbarMessage,
            snackbarTone = if (toast != null) NotoToastTone.INFO else st.snackbarTone,
        )
    }
}
