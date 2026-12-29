package com.notoplus.feature.tasks

import android.content.Intent
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.notoplus.core.ui.components.NotoQuickActionDock
import com.notoplus.core.ui.components.NotoSnackbarHost
import com.notoplus.core.ui.components.NotoToastTone
import com.notoplus.core.ui.components.NotoTopSearchDrawer
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoTheme
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import com.notoplus.feature.widget.QuickVoiceActivity

@Composable
fun NotoTasksRootScreen(
    vm: TasksViewModel,
    embeddedPCloudClientId: String,
    embeddedGoogleClientId: String,
    pcloudRedirectUri: String,
    googleRedirectUri: String,
    updateHandler: AppUpdateHandler = PlayStubUpdateHandler,
) {
    val state by vm.state.collectAsStateWithLifecycle()
    val ringingAlarm by AlarmSyncCoordinator.activeRingingAlarm.collectAsStateWithLifecycle()
    val context = LocalContext.current
    val snackbarHostState = remember { SnackbarHostState() }
    var searchDrawerOpen by remember { mutableStateOf(false) }

    LaunchedEffect(state.snackbarMessage) {
        val msg = state.snackbarMessage ?: return@LaunchedEffect
        snackbarHostState.showSnackbar(msg)
        vm.clearSnackbar()
    }

    val isWorkspaceSub = state.activeTab in setOf(
        TasksTab.OVERDUE,
        TasksTab.UPCOMING,
        TasksTab.RECURRING,
        TasksTab.TAGS,
        TasksTab.MATRIX,
        TasksTab.POMODORO,
        TasksTab.TRASH,
        TasksTab.STATS,
        TasksTab.WIDGETS,
        TasksTab.SETTINGS,
    )

    BackHandler(enabled = searchDrawerOpen || state.isSelectionMode || state.selectedIds.isNotEmpty() || state.activeTab != TasksTab.TODAY) {
        when {
            searchDrawerOpen -> searchDrawerOpen = false
            state.isSelectionMode || state.selectedIds.isNotEmpty() -> vm.clearSelection()
            state.activeTab == TasksTab.SETTINGS && state.settingsPage != SettingsPage.HUB -> vm.selectSettingsPage(SettingsPage.HUB)
            state.activeTab == TasksTab.PROJECTS && state.selectedProjectId != null -> vm.selectTab(TasksTab.PROJECTS)
            state.activeTab == TasksTab.TAGS && state.selectedTagName != null -> vm.selectTab(TasksTab.TAGS)
            isWorkspaceSub -> vm.selectTab(TasksTab.WORKSPACE)
            else -> vm.selectTab(TasksTab.TODAY)
        }
    }

    NotoTheme(themeMode = state.themeMode, locale = state.locale) {
        val c = NotoThemeTokens.colors
        val s = LocalNotoStrings.current
        val showDock = !state.isSelectionMode && state.selectedIds.isEmpty() && (
            state.activeTab in setOf(TasksTab.TODAY, TasksTab.INBOX, TasksTab.CALENDAR, TasksTab.UPCOMING, TasksTab.RECURRING, TasksTab.MATRIX) ||
                (state.activeTab == TasksTab.PROJECTS && state.selectedProjectId != null) ||
                (state.activeTab == TasksTab.TAGS && state.selectedTagName != null)
            )

        Box(Modifier.fillMaxSize()) {
            Scaffold(
                containerColor = c.background,
                snackbarHost = {
                    NotoSnackbarHost(
                        hostState = snackbarHostState,
                        tone = state.snackbarTone,
                        modifier = Modifier.padding(bottom = if (showDock) 72.dp else 0.dp),
                    )
                },
                bottomBar = {
                    NotoTasksBottomBar(
                        activeTab = state.activeTab,
                        overdueCount = state.overdueCount,
                        onSelectTab = { tab ->
                            searchDrawerOpen = false
                            vm.selectTab(tab, resetDateToToday = false)
                        },
                    )
                },
            ) { pad ->
                Box(Modifier.fillMaxSize().padding(bottom = pad.calculateBottomPadding())) {
                    when (state.activeTab) {
                        TasksTab.TODAY, TasksTab.INBOX, TasksTab.OVERDUE, TasksTab.UPCOMING ->
                            TasksListScreen(state = state, vm = vm, onOpenSearch = { searchDrawerOpen = true })
                        TasksTab.HABITS -> HabitsScreen(state = state, vm = vm)
                        TasksTab.CALENDAR -> TasksListScreen(state = state, vm = vm, onOpenSearch = { searchDrawerOpen = true })
                        TasksTab.WORKSPACE -> WorkspaceHubScreen(state = state, vm = vm)
                        TasksTab.RECURRING -> RecurringScreen(state = state, vm = vm)
                        TasksTab.PROJECTS -> if (state.selectedProjectId != null) {
                            TasksListScreen(state = state, vm = vm, onOpenSearch = { searchDrawerOpen = true })
                        } else {
                            ProjectsScreen(state = state, vm = vm)
                        }
                        TasksTab.TAGS -> if (state.selectedTagName != null) {
                            TasksListScreen(state = state, vm = vm, onOpenSearch = { searchDrawerOpen = true })
                        } else {
                            TagsScreen(state = state, vm = vm)
                        }
                        TasksTab.MATRIX -> EisenhowerMatrixScreen(state = state, vm = vm)
                        TasksTab.POMODORO -> PomodoroScreen(state = state, vm = vm)
                        TasksTab.TRASH -> TasksTrashScreen(state = state, vm = vm)
                        TasksTab.STATS -> StatisticsScreen(state = state, vm = vm)
                        TasksTab.WIDGETS -> WidgetsConfigScreen(state = state, vm = vm)
                        TasksTab.SETTINGS -> TasksSettingsScreen(
                            state = state,
                            vm = vm,
                            embeddedPCloudClientId = embeddedPCloudClientId,
                            embeddedGoogleClientId = embeddedGoogleClientId,
                            pcloudRedirectUri = pcloudRedirectUri,
                            googleRedirectUri = googleRedirectUri,
                            updateHandler = updateHandler,
                        )
                    }

                    if (showDock) {
                        NotoQuickActionDock(
                            voiceDesc = s.voiceInputLabel,
                            addDesc = s.quickAddTitle,
                            onVoiceClick = { context.startActivity(Intent(context, QuickVoiceActivity::class.java)) },
                            onAddClick = { vm.setQuickAddOpen(true) },
                            modifier = Modifier
                                .align(Alignment.BottomEnd)
                                .padding(end = 16.dp, bottom = 16.dp),
                        )
                    }
                }
            }

            NotoTopSearchDrawer(
                visible = searchDrawerOpen,
                query = state.searchQuery,
                placeholder = s.searchPlaceholder,
                closeDesc = s.close,
                onQueryChange = { vm.updateSearch(it) },
                onDismiss = { searchDrawerOpen = false },
            )
            if (state.quickAddOpen) {
                QuickAddSheet(
                    state = state,
                    onTextChanged = { vm.previewQuickAddNlp(it) },
                    onSubmitNatural = { text, fallback -> vm.submitQuickAddNatural(text, fallback) },
                    onSubmitStructured = { input, subtasks, attachments -> vm.createTask(input, subtasks, attachments) },
                    onToastError = { vm.showToast(it, NotoToastTone.ERROR) },
                    onOpenReliability = {
                        vm.setQuickAddOpen(false)
                        vm.openReliabilitySettings()
                    },
                    onDismiss = { vm.setQuickAddOpen(false) },
                )
            }

            state.editingTask?.let { detail ->
                TaskDetailSheet(
                    detail = detail,
                    projects = state.projects,
                    projectSections = state.editingProjectSections,
                    allTags = state.tags,
                    locale = state.locale,
                    dateFormat = state.dateFormat,
                    onSavePatch = { patch, closeAfter -> vm.updateTask(detail.id, patch, closeAfter) },
                    onToggleDone = { vm.toggleTask(detail.id) },
                    onToggleCancel = { t, d -> vm.toggleCancelTask(detail.id, t, d) },
                    onSplitRecurring = { t, d -> vm.splitRecurring(detail.id, t, d) },
                    onDuplicate = { t, d -> vm.saveAndDuplicateTask(detail.id, t, d) },
                    onDelete = { deleteSeries -> vm.deleteTask(detail.id, deleteSeries) },
                    onAddSubtask = { vm.addSubtask(detail.id, it) },
                    onRenameSubtask = { subId, titleText -> vm.renameSubtask(subId, detail.id, titleText) },
                    onToggleSubtask = { vm.toggleTask(it) },
                    onDeleteSubtask = { vm.deleteSubtask(it, detail.id) },
                    onAddAttachment = { vm.mutations.addTaskAttachment(detail.id, it) },
                    onOpenAttachment = { vm.mutations.openTaskAttachment(detail.id, it) },
                    onRemoveAttachment = { vm.mutations.removeTaskAttachment(detail.id, it) },
                    onToastError = { vm.showToast(it, NotoToastTone.ERROR) },
                    onOpenReliability = {
                        vm.closeTaskDetail()
                        vm.openReliabilitySettings()
                    },
                    onDismiss = { vm.closeTaskDetail() },
                )
            }
        }

        if (state.habitEditorOpen) {
            HabitEditorSheet(
                editing = state.editingHabitRow,
                onSave = { input, editingId -> vm.habits.saveHabit(input, editingId) },
                onDismiss = { vm.habits.closeEditor() },
            )
        }

        state.selectedHabitDetail?.let { detail ->
            HabitDetailSheet(
                detail = detail,
                selectedDateMs = state.habitDateMs,
                dateFormat = state.dateFormat,
                onToggleCheckin = { dateMs -> vm.habits.toggleCheckin(detail.row.id, dateMs) },
                onToggleSkip = { dateMs -> vm.habits.toggleSkip(detail.row.id, dateMs) },
                onSaveNote = { note -> vm.habits.saveNote(detail.row.id, note) },
                onEdit = {
                    vm.habits.closeDetail()
                    vm.habits.openEditEditor(detail.row)
                },
                onToggleArchive = { vm.habits.toggleArchive(detail.row.id) },
                onDelete = { vm.habits.deleteHabit(detail.row.id) },
                onDismiss = { vm.habits.closeDetail() },
            )
        }

        ringingAlarm?.let { event ->
            ForegroundAlarmDialog(event = event)
        }

        state.pendingAccountTransition?.let { tr ->
            AccountVaultOnboardingDialog(
                transition = tr,
                onMergeLocal = { vm.confirmAccountTransition(mergeLocal = true) },
                onKeepSeparate = { vm.confirmAccountTransition(mergeLocal = false) },
            )
        }
    }
}
