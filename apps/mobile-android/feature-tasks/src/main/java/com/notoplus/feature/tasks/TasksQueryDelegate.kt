package com.notoplus.feature.tasks

import android.content.Context
import android.util.Log
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import com.notoplus.feature.alarm.PomodoroEngine
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import uniffi.notoplus_mobile_ffi.MobileTaskViewMode
import uniffi.notoplus_mobile_ffi.TaskFilterQueryDto

/**
 * Handles query projection, NLP preview, subtask expansion, and disk reloads for [TasksViewModel].
 */
internal class TasksQueryDelegate(
    private val appCtx: Context,
    private val scope: CoroutineScope,
    private val state: MutableStateFlow<TasksUiState>,
) {
    private var refreshJob: Job? = null
    private var nlpJob: Job? = null

    fun reloadFromDiskAndRefresh() {
        scope.launch {
            NotoCoreRuntime.onIo {
                runCatching {
                    NotoCoreRuntime.tasksEngine(appCtx).reloadFromDisk()
                    AlarmSyncCoordinator.syncFromRust(appCtx)
                    PomodoroEngine.reloadSessionsFromRust(appCtx)
                }.onFailure { Log.e(TAG, "reloadFromDisk failed", it) }
            }
            refreshAll(syncAlarms = false)
        }
    }

    fun previewQuickAddNlp(rawText: String) {
        nlpJob?.cancel()
        if (rawText.isBlank()) {
            state.update { it.copy(quickAddPreview = null) }
            return
        }
        nlpJob = scope.launch {
            val loc = state.value.locale.wire
            val parsed = NotoCoreRuntime.onIo {
                runCatching { NotoCoreRuntime.tasksEngine(appCtx).parseNaturalTask(rawText, loc) }.getOrNull()
            }
            state.update { it.copy(quickAddPreview = parsed) }
        }
    }

    fun openTaskDetail(taskId: String) {
        scope.launch {
            val loc = state.value.locale.wire
            val pair = NotoCoreRuntime.onIo {
                runCatching {
                    val eng = NotoCoreRuntime.tasksEngine(appCtx)
                    val detail = eng.getTaskDetail(taskId, loc)
                    val secs = detail?.projectId?.let { eng.listProjectSections(it) } ?: emptyList()
                    detail to secs
                }.onFailure { Log.e(TAG, "openTaskDetail failed", it) }.getOrNull()
            }
            if (pair != null) {
                state.update { it.copy(editingTask = pair.first, editingProjectSections = pair.second) }
            }
        }
    }

    fun toggleExpandSubtasks(taskId: String) {
        if (taskId in state.value.expandedTaskSubtasks) {
            state.update { it.copy(expandedTaskSubtasks = it.expandedTaskSubtasks - taskId) }
            return
        }
        scope.launch {
            val loc = state.value.locale.wire
            val detail = NotoCoreRuntime.onIo {
                runCatching { NotoCoreRuntime.tasksEngine(appCtx).getTaskDetail(taskId, loc) }.getOrNull()
            }
            if (detail != null) {
                state.update { it.copy(expandedTaskSubtasks = it.expandedTaskSubtasks + (taskId to detail.subtasks)) }
            }
        }
    }

    fun refreshEditingIfStillOpen(targetId: String) {
        val currentlyOpen = state.value.editingTask?.id ?: return
        val eng = NotoCoreRuntime.tasksEngine(appCtx)
        val detail = eng.getTaskDetail(currentlyOpen, state.value.locale.wire)
        val secs = detail?.projectId?.let { eng.listProjectSections(it) } ?: emptyList()
        state.update { st ->
            if (st.editingTask?.id == currentlyOpen && (currentlyOpen == targetId || detail != null)) {
                st.copy(editingTask = detail, editingProjectSections = secs)
            } else {
                st
            }
        }
    }

    fun refreshAll(syncAlarms: Boolean) {
        refreshJob?.cancel()
        refreshJob = scope.launch {
            val cur = state.value
            val mode = when {
                cur.isGlobalSearch && cur.searchQuery.isNotBlank() -> MobileTaskViewMode.ALL
                cur.activeTab == TasksTab.INBOX -> MobileTaskViewMode.INBOX
                cur.activeTab == TasksTab.OVERDUE -> MobileTaskViewMode.OVERDUE
                cur.activeTab == TasksTab.UPCOMING -> MobileTaskViewMode.UPCOMING
                cur.activeTab == TasksTab.PROJECTS && cur.selectedProjectId != null -> MobileTaskViewMode.PROJECT
                cur.activeTab == TasksTab.TAGS && cur.selectedTagName != null -> MobileTaskViewMode.TAG
                else -> MobileTaskViewMode.TIMELINE
            }
            val loaded = NotoCoreRuntime.onIo {
                runCatching {
                    val eng = NotoCoreRuntime.tasksEngine(appCtx)
                    val auth = NotoCoreRuntime.authEngine(appCtx)
                    val query = TaskFilterQueryDto(
                        viewMode = mode,
                        selectedDateMs = cur.selectedDateMs,
                        projectId = cur.selectedProjectId,
                        tagName = cur.selectedTagName,
                        searchQuery = cur.searchQuery,
                        sortBy = cur.sortBy,
                        filterPriorities = cur.filterPriorities.toList(),
                        filterProjectIds = cur.filterProjectIds.toList(),
                        filterTags = cur.filterTags.toList(),
                        filterOverdue = cur.filterOverdue,
                        showCompleted = cur.showCompleted,
                        locale = cur.locale.wire,
                    )
                    val filtered = eng.queryTasks(query)
                    val week = eng.getWeekStrip(cur.selectedDateMs, cur.locale.wire)
                    val month = if (cur.activeTab == TasksTab.CALENDAR || (cur.activeTab == TasksTab.TODAY && cur.isMonthCalendarExpanded)) {
                        eng.getMonthGrid(cur.calendarMonthMs, cur.selectedDateMs, cur.locale.wire)
                    } else {
                        cur.monthGrid
                    }
                    val projects = eng.listProjects(includeArchived = true)
                    val projectSections = if (cur.activeTab == TasksTab.PROJECTS && cur.selectedProjectId != null) {
                        eng.listProjectSections(cur.selectedProjectId)
                    } else {
                        emptyList()
                    }
                    val tags = eng.listTags()
                    val recurring = if (cur.activeTab == TasksTab.RECURRING || cur.activeTab == TasksTab.WORKSPACE) {
                        eng.getRecurringOverview(cur.locale.wire)
                    } else {
                        cur.recurring
                    }
                    val trashedTasks = if (cur.activeTab == TasksTab.TRASH) {
                        eng.listTrashedTasks(cur.locale.wire)
                    } else {
                        cur.trashedTasks
                    }
                    val matrix = if (cur.activeTab == TasksTab.MATRIX) {
                        eng.getEisenhowerMatrix(cur.locale.wire)
                    } else {
                        cur.matrix
                    }
                    val stats = if (cur.activeTab == TasksTab.STATS) {
                        eng.getStatistics(cur.statsRange)
                    } else {
                        cur.statistics
                    }
                    val habits = eng.listHabitsForDate(cur.habitDateMs, cur.showArchivedHabits)
                    val inlineSubtasks = if (cur.showSubtasksInline) {
                        val map = HashMap<String, List<uniffi.notoplus_mobile_ffi.SubtaskDto>>()
                        for (row in (filtered.active + filtered.completed)) {
                            if (row.subtaskSummary.isNotBlank() && row.sourceTaskId !in map) {
                                eng.getTaskDetail(row.sourceTaskId, cur.locale.wire)?.subtasks?.let { subs ->
                                    map[row.sourceTaskId] = subs
                                }
                            }
                        }
                        map
                    } else {
                        null
                    }
                    if (syncAlarms) AlarmSyncCoordinator.syncFromRust(appCtx)
                    TasksLoadedPayload(
                        filtered = filtered,
                        week = week,
                        month = month,
                        projects = projects,
                        projectSections = projectSections,
                        tags = tags,
                        recurring = recurring,
                        trashedTasks = trashedTasks,
                        matrix = matrix,
                        stats = stats,
                        habits = habits,
                        cloudProvider = auth.getCloudProvider(),
                        pcloud = auth.getPcloudAccount(),
                        google = auth.getGoogleAccount(),
                        googleCfg = auth.getGoogleTasksConfig(),
                    ) to inlineSubtasks
                }.onFailure { Log.e(TAG, "refreshAll failed", it) }.getOrNull()
            } ?: return@launch

            val (payload, inlineSubtasks) = loaded
            state.update { st ->
                st.copy(
                    activeTasks = payload.filtered.active,
                    completedTasks = payload.filtered.completed,
                    todayCount = payload.filtered.timelineTodayCount,
                    inboxCount = payload.filtered.inboxCount,
                    overdueCount = payload.filtered.overdueCount,
                    trashCount = payload.filtered.trashCount,
                    weekStrip = payload.week,
                    monthGrid = payload.month,
                    projects = payload.projects,
                    projectSections = payload.projectSections,
                    tags = payload.tags,
                    recurring = payload.recurring,
                    trashedTasks = payload.trashedTasks,
                    matrix = payload.matrix,
                    statistics = payload.stats,
                    habits = payload.habits,
                    expandedTaskSubtasks = inlineSubtasks ?: st.expandedTaskSubtasks,
                    cloudProvider = payload.cloudProvider,
                    pcloudAccount = payload.pcloud,
                    googleAccount = payload.google,
                    googleConfig = payload.googleCfg,
                )
            }
        }
    }

    private companion object {
        const val TAG = "TasksQueryDelegate"
    }
}
