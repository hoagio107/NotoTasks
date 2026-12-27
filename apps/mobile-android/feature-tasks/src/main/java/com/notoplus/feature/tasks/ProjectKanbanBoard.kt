package com.notoplus.feature.tasks

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.automirrored.rounded.ArrowForward
import androidx.compose.material.icons.automirrored.rounded.List
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Flag
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material.icons.rounded.ViewKanban
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoCard
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoSegmentedControl
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.TaskRowDto

@Composable
internal fun ProjectWorkspaceHeaderBar(
    isKanban: Boolean,
    sectionCount: Int,
    onSelectKanban: (Boolean) -> Unit,
    onEditProject: () -> Unit,
    onAddSection: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    Column(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 4.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            NotoSegmentedControl(
                labels = listOf(s.projectViewList, s.projectViewKanban),
                icons = listOf(Icons.AutoMirrored.Rounded.List, Icons.Rounded.ViewKanban),
                selectedIndex = if (isKanban) 1 else 0,
                onSelect = { onSelectKanban(it == 1) },
                modifier = Modifier.weight(1f),
            )
            NotoActionIconBtn(Icons.Rounded.Edit, s.editProjectLabel, tone = c.textPrimary, containerColor = c.surfaceSecondary, onClick = onEditProject)
        }
        if (!isKanban) {
            ProjectSectionsBar(sectionCount = sectionCount, onAddClick = onAddSection)
        }
    }
}

private val KanbanPriorityColumns = listOf(
    MobilePriority.URGENT,
    MobilePriority.HIGH,
    MobilePriority.MEDIUM,
    MobilePriority.LOW,
    MobilePriority.NONE,
)

@Composable
internal fun ProjectKanbanBoard(
    tasks: List<TaskRowDto>,
    onToggleTask: (String) -> Unit,
    onOpenTask: (String) -> Unit,
    onShiftPriority: (String, MobilePriority) -> Unit,
    onAddInColumn: (MobilePriority) -> Unit,
    modifier: Modifier = Modifier,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var pickingColumnFor by remember { mutableStateOf<TaskRowDto?>(null) }

    LazyRow(
        modifier = modifier.fillMaxSize(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 104.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        items(KanbanPriorityColumns, key = { it.name }) { priority ->
            val colIdx = KanbanPriorityColumns.indexOf(priority)
            val colTasks = tasks.filter { it.priority == priority }
            val tone = priorityToneColor(priority, c)
            Column(
                modifier = Modifier
                    .width(276.dp)
                    .fillMaxHeight()
                    .clip(RoundedCornerShape(16.dp))
                    .background(c.surfaceSecondary.copy(alpha = 0.55f))
                    .padding(10.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Box(Modifier.size(8.dp).clip(CircleShape).background(tone))
                        Text(TaskDateHelpers.priorityLabel(priority, s), color = c.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.Bold)
                        NotoBadge("${colTasks.size}", tone)
                    }
                    NotoActionIconBtn(
                        icon = Icons.Rounded.Add,
                        contentDescription = s.quickAddTitle,
                        tone = c.primary,
                        onClick = { onAddInColumn(priority) },
                    )
                }

                if (colTasks.isEmpty()) {
                    Box(
                        modifier = Modifier.fillMaxWidth().padding(vertical = 24.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(s.kanbanEmptyColumn, color = c.textMuted, fontSize = 13.sp)
                    }
                } else {
                    LazyColumn(
                        modifier = Modifier.weight(1f).fillMaxWidth(),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        items(colTasks, key = { it.id }) { row ->
                            KanbanTaskCard(
                                row = row,
                                tone = tone,
                                canShiftLeft = colIdx > 0 && !row.isVirtual,
                                canShiftRight = colIdx < KanbanPriorityColumns.lastIndex && !row.isVirtual,
                                onToggle = { onToggleTask(row.id) },
                                onOpen = { onOpenTask(row.sourceTaskId) },
                                onLongPressMove = if (!row.isVirtual) ({ pickingColumnFor = row }) else null,
                                onShiftLeft = { onShiftPriority(row.sourceTaskId, KanbanPriorityColumns[colIdx - 1]) },
                                onShiftRight = { onShiftPriority(row.sourceTaskId, KanbanPriorityColumns[colIdx + 1]) },
                            )
                        }
                    }
                }
            }
        }
    }

    pickingColumnFor?.let { row ->
        V1OptionSheet(title = s.kanbanMoveColumnTitle, onDismiss = { pickingColumnFor = null }) {
            KanbanPriorityColumns.forEachIndexed { idx, p ->
                if (idx > 0) NotoDivider()
                NotoListItem(
                    title = TaskDateHelpers.priorityLabel(p, s),
                    leadingIcon = Icons.Rounded.Flag,
                    leadingTint = priorityToneColor(p, c),
                    selected = row.priority == p,
                    onClick = {
                        pickingColumnFor = null
                        if (row.priority != p) onShiftPriority(row.sourceTaskId, p)
                    },
                )
            }
        }
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun KanbanTaskCard(
    row: TaskRowDto,
    tone: Color,
    canShiftLeft: Boolean,
    canShiftRight: Boolean,
    onToggle: () -> Unit,
    onOpen: () -> Unit,
    onLongPressMove: (() -> Unit)?,
    onShiftLeft: () -> Unit,
    onShiftRight: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val isDone = row.completed || row.cancelled
    val scheduleText = listOf(row.dateLabel, row.timeLabel).filter { it.isNotBlank() }.joinToString(" · ")

    NotoCard(
        modifier = Modifier.combinedClickable(onClick = onOpen, onLongClick = onLongPressMove),
        contentPadding = PaddingValues(10.dp),
    ) {
        Row(verticalAlignment = Alignment.Top, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            Box(
                modifier = Modifier.size(36.dp).clip(CircleShape).clickable(onClick = onToggle),
                contentAlignment = Alignment.Center,
            ) {
                Box(
                    modifier = Modifier
                        .size(18.dp)
                        .clip(RoundedCornerShape(5.dp))
                        .background(if (row.completed) c.textMuted else Color.Transparent)
                        .border(2.dp, if (isDone) c.textMuted else tone, RoundedCornerShape(5.dp)),
                    contentAlignment = Alignment.Center,
                ) {
                    if (row.completed) Icon(Icons.Rounded.Check, contentDescription = null, tint = c.onPrimary, modifier = Modifier.size(12.dp))
                }
            }
            Column(Modifier.weight(1f).padding(top = 6.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(
                    text = row.title,
                    color = if (isDone) c.textMuted else c.textPrimary,
                    fontSize = 14.sp,
                    fontWeight = FontWeight.Medium,
                    textDecoration = if (isDone) TextDecoration.LineThrough else TextDecoration.None,
                    maxLines = 3,
                    overflow = TextOverflow.Ellipsis,
                )
                if (scheduleText.isNotBlank() || row.subtaskSummary.isNotBlank() || row.hasRepeat) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        if (scheduleText.isNotBlank()) {
                            Text(scheduleText, color = if (row.isOverdue && !isDone) c.destructive else c.primary, fontSize = 11.sp, fontWeight = FontWeight.Medium)
                        }
                        if (row.hasRepeat) Icon(Icons.Rounded.Repeat, contentDescription = null, tint = c.primary, modifier = Modifier.size(13.dp))
                        if (row.subtaskSummary.isNotBlank()) Text(row.subtaskSummary, color = c.textMuted, fontSize = 11.sp)
                    }
                }
            }
        }
        if (canShiftLeft || canShiftRight) {
            Row(Modifier.fillMaxWidth().padding(top = 2.dp), horizontalArrangement = Arrangement.End) {
                if (canShiftLeft) NotoActionIconBtn(Icons.AutoMirrored.Rounded.ArrowBack, null, onClick = onShiftLeft)
                if (canShiftRight) NotoActionIconBtn(Icons.AutoMirrored.Rounded.ArrowForward, null, onClick = onShiftRight)
            }
        }
    }
}
