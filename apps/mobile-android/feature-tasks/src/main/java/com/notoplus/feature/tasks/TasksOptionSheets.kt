package com.notoplus.feature.tasks

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.DriveFileMove
import androidx.compose.material.icons.automirrored.rounded.Label
import androidx.compose.material.icons.rounded.Block
import androidx.compose.material.icons.rounded.CheckBox
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Checklist
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Description
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.ErrorOutline
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.NightsStay
import androidx.compose.material.icons.rounded.Restore
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material.icons.rounded.Timer
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoPrimaryButton
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.core.ui.theme.parseHexColor
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.MobileTaskSort
import uniffi.notoplus_mobile_ffi.TaskRowDto

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun V1OptionSheet(
    title: String,
    onDismiss: () -> Unit,
    scrollable: Boolean = false,
    content: @Composable ColumnScope.() -> Unit,
) {
    val c = NotoThemeTokens.colors
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = c.popover,
        shape = RoundedCornerShape(topStart = 24.dp, topEnd = 24.dp),
    ) {
        val baseMod = Modifier.fillMaxWidth().let { if (scrollable) it.verticalScroll(rememberScrollState()) else it }
        Column(modifier = baseMod.padding(bottom = 24.dp)) {
            Text(
                text = title,
                color = c.textPrimary,
                fontSize = 17.sp,
                fontWeight = FontWeight.Bold,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.padding(horizontal = 20.dp, vertical = 6.dp),
            )
            NotoDivider(inset = 0.dp)
            content()
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun TaskSortFilterSheet(
    state: TasksUiState,
    vm: TasksViewModel,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val activeProjects = state.projects.filterNot { it.isArchived }
    val showOverdueToggle = state.activeTab != TasksTab.INBOX && state.activeTab != TasksTab.OVERDUE
    V1OptionSheet(title = s.sortAndFilterTitle, onDismiss = onDismiss, scrollable = true) {
        Text(
            s.sortByLabel,
            color = c.textMuted,
            fontSize = 13.sp,
            fontWeight = FontWeight.SemiBold,
            modifier = Modifier.padding(start = 16.dp, top = 10.dp, bottom = 2.dp),
        )
        for (sort in MobileTaskSort.entries) {
            NotoListItem(title = TaskDateHelpers.sortLabel(sort, s), selected = state.sortBy == sort, onClick = { vm.updateSort(sort) })
        }
        if (showOverdueToggle) {
            NotoDivider()
            NotoListItem(
                title = s.tabOverdue,
                leadingIcon = Icons.Rounded.ErrorOutline,
                leadingTint = if (state.filterOverdue) c.destructive else c.textMuted,
                trailingContent = { Switch(checked = state.filterOverdue, onCheckedChange = { vm.toggleOverdueFilter() }) },
                onClick = { vm.toggleOverdueFilter() },
            )
        }
        NotoDivider()
        Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(s.priorityLabel, color = c.textMuted, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                for (p in listOf(MobilePriority.URGENT, MobilePriority.HIGH, MobilePriority.MEDIUM, MobilePriority.LOW, MobilePriority.NONE)) {
                    NotoChip(TaskDateHelpers.priorityLabel(p, s), p in state.filterPriorities, { vm.togglePriorityFilter(p) }, dotColor = priorityToneColor(p, c))
                }
            }
            if (state.selectedProjectId == null) {
                Text(s.projectLabel, color = c.textMuted, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    NotoChip(s.tabInbox, "__inbox__" in state.filterProjectIds, { vm.toggleProjectFilter("__inbox__") }, dotColor = c.textMuted)
                    for (proj in activeProjects) {
                        NotoChip(proj.name, proj.id in state.filterProjectIds, { vm.toggleProjectFilter(proj.id) }, dotColor = parseHexColor(proj.colorHex, c.primary))
                    }
                }
            }
            if (state.tags.isNotEmpty() && state.selectedTagName == null) {
                Text(s.tagsLabel, color = c.textMuted, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    for (tag in state.tags) {
                        NotoChip("#${tag.name}", tag.name in state.filterTags, { vm.toggleTagFilter(tag.name) }, dotColor = parseHexColor(tag.color, c.primary))
                    }
                }
            }
        }
        NotoDivider(inset = 0.dp)
        Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            NotoSecondaryButton(s.clearFiltersLabel, { vm.clearActiveFilters() }, modifier = Modifier.weight(1f))
            NotoPrimaryButton(s.doneLabel, onDismiss, modifier = Modifier.weight(1f))
        }
    }
}

@Composable
internal fun TaskViewOptionsSheet(
    state: TasksUiState,
    vm: TasksViewModel,
    showCalendarOptions: Boolean,
    onDismiss: () -> Unit,
) {
    val s = LocalNotoStrings.current
    V1OptionSheet(title = s.viewOptionsTitle, onDismiss = onDismiss, scrollable = true) {
        OptionSwitchRow(s.showCompletedLabel, Icons.Rounded.CheckCircle, state.showCompleted) { vm.toggleShowCompleted() }
        OptionSwitchRow(s.showDescriptionsLabel, Icons.Rounded.Description, state.showDescriptions) { vm.setShowDescriptions(it) }
        OptionSwitchRow(s.showTagsLabel, Icons.AutoMirrored.Rounded.Label, state.showTags) { vm.setShowTags(it) }
        OptionSwitchRow(s.showProjectsLabel, Icons.Rounded.Folder, state.showProjects) { vm.setShowProjects(it) }
        OptionSwitchRow(s.showSubtasksLabel, Icons.Rounded.Checklist, state.showSubtasksInline, showDivider = showCalendarOptions) { vm.setShowSubtasksInline(it) }
        if (showCalendarOptions) {
            OptionSwitchRow(s.showLunarLabel, Icons.Rounded.NightsStay, state.showLunar) { vm.setShowLunar(it) }
            OptionSwitchRow(s.groupTimeBlocksLabel, Icons.Rounded.Schedule, state.groupTimeBlocks, showDivider = false) { vm.setGroupTimeBlocks(it) }
        }
        NotoDivider(inset = 0.dp)
        Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp)) {
            NotoPrimaryButton(s.doneLabel, onDismiss, modifier = Modifier.fillMaxWidth())
        }
    }
}

@Composable
private fun OptionSwitchRow(
    title: String,
    icon: ImageVector,
    checked: Boolean,
    showDivider: Boolean = true,
    onCheckedChange: (Boolean) -> Unit,
) {
    NotoListItem(
        title = title,
        leadingIcon = icon,
        trailingContent = { Switch(checked = checked, onCheckedChange = onCheckedChange) },
        onClick = { onCheckedChange(!checked) },
    )
    if (showDivider) NotoDivider()
}

@Composable
internal fun TaskContextMenuSheet(
    row: TaskRowDto,
    onEdit: () -> Unit,
    onFocusPomodoro: () -> Unit,
    onSelectMultiple: () -> Unit,
    onMoveProject: () -> Unit,
    onEditTags: () -> Unit,
    onDuplicate: () -> Unit,
    onToggleCancel: () -> Unit,
    onDelete: () -> Unit,
    onDismiss: () -> Unit,
) {
    val s = LocalNotoStrings.current
    V1OptionSheet(title = row.title, onDismiss = onDismiss) {
        NotoListItem(title = s.edit, leadingIcon = Icons.Rounded.Edit, onClick = { onDismiss(); onEdit() })
        NotoDivider()
        NotoListItem(title = s.pomodoroStartForTask, leadingIcon = Icons.Rounded.Timer, onClick = { onDismiss(); onFocusPomodoro() })
        if (!row.isVirtual) {
            NotoDivider()
            NotoListItem(title = s.selectMultipleLabel, leadingIcon = Icons.Rounded.CheckBox, onClick = { onDismiss(); onSelectMultiple() })
            NotoDivider()
            NotoListItem(title = s.moveToProject, leadingIcon = Icons.AutoMirrored.Rounded.DriveFileMove, onClick = { onDismiss(); onMoveProject() })
            NotoDivider()
            NotoListItem(title = s.editTags, leadingIcon = Icons.AutoMirrored.Rounded.Label, onClick = { onDismiss(); onEditTags() })
            NotoDivider()
            NotoListItem(title = s.duplicate, leadingIcon = Icons.Rounded.ContentCopy, onClick = { onDismiss(); onDuplicate() })
            NotoDivider()
            NotoListItem(
                title = if (row.cancelled) s.restore else s.wontDo,
                leadingIcon = if (row.cancelled) Icons.Rounded.Restore else Icons.Rounded.Block,
                onClick = { onDismiss(); onToggleCancel() },
            )
        }
        NotoDivider()
        NotoListItem(title = s.delete, leadingIcon = Icons.Rounded.Delete, isDestructive = true, onClick = { onDismiss(); onDelete() })
    }
}

@Composable
internal fun RecurringDeleteSheet(
    onDeleteThis: () -> Unit,
    onDeleteSeries: () -> Unit,
    onDismiss: () -> Unit,
) {
    val s = LocalNotoStrings.current
    V1OptionSheet(title = s.deleteRecurringTitle, onDismiss = onDismiss) {
        NotoListItem(title = s.deleteThisOnly, leadingIcon = Icons.Rounded.Delete, isDestructive = true, onClick = { onDismiss(); onDeleteThis() })
        NotoDivider()
        NotoListItem(title = s.deleteEntireSeries, leadingIcon = Icons.Rounded.Delete, isDestructive = true, onClick = { onDismiss(); onDeleteSeries() })
    }
}

@Composable
internal fun TaskMoreActionsSheet(
    hasActiveFilters: Boolean,
    onSelectMultiple: () -> Unit,
    onSyncNow: () -> Unit,
    onClearFilters: () -> Unit,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    V1OptionSheet(title = s.moreActionsTitle, onDismiss = onDismiss) {
        NotoListItem(title = s.selectMultipleLabel, leadingIcon = Icons.Rounded.CheckBox, onClick = { onDismiss(); onSelectMultiple() })
        NotoDivider()
        NotoListItem(title = s.pcloudSyncNow, leadingIcon = Icons.Rounded.Sync, leadingTint = c.info, onClick = { onDismiss(); onSyncNow() })
        if (hasActiveFilters) {
            NotoDivider()
            NotoListItem(title = s.clearFiltersLabel, leadingIcon = Icons.Rounded.Restore, isDestructive = true, onClick = { onDismiss(); onClearFilters() })
        }
    }
}
