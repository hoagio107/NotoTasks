package com.notoplus.feature.tasks

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoConfirmDialog
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.components.NotoV1SectionHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.ProjectSectionDto
import uniffi.notoplus_mobile_ffi.TaskRowDto

@Composable
internal fun ProjectSectionsBar(
    sectionCount: Int,
    onAddClick: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Text(
            text = "${s.sectionLabel} ($sectionCount)",
            color = c.textMuted,
            fontSize = 12.sp,
            fontWeight = FontWeight.SemiBold,
        )
        NotoSecondaryButton(
            text = s.addSectionLabel,
            onClick = onAddClick,
            icon = Icons.Rounded.Add,
        )
    }
}

internal fun LazyListScope.projectSectionTaskItems(
    state: TasksUiState,
    tagColors: Map<String, Color>,
    vm: TasksViewModel,
    onRenameSection: (ProjectSectionDto) -> Unit,
    onDeleteSection: (ProjectSectionDto) -> Unit,
    onOpenContextMenu: (TaskRowDto) -> Unit,
) {
    val validSectionIds = state.projectSections.mapTo(HashSet()) { it.id }
    val unsectioned = state.activeTasks.filter { it.sectionId == null || it.sectionId !in validSectionIds }
    if (unsectioned.isNotEmpty()) {
        val collapsed = "sec-none" in state.collapsedSections
        item(key = "sec-hdr-none") {
            val s = LocalNotoStrings.current
            val c = NotoThemeTokens.colors
            NotoV1SectionHeader(
                title = s.sectionUnassigned,
                count = unsectioned.size,
                dotColor = c.textMuted,
                isCollapsed = collapsed,
                onToggle = { vm.toggleSectionCollapsed("sec-none") },
            )
        }
        if (!collapsed) {
            itemsIndexed(unsectioned, key = { _, r -> r.id }) { idx, row ->
                BoundTaskRow(row, state, tagColors, vm, showDivider = idx < unsectioned.lastIndex) { onOpenContextMenu(row) }
            }
        }
    }

    for (sec in state.projectSections) {
        val secRows = state.activeTasks.filter { it.sectionId == sec.id }
        val collapsed = sec.id in state.collapsedSections
        item(key = "sec-hdr-${sec.id}") {
            val c = NotoThemeTokens.colors
            val s = LocalNotoStrings.current
            NotoV1SectionHeader(
                title = sec.name,
                count = secRows.size,
                dotColor = c.primary,
                isCollapsed = collapsed,
                onToggle = { vm.toggleSectionCollapsed(sec.id) },
                trailing = {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        IconButton(onClick = { onRenameSection(sec) }, modifier = Modifier.size(36.dp)) {
                            Icon(Icons.Rounded.Edit, contentDescription = s.rename, tint = c.textMuted, modifier = Modifier.size(16.dp))
                        }
                        IconButton(onClick = { onDeleteSection(sec) }, modifier = Modifier.size(36.dp)) {
                            Icon(Icons.Rounded.Delete, contentDescription = s.delete, tint = c.destructive, modifier = Modifier.size(16.dp))
                        }
                    }
                },
            )
        }
        if (!collapsed) {
            itemsIndexed(secRows, key = { _, r -> r.id }) { idx, row ->
                BoundTaskRow(row, state, tagColors, vm, showDivider = idx < secRows.lastIndex) { onOpenContextMenu(row) }
            }
        }
    }
}

@Composable
internal fun ProjectSectionDialogs(
    addingForProjectId: String?,
    renamingSection: ProjectSectionDto?,
    deletingSection: ProjectSectionDto?,
    onCreate: (String, String) -> Unit,
    onRename: (String, String) -> Unit,
    onDelete: (String) -> Unit,
    onDismissAll: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current

    addingForProjectId?.let { pid ->
        var draft by remember(pid) { mutableStateOf("") }
        AlertDialog(
            onDismissRequest = onDismissAll,
            containerColor = c.popover,
            titleContentColor = c.textPrimary,
            textContentColor = c.textMuted,
            title = { Text(s.addSectionLabel, color = c.textPrimary, fontWeight = FontWeight.SemiBold) },
            text = { NotoInputField(draft, { draft = it }, s.sectionNameHint) },
            confirmButton = {
                TextButton(onClick = {
                    if (draft.isNotBlank()) onCreate(pid, draft.trim())
                    onDismissAll()
                }) { Text(s.create, color = c.primary, fontWeight = FontWeight.SemiBold) }
            },
            dismissButton = { TextButton(onClick = onDismissAll) { Text(s.cancel, color = c.textMuted) } },
        )
    }

    renamingSection?.let { sec ->
        var draft by remember(sec.id) { mutableStateOf(sec.name) }
        AlertDialog(
            onDismissRequest = onDismissAll,
            containerColor = c.popover,
            titleContentColor = c.textPrimary,
            textContentColor = c.textMuted,
            title = { Text(s.rename, color = c.textPrimary, fontWeight = FontWeight.SemiBold) },
            text = { NotoInputField(draft, { draft = it }, s.sectionNameHint) },
            confirmButton = {
                TextButton(onClick = {
                    if (draft.isNotBlank()) onRename(sec.id, draft.trim())
                    onDismissAll()
                }) { Text(s.save, color = c.primary, fontWeight = FontWeight.SemiBold) }
            },
            dismissButton = { TextButton(onClick = onDismissAll) { Text(s.cancel, color = c.textMuted) } },
        )
    }

    deletingSection?.let { sec ->
        NotoConfirmDialog(
            title = s.confirmDeleteTitle,
            message = sec.name,
            confirmText = s.delete,
            cancelText = s.cancel,
            onConfirm = {
                onDelete(sec.id)
                onDismissAll()
            },
            onDismiss = onDismissAll,
        )
    }
}
