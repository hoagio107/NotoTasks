package com.notoplus.core.ui.theme

import android.app.Activity
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalView
import androidx.core.view.WindowCompat
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.rust.AppThemeMode
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.i18n.NotoStrings

@Immutable
data class NotoExtendedColors(
    val isDark: Boolean,
    val primary: Color,
    val onPrimary: Color,
    val primarySoft: Color,
    val accent: Color,
    val accentSoft: Color,
    val background: Color,
    val surface: Color,
    val popover: Color,
    val surfaceSecondary: Color,
    val muted: Color,
    val border: Color,
    val scrim: Color,
    val textPrimary: Color,
    val textMuted: Color,
    val success: Color,
    val warning: Color,
    val destructive: Color,
    val info: Color,
    val priorityNone: Color,
    val priorityLow: Color,
    val priorityMedium: Color,
    val priorityHigh: Color,
    val priorityUrgent: Color,
)

private val LightExtended = NotoExtendedColors(
    isDark = false,
    primary = Color(0xFF4772FA),
    onPrimary = Color(0xFFFFFFFF),
    primarySoft = Color(0x1A4772FA),
    accent = Color(0xFF2353EB),
    accentSoft = Color(0xFFE6ECFF),
    background = Color(0xFFF5F6F8),
    surface = Color(0xFFFFFFFF),
    popover = Color(0xFFFFFFFF),
    surfaceSecondary = Color(0xFFEDEFF3),
    muted = Color(0xFFEDEEF2),
    border = Color(0xFFE4E7ED),
    scrim = Color(0x6B0F172A),
    textPrimary = Color(0xFF171A24),
    textMuted = Color(0xFF6B7280),
    success = Color(0xFF1F9D61),
    warning = Color(0xFFC97300),
    destructive = Color(0xFFE5484D),
    info = Color(0xFF1D82F5),
    priorityNone = Color(0xFF94A3B8),
    priorityLow = Color(0xFF1D82F5),
    priorityMedium = Color(0xFFC97300),
    priorityHigh = Color(0xFFEA580C),
    priorityUrgent = Color(0xFFE5484D),
)

private val DarkExtended = NotoExtendedColors(
    isDark = true,
    primary = Color(0xFF5B84FF),
    onPrimary = Color(0xFFFFFFFF),
    primarySoft = Color(0x265B84FF),
    accent = Color(0xFF8EABFF),
    accentSoft = Color(0xFF1F2B51),
    background = Color(0xFF121317),
    surface = Color(0xFF1B1D24),
    popover = Color(0xFF222530),
    surfaceSecondary = Color(0xFF252833),
    muted = Color(0xFF232630),
    border = Color(0xFF2C303D),
    scrim = Color(0x6B0F172A),
    textPrimary = Color(0xFFEFF1F5),
    textMuted = Color(0xFF8F96A8),
    success = Color(0xFF32CE84),
    warning = Color(0xFFF9A825),
    destructive = Color(0xFFEF5B5B),
    info = Color(0xFF4FA3FF),
    priorityNone = Color(0xFF64748B),
    priorityLow = Color(0xFF4FA3FF),
    priorityMedium = Color(0xFFF9A825),
    priorityHigh = Color(0xFFFB923C),
    priorityUrgent = Color(0xFFEF5B5B),
)

val NotoPaletteSwatches: List<String> = listOf(
    "#3B82F6",
    "#6366F1",
    "#8B5CF6",
    "#EC4899",
    "#EF4444",
    "#F97316",
    "#F59E0B",
    "#10B981",
    "#14B8A6",
    "#06B6D4",
    "#84CC16",
    "#71717A",
)

val LocalNotoColors = staticCompositionLocalOf { DarkExtended }

object NotoThemeTokens {
    val colors: NotoExtendedColors
        @Composable get() = LocalNotoColors.current
}

@Composable
fun NotoTheme(
    themeMode: AppThemeMode = AppThemeMode.SYSTEM,
    locale: AppLocale = AppLocale.VI,
    content: @Composable () -> Unit,
) {
    val dark = when (themeMode) {
        AppThemeMode.DARK -> true
        AppThemeMode.LIGHT -> false
        AppThemeMode.SYSTEM -> isSystemInDarkTheme()
    }
    val ext = if (dark) DarkExtended else LightExtended
    val view = LocalView.current
    if (!view.isInEditMode) {
        SideEffect {
            val window = (view.context as? Activity)?.window ?: return@SideEffect
            val controller = WindowCompat.getInsetsController(window, view)
            controller.isAppearanceLightStatusBars = !dark
            controller.isAppearanceLightNavigationBars = !dark
        }
    }
    val scheme = if (dark) {
        darkColorScheme(
            primary = ext.primary,
            onPrimary = ext.onPrimary,
            primaryContainer = ext.accentSoft,
            onPrimaryContainer = ext.accent,
            secondary = ext.accent,
            onSecondary = ext.onPrimary,
            secondaryContainer = ext.surfaceSecondary,
            onSecondaryContainer = ext.textPrimary,
            tertiary = ext.info,
            onTertiary = ext.onPrimary,
            tertiaryContainer = ext.primarySoft,
            onTertiaryContainer = ext.info,
            background = ext.background,
            onBackground = ext.textPrimary,
            surface = ext.surface,
            onSurface = ext.textPrimary,
            surfaceVariant = ext.surfaceSecondary,
            onSurfaceVariant = ext.textMuted,
            surfaceContainerLowest = ext.background,
            surfaceContainerLow = ext.surface,
            surfaceContainer = ext.surface,
            surfaceContainerHigh = ext.popover,
            surfaceContainerHighest = ext.surfaceSecondary,
            inverseSurface = ext.popover,
            inverseOnSurface = ext.textPrimary,
            inversePrimary = ext.primary,
            outline = ext.border,
            outlineVariant = ext.border,
            scrim = ext.scrim,
            error = ext.destructive,
            onError = ext.onPrimary,
            errorContainer = ext.destructive.copy(alpha = 0.16f),
            onErrorContainer = ext.destructive,
        )
    } else {
        lightColorScheme(
            primary = ext.primary,
            onPrimary = ext.onPrimary,
            primaryContainer = ext.accentSoft,
            onPrimaryContainer = ext.accent,
            secondary = ext.accent,
            onSecondary = ext.onPrimary,
            secondaryContainer = ext.surfaceSecondary,
            onSecondaryContainer = ext.textPrimary,
            tertiary = ext.info,
            onTertiary = ext.onPrimary,
            tertiaryContainer = ext.primarySoft,
            onTertiaryContainer = ext.info,
            background = ext.background,
            onBackground = ext.textPrimary,
            surface = ext.surface,
            onSurface = ext.textPrimary,
            surfaceVariant = ext.surfaceSecondary,
            onSurfaceVariant = ext.textMuted,
            surfaceContainerLowest = ext.background,
            surfaceContainerLow = ext.surface,
            surfaceContainer = ext.surface,
            surfaceContainerHigh = ext.popover,
            surfaceContainerHighest = ext.surfaceSecondary,
            inverseSurface = ext.popover,
            inverseOnSurface = ext.textPrimary,
            inversePrimary = ext.primary,
            outline = ext.border,
            outlineVariant = ext.border,
            scrim = ext.scrim,
            error = ext.destructive,
            onError = ext.onPrimary,
            errorContainer = ext.destructive.copy(alpha = 0.12f),
            onErrorContainer = ext.destructive,
        )
    }

    CompositionLocalProvider(
        LocalNotoColors provides ext,
        LocalNotoStrings provides NotoStrings.forLocale(locale),
    ) {
        MaterialTheme(
            colorScheme = scheme,
            content = content,
        )
    }
}

fun parseHexColor(hex: String?, fallback: Color = Color(0xFF4772FA)): Color {
    val clean = hex?.trim()?.removePrefix("#").orEmpty()
    if (clean.length != 6 && clean.length != 8) return fallback
    return runCatching {
        val parsed = clean.toLong(16)
        if (clean.length == 6) Color(0xFF000000L or parsed) else Color(parsed)
    }.getOrDefault(fallback)
}

fun colorFromRgb24(rgb: Long): Color = Color(0xFF000000L or (rgb and 0xFFFFFFL))
