package com.notoplus.feature.tasks

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Label
import androidx.compose.material.icons.rounded.Alarm
import androidx.compose.material.icons.rounded.CalendarMonth
import androidx.compose.material.icons.rounded.Checklist
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Flag
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.HourglassEmpty
import androidx.compose.material.icons.rounded.Inbox
import androidx.compose.material.icons.rounded.Notifications
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.dp
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoFullScreenModal
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoSectionHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.core.ui.theme.parseHexColor
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.ProjectDto
import uniffi.notoplus_mobile_ffi.ProjectSectionDto
import uniffi.notoplus_mobile_ffi.ReminderDto
import uniffi.notoplus_mobile_ffi.TagDto

internal data class QuickAddModalCallbacks(
    val onSetDates: (Long?, Long?) -> Unit,
    val onSetTime: (Long, Boolean) -> Unit,
    val onSetDuration: (Long?) -> Unit,
    val onSetPriority: (MobilePriority) -> Unit,
    val onSetReminders: (List<ReminderDto>) -> Unit,
    val onSetTags: (List<String>) -> Unit,
    val onSetRepeat: (String?) -> Unit,
    val onSetProject: (String?) -> Unit,
    val onClearActive: () -> Unit,
)

@Composable
internal fun QuickAddOptionModal(
    section: TaskFormSection,
    draft: QuickAddDraftState,
    projects: List<ProjectDto>,
    allTags: List<TagDto>,
    locale: AppLocale,
    dateFormat: AppDateFormat,
    callbacks: QuickAddModalCallbacks,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    BackHandler(onBack = onDismiss)

    val (title, icon, tint, canClear) = when (section) {
        TaskFormSection.DATE -> ModalHeaderMeta(s.scheduleDateLabel, Icons.Rounded.CalendarMonth, c.primary, draft.scheduledDateMs != null)
        TaskFormSection.TIME -> ModalHeaderMeta(s.timeLabel, Icons.Rounded.Schedule, c.primary, draft.hasTime)
        TaskFormSection.DURATION -> ModalHeaderMeta(s.durationLabel, Icons.Rounded.HourglassEmpty, c.primary, (draft.durationMinutes ?: 0L) > 0L)
        TaskFormSection.REPEAT -> ModalHeaderMeta(s.repeatLabel, Icons.Rounded.Repeat, c.primary, !draft.repeatConfigJson.isNullOrBlank())
        TaskFormSection.REMINDERS -> ModalHeaderMeta(
            s.remindersLabel,
            if (draft.reminders.any { it.isAlarm }) Icons.Rounded.Alarm else Icons.Rounded.Notifications,
            if (draft.reminders.any { it.isAlarm }) c.warning else c.primary,
            draft.reminders.isNotEmpty(),
        )
        TaskFormSection.PROJECT -> ModalHeaderMeta(s.formSelectProject, Icons.Rounded.Folder, c.primary, draft.projectId != null)
        TaskFormSection.PRIORITY -> ModalHeaderMeta(
            s.formSetPriority,
            Icons.Rounded.Flag,
            if (draft.priority != MobilePriority.NONE) priorityToneColor(draft.priority, c) else c.primary,
            draft.priority != MobilePriority.NONE,
        )
        TaskFormSection.TAGS -> ModalHeaderMeta(s.formAddTags, Icons.AutoMirrored.Rounded.Label, c.primary, draft.tags.isNotEmpty())
        TaskFormSection.SUBTASKS -> ModalHeaderMeta(s.subtasksLabel, Icons.Rounded.Checklist, c.primary, draft.draftSubtasks.isNotEmpty())
    }

    val initialDraft = remember(section) { draft }
    fun cancelAndRevert() {
        when (section) {
            TaskFormSection.DATE -> callbacks.onSetDates(initialDraft.scheduledDateMs, initialDraft.dueDateMs)
            TaskFormSection.TIME -> {
                val base = initialDraft.scheduledDateMs ?: initialDraft.dueDateMs
                if (base != null) callbacks.onSetTime(base, initialDraft.hasTime) else callbacks.onClearActive()
            }
            TaskFormSection.DURATION -> callbacks.onSetDuration(initialDraft.durationMinutes)
            TaskFormSection.REPEAT -> callbacks.onSetRepeat(initialDraft.repeatConfigJson)
            TaskFormSection.REMINDERS -> callbacks.onSetReminders(initialDraft.reminders)
            TaskFormSection.PROJECT -> callbacks.onSetProject(initialDraft.projectId)
            TaskFormSection.PRIORITY -> callbacks.onSetPriority(initialDraft.priority)
            TaskFormSection.TAGS -> callbacks.onSetTags(initialDraft.tags)
            TaskFormSection.SUBTASKS -> Unit
        }
        onDismiss()
    }

    val isFullBleed = section in setOf(TaskFormSection.PROJECT, TaskFormSection.PRIORITY, TaskFormSection.REPEAT, TaskFormSection.TAGS, TaskFormSection.REMINDERS)
    NotoFullScreenModal(
        title = title,
        leadingIcon = icon,
        leadingTint = tint,
        onDismiss = ::cancelAndRevert,
        onConfirm = onDismiss,
        confirmDesc = s.confirm,
        contentPadding = if (isFullBleed) PaddingValues(vertical = 6.dp) else PaddingValues(horizontal = 18.dp, vertical = 16.dp),
        verticalSpacing = if (isFullBleed) 0.dp else 14.dp,
        trailingActions = if (canClear) {
            {
                NotoActionIconBtn(
                    icon = Icons.Rounded.DeleteOutline,
                    contentDescription = s.clear,
                    tone = c.destructive,
                    onClick = { callbacks.onClearActive() },
                )
            }
        } else {
            null
        },
    ) {
        when (section) {
            TaskFormSection.DATE -> TaskDatePickerPanel(draft.scheduledDateMs, draft.dueDateMs, draft.hasTime, dateFormat, callbacks.onSetDates)
            TaskFormSection.TIME -> TaskTimePickerPanel(draft.scheduledDateMs, draft.hasTime, callbacks.onSetTime)
            TaskFormSection.DURATION -> TaskDurationPickerPanel(draft.durationMinutes, callbacks.onSetDuration)
            TaskFormSection.REPEAT -> TaskRepeatPickerPanel(draft.repeatConfigJson, draft.repeatSummary, locale, dateFormat, callbacks.onSetRepeat, anchorDateMs = draft.scheduledDateMs ?: draft.dueDateMs)
            TaskFormSection.REMINDERS -> TaskRemindersPickerPanel("qa_modal", draft.reminders, draft.hasTime, callbacks.onSetReminders)
            TaskFormSection.PROJECT -> FullScreenProjectPicker(draft.projectId, projects) { pid -> callbacks.onSetProject(pid); onDismiss() }
            TaskFormSection.PRIORITY -> FullScreenPriorityPicker(draft.priority) { prio -> callbacks.onSetPriority(prio); onDismiss() }
            TaskFormSection.TAGS -> TaskTagsPickerPanel("qa_tags_modal", draft.tags, allTags, callbacks.onSetTags)
            TaskFormSection.SUBTASKS -> Unit
        }
    }
}

internal data class ModalHeaderMeta(
    val title: String,
    val icon: ImageVector,
    val tint: Color,
    val canClear: Boolean,
)

@Composable
internal fun FullScreenProjectPicker(
    selectedProjectId: String?,
    projects: List<ProjectDto>,
    selectedSectionId: String? = null,
    projectSections: List<ProjectSectionDto> = emptyList(),
    onSelectSection: ((String?) -> Unit)? = null,
    onSelect: (String?) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var query by remember { mutableStateOf("") }
    val qLow = query.trim().lowercase()
    val visible = remember(projects, selectedProjectId, qLow) {
        projects.filter { (!it.isArchived || it.id == selectedProjectId) && (qLow.isEmpty() || it.name.lowercase().contains(qLow)) }
    }
    Column(modifier = Modifier.fillMaxWidth()) {
        Box(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp)) {
            NotoInputField(
                value = query,
                onValueChange = { query = it },
                placeholder = s.pickerSearchProjectsHint,
                showClearButton = true,
                leadingIcon = { Icon(Icons.Rounded.Search, contentDescription = null, tint = c.textMuted, modifier = Modifier.size(18.dp)) },
            )
        }
        NotoListItem(
            title = s.tabInbox,
            leadingIcon = Icons.Rounded.Inbox,
            leadingTint = if (selectedProjectId == null) c.primary else c.textMuted,
            selected = selectedProjectId == null,
            onClick = { onSelect(null) },
        )
        for (proj in visible) {
            NotoDivider()
            val col = parseHexColor(proj.colorHex, c.primary)
            NotoListItem(
                title = proj.name,
                leadingIcon = projectIconVector(proj.icon),
                leadingTint = col,
                selected = selectedProjectId == proj.id,
                onClick = { onSelect(proj.id) },
            )
        }
        if (selectedProjectId != null && projectSections.isNotEmpty() && onSelectSection != null) {
            NotoDivider(inset = 0.dp)
            Box(Modifier.padding(horizontal = 16.dp, vertical = 6.dp)) { NotoSectionHeader(title = s.sectionLabel) }
            NotoListItem(s.sectionUnassigned, selected = selectedSectionId == null, onClick = { onSelectSection(null) })
            for (sec in projectSections) {
                NotoDivider()
                NotoListItem(sec.name, selected = selectedSectionId == sec.id, onClick = { onSelectSection(sec.id) })
            }
        }
    }
}

@Composable
internal fun FullScreenPriorityPicker(
    selected: MobilePriority,
    onSelect: (MobilePriority) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val ordered = listOf(MobilePriority.URGENT, MobilePriority.HIGH, MobilePriority.MEDIUM, MobilePriority.LOW, MobilePriority.NONE)
    Column(modifier = Modifier.fillMaxWidth()) {
        ordered.forEachIndexed { idx, p ->
            if (idx > 0) NotoDivider()
            NotoListItem(
                title = TaskDateHelpers.priorityLabel(p, s),
                leadingIcon = Icons.Rounded.Flag,
                leadingTint = priorityToneColor(p, c),
                selected = selected == p,
                onClick = { onSelect(p) },
            )
        }
    }
}
