package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Archive
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.DoNotDisturbOn
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Unarchive
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.ui.components.NotoConfirmDialog
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.core.ui.theme.parseHexColor
import uniffi.notoplus_mobile_ffi.HabitDetailDto
import java.util.Calendar

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun HabitDetailSheet(
    detail: HabitDetailDto,
    selectedDateMs: Long,
    dateFormat: AppDateFormat,
    onToggleCheckin: (Long) -> Unit,
    onToggleSkip: (Long) -> Unit,
    onSaveNote: (String) -> Unit,
    onEdit: () -> Unit,
    onToggleArchive: () -> Unit,
    onDelete: () -> Unit,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val row = detail.row
    val accent = parseHexColor(row.color, c.primary)
    var noteDraft by remember(row.id, row.dateYmd, row.note) { mutableStateOf(row.note.orEmpty()) }
    var showDeleteConfirm by remember { mutableStateOf(false) }
    val initCal = remember(selectedDateMs) { Calendar.getInstance().apply { timeInMillis = selectedDateMs } }
    var calYear by remember(row.id) { mutableIntStateOf(initCal.get(Calendar.YEAR)) }
    var calMonth by remember(row.id) { mutableIntStateOf(initCal.get(Calendar.MONTH)) }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        containerColor = c.popover,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(start = 18.dp, end = 18.dp, bottom = 28.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Box(
                    modifier = Modifier.size(36.dp).clip(RoundedCornerShape(10.dp)).background(accent.copy(alpha = 0.15f)),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(habitIconVector(row.icon), contentDescription = null, tint = accent, modifier = Modifier.size(20.dp))
                }
                Column(Modifier.weight(1f)) {
                    Text(row.name, color = c.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    if (!row.description.isNullOrBlank()) {
                        Text(row.description.orEmpty(), color = c.textMuted, fontSize = 13.sp, maxLines = 2, overflow = TextOverflow.Ellipsis)
                    }
                }
                IconButton(onClick = onEdit, modifier = Modifier.size(36.dp)) {
                    Icon(Icons.Rounded.Edit, contentDescription = s.edit, tint = c.textMuted, modifier = Modifier.size(19.dp))
                }
                IconButton(onClick = onToggleArchive, modifier = Modifier.size(36.dp)) {
                    Icon(
                        if (row.archived) Icons.Rounded.Unarchive else Icons.Rounded.Archive,
                        contentDescription = if (row.archived) s.habitUnarchive else s.habitArchive,
                        tint = c.textMuted,
                        modifier = Modifier.size(19.dp),
                    )
                }
                IconButton(onClick = { showDeleteConfirm = true }, modifier = Modifier.size(36.dp)) {
                    Icon(Icons.Rounded.DeleteOutline, contentDescription = s.delete, tint = c.destructive, modifier = Modifier.size(19.dp))
                }
            }

            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                HabitKpiTile(s.habitStreakCurrent, "${row.currentStreak}", c.warning, Modifier.weight(1f))
                HabitKpiTile(s.habitStreakBest, "${row.bestStreak}", accent, Modifier.weight(1f))
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                HabitKpiTile(s.habitRate30d, "${row.completionRate30d}%", c.success, Modifier.weight(1f))
                HabitKpiTile(s.habitTotalDone, "${row.totalCompletions}", c.textPrimary, Modifier.weight(1f))
            }

            HabitMonthCalendarGrid(
                year = calYear,
                monthZeroBased = calMonth,
                weekdays = s.weekdaysShort,
                completedDates = detail.completedDatesYmd.toSet(),
                skippedDates = detail.skippedDatesYmd.toSet(),
                accent = accent,
                onShiftMonth = { delta ->
                    val next = Calendar.getInstance().apply {
                        set(calYear, calMonth, 1)
                        add(Calendar.MONTH, delta)
                    }
                    calYear = next.get(Calendar.YEAR)
                    calMonth = next.get(Calendar.MONTH)
                },
                onToggleDayMs = onToggleCheckin,
            )

            HabitHeatmapSection(title = s.habitHeatmapTitle, cells = detail.heatmap, accent = accent)

            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text(TaskDateHelpers.formatDate(selectedDateMs, dateFormat), color = c.textPrimary, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                    NotoSecondaryButton(
                        text = if (row.isSkipped) s.habitUnskipDay else s.habitSkipDay,
                        icon = Icons.Rounded.DoNotDisturbOn,
                        onClick = { onToggleSkip(selectedDateMs) },
                    )
                }
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                    NotoInputField(value = noteDraft, onValueChange = { noteDraft = it }, placeholder = s.habitNoteHint, modifier = Modifier.weight(1f))
                    Box(
                        modifier = Modifier.size(44.dp).clip(RoundedCornerShape(10.dp)).background(c.primary).clickable { onSaveNote(noteDraft) },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(Icons.Rounded.Check, contentDescription = s.save, tint = c.onPrimary, modifier = Modifier.size(20.dp))
                    }
                }
            }
        }
    }

    if (showDeleteConfirm) {
        NotoConfirmDialog(
            title = row.name,
            message = s.habitDeleteConfirmMsg,
            confirmText = s.delete,
            cancelText = s.cancel,
            isDestructive = true,
            onConfirm = {
                showDeleteConfirm = false
                onDelete()
            },
            onDismiss = { showDeleteConfirm = false },
        )
    }
}

@Composable
private fun HabitKpiTile(label: String, value: String, accent: Color, modifier: Modifier) {
    val c = NotoThemeTokens.colors
    Column(
        modifier = modifier.clip(RoundedCornerShape(12.dp)).background(c.surfaceSecondary).padding(horizontal = 12.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        Text(value, color = accent, fontSize = 19.sp, fontWeight = FontWeight.Bold)
        Text(label, color = c.textMuted, fontSize = 11.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}
