package com.notoplus.feature.tasks

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.NightsStay
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material3.Switch
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.rust.AppThemeMode
import com.notoplus.core.ui.components.NotoSegmentedControl
import com.notoplus.core.ui.components.NotoSettingsControlBlock
import com.notoplus.core.ui.components.NotoSettingsDivider
import com.notoplus.core.ui.components.NotoSettingsGroup
import com.notoplus.core.ui.components.NotoSettingsRow
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens

@Composable
internal fun SettingsAppearancePage(
    state: TasksUiState,
    vm: TasksViewModel,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val themeModes = listOf(AppThemeMode.SYSTEM, AppThemeMode.LIGHT, AppThemeMode.DARK)

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(top = 10.dp, bottom = 36.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        item {
            NotoSettingsGroup(title = s.appearanceSection) {
                NotoSettingsControlBlock(label = s.settingsThemeLabel) {
                    NotoSegmentedControl(
                        labels = listOf(s.themeSystem, s.themeLight, s.themeDark),
                        selectedIndex = themeModes.indexOf(state.themeMode).coerceAtLeast(0),
                        onSelect = { vm.setThemeMode(themeModes[it]) },
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
                NotoSettingsDivider(insetStart = 14.dp)
                NotoSettingsControlBlock(label = s.settingsLanguageLabel) {
                    NotoSegmentedControl(
                        labels = listOf("Tiếng Việt", "English"),
                        selectedIndex = if (state.locale == AppLocale.EN) 1 else 0,
                        onSelect = { vm.setLocale(if (it == 1) AppLocale.EN else AppLocale.VI) },
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
                NotoSettingsDivider(insetStart = 14.dp)
                NotoSettingsControlBlock(label = s.settingsDateFormatLabel) {
                    NotoSegmentedControl(
                        labels = listOf("DD/MM/YYYY", "MM/DD/YYYY"),
                        selectedIndex = if (state.dateFormat == AppDateFormat.MDY) 1 else 0,
                        onSelect = { vm.setDateFormat(if (it == 1) AppDateFormat.MDY else AppDateFormat.DMY) },
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            }
        }

        item {
            NotoSettingsGroup(title = s.settingsGroupCalendarDisplay) {
                NotoSettingsRow(
                    title = s.showLunarLabel,
                    icon = Icons.Rounded.NightsStay,
                    iconTint = c.primary,
                    trailingContent = { Switch(checked = state.showLunar, onCheckedChange = { vm.setShowLunar(it) }) },
                    onClick = { vm.setShowLunar(!state.showLunar) },
                )
                NotoSettingsDivider()
                NotoSettingsRow(
                    title = s.groupTimeBlocksLabel,
                    icon = Icons.Rounded.Schedule,
                    iconTint = c.info,
                    trailingContent = { Switch(checked = state.groupTimeBlocks, onCheckedChange = { vm.setGroupTimeBlocks(it) }) },
                    onClick = { vm.setGroupTimeBlocks(!state.groupTimeBlocks) },
                )
            }
        }
    }
}
