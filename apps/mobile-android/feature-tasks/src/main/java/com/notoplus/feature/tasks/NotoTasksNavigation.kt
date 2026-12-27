package com.notoplus.feature.tasks

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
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
import com.notoplus.core.ui.components.NotoCard
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoSettingsDivider
import com.notoplus.core.ui.components.NotoSettingsGroup
import com.notoplus.core.ui.components.NotoSettingsRow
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
        runCatching { context.packageManager.getPackageInfo(context.packageName, 0).versionName }
            .getOrNull().orEmpty().ifBlank { "2.0.0" }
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
            .padding(top = 14.dp, bottom = 36.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp)) {
            NotoCard(contentPadding = PaddingValues(14.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(14.dp),
                ) {
                    Image(
                        painter = painterResource(id = R.drawable.ic_brand_nototasks),
                        contentDescription = s.appTasksName,
                        contentScale = ContentScale.Crop,
                        modifier = Modifier
                            .size(48.dp)
                            .clip(RoundedCornerShape(12.dp))
                            .border(1.dp, c.border, RoundedCornerShape(12.dp)),
                    )
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(s.appTasksName, color = c.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                        Text(syncSubtitle ?: "v$versionName", color = c.textMuted, fontSize = 12.sp)
                    }
                    NotoBadge("v$versionName", c.primary)
                }
            }
        }

        NotoSettingsGroup(title = s.workspaceGroupPlanning) {
            NotoSettingsRow(
                title = s.tabOverdue,
                subtitle = s.workspaceOverdueDesc,
                icon = Icons.Rounded.ErrorOutline,
                iconTint = c.destructive,
                hasChevron = true,
                trailingContent = if (state.overdueCount > 0) ({ NotoBadge("${state.overdueCount}", c.destructive) }) else null,
                onClick = { vm.selectTab(TasksTab.OVERDUE) },
            )
            NotoSettingsDivider()
            NotoSettingsRow(
                title = s.tabUpcoming,
                subtitle = s.workspaceUpcomingDesc,
                icon = Icons.Rounded.Schedule,
                iconTint = c.primary,
                hasChevron = true,
                onClick = { vm.selectTab(TasksTab.UPCOMING) },
            )
            NotoSettingsDivider()
            NotoSettingsRow(
                title = s.tabRecurring,
                subtitle = s.workspaceRecurringDesc,
                icon = Icons.Rounded.Repeat,
                iconTint = c.primary,
                hasChevron = true,
                trailingContent = if (state.recurring.active.isNotEmpty()) ({ NotoBadge("${state.recurring.active.size}", c.primary) }) else null,
                onClick = { vm.selectTab(TasksTab.RECURRING) },
            )
            NotoSettingsDivider()
            NotoSettingsRow(
                title = s.tabTags,
                subtitle = s.workspaceTagsDesc,
                icon = Icons.AutoMirrored.Rounded.Label,
                iconTint = c.info,
                hasChevron = true,
                trailingContent = if (state.tags.isNotEmpty()) ({ NotoBadge("${state.tags.size}", c.info) }) else null,
                onClick = { vm.selectTab(TasksTab.TAGS) },
            )
        }

        NotoSettingsGroup(title = s.workspaceGroupFocus) {
            NotoSettingsRow(
                title = s.tabPomodoro,
                subtitle = s.workspacePomodoroDesc,
                icon = Icons.Rounded.Timer,
                iconTint = c.priorityHigh,
                hasChevron = true,
                onClick = { vm.selectTab(TasksTab.POMODORO) },
            )
            NotoSettingsDivider()
            NotoSettingsRow(
                title = s.tabMatrix,
                subtitle = s.workspaceMatrixDesc,
                icon = Icons.Rounded.GridView,
                iconTint = c.warning,
                hasChevron = true,
                onClick = { vm.selectTab(TasksTab.MATRIX) },
            )
            NotoSettingsDivider()
            NotoSettingsRow(
                title = s.tabStats,
                subtitle = s.workspaceStatsDesc,
                icon = Icons.Rounded.BarChart,
                iconTint = c.success,
                hasChevron = true,
                onClick = { vm.selectTab(TasksTab.STATS) },
            )
        }

        NotoSettingsGroup(title = s.workspaceGroupSystem) {
            NotoSettingsRow(
                title = s.tabWidgets,
                subtitle = s.workspaceWidgetsDesc,
                icon = Icons.Rounded.Widgets,
                iconTint = c.accent,
                hasChevron = true,
                onClick = { vm.selectTab(TasksTab.WIDGETS) },
            )
            NotoSettingsDivider()
            NotoSettingsRow(
                title = s.tabTrash,
                subtitle = s.workspaceTrashDesc,
                icon = Icons.Rounded.DeleteOutline,
                iconTint = c.textMuted,
                hasChevron = true,
                trailingContent = if (state.trashCount > 0) ({ NotoBadge("${state.trashCount}", c.textMuted) }) else null,
                onClick = { vm.selectTab(TasksTab.TRASH) },
            )
            NotoSettingsDivider()
            NotoSettingsRow(
                title = s.pcloudSyncNow,
                subtitle = syncSubtitle,
                icon = Icons.Rounded.Sync,
                iconTint = c.info,
                trailingContent = if (state.isSyncing) ({ CircularProgressIndicator(Modifier.size(18.dp), strokeWidth = 2.dp, color = c.primary) }) else null,
                onClick = { if (!state.isSyncing) vm.syncNow(false) },
            )
            NotoSettingsDivider()
            NotoSettingsRow(
                title = s.tabSettings,
                subtitle = s.workspaceSettingsDesc,
                icon = Icons.Rounded.Settings,
                iconTint = c.textMuted,
                hasChevron = true,
                onClick = { vm.selectTab(TasksTab.SETTINGS) },
            )
        }
    }
}
