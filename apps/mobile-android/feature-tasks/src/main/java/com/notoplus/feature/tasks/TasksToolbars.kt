package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.DriveFileMove
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.DoneAll
import androidx.compose.material.icons.rounded.Flag
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoPrimaryButton
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.core.ui.theme.parseHexColor
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.MobileTaskSort
import uniffi.notoplus_mobile_ffi.ProjectDto
import uniffi.notoplus_mobile_ffi.TagDto

@Composable
internal fun MobileTaskToolbar(
    state: TasksUiState,
    onOpenSearch: () -> Unit,
    onOpenFilter: () -> Unit,
    onOpenViewOptions: () -> Unit,
    onOpenMore: () -> Unit,
) {
    val s = LocalNotoStrings.current
    val filterCount = state.filterPriorities.size + state.filterProjectIds.size +
        state.filterTags.size + (if (state.filterOverdue) 1 else 0)
    val hasSearch = state.searchQuery.isNotBlank()
    val hasSort = state.sortBy != MobileTaskSort.DEFAULT

    Row(verticalAlignment = Alignment.CenterVertically) {
        NotoActionIconBtn(
            icon = Icons.Rounded.Search,
            contentDescription = s.searchPlaceholder,
            selected = hasSearch,
            hasDot = hasSearch,
            onClick = onOpenSearch,
        )
        NotoActionIconBtn(
            icon = Icons.Rounded.Tune,
            contentDescription = s.sortAndFilterTitle,
            selected = filterCount > 0 || hasSort,
            badgeCount = filterCount,
            hasDot = filterCount == 0 && hasSort,
            onClick = onOpenFilter,
        )
        NotoActionIconBtn(
            icon = Icons.Rounded.Visibility,
            contentDescription = s.viewOptionsTitle,
            onClick = onOpenViewOptions,
        )
        NotoActionIconBtn(
            icon = Icons.Rounded.MoreVert,
            contentDescription = s.moreActionsTitle,
            onClick = onOpenMore,
        )
    }
}

@Composable
internal fun BulkActionToolbar(
    count: Int,
    onSelectAll: () -> Unit,
    onCompleteAll: () -> Unit,
    onMoveProject: () -> Unit,
    onSetPriority: () -> Unit,
    onDelete: () -> Unit,
    onClear: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val enabled = count > 0
    Surface(color = c.surface, shadowElevation = 6.dp, modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.fillMaxWidth()) {
            NotoDivider(inset = 0.dp)
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text("$count ${s.selectedCountSuffix}", color = c.textPrimary, fontWeight = FontWeight.SemiBold, fontSize = 15.sp)
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    TextButton(onClick = onSelectAll) {
                        Text(s.allLabel, color = c.primary, fontWeight = FontWeight.SemiBold, fontSize = 14.sp)
                    }
                    NotoActionIconBtn(Icons.Rounded.Close, s.close, onClear, tone = c.textPrimary, containerColor = c.surfaceSecondary)
                }
            }
            Row(
                modifier = Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, bottom = 10.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                BulkActionPill(Icons.Rounded.DoneAll, c.primary, c.primarySoft, enabled, onCompleteAll, Modifier.weight(1f))
                BulkActionPill(Icons.AutoMirrored.Rounded.DriveFileMove, c.textPrimary, c.surfaceSecondary, enabled, onMoveProject, Modifier.weight(1f))
                BulkActionPill(Icons.Rounded.Flag, c.warning, c.warning.copy(alpha = 0.14f), enabled, onSetPriority, Modifier.weight(1f))
                BulkActionPill(Icons.Rounded.Delete, c.destructive, c.destructive.copy(alpha = 0.12f), enabled, onDelete, Modifier.weight(1f))
            }
        }
    }
}

@Composable
private fun BulkActionPill(
    icon: ImageVector,
    tint: Color,
    bg: Color,
    enabled: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Box(
        modifier = modifier
            .height(44.dp)
            .alpha(if (enabled) 1f else 0.4f)
            .clip(RoundedCornerShape(12.dp))
            .background(bg)
            .let { if (enabled) it.clickable(onClick = onClick) else it },
        contentAlignment = Alignment.Center,
    ) {
        Icon(icon, contentDescription = null, tint = tint, modifier = Modifier.size(20.dp))
    }
}

@Composable
internal fun BulkMoveProjectDialog(
    projects: List<ProjectDto>,
    onSelect: (String?) -> Unit,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    V1OptionSheet(title = s.moveSelectedToProject, onDismiss = onDismiss, scrollable = true) {
        NotoListItem(title = s.tabInbox, onClick = { onSelect(null) })
        for (p in projects) {
            NotoDivider()
            NotoListItem(
                title = p.name,
                leadingContent = {
                    Box(Modifier.size(12.dp).clip(CircleShape).background(parseHexColor(p.colorHex, c.primary)))
                },
                onClick = { onSelect(p.id) },
            )
        }
    }
}

@Composable
internal fun BulkPrioritySheet(
    onSelect: (MobilePriority) -> Unit,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    V1OptionSheet(title = s.priorityLabel, onDismiss = onDismiss) {
        for (p in listOf(MobilePriority.URGENT, MobilePriority.HIGH, MobilePriority.MEDIUM, MobilePriority.LOW, MobilePriority.NONE)) {
            NotoListItem(
                title = TaskDateHelpers.priorityLabel(p, s),
                leadingIcon = Icons.Rounded.Flag,
                leadingTint = priorityToneColor(p, c),
                onClick = { onSelect(p) },
            )
            if (p != MobilePriority.NONE) NotoDivider()
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun QuickEditTagsSheet(
    initialTags: List<String>,
    allTags: List<TagDto>,
    onSave: (List<String>) -> Unit,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var chosen by remember(initialTags) { mutableStateOf(initialTags.toSet()) }
    V1OptionSheet(title = s.editTags, onDismiss = onDismiss, scrollable = true) {
        Column(Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            if (allTags.isEmpty()) {
                Text(s.noTagsYet, color = c.textMuted, fontSize = 14.sp)
            } else {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    for (tag in allTags) {
                        val active = tag.name in chosen
                        NotoChip(
                            label = "#${tag.name}",
                            selected = active,
                            dotColor = parseHexColor(tag.color, c.primary),
                            onClick = { chosen = if (active) chosen - tag.name else chosen + tag.name },
                        )
                    }
                }
            }
            NotoPrimaryButton(s.doneLabel, onClick = { onSave(chosen.toList()) }, modifier = Modifier.fillMaxWidth())
        }
    }
}
