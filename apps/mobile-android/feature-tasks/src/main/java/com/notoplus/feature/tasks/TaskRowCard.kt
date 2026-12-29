package com.notoplus.feature.tasks

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Alarm
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.Checklist
import androidx.compose.material.icons.rounded.HourglassEmpty
import androidx.compose.material.icons.rounded.Notifications
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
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
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoExtendedColors
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.core.ui.theme.parseHexColor
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.SubtaskDto
import uniffi.notoplus_mobile_ffi.TagDto
import uniffi.notoplus_mobile_ffi.TaskRowDto

internal fun priorityToneColor(priority: MobilePriority, c: NotoExtendedColors): Color = when (priority) {
    MobilePriority.URGENT -> c.priorityUrgent
    MobilePriority.HIGH -> c.priorityHigh
    MobilePriority.MEDIUM -> c.priorityMedium
    MobilePriority.LOW -> c.priorityLow
    MobilePriority.NONE -> c.priorityNone
}

@OptIn(ExperimentalFoundationApi::class, ExperimentalLayoutApi::class)
@Composable
fun TaskRowCard(
    row: TaskRowDto,
    tagColorMap: Map<String, Color>,
    expandedSubtasks: List<SubtaskDto>?,
    isSelected: Boolean,
    selectionActive: Boolean,
    onToggle: () -> Unit,
    onClick: () -> Unit,
    onLongClick: () -> Unit,
    onToggleExpandSubtasks: () -> Unit,
    onToggleSubtask: (String) -> Unit,
    modifier: Modifier = Modifier,
    showDescriptions: Boolean = true,
    showTags: Boolean = true,
    showProjects: Boolean = true,
    showDateLabel: Boolean = false,
    showDivider: Boolean = true,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val isDone = row.completed || row.cancelled
    val prioColor = priorityToneColor(row.priority, c)
    val checkBorder = when {
        isSelected -> c.primary
        isDone -> c.textMuted
        row.priority == MobilePriority.NONE -> c.textMuted.copy(alpha = 0.5f)
        else -> prioColor
    }
    val checkFill = when {
        isSelected -> c.primary
        row.completed -> c.textMuted
        else -> Color.Transparent
    }
    val scheduleText = when {
        showDateLabel || row.dateLabel.contains("→") -> listOf(row.dateLabel, row.timeLabel).filter { it.isNotBlank() }.joinToString(" · ")
        else -> row.timeLabel
    }
    val titleDecoration = if (isDone) TextDecoration.LineThrough else TextDecoration.None

    Column(
        modifier = modifier
            .fillMaxWidth()
            .background(if (isSelected) c.primarySoft else Color.Transparent)
            .alpha(if (isDone && !isSelected) 0.6f else 1f),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .combinedClickable(
                    onClick = { if (selectionActive) onLongClick() else onClick() },
                    onLongClick = onLongClick,
                )
                .padding(start = 4.dp, end = 16.dp, top = 4.dp, bottom = 10.dp),
            verticalAlignment = Alignment.Top,
            horizontalArrangement = Arrangement.spacedBy(2.dp),
        ) {
            Box(
                modifier = Modifier
                    .size(44.dp)
                    .clip(CircleShape)
                    .clickable(onClick = { if (selectionActive) onLongClick() else onToggle() }),
                contentAlignment = Alignment.Center,
            ) {
                Box(
                    modifier = Modifier
                        .size(20.dp)
                        .clip(RoundedCornerShape(6.dp))
                        .background(checkFill)
                        .border(2.dp, checkBorder, RoundedCornerShape(6.dp)),
                    contentAlignment = Alignment.Center,
                ) {
                    if (row.completed || isSelected) {
                        Icon(Icons.Rounded.Check, contentDescription = s.completedSection, tint = c.onPrimary, modifier = Modifier.size(14.dp))
                    }
                }
            }

            Column(
                modifier = Modifier.weight(1f).padding(top = 8.dp),
                verticalArrangement = Arrangement.spacedBy(5.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.Top,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Text(
                        text = row.title,
                        color = if (isDone) c.textMuted else c.textPrimary,
                        fontSize = 15.sp,
                        lineHeight = 22.sp,
                        fontWeight = if (isDone) FontWeight.Normal else FontWeight.Medium,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                        textDecoration = titleDecoration,
                        modifier = Modifier.weight(1f),
                    )
                    if (scheduleText.isNotBlank()) {
                        Text(
                            text = scheduleText,
                            color = if (row.isOverdue && !isDone) c.destructive else c.primary,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.Medium,
                            maxLines = 1,
                        )
                    }
                }

                if (showDescriptions && !row.description.isNullOrBlank()) {
                    Text(
                        text = row.description.orEmpty(),
                        color = c.textMuted,
                        fontSize = 13.sp,
                        lineHeight = 18.sp,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                    )
                }

                val hasMeta = (row.durationMinutes ?: 0L) > 0L || row.hasRepeat || row.hasAlarm ||
                    row.hasReminder || row.subtaskSummary.isNotBlank() ||
                    (showProjects && row.projectName.isNotBlank()) ||
                    (showTags && row.tags.isNotEmpty()) || row.isVirtual || row.cancelled
                if (hasMeta) {
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                        verticalArrangement = Arrangement.spacedBy(5.dp),
                    ) {
                        if (row.isVirtual) NotoBadge(s.recurringUpcomingBadge, c.info)
                        if (row.cancelled) NotoBadge(s.wontDo, c.warning)
                        row.durationMinutes?.takeIf { it > 0L }?.let { dur ->
                            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                                Icon(Icons.Rounded.HourglassEmpty, contentDescription = s.durationLabel, tint = c.textMuted, modifier = Modifier.size(14.dp))
                                Text(TaskDateHelpers.formatDurationHuman(dur), color = c.textMuted, fontSize = 12.sp)
                            }
                        }
                        if (row.hasRepeat) {
                            Icon(Icons.Rounded.Repeat, contentDescription = s.repeatLabel, tint = c.primary, modifier = Modifier.size(15.dp))
                        }
                        if (row.hasAlarm) {
                            Icon(Icons.Rounded.Alarm, contentDescription = s.alarmBadge, tint = c.warning, modifier = Modifier.size(15.dp))
                        } else if (row.hasReminder) {
                            Icon(Icons.Rounded.Notifications, contentDescription = s.remindersLabel, tint = c.warning, modifier = Modifier.size(15.dp))
                        }
                        if (row.subtaskSummary.isNotBlank()) {
                            Row(
                                modifier = Modifier
                                    .clip(RoundedCornerShape(6.dp))
                                    .clickable(onClick = onToggleExpandSubtasks)
                                    .padding(horizontal = 2.dp, vertical = 1.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(4.dp),
                            ) {
                                Icon(Icons.Rounded.Checklist, contentDescription = s.subtasksLabel, tint = c.textMuted, modifier = Modifier.size(14.dp))
                                Text(row.subtaskSummary, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.Medium)
                            }
                        }
                        if (showProjects && row.projectName.isNotBlank()) {
                            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                                Box(Modifier.size(8.dp).clip(CircleShape).background(parseHexColor(row.projectColor, c.primary)))
                                Text(row.projectName, color = c.textMuted, fontSize = 12.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            }
                        }
                        if (showTags) {
                            for (tag in row.tags.take(4)) {
                                val tagColor = tagColorMap[tag.lowercase()] ?: c.primary
                                Row(
                                    modifier = Modifier
                                        .clip(RoundedCornerShape(8.dp))
                                        .background(c.surfaceSecondary)
                                        .padding(horizontal = 8.dp, vertical = 2.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                                ) {
                                    Box(Modifier.size(6.dp).clip(CircleShape).background(tagColor))
                                    Text("#$tag", color = c.textMuted, fontSize = 12.sp, maxLines = 1)
                                }
                            }
                            if (row.tags.size > 4) {
                                NotoBadge("+${row.tags.size - 4}", c.textMuted)
                            }
                        }
                    }
                }

                if (!expandedSubtasks.isNullOrEmpty()) {
                    Column(
                        modifier = Modifier.fillMaxWidth().padding(top = 4.dp),
                        verticalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        for (sub in expandedSubtasks.take(6)) {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(RoundedCornerShape(6.dp))
                                    .clickable { onToggleSubtask(sub.id) }
                                    .padding(vertical = 3.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(16.dp)
                                        .clip(RoundedCornerShape(5.dp))
                                        .background(if (sub.completed) c.textMuted else Color.Transparent)
                                        .border(1.5.dp, if (sub.completed) c.textMuted else c.border, RoundedCornerShape(5.dp)),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    if (sub.completed) {
                                        Icon(Icons.Rounded.Check, contentDescription = null, tint = c.onPrimary, modifier = Modifier.size(11.dp))
                                    }
                                }
                                Spacer(Modifier.width(8.dp))
                                Text(
                                    text = sub.title,
                                    color = if (sub.completed) c.textMuted else c.textPrimary,
                                    fontSize = 13.sp,
                                    textDecoration = if (sub.completed) TextDecoration.LineThrough else TextDecoration.None,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                        }
                    }
                }
            }
            if (row.attachments.isNotEmpty()) {
                TaskRowAttachmentTrail(attachments = row.attachments)
            }
        }
        if (showDivider) NotoDivider(inset = 16.dp)
    }
}

internal fun buildTagColorMap(tags: List<TagDto>, fallback: Color): Map<String, Color> =
    tags.associate { it.name.lowercase() to parseHexColor(it.color, fallback) }
