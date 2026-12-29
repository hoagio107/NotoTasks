package com.notoplus.feature.tasks

import android.content.Intent
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.automirrored.rounded.RotateLeft
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.EventAvailable
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.alarm.AlarmReliabilityHelper
import com.notoplus.feature.widget.QuickVoiceActivity
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.ReminderDto
import uniffi.notoplus_mobile_ffi.TaskCreateInputDto
import uniffi.notoplus_mobile_ffi.formatRepeatSummaryFromJson

@Composable
fun QuickAddSheet(
    state: TasksUiState,
    onTextChanged: (String) -> Unit,
    onSubmitNatural: (String, Long?) -> Unit,
    onSubmitStructured: (TaskCreateInputDto, List<String>, List<DraftAttachment>) -> Unit,
    onToastError: (String) -> Unit = {},
    onOpenReliability: () -> Unit = {},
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
    var draftAttachments by remember { mutableStateOf<List<DraftAttachment>>(emptyList()) }
    var newDraftSubtask by remember { mutableStateOf("") }
    var showSubtasksInline by remember { mutableStateOf(false) }
    var subtaskFocusTrigger by remember { mutableIntStateOf(0) }
    var repeatConfigJson by remember { mutableStateOf<String?>(null) }
    var projectId by remember { mutableStateOf(state.selectedProjectId) }
    var activeModal by remember { mutableStateOf<TaskFormSection?>(null) }
    val pickAttachment = rememberAttachmentPicker({ draftAttachments = draftAttachments + it }, onToastError)

    val selectedProj = remember(state.projects, projectId) { state.projects.firstOrNull { it.id == projectId } }
    val repeatSummary = remember(repeatConfigJson, state.locale) {
        val loc = if (state.locale == AppLocale.EN) "en" else "vi"
        repeatConfigJson?.let { formatRepeatSummaryFromJson(it, loc) }.orEmpty()
    }
    val needsReliability = remember(reminders.size) {
        reminders.isNotEmpty() && AlarmReliabilityHelper.needsReliabilityAttention(context)
    }
    val hasExplicitFields = description.isNotBlank() || hasTime || durationMinutes != null ||
        priority != MobilePriority.NONE || reminders.isNotEmpty() || tags.isNotEmpty() || draftSubtasks.isNotEmpty() ||
        draftAttachments.isNotEmpty() || repeatConfigJson != null || projectId != null ||
        scheduledDateMs != defaultDateMs || dueDateMs != scheduledDateMs
    val hasResettable = title.isNotBlank() || hasExplicitFields

    LaunchedEffect(Unit) { runCatching { focusRequester.requestFocus() } }
    BackHandler { if (activeModal != null) activeModal = null else onDismiss() }

    fun resetForm() {
        title = ""; description = ""; scheduledDateMs = null; dueDateMs = null; hasTime = false
        durationMinutes = null; priority = MobilePriority.NONE; reminders = emptyList()
        tags = emptyList(); draftSubtasks = emptyList(); draftAttachments = emptyList(); newDraftSubtask = ""; showSubtasksInline = false; repeatConfigJson = null
        projectId = null; activeModal = null; onTextChanged("")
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
                title = trimmed,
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
            draftAttachments,
        )
    }

    val draft = QuickAddDraftState(
        scheduledDateMs, dueDateMs, hasTime, durationMinutes, priority,
        reminders, tags, draftSubtasks, newDraftSubtask, repeatConfigJson, repeatSummary, projectId,
    )

    Box(modifier = Modifier.fillMaxSize()) {
        Surface(color = c.background, modifier = Modifier.fillMaxSize()) {
            Column(modifier = Modifier.fillMaxSize()) {
                Row(
                    modifier = Modifier.fillMaxWidth().statusBarsPadding().padding(start = 4.dp, end = 8.dp, top = 8.dp, bottom = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    NotoActionIconBtn(Icons.AutoMirrored.Rounded.ArrowBack, s.close, onClick = onDismiss, tone = c.textPrimary)
                    Icon(Icons.Rounded.EventAvailable, contentDescription = null, tint = c.primary, modifier = Modifier.size(20.dp))
                    Text(s.quickAddTitle, color = c.textPrimary, fontSize = 17.sp, fontWeight = FontWeight.Bold, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
                    if (hasResettable) {
                        NotoActionIconBtn(Icons.AutoMirrored.Rounded.RotateLeft, s.resetDraftLabel, tone = c.destructive, onClick = { resetForm() })
                    }
                    NotoActionIconBtn(Icons.Rounded.Mic, s.voiceInputLabel, tone = c.primary, containerColor = c.primarySoft, onClick = {
                        onDismiss(); context.startActivity(Intent(context, QuickVoiceActivity::class.java))
                    })
                }

                Column(
                    modifier = Modifier.fillMaxWidth().weight(1f).verticalScroll(rememberScrollState()).imePadding().navigationBarsPadding(),
                ) {
                    QuickAddHeroInputs(
                        title = title,
                        description = description,
                        preview = state.quickAddPreview,
                        showPreview = !hasExplicitFields,
                        dateFormat = state.dateFormat,
                        focusRequester = focusRequester,
                        onTitleChange = { title = it; onTextChanged(it) },
                        onDescriptionChange = { description = it },
                        onSubmit = { submitCurrent() },
                    )

                    NotoDivider(inset = 0.dp)

                    QuickAddOptionRows(
                        draft = draft,
                        selectedProj = selectedProj,
                        allTags = state.tags,
                        dateFormat = state.dateFormat,
                        needsReliability = needsReliability,
                        actions = QuickAddRowActions(
                            onOpenSection = { sec ->
                                if (sec == TaskFormSection.SUBTASKS) {
                                    showSubtasksInline = true
                                    subtaskFocusTrigger += 1
                                } else {
                                    activeModal = sec
                                }
                            },
                            onClearDate = { scheduledDateMs = null; dueDateMs = null; hasTime = false },
                            onClearTime = {
                                hasTime = false
                                scheduledDateMs = scheduledDateMs?.let { TaskDateHelpers.localMidnightMs(it) }
                                dueDateMs = dueDateMs?.let { TaskDateHelpers.localMidnightMs(it) }
                            },
                            onClearDuration = { durationMinutes = null },
                            onClearRepeat = { repeatConfigJson = null },
                            onClearReminders = { reminders = emptyList() },
                            onRemoveReminder = { id -> reminders = reminders.filterNot { it.id == id } },
                            onClearProject = { projectId = null },
                            onClearPriority = { priority = MobilePriority.NONE },
                            onClearTags = { tags = emptyList() },
                            onRemoveTag = { tag -> tags = tags.filterNot { it.equals(tag, ignoreCase = true) } },
                            onClearSubtasks = { draftSubtasks = emptyList(); newDraftSubtask = ""; showSubtasksInline = false },
                            onOpenReliability = onOpenReliability,
                        ),
                    )
                    InlineDraftSubtasksSection(
                        subtasks = draftSubtasks,
                        draftInput = newDraftSubtask,
                        showInput = showSubtasksInline,
                        focusTrigger = subtaskFocusTrigger,
                        onDraftInputChange = { newDraftSubtask = it },
                        onAddSubtask = { clean -> draftSubtasks = draftSubtasks + clean; newDraftSubtask = "" },
                        onRemoveSubtask = { idx -> draftSubtasks = draftSubtasks.filterIndexed { i, _ -> i != idx } },
                        onBlurEmpty = { showSubtasksInline = false },
                    )
                    NotoDivider(inset = 0.dp)
                    InlineDraftAttachmentsSection(
                        drafts = draftAttachments,
                        onPickAttachment = pickAttachment,
                        onRemoveDraft = { id -> draftAttachments = draftAttachments.filterNot { it.id == id } },
                    )
                    Spacer(Modifier.height(92.dp))
                }
            }
        }

        val canSave = title.isNotBlank()
        Surface(
            onClick = { if (canSave) submitCurrent() },
            enabled = canSave,
            shape = RoundedCornerShape(16.dp),
            color = c.primary,
            shadowElevation = if (canSave) 6.dp else 0.dp,
            modifier = Modifier
                .align(Alignment.BottomEnd)
                .imePadding()
                .navigationBarsPadding()
                .padding(end = 18.dp, bottom = 18.dp)
                .size(56.dp)
                .alpha(if (canSave) 1f else 0.45f),
        ) {
            Box(contentAlignment = Alignment.Center) {
                Icon(Icons.Rounded.Check, contentDescription = s.quickAddSave, tint = c.onPrimary, modifier = Modifier.size(24.dp))
            }
        }

        activeModal?.let { sec ->
            QuickAddOptionModal(
                section = sec,
                draft = draft,
                projects = state.projects,
                allTags = state.tags,
                locale = state.locale,
                dateFormat = state.dateFormat,
                callbacks = QuickAddModalCallbacks(
                    onSetDates = { sMs, dMs -> scheduledDateMs = sMs; dueDateMs = dMs; if (sMs == null) hasTime = false },
                    onSetTime = { timed, isSet -> scheduledDateMs = timed; dueDateMs = timed; hasTime = isSet },
                    onSetDuration = { durationMinutes = it },
                    onSetPriority = { priority = it },
                    onSetReminders = { reminders = it },
                    onSetTags = { tags = it },
                    onSetRepeat = { json ->
                        repeatConfigJson = json
                        if (json != null && scheduledDateMs == null) {
                            val today = TaskDateHelpers.localMidnightMs()
                            scheduledDateMs = today; dueDateMs = today
                        }
                    },
                    onSetProject = { projectId = it },
                    onClearActive = {
                        when (sec) {
                            TaskFormSection.DATE -> { scheduledDateMs = null; dueDateMs = null; hasTime = false }
                            TaskFormSection.TIME -> { hasTime = false; scheduledDateMs = scheduledDateMs?.let { TaskDateHelpers.localMidnightMs(it) }; dueDateMs = dueDateMs?.let { TaskDateHelpers.localMidnightMs(it) } }
                            TaskFormSection.DURATION -> durationMinutes = null
                            TaskFormSection.REPEAT -> repeatConfigJson = null
                            TaskFormSection.REMINDERS -> reminders = emptyList()
                            TaskFormSection.PROJECT -> projectId = null
                            TaskFormSection.PRIORITY -> priority = MobilePriority.NONE
                            TaskFormSection.TAGS -> tags = emptyList()
                            TaskFormSection.SUBTASKS -> { draftSubtasks = emptyList(); newDraftSubtask = "" }
                        }
                    },
                ),
                onDismiss = { activeModal = null },
            )
        }
    }
}
