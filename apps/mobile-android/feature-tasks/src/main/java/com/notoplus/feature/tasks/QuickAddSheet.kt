package com.notoplus.feature.tasks

import android.content.Intent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.RotateLeft
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoFooterSquareIconBtn
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoModalActionFooter
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.widget.QuickVoiceActivity
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.ReminderDto
import uniffi.notoplus_mobile_ffi.TaskCreateInputDto
import uniffi.notoplus_mobile_ffi.formatRepeatSummaryFromJson

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun QuickAddSheet(
    state: TasksUiState,
    onTextChanged: (String) -> Unit,
    onSubmitNatural: (String, Long?) -> Unit,
    onSubmitStructured: (TaskCreateInputDto, List<String>) -> Unit,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val focusRequester = remember { FocusRequester() }
    val defaultDateMs = remember(state.activeTab, state.selectedDateMs, state.quickAddDefaultDateMs, state.quickAddForceInbox) {
        when {
            state.quickAddForceInbox || state.activeTab == TasksTab.INBOX -> null
            state.quickAddDefaultDateMs != null -> TaskDateHelpers.localMidnightMs(state.quickAddDefaultDateMs)
            else -> state.selectedDateMs
        }
    }

    var title by remember { mutableStateOf("") }
    var description by remember { mutableStateOf("") }
    var scheduledDateMs by remember { mutableStateOf(defaultDateMs) }
    var dueDateMs by remember { mutableStateOf(defaultDateMs) }
    var hasTime by remember { mutableStateOf(false) }
    var durationMinutes by remember { mutableStateOf<Long?>(null) }
    var priority by remember(state.quickAddDefaultPriority) { mutableStateOf(state.quickAddDefaultPriority) }
    var reminders by remember { mutableStateOf<List<ReminderDto>>(emptyList()) }
    var tags by remember { mutableStateOf<List<String>>(emptyList()) }
    var draftSubtasks by remember { mutableStateOf<List<String>>(emptyList()) }
    var newDraftSubtask by remember { mutableStateOf("") }
    var repeatConfigJson by remember { mutableStateOf<String?>(null) }
    var projectId by remember { mutableStateOf(state.selectedProjectId) }
    var activeSection by remember { mutableStateOf<TaskFormSection?>(null) }

    val selectedProj = remember(state.projects, projectId) { state.projects.firstOrNull { it.id == projectId } }
    val repeatSummary = remember(repeatConfigJson, state.locale) {
        val loc = if (state.locale == AppLocale.EN) "en" else "vi"
        repeatConfigJson?.let { formatRepeatSummaryFromJson(it, loc) }.orEmpty()
    }
    val hasExplicitFields = description.isNotBlank() || hasTime || durationMinutes != null ||
        priority != MobilePriority.NONE || reminders.isNotEmpty() || tags.isNotEmpty() || draftSubtasks.isNotEmpty() ||
        repeatConfigJson != null || projectId != null || scheduledDateMs != defaultDateMs || dueDateMs != scheduledDateMs
    val hasResettable = title.isNotBlank() || hasExplicitFields

    LaunchedEffect(Unit) { runCatching { focusRequester.requestFocus() } }

    fun resetForm() {
        title = ""; description = ""; scheduledDateMs = null; dueDateMs = null; hasTime = false
        durationMinutes = null; priority = MobilePriority.NONE; reminders = emptyList()
        tags = emptyList(); draftSubtasks = emptyList(); newDraftSubtask = ""; repeatConfigJson = null
        projectId = null; activeSection = null; onTextChanged("")
    }

    fun submitCurrent() {
        val trimmed = title.trim()
        if (trimmed.isEmpty()) return
        val preview = state.quickAddPreview
        if (!hasExplicitFields) {
            onSubmitNatural(trimmed, scheduledDateMs)
            return
        }
        val effSched = scheduledDateMs ?: preview?.scheduledDateMs
        val effDue = dueDateMs ?: effSched
        val effHasTime = hasTime || (preview?.hasTime == true && scheduledDateMs == null)
        val pendingSub = newDraftSubtask.trim().takeIf { it.isNotEmpty() }
        val allSubs = if (pendingSub != null) draftSubtasks + pendingSub else draftSubtasks
        onSubmitStructured(
            TaskCreateInputDto(
                title = preview?.title?.takeIf { it.isNotBlank() && !hasExplicitFields } ?: trimmed,
                description = description.trim().ifBlank { null },
                scheduledDateMs = if (reminders.isNotEmpty() && effSched == null) TaskDateHelpers.localMidnightMs() else effSched,
                dueDateMs = if (reminders.isNotEmpty() && effDue == null) TaskDateHelpers.localMidnightMs() else effDue,
                hasTime = effHasTime,
                durationMinutes = durationMinutes,
                priority = if (priority != MobilePriority.NONE) priority else (preview?.priority ?: MobilePriority.NONE),
                projectId = projectId ?: preview?.projectId,
                sectionId = null,
                tags = (tags + (preview?.tags ?: emptyList())).distinctBy { it.lowercase() },
                repeatConfigJson = repeatConfigJson ?: preview?.repeatConfigJson,
                reminders = reminders.ifEmpty { preview?.reminders ?: emptyList() },
            ),
            allSubs,
        )
    }

    fun toggleSection(sec: TaskFormSection) {
        activeSection = if (activeSection == sec) null else sec
    }

    ModalBottomSheet(onDismissRequest = onDismiss, containerColor = c.popover, shape = RoundedCornerShape(topStart = 24.dp, topEnd = 24.dp)) {
        Column(
            modifier = Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 18.dp).padding(bottom = 24.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                Text(s.quickAddTitle, color = c.textPrimary, fontSize = 17.sp, fontWeight = FontWeight.Bold)
                NotoActionIconBtn(Icons.Rounded.Mic, s.voiceInputLabel, tone = c.primary, containerColor = c.primarySoft, onClick = {
                    onDismiss(); context.startActivity(Intent(context, QuickVoiceActivity::class.java))
                })
            }

            BasicTextField(
                value = title,
                onValueChange = { title = it; onTextChanged(it) },
                textStyle = TextStyle(color = c.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.SemiBold),
                cursorBrush = SolidColor(c.primary),
                maxLines = 4,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = { submitCurrent() }),
                modifier = Modifier.fillMaxWidth().focusRequester(focusRequester),
                decorationBox = { inner ->
                    if (title.isEmpty()) Text(s.titlePlaceholder, color = c.textMuted, fontSize = 18.sp)
                    inner()
                },
            )

            BasicTextField(
                value = description,
                onValueChange = { description = it },
                textStyle = TextStyle(color = c.textPrimary, fontSize = 14.sp, lineHeight = 20.sp),
                cursorBrush = SolidColor(c.primary),
                maxLines = 4,
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(12.dp))
                    .background(c.muted.copy(alpha = 0.65f))
                    .padding(horizontal = 12.dp, vertical = 10.dp),
                decorationBox = { inner ->
                    if (description.isEmpty()) Text(s.descriptionPlaceholder, color = c.textMuted, fontSize = 14.sp)
                    inner()
                },
            )

            state.quickAddPreview?.takeIf { !hasExplicitFields }?.let { preview ->
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    preview.scheduledDateMs?.let { ms ->
                        val lbl = if (preview.hasTime) "${TaskDateHelpers.formatDate(ms, state.dateFormat)} ${TaskDateHelpers.formatTimeHm(ms)}" else TaskDateHelpers.formatDate(ms, state.dateFormat)
                        NotoBadge(lbl, c.info)
                    }
                    if (preview.isAlarm) NotoBadge(s.alarmBadge, c.warning)
                    if (preview.priority != MobilePriority.NONE) NotoBadge(TaskDateHelpers.priorityLabel(preview.priority, s), priorityToneColor(preview.priority, c))
                    preview.projectName?.let { NotoBadge("@$it", c.success) }
                    if (preview.repeatSummary.isNotBlank()) NotoBadge(preview.repeatSummary, c.primary)
                }
            }

            TaskFormActionBar(
                summary = TaskFormSummary(
                    scheduledDateMs = scheduledDateMs,
                    dueDateMs = dueDateMs,
                    hasTime = hasTime,
                    durationMinutes = durationMinutes,
                    priority = priority,
                    reminders = reminders,
                    tags = tags,
                    repeatSummary = repeatSummary,
                    subtasksCount = draftSubtasks.size,
                    projectName = selectedProj?.name,
                    projectColorHex = selectedProj?.colorHex,
                ),
                activeSection = activeSection,
                dateFormat = state.dateFormat,
                onSelectSection = { toggleSection(it) },
                clear = TaskFormClearHandlers(
                    onClearDate = { scheduledDateMs = null; dueDateMs = null; hasTime = false },
                    onClearTime = { hasTime = false; scheduledDateMs = scheduledDateMs?.let { TaskDateHelpers.localMidnightMs(it) }; dueDateMs = dueDateMs?.let { TaskDateHelpers.localMidnightMs(it) } },
                    onClearDuration = { durationMinutes = null },
                    onClearPriority = { priority = MobilePriority.NONE },
                    onClearReminders = { reminders = emptyList() },
                    onClearTags = { tags = emptyList() },
                    onClearRepeat = { repeatConfigJson = null },
                    onClearProject = { projectId = null },
                ),
            )

            when (activeSection) {
                TaskFormSection.DATE -> TaskDatePickerPanel(scheduledDateMs, dueDateMs, hasTime, state.dateFormat) { sMs, dMs ->
                    scheduledDateMs = sMs; dueDateMs = dMs; if (sMs == null) hasTime = false
                }
                TaskFormSection.TIME -> TaskTimePickerPanel(scheduledDateMs, hasTime) { timed, isSet ->
                    scheduledDateMs = timed; dueDateMs = timed; hasTime = isSet
                }
                TaskFormSection.DURATION -> TaskDurationPickerPanel(durationMinutes) { durationMinutes = it }
                TaskFormSection.PRIORITY -> TaskPriorityPickerPanel(priority) { priority = it }
                TaskFormSection.REMINDERS -> TaskRemindersPickerPanel("qa", reminders, hasTime) { reminders = it }
                TaskFormSection.TAGS -> TaskTagsPickerPanel("qa", tags, state.tags) { tags = it }
                TaskFormSection.REPEAT -> TaskRepeatPickerPanel(repeatConfigJson, repeatSummary, state.locale, state.dateFormat, { json ->
                    repeatConfigJson = json
                    if (json != null && scheduledDateMs == null) {
                        val today = TaskDateHelpers.localMidnightMs()
                        scheduledDateMs = today; dueDateMs = today
                    }
                })
                TaskFormSection.PROJECT -> TaskProjectPickerPanel(projectId, null, state.projects, emptyList(), { projectId = it })
                TaskFormSection.SUBTASKS -> DetailPanelBox {
                    Text("${s.subtasksLabel} (${draftSubtasks.size})", color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                    for ((idx, sub) in draftSubtasks.withIndex()) {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                            Text("• $sub", color = c.textPrimary, fontSize = 13.sp, modifier = Modifier.weight(1f))
                            NotoActionIconBtn(Icons.Rounded.Close, s.delete, tone = c.textMuted, onClick = {
                                draftSubtasks = draftSubtasks.filterIndexed { i, _ -> i != idx }
                            })
                        }
                    }
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        NotoInputField(newDraftSubtask, { newDraftSubtask = it }, s.addDraftSubtaskHint, modifier = Modifier.weight(1f))
                        NotoActionIconBtn(Icons.Rounded.Add, s.create, tone = c.primary, containerColor = c.primarySoft, onClick = {
                            val clean = newDraftSubtask.trim()
                            if (clean.isNotEmpty()) { draftSubtasks = draftSubtasks + clean; newDraftSubtask = "" }
                        })
                    }
                }
                null -> Unit
            }

            NotoDivider(inset = 0.dp)
            NotoModalActionFooter(
                cancelDesc = s.cancel,
                confirmDesc = s.quickAddSave,
                confirmEnabled = title.isNotBlank(),
                onCancel = onDismiss,
                onConfirm = { submitCurrent() },
                leftContent = {
                    NotoFooterSquareIconBtn(
                        icon = Icons.AutoMirrored.Rounded.RotateLeft,
                        contentDescription = s.resetDraftLabel,
                        tint = c.destructive,
                        containerColor = c.destructive.copy(alpha = 0.12f),
                        enabled = hasResettable,
                        onClick = { resetForm() },
                    )
                },
            )
        }
    }
}
