package com.notoplus.feature.tasks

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
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.ExpandMore
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.NightsStay
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoConfirmDialog
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoEmptyState
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoSegmentedControl
import com.notoplus.core.ui.components.NotoV1SubHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.RecurringChildDto
import uniffi.notoplus_mobile_ffi.RecurringSeriesItemDto

@Composable
fun RecurringScreen(state: TasksUiState, vm: TasksViewModel) {
    val s = LocalNotoStrings.current
    var segment by remember { mutableIntStateOf(0) }
    var menuSeries by remember { mutableStateOf<RecurringSeriesItemDto?>(null) }
    var confirmDeleteSeries by remember { mutableStateOf<RecurringSeriesItemDto?>(null) }
    val items = if (segment == 0) state.recurring.active else state.recurring.ended

    Column(Modifier.fillMaxSize()) {
        NotoV1SubHeader(
            title = s.tabRecurring,
            subtitle = s.workspaceRecurringDesc,
            onBack = { vm.selectTab(TasksTab.WORKSPACE) },
        )
        NotoSegmentedControl(
            labels = listOf(
                "${s.activeLabel} (${state.recurring.active.size})",
                "${s.endedSection} (${state.recurring.ended.size})",
            ),
            icons = listOf(Icons.Rounded.Repeat, Icons.Rounded.CheckCircle),
            selectedIndex = segment,
            onSelect = { segment = it },
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
        )
        NotoDivider(inset = 0.dp)
        LazyColumn(
            modifier = Modifier.weight(1f).fillMaxWidth(),
            contentPadding = PaddingValues(top = 4.dp, bottom = 104.dp),
        ) {
            if (items.isEmpty()) {
                item { NotoEmptyState(Icons.Rounded.Repeat, s.noTasksEmpty) }
            } else {
                itemsIndexed(items, key = { _, it -> "${segment}-${it.seriesId}" }) { idx, series ->
                    RecurringSeriesRowV1(
                        series = series,
                        state = state,
                        isEnded = segment == 1,
                        showDivider = idx < items.lastIndex,
                        vm = vm,
                        onOpenMenu = { menuSeries = series },
                    )
                }
            }
        }
    }

    menuSeries?.let { series ->
        V1OptionSheet(title = series.head.title, onDismiss = { menuSeries = null }) {
            NotoListItem(title = s.edit, leadingIcon = Icons.Rounded.Edit, onClick = { menuSeries = null; vm.openTaskDetail(series.head.id) })
            NotoDivider()
            NotoListItem(title = s.deleteEntireSeries, leadingIcon = Icons.Rounded.Delete, isDestructive = true, onClick = { menuSeries = null; confirmDeleteSeries = series })
        }
    }

    confirmDeleteSeries?.let { series ->
        NotoConfirmDialog(
            title = s.deleteRecurringTitle,
            message = series.head.title,
            confirmText = s.deleteEntireSeries,
            cancelText = s.cancel,
            onConfirm = { vm.deleteTask(series.head.id, deleteSeries = true); confirmDeleteSeries = null },
            onDismiss = { confirmDeleteSeries = null },
        )
    }
}

@Composable
private fun RecurringSeriesRowV1(
    series: RecurringSeriesItemDto,
    state: TasksUiState,
    isEnded: Boolean,
    showDivider: Boolean,
    vm: TasksViewModel,
    onOpenMenu: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val item = series.head
    val expanded = series.seriesId in state.expandedRecurringSeries
    val progressLabel = series.endOccurrences?.let { "✓ ${series.completedCount}/$it" } ?: "✓ ${series.completedCount}"
    val nextDateMs = item.scheduledDateMs ?: item.dueDateMs
    val checkboxColor = if (item.priority != MobilePriority.NONE) priorityToneColor(item.priority, c) else c.textMuted

    Column(Modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .alpha(if (isEnded || item.completed) 0.62f else 1f)
                .clickable { vm.openTaskDetail(item.id) }
                .padding(horizontal = 16.dp, vertical = 11.dp),
            verticalAlignment = Alignment.Top,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Box(
                modifier = Modifier
                    .padding(top = 2.dp)
                    .size(20.dp)
                    .clip(RoundedCornerShape(6.dp))
                    .background(if (item.completed) c.primary else Color.Transparent)
                    .border(
                        width = if (item.completed) 0.dp else 1.8.dp,
                        color = if (item.completed) Color.Transparent else checkboxColor,
                        shape = RoundedCornerShape(6.dp),
                    )
                    .clickable { vm.toggleTask(item.id) },
                contentAlignment = Alignment.Center,
            ) {
                if (item.completed) Icon(Icons.Rounded.Check, contentDescription = null, tint = c.onPrimary, modifier = Modifier.size(14.dp))
            }

            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(
                        text = item.title,
                        color = if (isEnded || item.completed) c.textMuted else c.textPrimary,
                        fontSize = 15.sp,
                        fontWeight = FontWeight.Medium,
                        textDecoration = if (isEnded || item.completed) TextDecoration.LineThrough else TextDecoration.None,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                    if (nextDateMs != null) {
                        Text(
                            text = TaskDateHelpers.formatDate(nextDateMs, state.dateFormat),
                            color = c.primary,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.Medium,
                        )
                    }
                }
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    if (item.repeatSummary.isNotBlank()) {
                        val isLunar = item.repeatSummary.contains("Âm", ignoreCase = true) ||
                            item.repeatSummary.contains("Lunar", ignoreCase = true)
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(3.dp)) {
                            Icon(
                                if (isLunar) Icons.Rounded.NightsStay else Icons.Rounded.Repeat,
                                contentDescription = null,
                                tint = c.primary,
                                modifier = Modifier.size(13.dp),
                            )
                            Text(item.repeatSummary, color = c.textMuted, fontSize = 12.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                    }
                    Text(progressLabel, color = c.success, fontSize = 12.sp, fontWeight = FontWeight.Medium)
                    if (series.children.isNotEmpty()) {
                        Row(
                            modifier = Modifier
                                .clip(RoundedCornerShape(6.dp))
                                .clickable { vm.toggleRecurringSeriesExpanded(series.seriesId) }
                                .padding(horizontal = 4.dp, vertical = 1.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(2.dp),
                        ) {
                            Icon(
                                if (expanded) Icons.Rounded.ExpandMore else Icons.Rounded.ChevronRight,
                                contentDescription = s.recurringOccurrencesLabel,
                                tint = c.textMuted,
                                modifier = Modifier.size(16.dp),
                            )
                            Text("${series.totalSpawnedCount}", color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.Medium)
                        }
                    }
                }
            }
            NotoActionIconBtn(Icons.Rounded.MoreVert, s.moreActionsTitle, onClick = onOpenMenu)
        }

        if (expanded && series.children.isNotEmpty()) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(start = 48.dp, end = 16.dp, bottom = 10.dp)
                    .clip(RoundedCornerShape(12.dp))
                    .background(c.surfaceSecondary.copy(alpha = 0.5f))
                    .padding(horizontal = 12.dp, vertical = 6.dp),
                verticalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                for ((cIdx, child) in series.children.withIndex()) {
                    RecurringChildRowV1(child = child, state = state, vm = vm)
                    if (cIdx < series.children.lastIndex) NotoDivider(inset = 0.dp)
                }
            }
        }
        if (showDivider) NotoDivider(inset = 48.dp)
    }
}

@Composable
private fun RecurringChildRowV1(
    child: RecurringChildDto,
    state: TasksUiState,
    vm: TasksViewModel,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val (statusLabel, statusColor) = when {
        child.isVirtual -> s.recurringUpcomingBadge to c.info
        child.cancelled -> s.wontDo to c.textMuted
        child.completed -> s.recurringDoneBadge to c.success
        child.isOverdue -> s.tabOverdue to c.destructive
        child.isCurrentHead -> s.recurringCurrentBadge to c.primary
        else -> s.activeLabel to c.textMuted
    }
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable { vm.openTaskDetail(child.sourceTaskId) }
            .padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Box(
            modifier = Modifier
                .size(17.dp)
                .clip(RoundedCornerShape(5.dp))
                .background(if (child.completed) c.success else Color.Transparent)
                .border(
                    width = if (child.completed) 0.dp else 1.5.dp,
                    color = if (child.completed) Color.Transparent else if (child.isVirtual) c.info else c.textMuted,
                    shape = RoundedCornerShape(5.dp),
                )
                .clickable { vm.toggleTask(child.id) },
            contentAlignment = Alignment.Center,
        ) {
            if (child.completed) Icon(Icons.Rounded.Check, contentDescription = null, tint = c.onPrimary, modifier = Modifier.size(12.dp))
        }
        Text(
            text = TaskDateHelpers.formatDate(child.dateMs, state.dateFormat),
            color = if (child.completed || child.cancelled) c.textMuted else c.textPrimary,
            fontSize = 13.sp,
            fontWeight = if (child.isCurrentHead) FontWeight.SemiBold else FontWeight.Normal,
            textDecoration = if (child.completed || child.cancelled) TextDecoration.LineThrough else TextDecoration.None,
            modifier = Modifier.weight(1f),
        )
        Text(statusLabel, color = statusColor, fontSize = 12.sp, fontWeight = FontWeight.Medium)
    }
}
