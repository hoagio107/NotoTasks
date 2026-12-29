package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Block
import androidx.compose.material.icons.rounded.CalendarMonth
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.DateRange
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.EventRepeat
import androidx.compose.material.icons.rounded.NightsStay
import androidx.compose.material.icons.rounded.Today
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material.icons.rounded.WorkOutline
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
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoProgressBar
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.SubtaskDto
import uniffi.notoplus_mobile_ffi.TaskDetailDto
import java.util.Calendar

@Composable
internal fun TaskRepeatPickerPanel(
    repeatConfigJson: String?,
    repeatSummary: String,
    locale: AppLocale,
    dateFormat: AppDateFormat,
    onSetRepeatJson: (String?) -> Unit,
    onSplit: (() -> Unit)? = null,
    anchorDateMs: Long? = null,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var customOpen by remember { mutableStateOf(false) }
    val activeKey = remember(repeatConfigJson) { TaskDateHelpers.detectRepeatPresetKey(repeatConfigJson) }
    val interval = remember(repeatConfigJson) { TaskDateHelpers.extractRepeatInterval(repeatConfigJson) }
    val anchorCal = remember(anchorDateMs) { Calendar.getInstance().apply { timeInMillis = anchorDateMs ?: TaskDateHelpers.localMidnightMs() } }
    val wdIdx = when (val dow = anchorCal.get(Calendar.DAY_OF_WEEK)) { Calendar.SUNDAY -> 6; else -> dow - Calendar.MONDAY }
    val wdStr = s.weekdaysShort.getOrElse(wdIdx) { "" }
    val dayOfMonth = anchorCal.get(Calendar.DAY_OF_MONTH)
    val monthNum = anchorCal.get(Calendar.MONTH) + 1
    val presets = listOf(
        Triple(TaskDateHelpers.REPEAT_OFF, s.repeatOff, Icons.Rounded.Block),
        Triple(TaskDateHelpers.REPEAT_DAILY, s.repeatDaily, Icons.Rounded.Today),
        Triple(TaskDateHelpers.REPEAT_WEEKLY, "${s.repeatWeekly} ($wdStr)", Icons.Rounded.DateRange),
        Triple(TaskDateHelpers.REPEAT_MONTHLY, "${s.repeatMonthly} ($dayOfMonth)", Icons.Rounded.CalendarMonth),
        Triple(TaskDateHelpers.REPEAT_YEARLY, "${s.repeatYearly} ($dayOfMonth/$monthNum)", Icons.Rounded.EventRepeat),
        Triple(TaskDateHelpers.REPEAT_WEEKDAYS, s.repeatWeekdays, Icons.Rounded.WorkOutline),
        Triple(TaskDateHelpers.REPEAT_LUNAR_MONTHLY, s.repeatLunarMonthly, Icons.Rounded.NightsStay),
        Triple(TaskDateHelpers.REPEAT_LUNAR_YEARLY, s.repeatLunarYearly, Icons.Rounded.NightsStay),
    )

    Column(modifier = Modifier.fillMaxWidth()) {
        if (repeatSummary.isNotBlank()) {
            Box(Modifier.padding(horizontal = 16.dp, vertical = 6.dp)) { NotoBadge(repeatSummary, c.primary) }
        }
        presets.forEachIndexed { idx, (key, label, icon) ->
            if (idx > 0) NotoDivider()
            val selected = activeKey == key
            NotoListItem(
                title = label,
                leadingIcon = icon,
                leadingTint = if (selected) c.primary else c.textMuted,
                selected = selected,
                onClick = { onSetRepeatJson(TaskDateHelpers.buildRepeatConfigJson(key, if (selected) interval else 1)) },
            )
        }
        NotoDivider()
        NotoListItem(
            title = s.repeatCustomLabel,
            leadingIcon = Icons.Rounded.Tune,
            leadingTint = if (activeKey == TaskDateHelpers.REPEAT_CUSTOM) c.primary else c.textMuted,
            selected = activeKey == TaskDateHelpers.REPEAT_CUSTOM,
            hasChevron = true,
            onClick = { customOpen = true },
        )
        if (activeKey != TaskDateHelpers.REPEAT_OFF && activeKey != TaskDateHelpers.REPEAT_WEEKDAYS && activeKey != TaskDateHelpers.REPEAT_CUSTOM) {
            NotoDivider(inset = 0.dp)
            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = 16.dp, vertical = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                Text("${s.repeatIntervalLabel}:", color = c.textMuted, fontSize = 13.sp)
                for (n in listOf(1, 2, 3, 4, 7)) NotoChip("${n}x", interval == n, { TaskDateHelpers.buildRepeatConfigJson(activeKey, n)?.let(onSetRepeatJson) })
            }
        }
        if (onSplit != null && !repeatConfigJson.isNullOrBlank()) {
            Box(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp)) { NotoSecondaryButton(s.repeatSplitOccurrence, onSplit, Modifier.fillMaxWidth()) }
        }
    }
    if (customOpen) {
        CustomRepeatSheet(repeatConfigJson, locale, dateFormat, { customOpen = false; onSetRepeatJson(it) }, { customOpen = false })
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
            containerColor = c.popover,
            titleContentColor = c.textPrimary,
            textContentColor = c.textMuted,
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
                containerColor = c.popover,
                titleContentColor = c.textPrimary,
                textContentColor = c.textMuted,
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
