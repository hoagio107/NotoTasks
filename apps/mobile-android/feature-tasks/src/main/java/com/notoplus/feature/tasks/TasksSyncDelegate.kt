package com.notoplus.feature.tasks

import android.content.Context
import android.net.Uri
import android.util.Log
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.components.NotoToastTone
import com.notoplus.core.ui.i18n.NotoStrings
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import uniffi.notoplus_mobile_ffi.GoogleTasksConfigDto
import uniffi.notoplus_mobile_ffi.MatrixViewDto
import uniffi.notoplus_mobile_ffi.MobileCloudProvider
import uniffi.notoplus_mobile_ffi.RecurringOverviewDto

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
    private val syncMutex = Mutex()

    fun restorePendingTransitionIfAny() {
        scope.launch {
            val pending = NotoCoreRuntime.onIo {
                runCatching { NotoCoreRuntime.tasksEngine(appCtx).getPendingAccountTransition() }.getOrNull()
            }
            if (pending != null) {
                state.update { it.copy(pendingAccountTransition = pending) }
            }
        }
    }

    fun setCloudProvider(provider: MobileCloudProvider) {
        scope.launch {
            syncMutex.withLock {
                NotoCoreRuntime.onIo {
                    runCatching { NotoCoreRuntime.authEngine(appCtx).setCloudProvider(provider) }
                }.onSuccess { saved ->
                    state.update { it.copy(cloudProvider = saved, syncStatusMessage = null, isSyncError = false) }
                    handleAccountTransitionLocked(shouldSyncAfter = false, shouldRefreshGtasks = false)
                }.onFailure { reportError(it.message) }
            }
        }
    }

    fun connectPCloudBrowser(clientId: String, redirectUri: String, isEmbedded: Boolean) {
        scope.launch {
            TasksCloudCoordinator.launchPCloud(appCtx, clientId, redirectUri, isEmbedded)
                .onFailure { reportError(it.message) }
        }
    }

    fun handlePCloudCallback(uri: Uri, embeddedClientId: String) {
        scope.launch {
            syncMutex.withLock {
                state.update { it.copy(isSyncing = true, syncStatusMessage = null, isSyncError = false) }
                TasksCloudCoordinator.handlePCloudCallback(appCtx, uri, embeddedClientId)
                    .onSuccess { acct ->
                        state.update { it.copy(pcloudAccount = acct, isSyncing = false) }
                        handleAccountTransitionLocked(shouldSyncAfter = true, shouldRefreshGtasks = false)
                    }
                    .onFailure { reportError(it.message) }
            }
        }
    }

    fun connectPCloudPastedUrl(clientId: String, pastedUrl: String) {
        scope.launch {
            syncMutex.withLock {
                state.update { it.copy(isSyncing = true, syncStatusMessage = null, isSyncError = false) }
                TasksCloudCoordinator.connectPCloudPasted(appCtx, clientId, pastedUrl)
                    .onSuccess { acct ->
                        state.update { it.copy(pcloudAccount = acct, isSyncing = false) }
                        handleAccountTransitionLocked(shouldSyncAfter = true, shouldRefreshGtasks = false)
                    }
                    .onFailure { reportError(it.message) }
            }
        }
    }

    fun disconnectPCloud(wipeLocalCache: Boolean = false) {
        disconnectProvider(MobileCloudProvider.P_CLOUD, wipeLocalCache)
    }

    fun connectGoogleTasksBrowser(clientId: String, redirectUri: String) {
        scope.launch {
            TasksCloudCoordinator.launchGooglePkce(appCtx, clientId, redirectUri)
                .onFailure { reportError(it.message) }
        }
    }

    fun handleGoogleTasksCallback(uri: Uri) {
        scope.launch {
            syncMutex.withLock {
                state.update { it.copy(isSyncing = true, syncStatusMessage = null, isSyncError = false) }
                TasksCloudCoordinator.handleGoogleCallback(appCtx, uri)
                    .onSuccess { acct ->
                        val cfg = readAuthMeta().second
                        state.update {
                            it.copy(googleAccount = acct, googleConfig = cfg ?: it.googleConfig, isSyncing = false)
                        }
                        val syncDrive = state.value.cloudProvider == MobileCloudProvider.GOOGLE_DRIVE
                        val refreshGtasks = cfg?.isEnabled == true || state.value.cloudProvider == MobileCloudProvider.P_CLOUD
                        handleAccountTransitionLocked(shouldSyncAfter = syncDrive, shouldRefreshGtasks = refreshGtasks)
                    }
                    .onFailure { reportError(it.message) }
            }
        }
    }

    fun confirmAccountTransition(mergeLocal: Boolean) {
        scope.launch {
            syncMutex.withLock {
                state.update { it.copy(isSyncing = true, isSyncError = false) }
                TasksCloudCoordinator.applyAccountTransition(appCtx, mergeLocal)
                    .onSuccess {
                        val (nextProvider, cfg) = readAuthMeta()
                        clearCrossAccountUiState(cloudProvider = nextProvider, googleConfig = cfg)
                        onRefreshAll()
                        runSyncLocked(forceFullGtasks = false)
                        if (state.value.googleAccount != null && cfg?.isEnabled == true) {
                            refreshGoogleListsLocked()
                        }
                    }
                    .onFailure { reportError(it.message) }
            }
        }
    }

    fun disconnectGoogleTasks(wipeLocalCache: Boolean = false) {
        disconnectProvider(MobileCloudProvider.GOOGLE_DRIVE, wipeLocalCache)
    }

    private fun disconnectProvider(provider: MobileCloudProvider, wipeLocalCache: Boolean) {
        scope.launch {
            syncMutex.withLock {
                TasksCloudCoordinator.disconnectCloudAccount(appCtx, provider, wipeLocalCache)
                    .onSuccess {
                        val (nextProvider, cfg) = readAuthMeta()
                        val toast = if (wipeLocalCache) NotoStrings.forLocale(state.value.locale).vaultWipedToast else null
                        clearCrossAccountUiState(
                            cloudProvider = nextProvider,
                            googleConfig = cfg,
                            clearPCloud = provider == MobileCloudProvider.P_CLOUD,
                            clearGoogle = provider == MobileCloudProvider.GOOGLE_DRIVE,
                            toast = toast,
                        )
                        onRefreshAll()
                    }
                    .onFailure { reportError(it.message) }
            }
        }
    }

    private suspend fun handleAccountTransitionLocked(shouldSyncAfter: Boolean, shouldRefreshGtasks: Boolean) {
        TasksCloudCoordinator.prepareAccountTransition(appCtx)
            .onSuccess { tr ->
                if (tr.needsLocalMergeChoice) {
                    state.update { it.copy(pendingAccountTransition = tr, isSyncing = false) }
                    return
                }
                if (tr.switchedImmediately) {
                    val (nextProvider, cfg) = readAuthMeta()
                    clearCrossAccountUiState(cloudProvider = nextProvider, googleConfig = cfg)
                    onRefreshAll()
                }
                if (shouldSyncAfter) runSyncLocked(forceFullGtasks = false)
                if (shouldRefreshGtasks) refreshGoogleListsLocked()
            }
            .onFailure { reportError(it.message) }
    }

    fun setGoogleTasksEnabled(enabled: Boolean) {
        scope.launch {
            syncMutex.withLock {
                NotoCoreRuntime.onIo {
                    runCatching { NotoCoreRuntime.authEngine(appCtx).setGoogleTasksEnabled(enabled) }
                }.onSuccess { cfg -> state.update { it.copy(googleConfig = cfg) } }
                    .onFailure { reportError(it.message) }
            }
        }
    }

    fun refreshGoogleTaskLists() {
        scope.launch { syncMutex.withLock { refreshGoogleListsLocked() } }
    }

    private suspend fun refreshGoogleListsLocked() {
        state.update { it.copy(isSyncing = true, isSyncError = false) }
        NotoCoreRuntime.onIo {
            runCatching { NotoCoreRuntime.authEngine(appCtx).refreshGoogleTaskLists() }
        }.onSuccess { cfg -> state.update { it.copy(googleConfig = cfg, isSyncing = false) } }
            .onFailure { reportError(it.message) }
    }

    fun toggleGoogleMapping(listId: String, enabled: Boolean, targetIsProject: Boolean, projectId: String?) {
        scope.launch {
            syncMutex.withLock {
                NotoCoreRuntime.onIo {
                    runCatching {
                        NotoCoreRuntime.authEngine(appCtx)
                            .updateGoogleTaskMapping(listId, enabled, targetIsProject, projectId)
                    }
                }.onSuccess { cfg -> state.update { it.copy(googleConfig = cfg) } }
                    .onFailure { reportError(it.message) }
            }
        }
    }

    fun syncNow(forceFullGtasks: Boolean = false) {
        scope.launch { syncMutex.withLock { runSyncLocked(forceFullGtasks) } }
    }

    private suspend fun runSyncLocked(forceFullGtasks: Boolean) {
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
                        snackbarTone = NotoToastTone.SUCCESS,
                    )
                }
                state.value.editingTask?.id?.let { openId ->
                    NotoCoreRuntime.onIo { onRefreshEditingIfOpen(openId) }
                }
                onRefreshAll()
            }
            .onFailure { reportError(it.message) }
    }

    private suspend fun readAuthMeta(): Pair<MobileCloudProvider?, GoogleTasksConfigDto?> =
        NotoCoreRuntime.onIo {
            val auth = NotoCoreRuntime.authEngine(appCtx)
            val provider = runCatching { auth.getCloudProvider() }.getOrNull()
            val cfg = runCatching { auth.getGoogleTasksConfig() }.getOrNull()
            provider to cfg
        }

    private fun clearCrossAccountUiState(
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

    private fun reportError(detail: String?) {
        val msg = detail?.takeIf { it.isNotBlank() } ?: "Sync failed"
        Log.e(TAG, "Cloud sync/auth error: $msg")
        state.update {
            it.copy(
                isSyncing = false,
                syncStatusMessage = msg,
                isSyncError = true,
                snackbarMessage = msg,
                snackbarTone = NotoToastTone.ERROR,
            )
        }
    }

    private companion object {
        const val TAG = "TasksSyncDelegate"
    }
}
