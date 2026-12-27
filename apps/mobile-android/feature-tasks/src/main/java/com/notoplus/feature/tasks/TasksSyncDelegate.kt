package com.notoplus.feature.tasks

import android.content.Context
import android.net.Uri
import android.util.Log
import com.notoplus.core.rust.NotoCoreRuntime
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

/**
 * Orchestrates pCloud and optional Google Tasks OAuth + 2-way sync state for [TasksViewModel].
 */
internal class TasksSyncDelegate(
    private val appCtx: Context,
    private val scope: CoroutineScope,
    private val state: MutableStateFlow<TasksUiState>,
    private val onRefreshAll: () -> Unit,
    private val onRefreshEditingIfOpen: (String) -> Unit,
) {
    fun connectPCloudBrowser(clientId: String, redirectUri: String, isEmbedded: Boolean) {
        scope.launch {
            TasksCloudCoordinator.launchPCloud(appCtx, clientId, redirectUri, isEmbedded)
                .onFailure { reportError(it.message) }
        }
    }

    fun handlePCloudCallback(uri: Uri, embeddedClientId: String) {
        scope.launch {
            state.update { it.copy(isSyncing = true, syncStatusMessage = null, isSyncError = false) }
            TasksCloudCoordinator.handlePCloudCallback(appCtx, uri, embeddedClientId)
                .onSuccess { acct ->
                    state.update { it.copy(pcloudAccount = acct, isSyncing = false) }
                    syncNow(forceFullGtasks = false)
                }
                .onFailure { reportError(it.message) }
        }
    }

    fun connectPCloudPastedUrl(clientId: String, pastedUrl: String) {
        scope.launch {
            state.update { it.copy(isSyncing = true, syncStatusMessage = null, isSyncError = false) }
            TasksCloudCoordinator.connectPCloudPasted(appCtx, clientId, pastedUrl)
                .onSuccess { acct ->
                    state.update { it.copy(pcloudAccount = acct, isSyncing = false) }
                    syncNow(forceFullGtasks = false)
                }
                .onFailure { reportError(it.message) }
        }
    }

    fun disconnectPCloud() {
        scope.launch {
            TasksCloudCoordinator.disconnectPCloud(appCtx)
                .onSuccess {
                    state.update { it.copy(pcloudAccount = null, syncStatusMessage = null, isSyncError = false) }
                }
                .onFailure { reportError(it.message) }
        }
    }

    fun connectGoogleTasksBrowser(clientId: String, redirectUri: String) {
        scope.launch {
            TasksCloudCoordinator.launchGooglePkce(appCtx, clientId, redirectUri)
                .onFailure { reportError(it.message) }
        }
    }

    fun handleGoogleTasksCallback(uri: Uri) {
        scope.launch {
            state.update { it.copy(isSyncing = true, syncStatusMessage = null, isSyncError = false) }
            TasksCloudCoordinator.handleGoogleCallback(appCtx, uri)
                .onSuccess { acct ->
                    state.update { it.copy(googleAccount = acct, isSyncing = false) }
                    refreshGoogleTaskLists()
                }
                .onFailure { reportError(it.message) }
        }
    }

    fun disconnectGoogleTasks() {
        scope.launch {
            TasksCloudCoordinator.disconnectGoogle(appCtx).onFailure { reportError(it.message) }
            onRefreshAll()
        }
    }

    fun setGoogleTasksEnabled(enabled: Boolean) {
        scope.launch {
            NotoCoreRuntime.onIo {
                runCatching { NotoCoreRuntime.authEngine(appCtx).setGoogleTasksEnabled(enabled) }
            }.onSuccess { cfg -> state.update { it.copy(googleConfig = cfg) } }
                .onFailure { reportError(it.message) }
        }
    }

    fun refreshGoogleTaskLists() {
        scope.launch {
            state.update { it.copy(isSyncing = true, isSyncError = false) }
            NotoCoreRuntime.onIo {
                runCatching { NotoCoreRuntime.authEngine(appCtx).refreshGoogleTaskLists() }
            }.onSuccess { cfg -> state.update { it.copy(googleConfig = cfg, isSyncing = false) } }
                .onFailure { reportError(it.message) }
        }
    }

    fun toggleGoogleMapping(listId: String, enabled: Boolean, targetIsProject: Boolean, projectId: String?) {
        scope.launch {
            NotoCoreRuntime.onIo {
                runCatching {
                    NotoCoreRuntime.authEngine(appCtx)
                        .updateGoogleTaskMapping(listId, enabled, targetIsProject, projectId)
                }
            }.onSuccess { cfg -> state.update { it.copy(googleConfig = cfg) } }
                .onFailure { reportError(it.message) }
        }
    }

    fun syncNow(forceFullGtasks: Boolean = false) {
        scope.launch {
            state.update { it.copy(isSyncing = true, syncStatusMessage = null, isSyncError = false) }
            TasksCloudCoordinator.syncTasksNow(appCtx, forceFullGtasks)
                .onSuccess { rep ->
                    val pulled = rep.pulledTasks + rep.googleTasksPulled
                    val pushed = rep.pushedTasks + rep.googleTasksPushed
                    val msg = "↓ $pulled • ↑ $pushed"
                    state.update {
                        it.copy(
                            isSyncing = false,
                            syncStatusMessage = msg,
                            isSyncError = false,
                            lastSyncedAtMs = rep.syncedAtMs,
                            snackbarMessage = msg,
                        )
                    }
                    state.value.editingTask?.id?.let { openId ->
                        NotoCoreRuntime.onIo { onRefreshEditingIfOpen(openId) }
                    }
                    onRefreshAll()
                }
                .onFailure { reportError(it.message) }
        }
    }

    private fun reportError(detail: String?) {
        val msg = detail?.takeIf { it.isNotBlank() } ?: "Sync failed"
        Log.e(TAG, "Cloud sync/auth error: $msg")
        state.update {
            it.copy(isSyncing = false, syncStatusMessage = msg, isSyncError = true, snackbarMessage = msg)
        }
    }

    private companion object {
        const val TAG = "TasksSyncDelegate"
    }
}
