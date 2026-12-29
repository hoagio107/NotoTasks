package com.notoplus.feature.tasks

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.BatteryAlert
import androidx.compose.material.icons.rounded.CalendarMonth
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Inbox
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.notoplus.core.ui.components.NotoBanner
import com.notoplus.core.ui.components.NotoConfirmDialog
import com.notoplus.core.ui.components.NotoEmptyState
import com.notoplus.core.ui.components.NotoV1SectionHeader
import com.notoplus.core.ui.components.NotoV1SubHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.alarm.AlarmReliabilityHelper
import uniffi.notoplus_mobile_ffi.MobileTaskSort
import uniffi.notoplus_mobile_ffi.ProjectSectionDto
import uniffi.notoplus_mobile_ffi.TaskRowDto

private data class TimeBlockSpec(
    val key: String,
    val label: String,
    val rangeText: String,
    val dotColor: Color,
    val rows: List<TaskRowDto>,
)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TasksListScreen(
    state: TasksUiState,
    vm: TasksViewModel,
    onOpenSearch: () -> Unit = {},
) {
    val context = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val tagColors = remember(state.tags, c.primary) { buildTagColorMap(state.tags, c.primary) }
    var needsReliabilityFix by remember { mutableStateOf(AlarmReliabilityHelper.needsReliabilityAttention(context)) }
    DisposableEffect(lifecycleOwner) {
        val obs = LifecycleEventObserver { _, ev ->
            if (ev == Lifecycle.Event.ON_RESUME) needsReliabilityFix = AlarmReliabilityHelper.needsReliabilityAttention(context)
        }
        lifecycleOwner.lifecycle.addObserver(obs)
        onDispose { lifecycleOwner.lifecycle.removeObserver(obs) }
    }
    var filterOpen by remember { mutableStateOf(false) }
    var viewOptionsOpen by remember { mutableStateOf(false) }
    var moreMenuOpen by remember { mutableStateOf(false) }
    var contextRow by remember { mutableStateOf<TaskRowDto?>(null) }
    var deletingRow by remember { mutableStateOf<TaskRowDto?>(null) }
    var movingProjectRow by remember { mutableStateOf<TaskRowDto?>(null) }
    var editingTagsRow by remember { mutableStateOf<TaskRowDto?>(null) }
    var confirmBulkDelete by remember { mutableStateOf(false) }
    var moveProjectDialogOpen by remember { mutableStateOf(false) }
    var bulkPriorityOpen by remember { mutableStateOf(false) }
    var addingSectionProjectId by remember { mutableStateOf<String?>(null) }
    var renamingSection by remember { mutableStateOf<ProjectSectionDto?>(null) }
    var deletingSection by remember { mutableStateOf<ProjectSectionDto?>(null) }
    var isProjectKanban by remember(state.selectedProjectId) { mutableStateOf(false) }
    var editingActiveProject by remember { mutableStateOf(false) }

    val hasActiveFilters = state.searchQuery.isNotBlank() || state.sortBy != MobileTaskSort.DEFAULT ||
        state.filterPriorities.isNotEmpty() || state.filterProjectIds.isNotEmpty() ||
        state.filterTags.isNotEmpty() || state.filterOverdue
    val activeProject = state.projects.firstOrNull { it.id == state.selectedProjectId }

    val screenTitle = when (state.activeTab) {
        TasksTab.TODAY, TasksTab.CALENDAR -> s.tabCalendar
        TasksTab.INBOX -> s.tabInbox
        TasksTab.OVERDUE -> s.tabOverdue
        TasksTab.UPCOMING -> s.tabUpcoming
        TasksTab.PROJECTS -> activeProject?.name ?: s.tabProjects
        TasksTab.TAGS -> state.selectedTagName?.let { "#$it" } ?: s.tabTags
        else -> s.tabToday
    }
    val screenSubtitle: String? = when (state.activeTab) {
        TasksTab.INBOX -> s.inboxSubtitle
        TasksTab.OVERDUE -> "${state.overdueCount} ${s.overdueSubtitleSuffix}"
        TasksTab.PROJECTS -> activeProject?.let { p ->
            val total = p.taskCount + p.completedCount
            if (total > 0u) "${p.completedCount}/$total" else null
        }
        else -> null
    }
    val backAction: (() -> Unit)? = when {
        state.activeTab == TasksTab.OVERDUE || state.activeTab == TasksTab.UPCOMING -> ({ vm.selectTab(TasksTab.WORKSPACE) })
        state.activeTab == TasksTab.PROJECTS && state.selectedProjectId != null -> ({ vm.selectTab(TasksTab.PROJECTS) })
        state.activeTab == TasksTab.TAGS && state.selectedTagName != null -> ({ vm.selectTab(TasksTab.TAGS) })
        else -> null
    }
    val showDateOnRows = state.activeTab != TasksTab.TODAY && state.activeTab != TasksTab.CALENDAR

    Box(Modifier.fillMaxSize()) {
        Column(Modifier.fillMaxSize()) {
            NotoV1SubHeader(
                title = screenTitle,
                subtitle = screenSubtitle,
                onBack = backAction,
                trailing = {
                    MobileTaskToolbar(state, onOpenSearch, { filterOpen = true }, { viewOptionsOpen = true }, { moreMenuOpen = true })
                },
            )
            if (state.activeTab == TasksTab.TODAY || state.activeTab == TasksTab.CALENDAR) {
                CalendarScheduleStrip(state = state, vm = vm)
                if (needsReliabilityFix) {
                    Box(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 4.dp)) {
                        NotoBanner(
                            text = s.reliabilityBannerText,
                            toneColor = c.warning,
                            icon = Icons.Rounded.BatteryAlert,
                            actionLabel = s.reliabilityBannerAction,
                            onAction = { vm.openReliabilitySettings() },
                        )
                    }
                }
            }
            if (state.activeTab == TasksTab.PROJECTS && state.selectedProjectId != null) {
                ProjectWorkspaceHeaderBar(
                    isKanban = isProjectKanban,
                    sectionCount = state.projectSections.size,
                    onSelectKanban = { isProjectKanban = it },
                    onEditProject = { editingActiveProject = true },
                    onAddSection = { addingSectionProjectId = state.selectedProjectId },
                )
            }

            PullToRefreshBox(
                isRefreshing = state.isSyncing,
                onRefresh = {
                    if (state.pcloudAccount != null || state.googleAccount != null) vm.syncNow(false) else vm.reloadFromDiskAndRefresh()
                },
                modifier = Modifier.weight(1f).fillMaxWidth(),
            ) {
                if (state.activeTab == TasksTab.PROJECTS && state.selectedProjectId != null && isProjectKanban) {
                    ProjectKanbanBoard(
                        tasks = state.activeTasks,
                        onToggleTask = { vm.toggleTask(it) },
                        onOpenTask = { vm.openTaskDetail(it) },
                        onShiftPriority = { id, p -> vm.updateTask(id, TaskDateHelpers.emptyPatch(priority = p)) },
                        onAddInColumn = { p -> vm.setQuickAddOpen(true, defaultPriority = p) },
                    )
                } else {
                LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(top = 4.dp, bottom = 112.dp)) {
                    if (state.activeTasks.isEmpty() && state.completedTasks.isEmpty()) {
                        item {
                            val (emptyIcon, emptyTitle, emptySub) = when {
                                state.searchQuery.isNotBlank() -> Triple(Icons.Rounded.CheckCircle, s.noResultsEmpty, null)
                                state.activeTab == TasksTab.INBOX -> Triple(Icons.Rounded.Inbox, s.noTasksEmpty, s.inboxEmptySubtitle)
                                state.activeTab == TasksTab.OVERDUE -> Triple(Icons.Rounded.CheckCircle, s.overdueEmptyTitle, s.overdueEmptySubtitle)
                                else -> Triple(Icons.Rounded.CalendarMonth, s.todayEmptyTitle, s.todayEmptySubtitle)
                            }
                            NotoEmptyState(icon = emptyIcon, title = emptyTitle, subtitle = emptySub)
                        }
                    } else if ((state.activeTab == TasksTab.TODAY || state.activeTab == TasksTab.CALENDAR) && state.groupTimeBlocks && !state.isGlobalSearch) {
                        val blocks = listOf(
                            TimeBlockSpec("morning", s.timeBlockMorning, "00:00 – 11:59", c.warning, state.activeTasks.filter { (it.hourOfDay ?: 99u) < 12u }),
                            TimeBlockSpec("afternoon", s.timeBlockAfternoon, "12:00 – 17:59", c.info, state.activeTasks.filter { (it.hourOfDay ?: 99u) in 12u..17u }),
                            TimeBlockSpec("evening", s.timeBlockEvening, "18:00 – 23:59", c.accent, state.activeTasks.filter { (it.hourOfDay ?: 99u) in 18u..23u }),
                            TimeBlockSpec("all_day", s.timeBlockAllDay, s.anytimeSubtitle, c.success, state.activeTasks.filter { it.hourOfDay == null }),
                        )
                        for (blk in blocks) {
                            if (blk.rows.isEmpty()) continue
                            val collapsed = blk.key in state.collapsedTimeBlocks
                            item(key = "hdr-${blk.key}") {
                                NotoV1SectionHeader(blk.label, blk.rows.size, blk.dotColor, rightText = blk.rangeText.ifBlank { null }, isCollapsed = collapsed, onToggle = { vm.toggleTimeBlockCollapsed(blk.key) })
                            }
                            if (!collapsed) {
                                itemsIndexed(blk.rows, key = { _, r -> r.id }) { idx, row ->
                                    BoundTaskRow(row, state, tagColors, vm, showDateLabel = false, showDivider = idx < blk.rows.lastIndex) { contextRow = row }
                                }
                            }
                        }
                    } else if (state.activeTab == TasksTab.PROJECTS && state.selectedProjectId != null && state.projectSections.isNotEmpty() && !state.isGlobalSearch) {
                        projectSectionTaskItems(state, tagColors, vm, { renamingSection = it }, { deletingSection = it }, { contextRow = it })
                    } else {
                        if (state.activeTasks.isNotEmpty()) {
                            val secTitle = when (state.activeTab) {
                                TasksTab.INBOX -> s.inboxSectionTitle
                                TasksTab.OVERDUE -> s.tabOverdue
                                else -> s.todoSectionTitle
                            }
                            val secDot = if (state.activeTab == TasksTab.OVERDUE) c.destructive else c.primary
                            item(key = "hdr-active") { NotoV1SectionHeader(secTitle, state.activeTasks.size, secDot) }
                        }
                        itemsIndexed(state.activeTasks, key = { _, r -> r.id }) { idx, row ->
                            BoundTaskRow(row, state, tagColors, vm, showDateLabel = showDateOnRows, showDivider = idx < state.activeTasks.lastIndex) { contextRow = row }
                        }
                    }

                    if (state.showCompleted && state.completedTasks.isNotEmpty()) {
                        val compCollapsed = "completed" in state.collapsedTimeBlocks
                        item(key = "hdr-completed") {
                            NotoV1SectionHeader(s.completedSection, state.completedTasks.size, c.success, titleColor = c.textMuted, isCollapsed = compCollapsed, onToggle = { vm.toggleTimeBlockCollapsed("completed") })
                        }
                        if (!compCollapsed) {
                            itemsIndexed(state.completedTasks, key = { _, r -> "done-${r.id}" }) { idx, row ->
                                BoundTaskRow(row, state, tagColors, vm, showDateLabel = showDateOnRows, showDivider = idx < state.completedTasks.lastIndex) { contextRow = row }
                            }
                        }
                    }
                }
                }
            }

            if (state.isSelectionMode || state.selectedIds.isNotEmpty()) {
                BulkActionToolbar(
                    count = state.selectedIds.size,
                    onSelectAll = { vm.selectAllVisible() },
                    onCompleteAll = { vm.bulkCompleteSelected() },
                    onMoveProject = { moveProjectDialogOpen = true },
                    onSetPriority = { bulkPriorityOpen = true },
                    onDelete = { confirmBulkDelete = true },
                    onClear = { vm.clearSelection() },
                )
            }
        }
    }

    if (filterOpen) TaskSortFilterSheet(state = state, vm = vm, onDismiss = { filterOpen = false })
    if (viewOptionsOpen) {
        TaskViewOptionsSheet(state = state, vm = vm, showCalendarOptions = state.activeTab == TasksTab.TODAY || state.activeTab == TasksTab.CALENDAR, onDismiss = { viewOptionsOpen = false })
    }
    if (moreMenuOpen) {
        TaskMoreActionsSheet(hasActiveFilters, { vm.enterSelectionMode() }, { vm.syncNow(false) }, { vm.clearActiveFilters() }) { moreMenuOpen = false }
    }
    TaskRowActionDialogs(
        state = state,
        vm = vm,
        contextRow = contextRow,
        deletingRow = deletingRow,
        movingProjectRow = movingProjectRow,
        editingTagsRow = editingTagsRow,
        onSetContextRow = { contextRow = it },
        onSetDeletingRow = { deletingRow = it },
        onSetMovingProjectRow = { movingProjectRow = it },
        onSetEditingTagsRow = { editingTagsRow = it },
    )
    if (confirmBulkDelete) {
        NotoConfirmDialog(
            title = s.confirmDeleteTitle,
            message = s.confirmDeleteBulkMsg,
            confirmText = "${s.delete} (${state.selectedIds.size})",
            cancelText = s.cancel,
            onConfirm = { confirmBulkDelete = false; vm.bulkDeleteSelected() },
            onDismiss = { confirmBulkDelete = false },
        )
    }
    if (moveProjectDialogOpen) {
        BulkMoveProjectDialog(state.projects.filterNot { it.isArchived }, { pid -> moveProjectDialogOpen = false; vm.bulkMoveToProject(pid) }) { moveProjectDialogOpen = false }
    }
    if (bulkPriorityOpen) {
        BulkPrioritySheet(onSelect = { p -> bulkPriorityOpen = false; vm.bulkSetPriority(p) }, onDismiss = { bulkPriorityOpen = false })
    }
    if (editingActiveProject && activeProject != null) {
        ProjectFormSheet(
            title = s.editProjectLabel,
            initialName = activeProject.name,
            initialColor = activeProject.colorHex,
            initialIcon = activeProject.icon,
            onSave = { name, hex, icon -> editingActiveProject = false; vm.updateProject(activeProject.id, name, hex, icon) },
            onDismiss = { editingActiveProject = false },
        )
    }
    ProjectSectionDialogs(addingSectionProjectId, renamingSection, deletingSection, { pid, name -> vm.createProjectSection(pid, name) }, { sid, name -> vm.renameProjectSection(sid, name) }, { sid -> vm.deleteProjectSection(sid) }) {
        addingSectionProjectId = null; renamingSection = null; deletingSection = null
    }
}
