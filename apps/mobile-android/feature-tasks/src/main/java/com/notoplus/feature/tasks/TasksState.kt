package com.notoplus.feature.tasks

import android.content.Context
import android.net.Uri
import com.notoplus.core.auth.GoogleTasksAuthCoordinator
import com.notoplus.core.auth.PCloudAuthCoordinator
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.rust.AppThemeMode
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.components.NotoToastTone
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import com.notoplus.feature.alarm.PomodoroEngine
import com.notoplus.feature.widget.WidgetStatePrefs
import uniffi.notoplus_mobile_ffi.AccountVaultTransitionDto
import uniffi.notoplus_mobile_ffi.FilteredTasksViewDto
import uniffi.notoplus_mobile_ffi.GoogleAccountDto
import uniffi.notoplus_mobile_ffi.GoogleTasksConfigDto
import uniffi.notoplus_mobile_ffi.HabitDetailDto
import uniffi.notoplus_mobile_ffi.HabitRowDto
import uniffi.notoplus_mobile_ffi.MatrixViewDto
import uniffi.notoplus_mobile_ffi.MobileCloudProvider
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.MobileStatsRange
import uniffi.notoplus_mobile_ffi.MobileTaskSort
import uniffi.notoplus_mobile_ffi.PCloudAccountDto
import uniffi.notoplus_mobile_ffi.ParsedNaturalTaskDto
import uniffi.notoplus_mobile_ffi.ProjectDto
import uniffi.notoplus_mobile_ffi.ProjectSectionDto
import uniffi.notoplus_mobile_ffi.RecurringOverviewDto
import uniffi.notoplus_mobile_ffi.TagDto
import uniffi.notoplus_mobile_ffi.TaskDetailDto
import uniffi.notoplus_mobile_ffi.TaskRowDto
import uniffi.notoplus_mobile_ffi.TasksStatisticsDto
import uniffi.notoplus_mobile_ffi.TasksSyncReportDto
import uniffi.notoplus_mobile_ffi.WeekDayCellDto

enum class TasksTab {
    TODAY,
    HABITS,
    INBOX,
    CALENDAR,
    WORKSPACE,
    OVERDUE,
    UPCOMING,
    RECURRING,
    PROJECTS,
    TAGS,
    MATRIX,
    POMODORO,
    TRASH,
    STATS,
    WIDGETS,
    SETTINGS,
}

enum class SettingsPage {
    HUB,
    APPEARANCE,
    ALARMS,
    RELIABILITY,
    SYNC,
    UPDATES,
}

data class TasksUiState(
    val activeTab: TasksTab = TasksTab.TODAY,
    val settingsPage: SettingsPage = SettingsPage.HUB,
    val selectedDateMs: Long = TaskDateHelpers.localMidnightMs(),
    val calendarMonthMs: Long = TaskDateHelpers.localMidnightMs(),
    val selectedProjectId: String? = null,
    val selectedTagName: String? = null,
    val searchQuery: String = "",
    val isGlobalSearch: Boolean = false,
    val sortBy: MobileTaskSort = MobileTaskSort.DEFAULT,
    val filterPriorities: Set<MobilePriority> = emptySet(),
    val filterProjectIds: Set<String> = emptySet(),
    val filterTags: Set<String> = emptySet(),
    val filterOverdue: Boolean = false,
    val showCompleted: Boolean = true,
    val showDescriptions: Boolean = false,
    val showTags: Boolean = true,
    val showProjects: Boolean = true,
    val showSubtasksInline: Boolean = false,
    val showLunar: Boolean = true,
    val groupTimeBlocks: Boolean = true,
    val isMonthCalendarExpanded: Boolean = false,
    val collapsedTimeBlocks: Set<String> = setOf("completed"),
    val themeMode: AppThemeMode = AppThemeMode.SYSTEM,
    val locale: AppLocale = AppLocale.VI,
    val dateFormat: AppDateFormat = AppDateFormat.DMY,
    val syncIntervalMinutes: Int = 30,
    val lastSyncedAtMs: Long = 0L,
    val activeTasks: List<TaskRowDto> = emptyList(),
    val completedTasks: List<TaskRowDto> = emptyList(),
    val todayCount: Int = 0,
    val inboxCount: Int = 0,
    val overdueCount: Int = 0,
    val trashCount: Int = 0,
    val weekStrip: List<WeekDayCellDto> = emptyList(),
    val monthGrid: List<WeekDayCellDto> = emptyList(),
    val projects: List<ProjectDto> = emptyList(),
    val projectSections: List<ProjectSectionDto> = emptyList(),
    val collapsedSections: Set<String> = emptySet(),
    val tags: List<TagDto> = emptyList(),
    val recurring: RecurringOverviewDto = RecurringOverviewDto(emptyList(), emptyList()),
    val expandedRecurringSeries: Set<String> = emptySet(),
    val trashedTasks: List<TaskRowDto> = emptyList(),
    val matrix: MatrixViewDto = MatrixViewDto(emptyList(), emptyList(), emptyList(), emptyList()),
    val statsRange: MobileStatsRange = MobileStatsRange.DAYS7,
    val statistics: TasksStatisticsDto? = null,
    val habits: List<HabitRowDto> = emptyList(),
    val habitDateMs: Long = TaskDateHelpers.localMidnightMs(),
    val showArchivedHabits: Boolean = false,
    val selectedHabitDetail: HabitDetailDto? = null,
    val habitEditorOpen: Boolean = false,
    val editingHabitRow: HabitRowDto? = null,
    val editingTask: TaskDetailDto? = null,
    val editingProjectSections: List<ProjectSectionDto> = emptyList(),
    val quickAddOpen: Boolean = false,
    val quickAddDefaultDateMs: Long? = null,
    val quickAddForceInbox: Boolean = false,
    val quickAddDefaultPriority: MobilePriority = MobilePriority.NONE,
    val quickAddPreview: ParsedNaturalTaskDto? = null,
    val isSelectionMode: Boolean = false,
    val selectedIds: Set<String> = emptySet(),
    val expandedTaskSubtasks: Map<String, List<uniffi.notoplus_mobile_ffi.SubtaskDto>> = emptyMap(),
    val cloudProvider: MobileCloudProvider = MobileCloudProvider.P_CLOUD,
    val pcloudAccount: PCloudAccountDto? = null,
    val googleAccount: GoogleAccountDto? = null,
    val googleConfig: GoogleTasksConfigDto? = null,
    val pendingAccountTransition: AccountVaultTransitionDto? = null,
    val isSyncing: Boolean = false,
    val syncStatusMessage: String? = null,
    val isSyncError: Boolean = false,
    val snackbarMessage: String? = null,
    val snackbarTone: NotoToastTone = NotoToastTone.INFO,
)

internal data class TasksLoadedPayload(
    val filtered: FilteredTasksViewDto,
    val week: List<WeekDayCellDto>,
    val month: List<WeekDayCellDto>,
    val projects: List<ProjectDto>,
    val projectSections: List<ProjectSectionDto>,
    val tags: List<TagDto>,
    val recurring: RecurringOverviewDto,
    val trashedTasks: List<TaskRowDto>,
    val matrix: MatrixViewDto,
    val stats: TasksStatisticsDto?,
    val habits: List<HabitRowDto>,
    val cloudProvider: MobileCloudProvider,
    val pcloud: PCloudAccountDto?,
    val google: GoogleAccountDto?,
    val googleCfg: GoogleTasksConfigDto?,
)

internal object TasksCloudCoordinator {
    suspend fun launchPCloud(ctx: Context, clientId: String, redirectUri: String, isEmbedded: Boolean): Result<Unit> =
        PCloudAuthCoordinator.launchBrowserAuth(ctx, clientId, redirectUri, isEmbedded)

    suspend fun handlePCloudCallback(ctx: Context, uri: Uri, embeddedClientId: String): Result<PCloudAccountDto> =
        PCloudAuthCoordinator.handleCallbackUri(ctx, uri, embeddedClientId)

    suspend fun connectPCloudPasted(ctx: Context, clientId: String, pastedUrl: String): Result<PCloudAccountDto> =
        PCloudAuthCoordinator.connectFromPastedUrl(ctx, clientId, pastedUrl)

    suspend fun launchGooglePkce(ctx: Context, clientId: String, redirectUri: String): Result<Unit> =
        GoogleTasksAuthCoordinator.launchBrowserPkce(ctx, clientId, redirectUri)

    suspend fun handleGoogleCallback(ctx: Context, uri: Uri): Result<GoogleAccountDto> =
        GoogleTasksAuthCoordinator.handleCallbackUri(ctx, uri)

    suspend fun prepareAccountTransition(ctx: Context): Result<AccountVaultTransitionDto> =
        NotoCoreRuntime.onIo {
            runCatching {
                val tr = NotoCoreRuntime.tasksEngine(ctx).prepareAccountVaultTransition()
                if (tr.switchedImmediately) {
                    refreshSidecarsAfterVaultSwitch(ctx)
                }
                tr
            }
        }

    suspend fun applyAccountTransition(ctx: Context, mergeLocal: Boolean): Result<Boolean> =
        NotoCoreRuntime.onIo {
            runCatching {
                val applied = NotoCoreRuntime.tasksEngine(ctx).applyAccountVaultTransition(mergeLocal)
                if (applied) {
                    refreshSidecarsAfterVaultSwitch(ctx)
                }
                applied
            }
        }

    suspend fun disconnectCloudAccount(
        ctx: Context,
        provider: MobileCloudProvider,
        wipeLocalCache: Boolean,
    ): Result<Unit> =
        NotoCoreRuntime.onIo {
            runCatching {
                NotoCoreRuntime.tasksEngine(ctx).disconnectCloudAccount(provider, wipeLocalCache)
                refreshSidecarsAfterVaultSwitch(ctx)
            }
        }

    private fun refreshSidecarsAfterVaultSwitch(ctx: Context) {
        NotoCoreRuntime.saveTasksLastSyncMs(ctx, 0L)
        AlarmSyncCoordinator.syncFromRust(ctx)
        PomodoroEngine.clearAttachedTask(ctx)
        PomodoroEngine.reloadSessionsFromRust(ctx)
        WidgetStatePrefs.refreshAll(ctx)
    }

    suspend fun syncTasksNow(ctx: Context, forceFullGtasks: Boolean): Result<TasksSyncReportDto> =
        NotoCoreRuntime.onIo {
            runCatching {
                val rep = NotoCoreRuntime.tasksEngine(ctx).syncTasksNow(forceFullGtasks)
                NotoCoreRuntime.saveTasksLastSyncMs(ctx, rep.syncedAtMs)
                AlarmSyncCoordinator.syncFromRust(ctx)
                PomodoroEngine.reloadSessionsFromRust(ctx)
                WidgetStatePrefs.refreshAll(ctx)
                rep
            }
        }
}
