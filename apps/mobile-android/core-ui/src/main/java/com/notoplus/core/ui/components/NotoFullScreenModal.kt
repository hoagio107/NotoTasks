package com.notoplus.core.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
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
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens

/**
 * Full-screen edge-to-edge modal surface for task option pickers on compact mobile screens.
 * Handles system back press, status/navigation bars, and IME insets cleanly without cramped drawers.
 */
@Composable
fun NotoFullScreenModal(
    title: String,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    leadingIcon: ImageVector? = null,
    leadingTint: Color? = null,
    onConfirm: (() -> Unit)? = null,
    confirmDesc: String? = null,
    trailingActions: (@Composable RowScope.() -> Unit)? = null,
    scrollable: Boolean = true,
    contentPadding: PaddingValues = PaddingValues(horizontal = 18.dp, vertical = 16.dp),
    verticalSpacing: androidx.compose.ui.unit.Dp = 14.dp,
    content: @Composable ColumnScope.() -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    Surface(
        color = c.background,
        modifier = modifier.fillMaxSize(),
    ) {
        Column(modifier = Modifier.fillMaxSize()) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .statusBarsPadding()
                    .padding(start = 6.dp, end = 12.dp, top = 8.dp, bottom = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                NotoActionIconBtn(
                    icon = Icons.AutoMirrored.Rounded.ArrowBack,
                    contentDescription = s.close,
                    onClick = onDismiss,
                    tone = c.textPrimary,
                )
                if (leadingIcon != null) {
                    Icon(
                        imageVector = leadingIcon,
                        contentDescription = null,
                        tint = leadingTint ?: c.primary,
                        modifier = Modifier.size(20.dp),
                    )
                }
                Text(
                    text = title,
                    color = c.textPrimary,
                    fontSize = 18.sp,
                    fontWeight = FontWeight.Bold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
                if (trailingActions != null) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(2.dp),
                        content = trailingActions,
                    )
                }
            }
            NotoDivider(inset = 0.dp)
            val bodyMod = Modifier
                .fillMaxWidth()
                .weight(1f)
                .let { if (scrollable) it.verticalScroll(rememberScrollState()) else it }
                .let { if (onConfirm == null) it.imePadding().navigationBarsPadding() else it }
                .padding(contentPadding)
            Column(
                modifier = bodyMod,
                verticalArrangement = Arrangement.spacedBy(verticalSpacing),
                content = content,
            )
            if (onConfirm != null) {
                NotoDivider(inset = 0.dp)
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(c.background)
                        .imePadding()
                        .navigationBarsPadding()
                        .padding(horizontal = 16.dp, vertical = 12.dp),
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    NotoSecondaryButton(
                        text = s.cancel,
                        onClick = onDismiss,
                        modifier = Modifier.weight(1f),
                    )
                    NotoPrimaryButton(
                        text = confirmDesc ?: s.confirm,
                        onClick = onConfirm,
                        modifier = Modifier.weight(1f),
                    )
                }
            }
        }
    }
}

/**
 * Spacious, scannable full-width option row for full-screen task creation/edit pages.
 * Tapping the row opens its dedicated full-screen picker modal; optional trailing clear button
 * resets the value directly without opening the modal.
 */
@Composable
fun NotoFormOptionRow(
    icon: ImageVector,
    title: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    subtitleColor: Color? = null,
    isActive: Boolean = false,
    activeTint: Color? = null,
    onClear: (() -> Unit)? = null,
    clearDesc: String? = null,
    showChevron: Boolean = false,
    valueContent: (@Composable ColumnScope.() -> Unit)? = null,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val resolvedTint = if (isActive) (activeTint ?: c.primary) else c.textMuted
    Row(
        modifier = modifier
            .fillMaxWidth()
            .defaultMinSize(minHeight = 56.dp)
            .clickable(onClick = onClick)
            .padding(start = 18.dp, end = if (onClear != null && isActive) 8.dp else 16.dp, top = 11.dp, bottom = 11.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = resolvedTint,
            modifier = Modifier.size(22.dp),
        )
        Column(
            modifier = Modifier.weight(1f),
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            if (valueContent != null) {
                valueContent()
            } else {
                Text(
                    text = title,
                    color = if (isActive) c.textPrimary else c.textMuted,
                    fontSize = 15.sp,
                    fontWeight = if (isActive) FontWeight.Medium else FontWeight.Normal,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                if (!subtitle.isNullOrBlank()) {
                    Text(
                        text = subtitle,
                        color = subtitleColor ?: if (isActive) c.primary else c.textMuted,
                        fontSize = 13.sp,
                        fontWeight = if (isActive) FontWeight.Medium else FontWeight.Normal,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }
        if (onClear != null && isActive) {
            NotoActionIconBtn(
                icon = Icons.Rounded.Close,
                contentDescription = clearDesc ?: s.clear,
                onClick = onClear,
                tone = c.textMuted,
            )
        } else if (showChevron) {
            Box(modifier = Modifier.padding(end = 2.dp)) {
                Icon(
                    imageVector = Icons.Rounded.ChevronRight,
                    contentDescription = null,
                    tint = c.textMuted.copy(alpha = 0.6f),
                    modifier = Modifier.size(18.dp),
                )
            }
        }
    }
}

/**
 * Icon-first mobile preset tile (icon above concise label) designed for equal-width grid rows
 * inside full-screen date, time, duration, and repeat modals with zero horizontal clipping.
 */
@Composable
fun NotoIconTile(
    icon: ImageVector,
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    accentColor: Color? = null,
) {
    val c = NotoThemeTokens.colors
    val accent = accentColor ?: c.primary
    val shape = RoundedCornerShape(12.dp)
    val bg = if (selected) accent.copy(alpha = 0.14f) else c.surface
    val border = if (selected) accent.copy(alpha = 0.55f) else c.border.copy(alpha = 0.6f)
    val fg = if (selected) accent else c.textPrimary
    Column(
        modifier = modifier
            .defaultMinSize(minHeight = 62.dp)
            .clip(shape)
            .background(bg)
            .border(1.dp, border, shape)
            .clickable(onClick = onClick)
            .padding(horizontal = 6.dp, vertical = 10.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(5.dp, Alignment.CenterVertically),
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = if (selected) accent else c.textMuted,
            modifier = Modifier.size(20.dp),
        )
        Text(
            text = label,
            color = fg,
            fontSize = 11.sp,
            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            textAlign = TextAlign.Center,
        )
    }
}
