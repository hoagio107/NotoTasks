package com.notoplus.core.ui.components

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.theme.NotoThemeTokens
import kotlinx.coroutines.delay

@Composable
fun NotoDayNumberBox(
    day: Int,
    isSelected: Boolean,
    isToday: Boolean,
    isCurrentMonth: Boolean = true,
) {
    val c = NotoThemeTokens.colors
    val shape = RoundedCornerShape(6.dp)
    val bg = when {
        isSelected -> c.primary
        isToday -> c.primarySoft
        else -> Color.Transparent
    }
    val borderColor = if (isSelected || isToday) c.primary else Color.Transparent
    val fg = when {
        isSelected -> c.onPrimary
        isToday -> c.primary
        else -> c.textPrimary
    }
    Box(
        modifier = Modifier
            .size(28.dp)
            .alpha(if (isCurrentMonth || isSelected) 1f else 0.45f)
            .clip(shape)
            .background(bg)
            .border(1.5.dp, borderColor, shape),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = "$day",
            color = fg,
            fontSize = 13.sp,
            fontWeight = if (isSelected || isToday) FontWeight.Bold else FontWeight.Medium,
        )
    }
}

@Composable
fun NotoSegmentedControl(
    labels: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    icons: List<ImageVector?>? = null,
) {
    val c = NotoThemeTokens.colors
    val trackShape = RoundedCornerShape(10.dp)
    Row(
        modifier = modifier
            .clip(trackShape)
            .background(c.surfaceSecondary)
            .padding(3.dp),
        horizontalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        labels.forEachIndexed { idx, label ->
            val active = idx == selectedIndex
            val segShape = RoundedCornerShape(8.dp)
            val icon = icons?.getOrNull(idx)
            val fg = if (active) c.primary else c.textMuted
            Row(
                modifier = Modifier
                    .weight(1f)
                    .clip(segShape)
                    .background(if (active) c.surface else Color.Transparent)
                    .border(
                        width = if (active) 1.dp else 0.dp,
                        color = if (active) c.border.copy(alpha = 0.6f) else Color.Transparent,
                        shape = segShape,
                    )
                    .clickable { onSelect(idx) }
                    .padding(horizontal = 6.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(4.dp, Alignment.CenterHorizontally),
            ) {
                if (icon != null) {
                    Icon(icon, contentDescription = null, tint = fg, modifier = Modifier.size(14.dp))
                }
                Text(
                    text = label,
                    color = fg,
                    fontSize = 12.sp,
                    fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

@Composable
fun NotoQuickActionDock(
    voiceDesc: String,
    addDesc: String,
    onVoiceClick: () -> Unit,
    onAddClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val c = NotoThemeTokens.colors
    Row(
        modifier = modifier,
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Surface(
            onClick = onVoiceClick,
            shape = CircleShape,
            color = c.surface,
            shadowElevation = 6.dp,
            modifier = Modifier.size(48.dp).border(1.dp, c.primary.copy(alpha = 0.3f), CircleShape),
        ) {
            Box(contentAlignment = Alignment.Center) {
                Icon(Icons.Rounded.Mic, contentDescription = voiceDesc, tint = c.primary, modifier = Modifier.size(21.dp))
            }
        }
        Surface(
            onClick = onAddClick,
            shape = CircleShape,
            color = c.primary,
            shadowElevation = 6.dp,
            modifier = Modifier.size(56.dp),
        ) {
            Box(contentAlignment = Alignment.Center) {
                Icon(Icons.Rounded.Add, contentDescription = addDesc, tint = c.onPrimary, modifier = Modifier.size(24.dp))
            }
        }
    }
}

@Composable
fun NotoTopSearchDrawer(
    visible: Boolean,
    query: String,
    placeholder: String,
    closeDesc: String,
    onQueryChange: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val focusRequester = remember { FocusRequester() }
    LaunchedEffect(visible) {
        if (visible) {
            delay(120L)
            runCatching { focusRequester.requestFocus() }
        }
    }
    AnimatedVisibility(visible = visible, enter = fadeIn(), exit = fadeOut()) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(c.scrim)
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = onDismiss,
                ),
        )
    }
    AnimatedVisibility(
        visible = visible,
        enter = slideInVertically { -it } + fadeIn(),
        exit = slideOutVertically { -it } + fadeOut(),
    ) {
        Surface(
            color = c.popover,
            shape = RoundedCornerShape(bottomStart = 24.dp, bottomEnd = 24.dp),
            shadowElevation = 8.dp,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .statusBarsPadding()
                    .padding(horizontal = 16.dp, vertical = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                NotoInputField(
                    value = query,
                    onValueChange = onQueryChange,
                    placeholder = placeholder,
                    showClearButton = true,
                    leadingIcon = {
                        Icon(Icons.Rounded.Search, contentDescription = null, tint = c.textMuted, modifier = Modifier.size(19.dp))
                    },
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                    keyboardActions = KeyboardActions(onSearch = { onDismiss() }),
                    modifier = Modifier.weight(1f).focusRequester(focusRequester),
                )
                NotoActionIconBtn(
                    icon = Icons.Rounded.Close,
                    contentDescription = closeDesc,
                    onClick = onDismiss,
                    containerColor = c.surfaceSecondary,
                    tone = c.textPrimary,
                )
            }
        }
    }
}
