package com.notoplus.feature.tasks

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
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Archive
import androidx.compose.material.icons.rounded.ArrowDownward
import androidx.compose.material.icons.rounded.ArrowUpward
import androidx.compose.material.icons.rounded.CreateNewFolder
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.FolderOpen
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoConfirmDialog
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoEmptyState
import com.notoplus.core.ui.components.NotoFab
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoProgressBar
import com.notoplus.core.ui.components.NotoTopSearchDrawer
import com.notoplus.core.ui.components.NotoV1SubHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoPaletteSwatches
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.core.ui.theme.parseHexColor
import uniffi.notoplus_mobile_ffi.ProjectDto

@Composable
fun ProjectsScreen(state: TasksUiState, vm: TasksViewModel) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var searchOpen by remember { mutableStateOf(false) }
    var headerMenuOpen by remember { mutableStateOf(false) }
    var archivedSheetOpen by remember { mutableStateOf(false) }
    var query by remember { mutableStateOf("") }
    var creatingNew by remember { mutableStateOf(false) }
    var editingProject by remember { mutableStateOf<ProjectDto?>(null) }
    var menuProject by remember { mutableStateOf<ProjectDto?>(null) }
    var archivingProject by remember { mutableStateOf<ProjectDto?>(null) }
    var confirmDeleteProject by remember { mutableStateOf<ProjectDto?>(null) }

    val allActive = remember(state.projects) { state.projects.filterNot { it.isArchived } }
    val activeProjects = remember(allActive, query) {
        val q = query.trim().lowercase()
        if (q.isEmpty()) allActive else allActive.filter { it.name.lowercase().contains(q) }
    }
    val archivedProjects = remember(state.projects) { state.projects.filter { it.isArchived } }

    fun moveProject(proj: ProjectDto, delta: Int) {
        val ids = allActive.map { it.id }.toMutableList()
        val idx = ids.indexOf(proj.id)
        val target = idx + delta
        if (idx >= 0 && target in ids.indices) {
            ids.removeAt(idx)
            ids.add(target, proj.id)
            vm.reorderProjects(ids + archivedProjects.map { it.id })
        }
    }

    Box(Modifier.fillMaxSize()) {
        Column(Modifier.fillMaxSize()) {
            NotoV1SubHeader(
                title = s.tabProjects,
                subtitle = "${allActive.size} ${s.tabProjects.lowercase()}",
                trailing = {
                    NotoActionIconBtn(
                        icon = Icons.Rounded.Search,
                        contentDescription = s.searchPlaceholder,
                        selected = query.isNotBlank(),
                        hasDot = query.isNotBlank(),
                        onClick = { searchOpen = true },
                    )
                    NotoActionIconBtn(
                        icon = Icons.Rounded.MoreVert,
                        contentDescription = s.moreActionsTitle,
                        onClick = { headerMenuOpen = true },
                    )
                },
            )
            LazyColumn(
                modifier = Modifier.weight(1f).fillMaxWidth(),
                contentPadding = PaddingValues(top = 4.dp, bottom = 104.dp),
            ) {
                if (activeProjects.isEmpty()) {
                    item {
                        NotoEmptyState(
                            icon = Icons.Rounded.FolderOpen,
                            title = if (query.isNotBlank()) s.noResultsEmpty else s.noProjectsYet,
                            actionLabel = if (query.isBlank()) s.newProjectLabel else null,
                            onAction = if (query.isBlank()) ({ creatingNew = true }) else null,
                        )
                    }
                } else {
                    itemsIndexed(activeProjects, key = { _, it -> it.id }) { idx, proj ->
                        ProjectRowV1(
                            proj = proj,
                            showDivider = idx < activeProjects.lastIndex,
                            onOpen = { vm.selectTab(TasksTab.PROJECTS, projectId = proj.id) },
                            onMore = { menuProject = proj },
                        )
                    }
                }
            }
        }

        NotoFab(
            contentDescription = s.newProjectLabel,
            onClick = { creatingNew = true },
            modifier = Modifier.align(Alignment.BottomEnd).padding(end = 16.dp, bottom = 16.dp),
        )

        NotoTopSearchDrawer(searchOpen, query, s.searchPlaceholder, s.close, { query = it }, { searchOpen = false })
    }

    if (headerMenuOpen) {
        V1OptionSheet(title = s.moreActionsTitle, onDismiss = { headerMenuOpen = false }) {
            NotoListItem(
                title = s.newProjectLabel,
                leadingIcon = Icons.Rounded.CreateNewFolder,
                leadingTint = c.primary,
                onClick = { headerMenuOpen = false; creatingNew = true },
            )
            NotoDivider()
            NotoListItem(
                title = "${s.archivedProjectsLabel} (${archivedProjects.size})",
                leadingIcon = Icons.Rounded.Archive,
                onClick = { headerMenuOpen = false; archivedSheetOpen = true },
            )
        }
    }

    if (archivedSheetOpen) {
        ArchivedProjectsSheet(
            archivedProjects = archivedProjects,
            onUnarchive = { vm.toggleArchiveProject(it.id) },
            onDelete = { archivedSheetOpen = false; confirmDeleteProject = it },
            onDismiss = { archivedSheetOpen = false },
        )
    }

    if (creatingNew) {
        ProjectFormSheet(
            title = s.newProjectLabel,
            initialName = "",
            initialColor = NotoPaletteSwatches.first(),
            initialIcon = "folder",
            onSave = { name, color, icon -> vm.createProject(name, color, icon); creatingNew = false },
            onDismiss = { creatingNew = false },
        )
    }

    editingProject?.let { proj ->
        ProjectFormSheet(
            title = s.edit,
            initialName = proj.name,
            initialColor = proj.colorHex.ifBlank { NotoPaletteSwatches.first() },
            initialIcon = proj.icon,
            onSave = { name, color, icon -> vm.updateProject(proj.id, name, color, icon); editingProject = null },
            onDismiss = { editingProject = null },
        )
    }

    menuProject?.let { proj ->
        val idx = allActive.indexOfFirst { it.id == proj.id }
        V1OptionSheet(title = proj.name, onDismiss = { menuProject = null }) {
            NotoListItem(title = s.edit, leadingIcon = Icons.Rounded.Edit, onClick = { menuProject = null; editingProject = proj })
            if (idx > 0) {
                NotoDivider()
                NotoListItem(title = s.moveUpLabel, leadingIcon = Icons.Rounded.ArrowUpward, onClick = { menuProject = null; moveProject(proj, -1) })
            }
            if (idx in 0 until allActive.lastIndex) {
                NotoDivider()
                NotoListItem(title = s.moveDownLabel, leadingIcon = Icons.Rounded.ArrowDownward, onClick = { menuProject = null; moveProject(proj, 1) })
            }
            NotoDivider()
            NotoListItem(title = s.archivedLabel, leadingIcon = Icons.Rounded.Archive, onClick = { menuProject = null; archivingProject = proj })
            NotoDivider()
            NotoListItem(title = s.delete, leadingIcon = Icons.Rounded.Delete, isDestructive = true, onClick = { menuProject = null; confirmDeleteProject = proj })
        }
    }

    archivingProject?.let { proj ->
        ProjectArchiveSheet(
            project = proj,
            onCompleteAndArchive = { vm.archiveProjectWithTasks(proj.id, completePending = true) },
            onKeepAndArchive = { vm.archiveProjectWithTasks(proj.id, completePending = false) },
            onDismiss = { archivingProject = null },
        )
    }

    confirmDeleteProject?.let { proj ->
        NotoConfirmDialog(
            title = s.confirmDeleteTitle,
            message = proj.name,
            confirmText = s.delete,
            cancelText = s.cancel,
            onConfirm = { vm.deleteProject(proj.id); confirmDeleteProject = null },
            onDismiss = { confirmDeleteProject = null },
        )
    }
}

@Composable
private fun ProjectRowV1(
    proj: ProjectDto,
    showDivider: Boolean,
    onOpen: () -> Unit,
    onMore: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val projColor = parseHexColor(proj.colorHex, c.primary)
    val total = proj.taskCount + proj.completedCount
    val progress = if (total > 0u) proj.completedCount.toFloat() / total.toFloat() else 0f
    val barColor = if (total > 0u && proj.completedCount == total) c.success else c.info

    Column(Modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clickable(onClick = onOpen)
                .padding(start = 16.dp, end = 8.dp, top = 12.dp, bottom = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Icon(projectIconVector(proj.icon), contentDescription = null, tint = projColor, modifier = Modifier.size(22.dp))
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(
                        text = proj.name,
                        color = c.textPrimary,
                        fontSize = 16.sp,
                        fontWeight = FontWeight.SemiBold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                    Text(
                        text = "${proj.completedCount}/$total",
                        color = c.textMuted,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Medium,
                    )
                }
                if (total > 0u) {
                    NotoProgressBar(progress = progress, color = barColor, height = 6.dp)
                }
            }
            NotoActionIconBtn(Icons.Rounded.MoreVert, s.moreActionsTitle, onClick = onMore)
        }
        if (showDivider) NotoDivider(inset = 16.dp)
    }
}
