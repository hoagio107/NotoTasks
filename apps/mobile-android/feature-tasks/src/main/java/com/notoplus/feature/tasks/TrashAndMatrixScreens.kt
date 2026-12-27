package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.DeleteForever
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.DeleteSweep
import androidx.compose.material.icons.rounded.GridView
import androidx.compose.material.icons.rounded.RestoreFromTrash
import androidx.compose.material.icons.rounded.SwapHoriz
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
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoConfirmDialog
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoEmptyState
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoV1SectionHeader
import com.notoplus.core.ui.components.NotoV1SubHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.MobileMatrixQuadrant
import uniffi.notoplus_mobile_ffi.TaskRowDto

@Composable
fun TasksTrashScreen(state: TasksUiState, vm: TasksViewModel) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var confirmEmpty by remember { mutableStateOf(false) }
    var confirmPurgeRow by remember { mutableStateOf<TaskRowDto?>(null) }

    Column(Modifier.fillMaxSize()) {
        NotoV1SubHeader(
            title = s.tabTrash,
            subtitle = if (state.trashedTasks.isNotEmpty()) "${state.trashedTasks.size}" else null,
            onBack = { vm.selectTab(TasksTab.WORKSPACE) },
            trailing = {
                if (state.trashedTasks.isNotEmpty()) {
                    NotoActionIconBtn(Icons.Rounded.DeleteSweep, s.notesEmptyTrash, tone = c.destructive, onClick = { confirmEmpty = true })
                }
            },
        )
        LazyColumn(
            modifier = Modifier.weight(1f).fillMaxWidth(),
            contentPadding = PaddingValues(top = 6.dp, bottom = 96.dp),
        ) {
            if (state.trashedTasks.isEmpty()) {
                item { NotoEmptyState(Icons.Rounded.DeleteOutline, s.trashEmptyMsg) }
            }
            itemsIndexed(state.trashedTasks, key = { _, it -> it.id }) { idx, row ->
                Column(Modifier.fillMaxWidth()) {
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(start = 16.dp, end = 8.dp, top = 11.dp, bottom = 11.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                            Text(
                                text = row.title,
                                color = c.textPrimary,
                                fontSize = 15.sp,
                                fontWeight = FontWeight.Medium,
                                textDecoration = if (row.completed) TextDecoration.LineThrough else TextDecoration.None,
                                maxLines = 2,
                                overflow = TextOverflow.Ellipsis,
                            )
                            val meta = listOf(row.projectName, row.dateLabel).filter { it.isNotBlank() }.joinToString(" · ")
                            if (meta.isNotEmpty()) Text(meta, color = c.textMuted, fontSize = 12.sp)
                        }
                        NotoActionIconBtn(Icons.Rounded.RestoreFromTrash, s.restore, tone = c.primary, onClick = { vm.restoreTrashedTask(row.id) })
                        NotoActionIconBtn(Icons.Rounded.DeleteForever, s.deleteForever, tone = c.destructive, onClick = { confirmPurgeRow = row })
                    }
                    if (idx < state.trashedTasks.lastIndex) NotoDivider()
                }
            }
        }
    }

    if (confirmEmpty) {
        NotoConfirmDialog(
            title = s.notesEmptyTrash,
            message = s.confirmDeletePermanentMsg,
            confirmText = s.deleteForever,
            cancelText = s.cancel,
            onConfirm = { confirmEmpty = false; vm.emptyTrash() },
            onDismiss = { confirmEmpty = false },
        )
    }

    confirmPurgeRow?.let { row ->
        NotoConfirmDialog(
            title = s.deleteForever,
            message = "${row.title}\n${s.confirmDeletePermanentMsg}",
            confirmText = s.deleteForever,
            cancelText = s.cancel,
            onConfirm = { vm.purgeTaskPermanently(row.id); confirmPurgeRow = null },
            onDismiss = { confirmPurgeRow = null },
        )
    }
}

private data class MatrixQuadSpec(
    val quadrant: MobileMatrixQuadrant,
    val title: String,
    val accent: Color,
    val rows: List<TaskRowDto>,
)

@Composable
fun EisenhowerMatrixScreen(state: TasksUiState, vm: TasksViewModel) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var activeFilter by remember { mutableStateOf<MobileMatrixQuadrant?>(null) }
    var movingTask by remember { mutableStateOf<TaskRowDto?>(null) }

    val quads = listOf(
        MatrixQuadSpec(MobileMatrixQuadrant.URGENT_IMPORTANT, s.matrixQ1, c.destructive, state.matrix.urgentImportant),
        MatrixQuadSpec(MobileMatrixQuadrant.NOT_URGENT_IMPORTANT, s.matrixQ2, c.primary, state.matrix.notUrgentImportant),
        MatrixQuadSpec(MobileMatrixQuadrant.URGENT_NOT_IMPORTANT, s.matrixQ3, c.warning, state.matrix.urgentNotImportant),
        MatrixQuadSpec(MobileMatrixQuadrant.NOT_URGENT_NOT_IMPORTANT, s.matrixQ4, c.textMuted, state.matrix.notUrgentNotImportant),
    )
    val visibleQuads = if (activeFilter == null) quads else quads.filter { it.quadrant == activeFilter }

    Column(Modifier.fillMaxSize()) {
        NotoV1SubHeader(title = s.tabMatrix, onBack = { vm.selectTab(TasksTab.WORKSPACE) })
        Row(
            modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = 16.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            NotoChip(s.activeLabel, activeFilter == null, { activeFilter = null })
            for ((idx, q) in quads.withIndex()) {
                NotoChip(
                    label = "Q${idx + 1} (${q.rows.size})",
                    selected = activeFilter == q.quadrant,
                    dotColor = q.accent,
                    onClick = { activeFilter = if (activeFilter == q.quadrant) null else q.quadrant },
                )
            }
        }
        NotoDivider(inset = 0.dp)
        LazyColumn(
            modifier = Modifier.weight(1f).fillMaxWidth(),
            contentPadding = PaddingValues(top = 4.dp, bottom = 104.dp),
        ) {
            if (visibleQuads.all { it.rows.isEmpty() }) {
                item { NotoEmptyState(Icons.Rounded.GridView, s.noTasksEmpty) }
            }
            for (q in visibleQuads) {
                item(key = "mq-hdr-${q.quadrant}") {
                    NotoV1SectionHeader(title = q.title, count = q.rows.size, dotColor = q.accent)
                }
                itemsIndexed(q.rows, key = { _, it -> "${q.quadrant}-${it.id}" }) { idx, row ->
                    MatrixTaskRowV1(row = row, accent = q.accent, showDivider = idx < q.rows.lastIndex, vm = vm) { movingTask = row }
                }
            }
        }
    }

    movingTask?.let { target ->
        V1OptionSheet(title = s.matrixMoveTitle, onDismiss = { movingTask = null }) {
            for ((idx, q) in quads.withIndex()) {
                NotoListItem(
                    title = q.title,
                    leadingContent = { Box(Modifier.size(12.dp).clip(CircleShape).background(q.accent)) },
                    onClick = { vm.moveTaskToMatrixQuadrant(target.id, q.quadrant); movingTask = null },
                )
                if (idx < quads.lastIndex) NotoDivider()
            }
        }
    }
}

@Composable
private fun MatrixTaskRowV1(
    row: TaskRowDto,
    accent: Color,
    showDivider: Boolean,
    vm: TasksViewModel,
    onMove: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    Column(Modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clickable { vm.openTaskDetail(row.sourceTaskId) }
                .padding(start = 16.dp, end = 8.dp, top = 10.dp, bottom = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Box(
                modifier = Modifier
                    .size(20.dp)
                    .clip(RoundedCornerShape(6.dp))
                    .background(if (row.completed) c.primary else Color.Transparent)
                    .border(if (row.completed) 0.dp else 1.8.dp, if (row.completed) Color.Transparent else accent, RoundedCornerShape(6.dp))
                    .clickable { vm.toggleTask(row.id) },
                contentAlignment = Alignment.Center,
            ) {
                if (row.completed) Icon(Icons.Rounded.Check, contentDescription = null, tint = c.onPrimary, modifier = Modifier.size(14.dp))
            }
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(row.title, color = c.textPrimary, fontSize = 15.sp, fontWeight = FontWeight.Medium, maxLines = 2, overflow = TextOverflow.Ellipsis)
                val meta = listOf(row.dateLabel, row.projectName).filter { it.isNotBlank() }.joinToString(" · ")
                if (meta.isNotEmpty()) {
                    Text(meta, color = if (row.isOverdue) c.destructive else c.textMuted, fontSize = 12.sp)
                }
            }
            NotoActionIconBtn(Icons.Rounded.SwapHoriz, s.matrixMoveTitle, onClick = onMove)
        }
        if (showDivider) NotoDivider(inset = 48.dp)
    }
}
