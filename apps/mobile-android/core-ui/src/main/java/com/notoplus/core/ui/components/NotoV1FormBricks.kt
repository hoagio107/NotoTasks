package com.notoplus.core.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.ui.unit.Dp
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.theme.NotoThemeTokens

/** V1 `IconButton` rounded-square action button used in `TaskFormActionBar`. */
@Composable
fun NotoFormIconBtn(
    icon: ImageVector,
    contentDescription: String,
    isActive: Boolean,
    isOpen: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    activeTint: Color? = null,
) {
    val c = NotoThemeTokens.colors
    val shape = RoundedCornerShape(12.dp)
    val resolvedTint = activeTint ?: c.primary
    val bg = when {
        isOpen -> resolvedTint.copy(alpha = 0.2f)
        isActive -> resolvedTint.copy(alpha = 0.12f)
        else -> Color.Transparent
    }
    val border = when {
        isOpen -> resolvedTint.copy(alpha = 0.5f)
        isActive -> resolvedTint.copy(alpha = 0.24f)
        else -> Color.Transparent
    }
    val tint = if (isActive || isOpen) resolvedTint else c.textMuted
    Box(
        modifier = modifier
            .size(44.dp)
            .clip(shape)
            .background(bg)
            .border(1.dp, border, shape)
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(icon, contentDescription = contentDescription, tint = tint, modifier = Modifier.size(19.dp))
    }
}

/** V1 `ModalActionFooter` — optional left icon button + compact `48dp` rounded-square `X` and `Check`. */
@Composable
fun NotoModalActionFooter(
    cancelDesc: String,
    confirmDesc: String,
    confirmEnabled: Boolean,
    onCancel: () -> Unit,
    onConfirm: () -> Unit,
    modifier: Modifier = Modifier,
    leftContent: (@Composable () -> Unit)? = null,
) {
    val c = NotoThemeTokens.colors
    val shape = RoundedCornerShape(12.dp)
    Row(
        modifier = modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = if (leftContent != null) Arrangement.SpaceBetween else Arrangement.End,
    ) {
        if (leftContent != null) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                leftContent()
            }
        }
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Box(
                modifier = Modifier
                    .size(48.dp)
                    .clip(shape)
                    .background(c.surfaceSecondary)
                    .clickable(onClick = onCancel),
                contentAlignment = Alignment.Center,
            ) {
                Icon(Icons.Rounded.Close, contentDescription = cancelDesc, tint = c.textPrimary, modifier = Modifier.size(21.dp))
            }
            Box(
                modifier = Modifier
                    .size(48.dp)
                    .alpha(if (confirmEnabled) 1f else 0.45f)
                    .clip(shape)
                    .background(c.primary)
                    .let { if (confirmEnabled) it.clickable(onClick = onConfirm) else it },
                contentAlignment = Alignment.Center,
            ) {
                Icon(Icons.Rounded.Check, contentDescription = confirmDesc, tint = c.onPrimary, modifier = Modifier.size(22.dp))
            }
        }
    }
}

/** V1 compact `48dp` rounded-square icon button (e.g. soft-destructive Reset / Delete in modal footers). */
@Composable
fun NotoFooterSquareIconBtn(
    icon: ImageVector,
    contentDescription: String,
    tint: Color,
    containerColor: Color,
    enabled: Boolean = true,
    onClick: () -> Unit,
) {
    val shape = RoundedCornerShape(12.dp)
    Box(
        modifier = Modifier
            .size(48.dp)
            .alpha(if (enabled) 1f else 0.4f)
            .clip(shape)
            .background(containerColor)
            .let { if (enabled) it.clickable(onClick = onClick) else it },
        contentAlignment = Alignment.Center,
    ) {
        Icon(icon, contentDescription = contentDescription, tint = tint, modifier = Modifier.size(20.dp))
    }
}

/** V1 removable active property chip for `TaskFormActionBar`. */
@Composable
fun NotoRemovableChip(
    label: String,
    onClick: () -> Unit,
    onRemove: (() -> Unit)? = null,
    toneColor: Color? = null,
    dotColor: Color? = null,
    icon: ImageVector? = null,
) {
    val c = NotoThemeTokens.colors
    val accent = toneColor ?: c.primary
    Surface(
        shape = RoundedCornerShape(20.dp),
        color = accent.copy(alpha = 0.12f),
        border = BorderStroke(1.dp, accent.copy(alpha = 0.28f)),
        modifier = Modifier.defaultMinSize(minHeight = 32.dp).clip(RoundedCornerShape(20.dp)).clickable(onClick = onClick),
    ) {
        Row(
            modifier = Modifier.padding(start = 10.dp, end = if (onRemove != null) 6.dp else 10.dp, top = 5.dp, bottom = 5.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(5.dp),
        ) {
            if (dotColor != null) {
                Box(Modifier.size(7.dp).clip(CircleShape).background(dotColor))
            } else if (icon != null) {
                Icon(icon, contentDescription = null, tint = accent, modifier = Modifier.size(14.dp))
            }
            Text(label, color = accent, fontSize = 12.sp, fontWeight = FontWeight.Medium, maxLines = 1, overflow = TextOverflow.Ellipsis)
            if (onRemove != null) {
                Box(
                    modifier = Modifier.size(20.dp).clip(CircleShape).clickable(onClick = onRemove),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(Icons.Rounded.Close, contentDescription = null, tint = accent, modifier = Modifier.size(13.dp))
                }
            }
        }
    }
}

/** V1 floating primary `+` action button (`56dp` circle). */
@Composable
fun NotoFab(
    contentDescription: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val c = NotoThemeTokens.colors
    Surface(
        onClick = onClick,
        shape = CircleShape,
        color = c.primary,
        shadowElevation = 6.dp,
        modifier = modifier.size(56.dp),
    ) {
        Box(contentAlignment = Alignment.Center) {
            Icon(Icons.Rounded.Add, contentDescription = contentDescription, tint = c.onPrimary, modifier = Modifier.size(24.dp))
        }
    }
}

/** Shared V1 rounded progress track for Projects, Subtasks, Statistics & Habits. */
@Composable
fun NotoProgressBar(
    progress: Float,
    color: Color,
    modifier: Modifier = Modifier,
    height: Dp = 6.dp,
) {
    val c = NotoThemeTokens.colors
    val clamped = progress.coerceIn(0f, 1f)
    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(height)
            .clip(CircleShape)
            .background(c.surfaceSecondary),
    ) {
        if (clamped > 0f) {
            Box(
                modifier = Modifier
                    .fillMaxWidth(clamped)
                    .fillMaxHeight()
                    .clip(CircleShape)
                    .background(color),
            )
        }
    }
}
