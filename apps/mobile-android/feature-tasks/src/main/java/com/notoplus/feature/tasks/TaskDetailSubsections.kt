package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Check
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoConfirmDialog
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoProgressBar
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.core.ui.theme.parseHexColor
import uniffi.notoplus_mobile_ffi.ProjectDto
import uniffi.notoplus_mobile_ffi.ProjectSectionDto
import uniffi.notoplus_mobile_ffi.SubtaskDto
import uniffi.notoplus_mobile_ffi.TagDto
import uniffi.notoplus_mobile_ffi.TaskDetailDto

@Composable
internal fun TaskRepeatPickerPanel(
    repeatConfigJson: String?,
    repeatSummary: String,
    locale: AppLocale,
    dateFormat: AppDateFormat,
    onSetRepeatJson: (String?) -> Unit,
    onSplit: (() -> Unit)? = null,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var customOpen by remember { mutableStateOf(false) }
    val activeKey = remember(repeatConfigJson) { TaskDateHelpers.detectRepeatPresetKey(repeatConfigJson) }
    val interval = remember(repeatConfigJson) { TaskDateHelpers.extractRepeatInterval(repeatConfigJson) }
    val presets = listOf(
        TaskDateHelpers.REPEAT_OFF to s.repeatOff,
        TaskDateHelpers.REPEAT_DAILY to s.repeatDaily,
        TaskDateHelpers.REPEAT_WEEKDAYS to s.repeatWeekdays,
        TaskDateHelpers.REPEAT_WEEKLY to s.repeatWeekly,
        TaskDateHelpers.REPEAT_MONTHLY to s.repeatMonthly,
        TaskDateHelpers.REPEAT_YEARLY to s.repeatYearly,
        TaskDateHelpers.REPEAT_LUNAR_MONTHLY to s.repeatLunarMonthly,
        TaskDateHelpers.REPEAT_LUNAR_YEARLY to s.repeatLunarYearly,
    )

    DetailPanelBox {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
            Text(s.repeatLabel, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
            if (repeatSummary.isNotBlank()) NotoBadge(repeatSummary, c.primary)
        }
        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            for ((key, label) in presets) {
                NotoChip(label, activeKey == key, { onSetRepeatJson(TaskDateHelpers.buildRepeatConfigJson(key, if (key == activeKey) interval else 1)) })
            }
            NotoChip(s.repeatCustomLabel, activeKey == TaskDateHelpers.REPEAT_CUSTOM, { customOpen = true })
        }
        if (activeKey != TaskDateHelpers.REPEAT_OFF && activeKey != TaskDateHelpers.REPEAT_WEEKDAYS && activeKey != TaskDateHelpers.REPEAT_CUSTOM) {
            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                Text("${s.repeatIntervalLabel}:", color = c.textMuted, fontSize = 12.sp)
                for (n in listOf(1, 2, 3, 4, 7)) {
                    NotoChip("${n}x", interval == n, { TaskDateHelpers.buildRepeatConfigJson(activeKey, n)?.let(onSetRepeatJson) })
                }
            }
        }
        if (onSplit != null && !repeatConfigJson.isNullOrBlank()) {
            NotoSecondaryButton(text = s.repeatSplitOccurrence, onClick = onSplit, modifier = Modifier.fillMaxWidth())
        }
    }
    if (customOpen) {
        CustomRepeatSheet(repeatConfigJson, locale, dateFormat, { customOpen = false; onSetRepeatJson(it) }, { customOpen = false })
    }
}

@Composable
internal fun TaskProjectPickerPanel(
    selectedProjectId: String?,
    selectedSectionId: String?,
    projects: List<ProjectDto>,
    projectSections: List<ProjectSectionDto>,
    onSelectProject: (String?) -> Unit,
    onSelectSection: ((String?) -> Unit)? = null,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val visibleProjects = remember(projects, selectedProjectId) { projects.filter { !it.isArchived || it.id == selectedProjectId } }

    DetailPanelBox {
        Text(s.projectLabel, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            NotoChip(s.tabInbox, selectedProjectId == null, { onSelectProject(null) })
            for (proj in visibleProjects) {
                NotoChip(proj.name, selectedProjectId == proj.id, { onSelectProject(proj.id) }, dotColor = parseHexColor(proj.colorHex, c.primary))
            }
        }
        if (selectedProjectId != null && projectSections.isNotEmpty() && onSelectSection != null) {
            Text(s.sectionLabel, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                NotoChip(s.sectionUnassigned, selectedSectionId == null, { onSelectSection(null) })
                for (sec in projectSections) NotoChip(sec.name, selectedSectionId == sec.id, { onSelectSection(sec.id) })
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun TaskTagsPickerPanel(
    key: Any,
    selectedTags: List<String>,
    allTags: List<TagDto>,
    onChangeTags: (List<String>) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var newTag by remember(key) { mutableStateOf("") }
    val tagColors = remember(allTags, c.primary) { buildTagColorMap(allTags, c.primary) }

    DetailPanelBox {
        Text(s.tagsLabel, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            val q = newTag.trim().removePrefix("#").lowercase()
            val candidateTags = (selectedTags + allTags.map { it.name })
                .distinctBy { it.lowercase() }
                .filter { q.isEmpty() || it.lowercase().contains(q) }
            for (tag in candidateTags) {
                val active = selectedTags.any { it.equals(tag, ignoreCase = true) }
                NotoChip("#$tag", active, {
                    val next = if (active) selectedTags.filterNot { it.equals(tag, ignoreCase = true) } else selectedTags + tag
                    onChangeTags(next)
                }, dotColor = tagColors[tag.lowercase()] ?: c.primary)
            }
        }
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            NotoInputField(newTag, { newTag = it }, s.addTagHint, modifier = Modifier.weight(1f))
            IconButton(onClick = {
                val clean = newTag.trim().removePrefix("#")
                if (clean.isNotEmpty() && selectedTags.none { it.equals(clean, ignoreCase = true) }) {
                    onChangeTags(selectedTags + clean)
                    newTag = ""
                }
            }) { Icon(Icons.Rounded.Add, contentDescription = s.create, tint = c.primary) }
        }
    }
}

@Composable
internal fun TaskSubtasksSection(
    detail: TaskDetailDto,
    onAddSubtask: (String) -> Unit,
    onToggleSubtask: (String) -> Unit,
    onStartRename: (SubtaskDto) -> Unit,
    onStartDelete: (SubtaskDto) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var newSubtask by remember(detail.id) { mutableStateOf("") }

    val doneCount = detail.subtasks.count { it.completed }
    val totalCount = detail.subtasks.size
    DetailPanelBox {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Text(s.subtasksLabel, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
            if (totalCount > 0) Text("$doneCount/$totalCount", color = if (doneCount == totalCount) c.success else c.primary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
        }
        if (totalCount > 0) {
            NotoProgressBar(progress = doneCount.toFloat() / totalCount.toFloat(), color = if (doneCount == totalCount) c.success else c.primary, height = 5.dp)
        }
        for (sub in detail.subtasks) {
            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth()) {
                Box(
                    modifier = Modifier.size(44.dp).clip(CircleShape).clickable { onToggleSubtask(sub.id) },
                    contentAlignment = Alignment.Center,
                ) {
                    Box(
                        modifier = Modifier
                            .size(20.dp)
                            .clip(RoundedCornerShape(6.dp))
                            .background(if (sub.completed) c.primary else Color.Transparent)
                            .border(2.dp, if (sub.completed) c.primary else c.textMuted, RoundedCornerShape(6.dp)),
                        contentAlignment = Alignment.Center,
                    ) {
                        if (sub.completed) Icon(Icons.Rounded.Check, contentDescription = s.completedSection, tint = c.onPrimary, modifier = Modifier.size(13.dp))
                    }
                }
                Text(
                    text = sub.title,
                    color = if (sub.completed) c.textMuted else c.textPrimary,
                    fontSize = 13.sp,
                    textDecoration = if (sub.completed) TextDecoration.LineThrough else TextDecoration.None,
                    modifier = Modifier.weight(1f).clickable { onStartRename(sub) },
                )
                IconButton(onClick = { onStartRename(sub) }) {
                    Icon(Icons.Rounded.Edit, contentDescription = s.edit, tint = c.textMuted)
                }
                IconButton(onClick = { onStartDelete(sub) }) {
                    Icon(Icons.Rounded.Delete, contentDescription = s.delete, tint = c.destructive)
                }
            }
        }
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            NotoInputField(newSubtask, { newSubtask = it }, s.addSubtaskHint, modifier = Modifier.weight(1f))
            IconButton(onClick = {
                if (newSubtask.isNotBlank()) {
                    onAddSubtask(newSubtask.trim())
                    newSubtask = ""
                }
            }) { Icon(Icons.Rounded.Add, contentDescription = s.create, tint = c.primary) }
        }
    }
}

@Composable
internal fun TaskDetailDialogs(
    detail: TaskDetailDto,
    confirmDelete: Boolean,
    renamingSubtask: SubtaskDto?,
    deletingSubtask: SubtaskDto?,
    onRenameSubtask: (String, String) -> Unit,
    onDeleteSubtask: (String) -> Unit,
    onDeleteTask: (Boolean) -> Unit,
    onDismissDeleteTask: () -> Unit,
    onDismissSubtaskDialogs: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    renamingSubtask?.let { sub ->
        var editText by remember(sub.id) { mutableStateOf(sub.title) }
        AlertDialog(
            onDismissRequest = onDismissSubtaskDialogs,
            containerColor = c.surface,
            title = { Text(s.edit, color = c.textPrimary, fontWeight = FontWeight.SemiBold) },
            text = { NotoInputField(editText, { editText = it }, s.subtasksLabel) },
            confirmButton = {
                TextButton(onClick = { if (editText.isNotBlank()) onRenameSubtask(sub.id, editText.trim()); onDismissSubtaskDialogs() }) {
                    Text(s.save, color = c.primary, fontWeight = FontWeight.SemiBold)
                }
            },
            dismissButton = { TextButton(onClick = onDismissSubtaskDialogs) { Text(s.cancel, color = c.textMuted) } },
        )
    }
    deletingSubtask?.let { sub ->
        NotoConfirmDialog(
            title = s.confirmDeleteTitle, message = sub.title, confirmText = s.delete, cancelText = s.cancel,
            onConfirm = { onDeleteSubtask(sub.id); onDismissSubtaskDialogs() }, onDismiss = onDismissSubtaskDialogs,
        )
    }
    if (confirmDelete) {
        if (!detail.repeatConfigJson.isNullOrBlank()) {
            AlertDialog(
                onDismissRequest = onDismissDeleteTask,
                containerColor = c.surface,
                title = { Text(s.confirmDeleteTitle, color = c.textPrimary, fontWeight = FontWeight.SemiBold) },
                text = { Text(detail.title, color = c.textMuted, fontSize = 14.sp) },
                confirmButton = {
                    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        TextButton(onClick = { onDismissDeleteTask(); onDeleteTask(false) }) { Text(s.deleteSingleOccurrence, color = c.destructive, fontWeight = FontWeight.SemiBold) }
                        TextButton(onClick = { onDismissDeleteTask(); onDeleteTask(true) }) { Text(s.deleteEntireSeries, color = c.destructive, fontWeight = FontWeight.Bold) }
                    }
                },
                dismissButton = { TextButton(onClick = onDismissDeleteTask) { Text(s.cancel, color = c.textMuted) } },
            )
        } else {
            NotoConfirmDialog(
                title = s.confirmDeleteTitle, message = s.confirmDeleteTaskMsg, confirmText = s.delete, cancelText = s.cancel,
                onConfirm = { onDismissDeleteTask(); onDeleteTask(false) }, onDismiss = onDismissDeleteTask,
            )
        }
    }
}
