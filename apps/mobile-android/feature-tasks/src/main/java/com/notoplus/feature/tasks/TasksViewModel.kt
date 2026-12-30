package com.notoplus.feature.tasks

import android.app.Application
import android.content.Context
import android.net.Uri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.rust.AppThemeMode
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.components.NotoToastTone
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import com.notoplus.feature.widget.QuickNotifManager
import com.notoplus.feature.widget.WidgetStatePrefs
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import uniffi.notoplus_mobile_ffi.MobileCloudProvider
import uniffi.notoplus_mobile_ffi.MobileMatrixQuadrant
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.MobileStatsRange
import uniffi.notoplus_mobile_ffi.MobileTaskSort
import uniffi.notoplus_mobile_ffi.TaskCreateInputDto
import uniffi.notoplus_mobile_ffi.TaskUpdatePatchDto
import java.util.Calendar

class TasksViewModel(application: Application) : AndroidViewModel(application) {
    private val appCtx: Context get() = getApplication<Application>().applicationContext
    private var lastKnownTodayMs: Long = TaskDateHelpers.localMidnightMs()

    private val _state = MutableStateFlow(
        TasksUiState(
            selectedDateMs = lastKnownTodayMs,
            calendarMonthMs = lastKnownTodayMs,
            themeMode = NotoCoreRuntime.readThemeMode(appCtx),
            locale = NotoCoreRuntime.readLocale(appCtx),
            dateFormat = NotoCoreRuntime.readDateFormat(appCtx),
            showLunar = NotoCoreRuntime.readShowLunar(appCtx),
            groupTimeBlocks = NotoCoreRuntime.readGroupTimeBlocks(appCtx),
            showCompleted = NotoCoreRuntime.readShowCompleted(appCtx),
            showDescriptions = NotoCoreRuntime.readShowDescriptions(appCtx),
            showTags = NotoCoreRuntime.readShowTags(appCtx),
            showProjects = NotoCoreRuntime.readShowProjects(appCtx),
            showSubtasksInline = NotoCoreRuntime.readShowSubtasksInline(appCtx),
            syncIntervalMinutes = NotoCoreRuntime.readSyncIntervalMinutes(appCtx),
            lastSyncedAtMs = NotoCoreRuntime.readTasksLastSyncMs(appCtx),
        ),
    )
    val state: StateFlow<TasksUiState> = _state.asStateFlow()

    private val queryDelegate = TasksQueryDelegate(appCtx, viewModelScope, _state)
    private val syncDelegate = TasksSyncDelegate(
        appCtx = appCtx,
        scope = viewModelScope,
        state = _state,
        onRefreshAll = { queryDelegate.refreshAll(syncAlarms = true) },
        onRefreshEditingIfOpen = { queryDelegate.refreshEditingIfStillOpen(it) },
    )
    internal val mutations = TasksMutationDelegate(
        appCtx = appCtx,
        scope = viewModelScope,
        state = _state,
        queryDelegate = queryDelegate,
        onScheduleDebouncedSync = { syncDelegate.scheduleDebouncedSync() },
    )
    val habits = TasksHabitsDelegate(appCtx, viewModelScope, _state, queryDelegate)

    init {
        AlarmSyncCoordinator.onTasksMutatedCallback = { ctx ->
            WidgetStatePrefs.refreshAll(ctx)
            TasksSyncWorker.enqueueImmediateSync(ctx)
        }
        TasksSyncWorker.schedulePeriodicSync(appCtx)
        viewModelScope.launch {
            NotoCoreRuntime.tasksRefreshEvents.collect { queryDelegate.reloadFromDiskAndRefresh() }
        }
        syncDelegate.restorePendingTransitionIfAny()
        queryDelegate.refreshAll(syncAlarms = true)
    }

    fun onForegroundResume() {
        val currentToday = TaskDateHelpers.localMidnightMs()
        if (currentToday != lastKnownTodayMs) {
            val wasOnOldToday = TaskDateHelpers.isSameLocalDay(_state.value.selectedDateMs, lastKnownTodayMs)
            lastKnownTodayMs = currentToday
            if (wasOnOldToday) {
                _state.update { it.copy(selectedDateMs = currentToday, calendarMonthMs = currentToday) }
            }
        }
        queryDelegate.reloadFromDiskAndRefresh()
        syncDelegate.syncSilentlyIfDue()
    }

    fun reloadFromDiskAndRefresh() = queryDelegate.reloadFromDiskAndRefresh()
    fun clearSnackbar() = _state.update { it.copy(snackbarMessage = null) }
    fun selectSettingsPage(page: SettingsPage) = _state.update { it.copy(settingsPage = page) }
    fun openReliabilitySettings() = _state.update { it.copy(activeTab = TasksTab.SETTINGS, settingsPage = SettingsPage.RELIABILITY) }

    fun selectTab(tab: TasksTab, projectId: String? = null, tagName: String? = null, resetDateToToday: Boolean = false) {
        val nextDate = if (resetDateToToday) TaskDateHelpers.localMidnightMs() else _state.value.selectedDateMs
        val changedContext = tab != _state.value.activeTab || projectId != _state.value.selectedProjectId || tagName != _state.value.selectedTagName
        _state.update {
            it.copy(
                activeTab = tab,
                settingsPage = if (tab == TasksTab.SETTINGS) it.settingsPage else SettingsPage.HUB,
                selectedDateMs = nextDate,
                selectedProjectId = projectId,
                selectedTagName = tagName,
                isSelectionMode = false,
                selectedIds = emptySet(),
                isGlobalSearch = false,
                searchQuery = if (changedContext) "" else it.searchQuery,
                sortBy = if (changedContext) MobileTaskSort.DEFAULT else it.sortBy,
                filterPriorities = if (changedContext) emptySet() else it.filterPriorities,
                filterProjectIds = if (changedContext) emptySet() else it.filterProjectIds,
                filterTags = if (changedContext) emptySet() else it.filterTags,
                filterOverdue = if (changedContext) false else it.filterOverdue,
            )
        }
        queryDelegate.refreshAll(syncAlarms = false)
    }

    fun selectDate(dateMs: Long) {
        val normalized = TaskDateHelpers.localMidnightMs(dateMs)
        _state.update { it.copy(selectedDateMs = normalized, calendarMonthMs = normalized) }
        queryDelegate.refreshAll(syncAlarms = false)
    }

    fun shiftWeek(deltaWeeks: Int) {
        val next = TaskDateHelpers.shiftLocalDaysMidnightMs(_state.value.selectedDateMs, deltaWeeks * 7)
        _state.update { it.copy(selectedDateMs = next, calendarMonthMs = next) }
        queryDelegate.refreshAll(syncAlarms = false)
    }

    fun shiftCalendarMonth(deltaMonths: Int) {
        val cal = Calendar.getInstance().apply {
            timeInMillis = _state.value.calendarMonthMs
            add(Calendar.MONTH, deltaMonths)
            set(Calendar.DAY_OF_MONTH, 1)
        }
        val firstOfMonth = TaskDateHelpers.localMidnightMs(cal.timeInMillis)
        _state.update { it.copy(calendarMonthMs = firstOfMonth, selectedDateMs = firstOfMonth) }
        queryDelegate.refreshAll(syncAlarms = false)
    }

    fun updateSearch(query: String) {
        _state.update { it.copy(searchQuery = query) }
        queryDelegate.refreshAll(syncAlarms = false)
    }

    fun toggleGlobalSearch() {
        _state.update { it.copy(isGlobalSearch = !it.isGlobalSearch) }
        queryDelegate.refreshAll(syncAlarms = false)
    }

    fun clearActiveFilters() {
        _state.update {
            it.copy(
                searchQuery = "",
                isGlobalSearch = false,
                sortBy = MobileTaskSort.DEFAULT,
                filterPriorities = emptySet(),
                filterProjectIds = emptySet(),
                filterTags = emptySet(),
                filterOverdue = false,
            )
        }
        queryDelegate.refreshAll(syncAlarms = false)
    }

    fun updateSort(sort: MobileTaskSort) {
        _state.update { it.copy(sortBy = sort) }
        queryDelegate.refreshAll(syncAlarms = false)
    }

    fun togglePriorityFilter(priority: MobilePriority) {
        _state.update { st -> st.copy(filterPriorities = if (priority in st.filterPriorities) st.filterPriorities - priority else st.filterPriorities + priority) }
        queryDelegate.refreshAll(syncAlarms = false)
    }
    fun toggleProjectFilter(projectId: String) {
        _state.update { st -> st.copy(filterProjectIds = if (projectId in st.filterProjectIds) st.filterProjectIds - projectId else st.filterProjectIds + projectId) }
        queryDelegate.refreshAll(syncAlarms = false)
    }
    fun toggleTagFilter(tagName: String) {
        _state.update { st -> st.copy(filterTags = if (tagName in st.filterTags) st.filterTags - tagName else st.filterTags + tagName) }
        queryDelegate.refreshAll(syncAlarms = false)
    }
    fun toggleOverdueFilter() { _state.update { it.copy(filterOverdue = !it.filterOverdue) }; queryDelegate.refreshAll(syncAlarms = false) }
    fun setShowDescriptions(show: Boolean) { NotoCoreRuntime.saveShowDescriptions(appCtx, show); _state.update { it.copy(showDescriptions = show) } }
    fun setShowTags(show: Boolean) { NotoCoreRuntime.saveShowTags(appCtx, show); _state.update { it.copy(showTags = show) } }
    fun setShowProjects(show: Boolean) { NotoCoreRuntime.saveShowProjects(appCtx, show); _state.update { it.copy(showProjects = show) } }
    fun setShowSubtasksInline(show: Boolean) {
        NotoCoreRuntime.saveShowSubtasksInline(appCtx, show)
        _state.update { it.copy(showSubtasksInline = show, expandedTaskSubtasks = if (show) it.expandedTaskSubtasks else emptyMap()) }
        queryDelegate.refreshAll(syncAlarms = false)
    }
    fun setMonthCalendarExpanded(expanded: Boolean) { _state.update { it.copy(isMonthCalendarExpanded = expanded) }; queryDelegate.refreshAll(syncAlarms = false) }
    fun toggleShowCompleted() {
        val next = !_state.value.showCompleted
        NotoCoreRuntime.saveShowCompleted(appCtx, next)
        _state.update { it.copy(showCompleted = next) }
        queryDelegate.refreshAll(syncAlarms = false)
    }
    fun toggleTimeBlockCollapsed(blockKey: String) = _state.update { st -> st.copy(collapsedTimeBlocks = if (blockKey in st.collapsedTimeBlocks) st.collapsedTimeBlocks - blockKey else st.collapsedTimeBlocks + blockKey) }
    fun toggleSectionCollapsed(sectionKey: String) = _state.update { st -> st.copy(collapsedSections = if (sectionKey in st.collapsedSections) st.collapsedSections - sectionKey else st.collapsedSections + sectionKey) }
    fun toggleRecurringSeriesExpanded(seriesId: String) = _state.update { st -> st.copy(expandedRecurringSeries = if (seriesId in st.expandedRecurringSeries) st.expandedRecurringSeries - seriesId else st.expandedRecurringSeries + seriesId) }
    fun setThemeMode(mode: AppThemeMode) {
        NotoCoreRuntime.saveThemeMode(appCtx, mode); _state.update { it.copy(themeMode = mode) }
        viewModelScope.launch { NotoCoreRuntime.onIo { WidgetStatePrefs.refreshAll(appCtx) } }
    }
    fun setLocale(locale: AppLocale) {
        NotoCoreRuntime.saveLocale(appCtx, locale); _state.update { it.copy(locale = locale) }
        queryDelegate.refreshAll(syncAlarms = false)
        viewModelScope.launch {
            NotoCoreRuntime.onIo {
                WidgetStatePrefs.refreshAll(appCtx)
                QuickNotifManager.showOrUpdate(appCtx)
            }
        }
    }
    fun setDateFormat(fmt: AppDateFormat) { NotoCoreRuntime.saveDateFormat(appCtx, fmt); _state.update { it.copy(dateFormat = fmt) } }
    fun setSyncInterval(minutes: Int) { NotoCoreRuntime.saveSyncIntervalMinutes(appCtx, minutes); _state.update { it.copy(syncIntervalMinutes = minutes) }; TasksSyncWorker.schedulePeriodicSync(appCtx, minutes) }
    fun setShowLunar(show: Boolean) { NotoCoreRuntime.saveShowLunar(appCtx, show); _state.update { it.copy(showLunar = show) } }
    fun setGroupTimeBlocks(group: Boolean) { NotoCoreRuntime.saveGroupTimeBlocks(appCtx, group); _state.update { it.copy(groupTimeBlocks = group) } }
    fun setStatsRange(range: MobileStatsRange) { _state.update { it.copy(statsRange = range) }; queryDelegate.refreshAll(syncAlarms = false) }

    fun setQuickAddOpen(
        open: Boolean,
        defaultDateMs: Long? = null,
        forceInbox: Boolean = false,
        defaultPriority: MobilePriority = MobilePriority.NONE,
    ) = _state.update {
        it.copy(
            quickAddOpen = open,
            quickAddDefaultDateMs = defaultDateMs,
            quickAddForceInbox = forceInbox,
            quickAddDefaultPriority = if (open) defaultPriority else MobilePriority.NONE,
            quickAddPreview = null,
        )
    }
    fun showToast(message: String, tone: NotoToastTone = NotoToastTone.INFO) =
        _state.update { it.copy(snackbarMessage = message, snackbarTone = tone) }
    fun previewQuickAddNlp(rawText: String) = queryDelegate.previewQuickAddNlp(rawText)
    fun openTaskDetail(taskId: String) = queryDelegate.openTaskDetail(taskId)
    fun closeTaskDetail() = _state.update { it.copy(editingTask = null, editingProjectSections = emptyList()) }
    fun toggleExpandSubtasks(taskId: String) = queryDelegate.toggleExpandSubtasks(taskId)

    fun enterSelectionMode() = _state.update { it.copy(isSelectionMode = true) }
    fun toggleSelectTask(taskId: String) = _state.update { st ->
        val next = if (taskId in st.selectedIds) st.selectedIds - taskId else st.selectedIds + taskId
        st.copy(isSelectionMode = true, selectedIds = next)
    }
    fun selectAllVisible() = _state.update { st ->
        st.copy(isSelectionMode = true, selectedIds = st.activeTasks.filterNot { it.isVirtual }.mapTo(HashSet()) { it.id })
    }
    fun clearSelection() = _state.update { it.copy(isSelectionMode = false, selectedIds = emptySet()) }

    fun submitQuickAddNatural(rawText: String, fallbackDateMs: Long?) = mutations.submitQuickAddNatural(rawText, fallbackDateMs)
    fun createTask(
        input: TaskCreateInputDto,
        draftSubtasks: List<String> = emptyList(),
        draftAttachments: List<DraftAttachment> = emptyList(),
    ) = mutations.createTask(input, draftSubtasks, draftAttachments)
    fun toggleTask(taskId: String) = mutations.toggleTask(taskId)
    fun updateTask(taskId: String, patch: TaskUpdatePatchDto, closeAfter: Boolean = false) = mutations.updateTask(taskId, patch, closeAfter)
    fun toggleCancelTask(taskId: String, pendingTitle: String? = null, pendingDesc: String? = null) =
        mutations.toggleCancelTask(taskId, pendingTitle, pendingDesc)
    fun splitRecurring(taskId: String, pendingTitle: String? = null, pendingDesc: String? = null) =
        mutations.splitRecurring(taskId, pendingTitle, pendingDesc)
    fun saveAndDuplicateTask(taskId: String, pendingTitle: String?, pendingDesc: String?) =
        mutations.saveAndDuplicateTask(taskId, pendingTitle, pendingDesc)
    fun deleteTask(taskId: String, deleteSeries: Boolean = false) = mutations.deleteTask(taskId, deleteSeries)
    fun restoreTrashedTask(taskId: String) = mutations.restoreTrashedTask(taskId)
    fun purgeTaskPermanently(taskId: String) = mutations.purgeTaskPermanently(taskId)
    fun emptyTrash() = mutations.emptyTrash()
    fun createProjectSection(projectId: String, name: String) = mutations.createProjectSection(projectId, name)
    fun renameProjectSection(sectionId: String, name: String) = mutations.renameProjectSection(sectionId, name)
    fun deleteProjectSection(sectionId: String) = mutations.deleteProjectSection(sectionId)
    fun moveTaskToSection(taskId: String, sectionId: String?) = mutations.moveTaskToSection(taskId, sectionId)
    fun moveTaskToMatrixQuadrant(taskId: String, quadrant: MobileMatrixQuadrant) =
        mutations.moveTaskToMatrixQuadrant(taskId, quadrant)
    fun addSubtask(parentId: String, title: String) = mutations.addSubtask(parentId, title)
    fun renameSubtask(subtaskId: String, parentId: String, title: String) = mutations.renameSubtask(subtaskId, parentId, title)
    fun deleteSubtask(subtaskId: String, parentId: String) = mutations.deleteSubtask(subtaskId, parentId)
    fun createProject(name: String, colorHex: String, icon: String? = null) = mutations.createProject(name, colorHex, icon)
    fun updateProject(id: String, name: String, colorHex: String, icon: String? = null) = mutations.updateProject(id, name, colorHex, icon)
    fun toggleArchiveProject(id: String) = mutations.toggleArchiveProject(id)
    fun archiveProjectWithTasks(id: String, completePending: Boolean) = mutations.archiveProjectWithTasks(id, completePending)
    fun reorderProjects(orderedIds: List<String>) = mutations.reorderProjects(orderedIds)
    fun deleteProject(id: String) = mutations.deleteProject(id)
    fun createTag(name: String, colorHex: String) = mutations.createTag(name, colorHex)
    fun renameTag(oldName: String, newName: String) = mutations.renameTag(oldName, newName)
    fun updateTagColor(name: String, colorHex: String) = mutations.updateTagColor(name, colorHex)
    fun deleteTag(name: String) = mutations.deleteTag(name)
    fun bulkDeleteSelected() = mutations.bulkDeleteSelected()
    fun bulkCompleteSelected() = mutations.bulkCompleteSelected()
    fun bulkMoveToProject(projectId: String?) = mutations.bulkMoveToProject(projectId)
    fun bulkSetPriority(priority: MobilePriority) = mutations.bulkSetPriority(priority)

    fun setCloudProvider(provider: MobileCloudProvider) = syncDelegate.setCloudProvider(provider)
    fun connectPCloudBrowser(clientId: String, redirectUri: String, isEmbedded: Boolean) =
        syncDelegate.connectPCloudBrowser(clientId, redirectUri, isEmbedded)
    fun handlePCloudCallback(uri: Uri, embeddedClientId: String) = syncDelegate.handlePCloudCallback(uri, embeddedClientId)
    fun connectPCloudPastedUrl(clientId: String, pastedUrl: String) = syncDelegate.connectPCloudPastedUrl(clientId, pastedUrl)
    fun disconnectPCloud(wipeLocalCache: Boolean = false) = syncDelegate.disconnectPCloud(wipeLocalCache)
    fun connectGoogleTasksBrowser(clientId: String, redirectUri: String) = syncDelegate.connectGoogleTasksBrowser(clientId, redirectUri)
    fun handleGoogleTasksCallback(uri: Uri) = syncDelegate.handleGoogleTasksCallback(uri)
    fun confirmAccountTransition(mergeLocal: Boolean) = syncDelegate.confirmAccountTransition(mergeLocal)
    fun disconnectGoogleTasks(wipeLocalCache: Boolean = false) = syncDelegate.disconnectGoogleTasks(wipeLocalCache)
    fun setGoogleTasksEnabled(enabled: Boolean) = syncDelegate.setGoogleTasksEnabled(enabled)
    fun refreshGoogleTaskLists() = syncDelegate.refreshGoogleTaskLists()
    fun toggleGoogleMapping(listId: String, enabled: Boolean, targetIsProject: Boolean, projectId: String?) =
        syncDelegate.toggleGoogleMapping(listId, enabled, targetIsProject, projectId)
    fun syncNow(forceFullGtasks: Boolean = false) = syncDelegate.syncNow(forceFullGtasks)
}
