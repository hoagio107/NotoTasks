package com.notoplus.core.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.ErrorOutline
import androidx.compose.material.icons.rounded.Info
import androidx.compose.material.icons.rounded.WarningAmber
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Icon
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.theme.NotoThemeTokens

@Composable
fun NotoSectionHeader(
    title: String,
    count: Int? = null,
    modifier: Modifier = Modifier,
    trailing: (@Composable () -> Unit)? = null,
) {
    val c = NotoThemeTokens.colors
    Row(
        modifier = modifier.fillMaxWidth().padding(vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(
                text = title.uppercase(),
                color = c.textMuted,
                fontSize = 11.sp,
                fontWeight = FontWeight.Bold,
                letterSpacing = 0.6.sp,
            )
            if (count != null) {
                NotoBadge(count.toString(), c.primary)
            }
        }
        trailing?.invoke()
    }
}

@Composable
fun NotoBanner(
    text: String,
    toneColor: Color,
    modifier: Modifier = Modifier,
    icon: ImageVector? = null,
    actionLabel: String? = null,
    onAction: (() -> Unit)? = null,
) {
    val c = NotoThemeTokens.colors
    val shape = RoundedCornerShape(14.dp)
    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(c.surface)
            .border(1.dp, c.border.copy(alpha = 0.65f), shape)
            .let { if (onAction != null && actionLabel == null) it.clickable(onClick = onAction) else it }
            .padding(horizontal = 12.dp, vertical = 11.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        if (icon != null) {
            NotoIconBadge(icon = icon, tint = toneColor, size = 34.dp, iconSize = 18.dp)
        } else {
            Box(
                modifier = Modifier
                    .size(width = 4.dp, height = 24.dp)
                    .clip(CircleShape)
                    .background(toneColor),
            )
        }
        Text(
            text = text,
            color = c.textPrimary,
            fontSize = 13.sp,
            fontWeight = FontWeight.Medium,
            lineHeight = 18.sp,
            modifier = Modifier.weight(1f),
        )
        if (!actionLabel.isNullOrBlank() && onAction != null) {
            Text(
                text = actionLabel,
                color = toneColor,
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold,
                modifier = Modifier
                    .clip(RoundedCornerShape(10.dp))
                    .background(toneColor.copy(alpha = 0.14f))
                    .clickable(onClick = onAction)
                    .padding(horizontal = 11.dp, vertical = 7.dp),
            )
        }
    }
}

@Composable
fun NotoEmptyState(
    icon: ImageVector,
    title: String,
    subtitle: String? = null,
    modifier: Modifier = Modifier,
    actionLabel: String? = null,
    onAction: (() -> Unit)? = null,
) {
    val c = NotoThemeTokens.colors
    Column(
        modifier = modifier.fillMaxWidth().padding(top = 28.dp, bottom = 96.dp, start = 32.dp, end = 32.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Box(
            modifier = Modifier.size(64.dp).clip(CircleShape).background(c.surfaceSecondary),
            contentAlignment = Alignment.Center,
        ) {
            Icon(icon, contentDescription = null, tint = c.primary, modifier = Modifier.size(32.dp))
        }
        Text(
            title,
            color = c.textPrimary,
            fontSize = 17.sp,
            fontWeight = FontWeight.SemiBold,
            textAlign = TextAlign.Center,
        )
        if (!subtitle.isNullOrBlank()) {
            Text(subtitle, color = c.textMuted, fontSize = 14.sp, textAlign = TextAlign.Center)
        }
        if (!actionLabel.isNullOrBlank() && onAction != null) {
            NotoPrimaryButton(text = actionLabel, onClick = onAction, modifier = Modifier.padding(top = 8.dp))
        }
    }
}

@Composable
fun NotoConfirmDialog(
    title: String,
    message: String,
    confirmText: String,
    cancelText: String,
    isDestructive: Boolean = true,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = c.popover,
        titleContentColor = c.textPrimary,
        textContentColor = c.textMuted,
        title = { Text(title, fontWeight = FontWeight.SemiBold) },
        text = { Text(message, fontSize = 14.sp) },
        confirmButton = {
            TextButton(onClick = onConfirm) {
                Text(
                    confirmText,
                    color = if (isDestructive) c.destructive else c.primary,
                    fontWeight = FontWeight.SemiBold,
                )
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text(cancelText, color = c.textMuted)
            }
        },
    )
}

enum class NotoToastTone {
    INFO,
    SUCCESS,
    WARNING,
    ERROR,
}

/**
 * Centralized themed Toast / Snackbar host adhering strictly to `NotoThemeTokens.colors`
 * (`popover` surface, specular hairline border, semantic tone icon) instead of Material 3's
 * un-themed default `inverseSurface`.
 */
@Composable
fun NotoSnackbarHost(
    hostState: SnackbarHostState,
    tone: NotoToastTone = NotoToastTone.INFO,
    modifier: Modifier = Modifier,
) {
    val c = NotoThemeTokens.colors
    val (accent, icon) = when (tone) {
        NotoToastTone.INFO -> c.primary to Icons.Rounded.Info
        NotoToastTone.SUCCESS -> c.success to Icons.Rounded.CheckCircle
        NotoToastTone.WARNING -> c.warning to Icons.Rounded.WarningAmber
        NotoToastTone.ERROR -> c.destructive to Icons.Rounded.ErrorOutline
    }
    val borderColor = c.border

    SnackbarHost(
        hostState = hostState,
        modifier = modifier.padding(horizontal = 16.dp, vertical = 10.dp),
    ) { data ->
        Surface(
            shape = RoundedCornerShape(14.dp),
            color = c.popover,
            border = BorderStroke(1.dp, borderColor),
            shadowElevation = 6.dp,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Row(
                modifier = Modifier.padding(horizontal = 12.dp, vertical = 11.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                NotoIconBadge(icon = icon, tint = accent, size = 30.dp, iconSize = 17.dp)
                Text(
                    text = data.visuals.message,
                    color = c.textPrimary,
                    fontSize = 13.sp,
                    fontWeight = FontWeight.Medium,
                    lineHeight = 18.sp,
                    modifier = Modifier.weight(1f),
                )
                data.visuals.actionLabel?.let { actionLabel ->
                    TextButton(onClick = { data.performAction() }) {
                        Text(actionLabel, color = c.primary, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                    }
                }
            }
        }
    }
}
