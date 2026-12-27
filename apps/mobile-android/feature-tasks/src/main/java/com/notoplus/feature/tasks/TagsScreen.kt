package com.notoplus.feature.tasks

import androidx.compose.foundation.background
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
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Label
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.SortByAlpha
import androidx.compose.material.icons.rounded.Tag
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoColorSwatch
import com.notoplus.core.ui.components.NotoConfirmDialog
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoEmptyState
import com.notoplus.core.ui.components.NotoFab
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoModalActionFooter
import com.notoplus.core.ui.components.NotoTopSearchDrawer
import com.notoplus.core.ui.components.NotoV1SubHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoPaletteSwatches
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.core.ui.theme.parseHexColor
import uniffi.notoplus_mobile_ffi.TagDto

@Composable
fun TagsScreen(state: TasksUiState, vm: TasksViewModel) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var searchOpen by remember { mutableStateOf(false) }
    var sortMenuOpen by remember { mutableStateOf(false) }
    var sortByCount by remember { mutableStateOf(false) }
    var query by remember { mutableStateOf("") }
    var creatingNew by remember { mutableStateOf(false) }
    var editingTag by remember { mutableStateOf<TagDto?>(null) }
    var menuTag by remember { mutableStateOf<TagDto?>(null) }
    var confirmDeleteTag by remember { mutableStateOf<String?>(null) }

    val filtered = remember(state.tags, query, sortByCount) {
        val q = query.trim().lowercase()
        val list = if (q.isEmpty()) state.tags else state.tags.filter { it.name.lowercase().contains(q) }
        if (sortByCount) list.sortedByDescending { it.taskCount } else list.sortedBy { it.name.lowercase() }
    }

    Box(Modifier.fillMaxSize()) {
        Column(Modifier.fillMaxSize()) {
            NotoV1SubHeader(
                title = s.tabTags,
                subtitle = "${state.tags.size} ${s.tabTags.lowercase()}",
                onBack = { vm.selectTab(TasksTab.WORKSPACE) },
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
                        contentDescription = s.sortByLabel,
                        selected = sortByCount,
                        hasDot = sortByCount,
                        onClick = { sortMenuOpen = true },
                    )
                },
            )
            LazyColumn(
                modifier = Modifier.weight(1f).fillMaxWidth(),
                contentPadding = PaddingValues(top = 4.dp, bottom = 104.dp),
            ) {
                if (filtered.isEmpty()) {
                    item {
                        NotoEmptyState(
                            icon = Icons.AutoMirrored.Rounded.Label,
                            title = if (query.isNotBlank()) s.noResultsEmpty else s.noTagsYet,
                            actionLabel = if (query.isBlank()) s.newTagLabel else null,
                            onAction = if (query.isBlank()) ({ creatingNew = true }) else null,
                        )
                    }
                }
                itemsIndexed(filtered, key = { _, it -> it.name }) { idx, tag ->
                    val tagColor = parseHexColor(tag.color, c.primary)
                    Column(Modifier.fillMaxWidth()) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { vm.selectTab(TasksTab.TAGS, tagName = tag.name) }
                                .padding(start = 16.dp, end = 8.dp, top = 12.dp, bottom = 12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            Box(Modifier.size(20.dp).clip(CircleShape).background(tagColor))
                            Text(
                                text = "#${tag.name}",
                                color = c.textPrimary,
                                fontSize = 15.sp,
                                fontWeight = FontWeight.Medium,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.weight(1f),
                            )
                            NotoBadge("${tag.taskCount}", c.textMuted)
                            NotoActionIconBtn(Icons.Rounded.MoreVert, s.moreActionsTitle, onClick = { menuTag = tag })
                        }
                        if (idx < filtered.lastIndex) NotoDivider(inset = 16.dp)
                    }
                }
            }
        }
        NotoFab(
            contentDescription = s.newTagLabel,
            onClick = { creatingNew = true },
            modifier = Modifier.align(Alignment.BottomEnd).padding(end = 16.dp, bottom = 16.dp),
        )
        NotoTopSearchDrawer(searchOpen, query, s.searchPlaceholder, s.close, { query = it }, { searchOpen = false })
    }

    if (sortMenuOpen) {
        V1OptionSheet(title = s.sortByLabel, onDismiss = { sortMenuOpen = false }) {
            NotoListItem(
                title = s.sortByName,
                leadingIcon = Icons.Rounded.SortByAlpha,
                selected = !sortByCount,
                onClick = { sortByCount = false; sortMenuOpen = false },
            )
            NotoDivider()
            NotoListItem(
                title = s.sortByCount,
                leadingIcon = Icons.Rounded.Tag,
                selected = sortByCount,
                onClick = { sortByCount = true; sortMenuOpen = false },
            )
        }
    }

    if (creatingNew) {
        TagFormSheet(
            title = s.newTagLabel,
            initialName = "",
            initialColor = NotoPaletteSwatches.first(),
            onSave = { name, color -> vm.createTag(name, color); creatingNew = false },
            onDismiss = { creatingNew = false },
        )
    }

    editingTag?.let { tag ->
        TagFormSheet(
            title = s.edit,
            initialName = tag.name,
            initialColor = tag.color.ifBlank { NotoPaletteSwatches.first() },
            onSave = { clean, color ->
                if (!clean.equals(tag.name, ignoreCase = true)) vm.renameTag(tag.name, clean)
                vm.updateTagColor(clean, color)
                editingTag = null
            },
            onDismiss = { editingTag = null },
        )
    }

    menuTag?.let { tag ->
        V1OptionSheet(title = "#${tag.name}", onDismiss = { menuTag = null }) {
            NotoListItem(title = s.edit, leadingIcon = Icons.Rounded.Edit, onClick = { menuTag = null; editingTag = tag })
            NotoDivider()
            NotoListItem(title = s.delete, leadingIcon = Icons.Rounded.Delete, isDestructive = true, onClick = { menuTag = null; confirmDeleteTag = tag.name })
        }
    }

    confirmDeleteTag?.let { name ->
        NotoConfirmDialog(
            title = s.confirmDeleteTitle,
            message = "#$name",
            confirmText = s.delete,
            cancelText = s.cancel,
            onConfirm = { vm.deleteTag(name); confirmDeleteTag = null },
            onDismiss = { confirmDeleteTag = null },
        )
    }
}

@Composable
private fun TagFormSheet(
    title: String,
    initialName: String,
    initialColor: String,
    onSave: (String, String) -> Unit,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var name by remember(initialName) { mutableStateOf(initialName) }
    var color by remember(initialColor) { mutableStateOf(initialColor) }
    val clean = name.trim().removePrefix("#")
    V1OptionSheet(title = title, onDismiss = onDismiss) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 14.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            NotoInputField(name, { name = it }, s.addTagHint, showClearButton = true)
            Row(
                modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                for (hex in NotoPaletteSwatches) {
                    NotoColorSwatch(parseHexColor(hex, c.primary), color.equals(hex, ignoreCase = true), { color = hex })
                }
            }
            NotoModalActionFooter(
                cancelDesc = s.cancel,
                confirmDesc = s.save,
                confirmEnabled = clean.isNotEmpty(),
                onCancel = onDismiss,
                onConfirm = { onSave(clean, color) },
            )
        }
    }
}
