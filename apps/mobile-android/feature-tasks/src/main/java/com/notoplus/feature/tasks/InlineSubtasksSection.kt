package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material3.Icon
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
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.SubtaskDto

/** In-page subtasks list + inline input for Quick Add (never opens a separate modal). */
@Composable
internal fun InlineDraftSubtasksSection(
    subtasks: List<String>,
    draftInput: String,
    showInput: Boolean,
    focusTrigger: Int,
    onDraftInputChange: (String) -> Unit,
    onAddSubtask: (String) -> Unit,
    onRemoveSubtask: (Int) -> Unit,
    onBlurEmpty: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val inputVisible = showInput || draftInput.isNotBlank()
    if (subtasks.isEmpty() && !inputVisible) return

    Column(
        modifier = Modifier.fillMaxWidth().padding(start = 52.dp, end = 12.dp, bottom = 8.dp),
        verticalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        subtasks.forEachIndexed { idx, sub ->
            Row(
                modifier = Modifier.fillMaxWidth().padding(vertical = 2.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Box(
                    modifier = Modifier
                        .size(18.dp)
                        .clip(RoundedCornerShape(5.dp))
                        .border(1.5.dp, c.textMuted, RoundedCornerShape(5.dp)),
                )
                Text(sub, color = c.textPrimary, fontSize = 14.sp, modifier = Modifier.weight(1f))
                NotoActionIconBtn(Icons.Rounded.Close, s.delete, tone = c.textMuted, onClick = { onRemoveSubtask(idx) })
            }
        }
        if (inputVisible) {
            InlineSubtaskInputRow(
                value = draftInput,
                focusTrigger = focusTrigger,
                onValueChange = onDraftInputChange,
                onCommit = onAddSubtask,
                onBlurEmpty = onBlurEmpty,
            )
        }
    }
}

/** In-page subtasks list + inline input for Task Detail (never opens a separate modal). */
@Composable
internal fun InlineDetailSubtasksSection(
    subtasks: List<SubtaskDto>,
    showInput: Boolean,
    focusTrigger: Int,
    onAddSubtask: (String) -> Unit,
    onToggleSubtask: (String) -> Unit,
    onStartRename: (SubtaskDto) -> Unit,
    onStartDelete: (SubtaskDto) -> Unit,
    onBlurEmpty: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var draftInput by remember { mutableStateOf("") }
    val inputVisible = showInput || draftInput.isNotBlank()
    if (subtasks.isEmpty() && !inputVisible) return

    Column(
        modifier = Modifier.fillMaxWidth().padding(start = 52.dp, end = 12.dp, bottom = 8.dp),
        verticalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        for (sub in subtasks) {
            Row(
                modifier = Modifier.fillMaxWidth().padding(vertical = 2.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Box(
                    modifier = Modifier
                        .size(20.dp)
                        .clip(RoundedCornerShape(5.dp))
                        .background(if (sub.completed) c.primary else Color.Transparent)
                        .border(if (sub.completed) 0.dp else 1.5.dp, if (sub.completed) Color.Transparent else c.textMuted, RoundedCornerShape(5.dp))
                        .clickable { onToggleSubtask(sub.id) },
                    contentAlignment = Alignment.Center,
                ) {
                    if (sub.completed) Icon(Icons.Rounded.Check, contentDescription = null, tint = c.onPrimary, modifier = Modifier.size(13.dp))
                }
                Text(
                    text = sub.title,
                    color = if (sub.completed) c.textMuted else c.textPrimary,
                    fontSize = 14.sp,
                    textDecoration = if (sub.completed) TextDecoration.LineThrough else TextDecoration.None,
                    modifier = Modifier.weight(1f).clickable { onStartRename(sub) },
                )
                NotoActionIconBtn(Icons.Rounded.Close, s.delete, tone = c.textMuted, onClick = { onStartDelete(sub) })
            }
        }
        if (inputVisible) {
            InlineSubtaskInputRow(
                value = draftInput,
                focusTrigger = focusTrigger,
                onValueChange = { draftInput = it },
                onCommit = { text ->
                    onAddSubtask(text)
                    draftInput = ""
                },
                onBlurEmpty = onBlurEmpty,
            )
        }
    }
}

@Composable
private fun InlineSubtaskInputRow(
    value: String,
    focusTrigger: Int,
    onValueChange: (String) -> Unit,
    onCommit: (String) -> Unit,
    onBlurEmpty: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val focusRequester = remember { FocusRequester() }
    var isFocused by remember { mutableStateOf(false) }
    var hadFocus by remember { mutableStateOf(false) }

    LaunchedEffect(focusTrigger) {
        if (focusTrigger > 0) runCatching { focusRequester.requestFocus() }
    }

    fun submitLine(raw: String) {
        val clean = raw.trim()
        if (clean.isNotEmpty()) {
            onCommit(clean)
            runCatching { focusRequester.requestFocus() }
        }
    }

    Row(
        modifier = Modifier.fillMaxWidth().padding(top = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Column(modifier = Modifier.weight(1f)) {
            BasicTextField(
                value = value,
                onValueChange = { next ->
                    if (next.contains('\n')) {
                        val before = next.substringBefore('\n')
                        val after = next.substringAfter('\n').replace("\n", "")
                        if (before.isNotBlank()) onCommit(before.trim())
                        onValueChange(after)
                        runCatching { focusRequester.requestFocus() }
                    } else {
                        onValueChange(next)
                    }
                },
                singleLine = true,
                textStyle = TextStyle(color = c.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.Normal),
                cursorBrush = SolidColor(c.primary),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Next),
                keyboardActions = KeyboardActions(
                    onNext = { submitLine(value) },
                    onDone = { submitLine(value) },
                ),
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(vertical = 8.dp)
                    .focusRequester(focusRequester)
                    .onFocusChanged { st ->
                        if (st.isFocused) hadFocus = true
                        if (hadFocus && isFocused && !st.isFocused && value.isBlank()) onBlurEmpty()
                        isFocused = st.isFocused
                    }
                    .onPreviewKeyEvent { ev ->
                        if (ev.type == KeyEventType.KeyDown && (ev.key == Key.Enter || ev.key == Key.NumPadEnter)) {
                            submitLine(value)
                            true
                        } else {
                            false
                        }
                    },
                decorationBox = { inner ->
                    if (value.isEmpty()) Text(s.addDraftSubtaskHint, color = c.textMuted, fontSize = 14.sp)
                    inner()
                },
            )
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(if (isFocused) 1.5.dp else 1.dp)
                    .background(if (isFocused) c.primary else c.border.copy(alpha = 0.7f)),
            )
        }
        NotoActionIconBtn(
            icon = Icons.Rounded.Add,
            contentDescription = s.create,
            tone = if (value.isNotBlank()) c.onPrimary else c.textMuted,
            containerColor = if (value.isNotBlank()) c.primary else c.surface,
            onClick = { submitLine(value) },
        )
    }
}
