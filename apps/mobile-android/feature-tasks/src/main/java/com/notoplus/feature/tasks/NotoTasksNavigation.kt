package com.notoplus.feature.tasks

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Label
import androidx.compose.material.icons.rounded.BarChart
import androidx.compose.material.icons.rounded.CalendarMonth
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.ErrorOutline
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.GridView
import androidx.compose.material.icons.rounded.Inbox
import androidx.compose.material.icons.rounded.LocalFireDepartment
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material.icons.rounded.Timer
import androidx.compose.material.icons.rounded.Widgets
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens

@Composable
internal fun NotoTasksBottomBar(
    activeTab: TasksTab,
    overdueCount: Int,
    onSelectTab: (TasksTab) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val isWorkspace = activeTab !in setOf(
        TasksTab.TODAY,
        TasksTab.CALENDAR,
        TasksTab.HABITS,
        TasksTab.PROJECTS,
        TasksTab.INBOX,
    )

    Surface(
        color = c.surface,
        shadowElevation = 6.dp,
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column(Modifier.fillMaxWidth().navigationBarsPadding()) {
            NotoDivider(inset = 0.dp)
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                BottomTabIconCell(Icons.Rounded.CalendarMonth, s.tabCalendar, activeTab == TasksTab.TODAY || activeTab == TasksTab.CALENDAR, false, { onSelectTab(TasksTab.TODAY) }, Modifier.weight(1f))
                BottomTabIconCell(Icons.Rounded.LocalFireDepartment, s.tabHabits, activeTab == TasksTab.HABITS, false, { onSelectTab(TasksTab.HABITS) }, Modifier.weight(1f))
                BottomTabIconCell(Icons.Rounded.Folder, s.tabProjects, activeTab == TasksTab.PROJECTS, false, { onSelectTab(TasksTab.PROJECTS) }, Modifier.weight(1f))
                BottomTabIconCell(Icons.Rounded.Inbox, s.tabInbox, activeTab == TasksTab.INBOX, false, { onSelectTab(TasksTab.INBOX) }, Modifier.weight(1f))
                BottomTabIconCell(Icons.Rounded.GridView, s.tabWorkspace, isWorkspace, overdueCount > 0 && !isWorkspace, { onSelectTab(TasksTab.WORKSPACE) }, Modifier.weight(1f))
            }
        }
    }
}

@Composable
private fun BottomTabIconCell(
    icon: ImageVector,
    contentDescription: String,
    selected: Boolean,
    showAlertDot: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val c = NotoThemeTokens.colors
    Box(
        modifier = modifier
            .clip(RoundedCornerShape(12.dp))
            .clickable(onClick = onClick)
            .padding(vertical = 8.dp),
        contentAlignment = Alignment.Center,
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            Icon(
                imageVector = icon,
                contentDescription = contentDescription,
                tint = if (selected) c.primary else c.textMuted,
                modifier = Modifier.size(24.dp),
            )
            if (showAlertDot) {
                Box(Modifier.size(6.dp).clip(CircleShape).background(c.destructive))
            }
        }
    }
}

@Composable
internal fun WorkspaceHubScreen(
    state: TasksUiState,
    vm: TasksViewModel,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val context = LocalContext.current
    val versionName = remember {
        runCatching { context.packageManager.getPackageInfo(context.packageName, 0).versionName }.getOrDefault("2.0.0")
    }
    val syncSubtitle = remember(state.lastSyncedAtMs, state.dateFormat, state.isSyncing, s) {
        when {
            state.isSyncing -> s.pcloudSyncing
            state.lastSyncedAtMs > 0L -> "${s.lastSyncedLabel}: ${TaskDateHelpers.formatDate(state.lastSyncedAtMs, state.dateFormat)} ${TaskDateHelpers.formatTimeHm(state.lastSyncedAtMs)}"
            else -> null
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .verticalScroll(rememberScrollState())
            .padding(bottom = 36.dp),
    ) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 24.dp, vertical = 28.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Image(
                painter = painterResource(id = R.drawable.ic_brand_nototasks),
                contentDescription = s.appTasksName,
                contentScale = ContentScale.Crop,
                modifier = Modifier
                    .size(68.dp)
                    .clip(RoundedCornerShape(18.dp))
                    .border(1.dp, c.border, RoundedCornerShape(18.dp)),
            )
            Text(s.appTasksName, color = c.textPrimary, fontSize = 22.sp, fontWeight = FontWeight.Bold)
            Text("v$versionName", color = c.textMuted, fontSize = 13.sp)
        }

        NotoDivider()
        NotoListItem(
            title = s.tabOverdue,
            subtitle = s.workspaceOverdueDesc,
            leadingIcon = Icons.Rounded.ErrorOutline,
            leadingTint = c.destructive,
            hasChevron = true,
            trailingContent = if (state.overdueCount > 0) {
                { NotoBadge("${state.overdueCount}", c.destructive) }
            } else {
                null
            },
            onClick = { vm.selectTab(TasksTab.OVERDUE) },
        )
        NotoDivider()
        NotoListItem(
            title = s.tabUpcoming,
            subtitle = s.workspaceUpcomingDesc,
            leadingIcon = Icons.Rounded.Schedule,
            leadingTint = c.primary,
            hasChevron = true,
            onClick = { vm.selectTab(TasksTab.UPCOMING) },
        )
        NotoDivider()
        NotoListItem(
            title = s.tabTags,
            subtitle = s.workspaceTagsDesc,
            leadingIcon = Icons.AutoMirrored.Rounded.Label,
            leadingTint = c.info,
            hasChevron = true,
            trailingContent = if (state.tags.isNotEmpty()) {
                { NotoBadge("${state.tags.size}", c.info) }
            } else {
                null
            },
            onClick = { vm.selectTab(TasksTab.TAGS) },
        )
        NotoDivider()
        NotoListItem(
            title = s.tabRecurring,
            subtitle = s.workspaceRecurringDesc,
            leadingIcon = Icons.Rounded.Repeat,
            leadingTint = c.primary,
            hasChevron = true,
            trailingContent = if (state.recurring.active.isNotEmpty()) {
                { NotoBadge("${state.recurring.active.size}", c.primary) }
            } else {
                null
            },
            onClick = { vm.selectTab(TasksTab.RECURRING) },
        )
        NotoDivider()
        NotoListItem(
            title = s.tabMatrix,
            subtitle = s.workspaceMatrixDesc,
            leadingIcon = Icons.Rounded.GridView,
            leadingTint = c.warning,
            hasChevron = true,
            onClick = { vm.selectTab(TasksTab.MATRIX) },
        )
        NotoDivider()
        NotoListItem(
            title = s.tabPomodoro,
            subtitle = s.workspacePomodoroDesc,
            leadingIcon = Icons.Rounded.Timer,
            leadingTint = c.priorityHigh,
            hasChevron = true,
            onClick = { vm.selectTab(TasksTab.POMODORO) },
        )
        NotoDivider()
        NotoListItem(
            title = s.tabTrash,
            subtitle = s.workspaceTrashDesc,
            leadingIcon = Icons.Rounded.DeleteOutline,
            leadingTint = c.textMuted,
            hasChevron = true,
            trailingContent = if (state.trashCount > 0) {
                { NotoBadge("${state.trashCount}", c.textMuted) }
            } else {
                null
            },
            onClick = { vm.selectTab(TasksTab.TRASH) },
        )
        NotoDivider()
        NotoListItem(
            title = s.tabStats,
            subtitle = s.workspaceStatsDesc,
            leadingIcon = Icons.Rounded.BarChart,
            leadingTint = c.success,
            hasChevron = true,
            onClick = { vm.selectTab(TasksTab.STATS) },
        )
        NotoDivider()
        NotoListItem(
            title = s.tabWidgets,
            subtitle = s.workspaceWidgetsDesc,
            leadingIcon = Icons.Rounded.Widgets,
            leadingTint = c.accent,
            hasChevron = true,
            onClick = { vm.selectTab(TasksTab.WIDGETS) },
        )
        NotoDivider()
        NotoListItem(
            title = s.pcloudSyncNow,
            subtitle = syncSubtitle,
            leadingIcon = Icons.Rounded.Sync,
            leadingTint = c.info,
            trailingContent = if (state.isSyncing) {
                { CircularProgressIndicator(Modifier.size(18.dp), strokeWidth = 2.dp, color = c.primary) }
            } else {
                null
            },
            onClick = { if (!state.isSyncing) vm.syncNow(false) },
        )
        NotoDivider()
        NotoListItem(
            title = s.tabSettings,
            subtitle = s.workspaceSettingsDesc,
            leadingIcon = Icons.Rounded.Settings,
            leadingTint = c.textMuted,
            hasChevron = true,
            onClick = { vm.selectTab(TasksTab.SETTINGS) },
        )
    }
}
