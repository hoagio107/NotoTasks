package com.notoplus.feature.tasks

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Alarm
import androidx.compose.material.icons.rounded.BatteryAlert
import androidx.compose.material.icons.rounded.Cloud
import androidx.compose.material.icons.rounded.Info
import androidx.compose.material.icons.rounded.NightsStay
import androidx.compose.material.icons.rounded.Palette
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.Shield
import androidx.compose.material3.Switch
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.rust.AppThemeMode
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoBanner
import com.notoplus.core.ui.components.NotoSegmentedControl
import com.notoplus.core.ui.components.NotoSettingsControlBlock
import com.notoplus.core.ui.components.NotoSettingsDivider
import com.notoplus.core.ui.components.NotoSettingsGroup
import com.notoplus.core.ui.components.NotoSettingsRow
import com.notoplus.core.ui.components.NotoV1SubHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.alarm.AlarmReliabilityHelper
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import uniffi.notoplus_mobile_ffi.MobileCloudProvider

@Composable
fun TasksSettingsScreen(
    state: TasksUiState,
    vm: TasksViewModel,
    embeddedPCloudClientId: String,
    embeddedGoogleClientId: String,
    pcloudRedirectUri: String,
    googleRedirectUri: String,
) {
    val context = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current
    val s = LocalNotoStrings.current
    var scheduledAlarms by remember { mutableIntStateOf(0) }
    var needsReliability by remember { mutableStateOf(AlarmReliabilityHelper.needsReliabilityAttention(context)) }
    val versionName = remember {
        runCatching { context.packageManager.getPackageInfo(context.packageName, 0).versionName }
            .getOrNull().orEmpty().ifBlank { "2.0.0" }
    }

    LaunchedEffect(Unit) {
        scheduledAlarms = NotoCoreRuntime.onIo { AlarmSyncCoordinator.scheduledCount(context) }
    }
    DisposableEffect(lifecycleOwner) {
        val obs = LifecycleEventObserver { _, ev ->
            if (ev == Lifecycle.Event.ON_RESUME) {
                needsReliability = AlarmReliabilityHelper.needsReliabilityAttention(context)
            }
        }
        lifecycleOwner.lifecycle.addObserver(obs)
        onDispose { lifecycleOwner.lifecycle.removeObserver(obs) }
    }

    val pageTitle = when (state.settingsPage) {
        SettingsPage.HUB -> s.tabSettings
        SettingsPage.APPEARANCE -> s.settingsCatAppearance
        SettingsPage.ALARMS -> s.settingsCatAlarms
        SettingsPage.RELIABILITY -> s.settingsCatReliability
        SettingsPage.SYNC -> s.settingsCatSync
    }
    val pageSubtitle = if (state.settingsPage == SettingsPage.HUB) s.settingsSubtitle else null
    val onBack: () -> Unit = {
        if (state.settingsPage == SettingsPage.HUB) vm.selectTab(TasksTab.WORKSPACE) else vm.selectSettingsPage(SettingsPage.HUB)
    }

    Column(Modifier.fillMaxSize()) {
        NotoV1SubHeader(title = pageTitle, subtitle = pageSubtitle, onBack = onBack)
        AnimatedContent(
            targetState = state.settingsPage,
            transitionSpec = { fadeIn() togetherWith fadeOut() },
            label = "settings_page",
            modifier = Modifier.weight(1f).fillMaxWidth(),
        ) { page ->
            when (page) {
                SettingsPage.HUB -> SettingsHubContent(
                    state = state,
                    needsReliability = needsReliability,
                    scheduledAlarms = scheduledAlarms,
                    versionName = versionName,
                    onOpenPage = { vm.selectSettingsPage(it) },
                )
                SettingsPage.APPEARANCE -> SettingsAppearancePage(state = state, vm = vm)
                SettingsPage.ALARMS -> SettingsAlarmsPage(onToast = { vm.showToast(it) })
                SettingsPage.RELIABILITY -> SettingsReliabilityPage(
                    scheduledAlarms = scheduledAlarms,
                    onAlarmsResynced = { scheduledAlarms = it },
                    onToast = { vm.showToast(it) },
                )
                SettingsPage.SYNC -> SettingsSyncPage(
                    state = state,
                    vm = vm,
                    embeddedPCloudClientId = embeddedPCloudClientId,
                    embeddedGoogleClientId = embeddedGoogleClientId,
                    pcloudRedirectUri = pcloudRedirectUri,
                    googleRedirectUri = googleRedirectUri,
                )
            }
        }
    }
}

@Composable
private fun SettingsHubContent(
    state: TasksUiState,
    needsReliability: Boolean,
    scheduledAlarms: Int,
    versionName: String,
    onOpenPage: (SettingsPage) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val themeSummary = when (state.themeMode) {
        AppThemeMode.SYSTEM -> s.themeSystem
        AppThemeMode.LIGHT -> s.themeLight
        AppThemeMode.DARK -> s.themeDark
    }
    val localeSummary = if (state.locale == AppLocale.EN) "EN" else "VI"
    val syncConnected = if (state.cloudProvider == MobileCloudProvider.GOOGLE_DRIVE) state.googleAccount != null else state.pcloudAccount != null
    val syncProviderName = if (state.cloudProvider == MobileCloudProvider.GOOGLE_DRIVE) s.cloudProviderGoogleDrive else s.cloudProviderPCloud

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(top = 8.dp, bottom = 36.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        if (needsReliability) {
            item {
                Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp)) {
                    NotoBanner(
                        text = s.reliabilityBannerText,
                        toneColor = c.warning,
                        icon = Icons.Rounded.BatteryAlert,
                        actionLabel = s.reliabilityBannerAction,
                        onAction = { onOpenPage(SettingsPage.RELIABILITY) },
                    )
                }
            }
        }

        item {
            NotoSettingsGroup(title = s.settingsGroupGeneral) {
                NotoSettingsRow(
                    title = s.settingsCatAppearance,
                    subtitle = s.settingsCatAppearanceDesc,
                    icon = Icons.Rounded.Palette,
                    iconTint = c.primary,
                    valueText = "$themeSummary · $localeSummary",
                    hasChevron = true,
                    onClick = { onOpenPage(SettingsPage.APPEARANCE) },
                )
                NotoSettingsDivider()
                NotoSettingsRow(
                    title = s.settingsCatAlarms,
                    subtitle = s.settingsCatAlarmsDesc,
                    icon = Icons.Rounded.Alarm,
                    iconTint = c.warning,
                    hasChevron = true,
                    onClick = { onOpenPage(SettingsPage.ALARMS) },
                )
            }
        }

        item {
            NotoSettingsGroup(title = s.settingsGroupSystem) {
                NotoSettingsRow(
                    title = s.settingsCatReliability,
                    subtitle = s.settingsCatReliabilityDesc,
                    icon = Icons.Rounded.Shield,
                    iconTint = if (needsReliability) c.destructive else c.success,
                    trailingContent = {
                        NotoBadge(
                            text = if (needsReliability) "!" else "$scheduledAlarms",
                            toneColor = if (needsReliability) c.destructive else c.success,
                        )
                    },
                    hasChevron = true,
                    onClick = { onOpenPage(SettingsPage.RELIABILITY) },
                )
                NotoSettingsDivider()
                NotoSettingsRow(
                    title = s.settingsCatSync,
                    subtitle = "$syncProviderName · ${s.settingsCatSyncDesc}",
                    icon = Icons.Rounded.Cloud,
                    iconTint = c.info,
                    trailingContent = {
                        NotoBadge(
                            text = if (syncConnected) s.settingsStatusConnected else s.settingsStatusNotConnected,
                            toneColor = if (syncConnected) c.success else c.textMuted,
                        )
                    },
                    hasChevron = true,
                    onClick = { onOpenPage(SettingsPage.SYNC) },
                )
                NotoSettingsDivider()
                NotoSettingsRow(
                    title = s.appVersionLabel,
                    icon = Icons.Rounded.Info,
                    iconTint = c.textMuted,
                    valueText = "v$versionName",
                )
            }
        }
    }
}

@Composable
private fun SettingsAppearancePage(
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
