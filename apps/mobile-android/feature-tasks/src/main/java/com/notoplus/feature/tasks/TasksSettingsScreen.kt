package com.notoplus.feature.tasks

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Cloud
import androidx.compose.material.icons.rounded.Info
import androidx.compose.material.icons.rounded.NightsStay
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material3.Switch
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.auth.PCloudSyncSection
import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.rust.AppThemeMode
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.components.NotoCard
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoConfirmDialog
import com.notoplus.core.ui.components.NotoDangerButton
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoPrimaryButton
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.components.NotoSegmentedControl
import com.notoplus.core.ui.components.NotoV1SectionHeader
import com.notoplus.core.ui.components.NotoV1SubHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.alarm.AlarmSyncCoordinator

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
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var googleClientInput by remember { mutableStateOf(embeddedGoogleClientId) }
    var confirmDisconnectGoogle by remember { mutableStateOf(false) }
    var scheduledAlarms by remember { mutableIntStateOf(0) }
    val versionName = remember {
        runCatching { context.packageManager.getPackageInfo(context.packageName, 0).versionName }.getOrDefault("2.0.0")
    }
    val lastSyncLabel = remember(state.lastSyncedAtMs, state.dateFormat) {
        if (state.lastSyncedAtMs > 0L) {
            "${TaskDateHelpers.formatDate(state.lastSyncedAtMs, state.dateFormat)} ${TaskDateHelpers.formatTimeHm(state.lastSyncedAtMs)}"
        } else {
            null
        }
    }

    LaunchedEffect(Unit) {
        val savedG = NotoCoreRuntime.onIo { NotoCoreRuntime.readGoogleClientIdOverride(context) }
        if (googleClientInput.isBlank() && savedG.isNotBlank()) googleClientInput = savedG
        scheduledAlarms = NotoCoreRuntime.onIo { AlarmSyncCoordinator.scheduledCount(context) }
    }

    val intervals = listOf(15, 30, 60, 0)
    val themeModes = listOf(AppThemeMode.SYSTEM, AppThemeMode.LIGHT, AppThemeMode.DARK)

    Column(Modifier.fillMaxSize()) {
        NotoV1SubHeader(title = s.tabSettings, subtitle = s.settingsSubtitle, onBack = { vm.selectTab(TasksTab.WORKSPACE) })
        NotoDivider(inset = 0.dp)
        LazyColumn(
            modifier = Modifier.weight(1f).fillMaxWidth(),
            contentPadding = PaddingValues(top = 8.dp, bottom = 36.dp),
        ) {
            item {
                NotoV1SectionHeader(s.appearanceSection, dotColor = c.primary)
                Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    NotoSegmentedControl(
                        labels = listOf(s.themeSystem, s.themeLight, s.themeDark),
                        selectedIndex = themeModes.indexOf(state.themeMode).coerceAtLeast(0),
                        onSelect = { vm.setThemeMode(themeModes[it]) },
                        modifier = Modifier.fillMaxWidth(),
                    )
                    NotoSegmentedControl(
                        labels = listOf("Tiếng Việt", "English"),
                        selectedIndex = if (state.locale == AppLocale.EN) 1 else 0,
                        onSelect = { vm.setLocale(if (it == 1) AppLocale.EN else AppLocale.VI) },
                        modifier = Modifier.fillMaxWidth(),
                    )
                    NotoSegmentedControl(
                        labels = listOf("DD/MM/YYYY", "MM/DD/YYYY"),
                        selectedIndex = if (state.dateFormat == AppDateFormat.MDY) 1 else 0,
                        onSelect = { vm.setDateFormat(if (it == 1) AppDateFormat.MDY else AppDateFormat.DMY) },
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Text(s.syncIntervalLabel, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.Medium)
                    NotoSegmentedControl(
                        labels = intervals.map { if (it == 0) s.syncManualOnly else "${it}m" },
                        selectedIndex = intervals.indexOf(state.syncIntervalMinutes).coerceAtLeast(0),
                        onSelect = { vm.setSyncInterval(intervals[it]) },
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
                NotoDivider()
                NotoListItem(
                    title = s.showLunarLabel,
                    leadingIcon = Icons.Rounded.NightsStay,
                    trailingContent = { Switch(checked = state.showLunar, onCheckedChange = { vm.setShowLunar(it) }) },
                    onClick = { vm.setShowLunar(!state.showLunar) },
                )
                NotoDivider()
                NotoListItem(
                    title = s.groupTimeBlocksLabel,
                    leadingIcon = Icons.Rounded.Schedule,
                    trailingContent = { Switch(checked = state.groupTimeBlocks, onCheckedChange = { vm.setGroupTimeBlocks(it) }) },
                    onClick = { vm.setGroupTimeBlocks(!state.groupTimeBlocks) },
                )
                NotoDivider(inset = 0.dp)
            }

            item {
                SettingsBackgroundReliabilitySection(onAlarmsResynced = { scheduledAlarms = it }, onToast = { vm.showToast(it) })
                NotoDivider(inset = 0.dp)
                SettingsAlarmAndVoiceSection(scheduledAlarms = scheduledAlarms, onToast = { vm.showToast(it) })
                NotoDivider(inset = 0.dp)
            }

            item {
                Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    PCloudSyncSection(
                        account = state.pcloudAccount,
                        embeddedClientId = embeddedPCloudClientId,
                        redirectUri = pcloudRedirectUri,
                        isSyncing = state.isSyncing,
                        statusMessage = state.syncStatusMessage,
                        isStatusError = state.isSyncError,
                        lastSyncedLabel = lastSyncLabel,
                        onConnectBrowser = { id -> vm.connectPCloudBrowser(id, pcloudRedirectUri, embeddedPCloudClientId.isNotBlank()) },
                        onConnectPastedUrl = { id, url -> vm.connectPCloudPastedUrl(id, url) },
                        onSyncNow = { vm.syncNow(false) },
                        onDisconnect = { vm.disconnectPCloud() },
                    )
                    NotoCard {
                        Text(s.gtasksSection, color = c.textPrimary, fontSize = 15.sp, fontWeight = FontWeight.SemiBold)
                        Spacer(Modifier.height(8.dp))
                        if (state.googleAccount != null) {
                            Text(state.googleAccount.email, color = c.textMuted, fontSize = 13.sp)
                            Spacer(Modifier.height(6.dp))
                            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                                Text(s.activeLabel, color = c.textPrimary, fontSize = 14.sp)
                                Switch(checked = state.googleConfig?.isEnabled ?: true, onCheckedChange = { vm.setGoogleTasksEnabled(it) })
                            }
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                NotoSecondaryButton(s.gtasksRefreshLists, { vm.refreshGoogleTaskLists() }, icon = Icons.Rounded.Refresh)
                                NotoSecondaryButton(s.gtasksForceResync, { vm.syncNow(forceFullGtasks = true) }, icon = Icons.Rounded.Sync)
                            }
                            Spacer(Modifier.height(6.dp))
                            NotoDangerButton(s.gtasksDisconnect, { confirmDisconnectGoogle = true }, modifier = Modifier.fillMaxWidth())
                            state.googleConfig?.mappings?.forEach { m ->
                                val isProj = m.targetIsProject
                                Row(
                                    modifier = Modifier.fillMaxWidth().padding(top = 8.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Column(Modifier.weight(1f)) {
                                        Text(m.googleTaskListTitle, color = c.textPrimary, fontSize = 13.sp)
                                        NotoChip(
                                            label = if (isProj) s.gtasksTargetProject else s.gtasksTargetInbox,
                                            selected = isProj,
                                            onClick = { vm.toggleGoogleMapping(m.googleTaskListId, m.isEnabled, !isProj, m.projectId) },
                                        )
                                    }
                                    Switch(checked = m.isEnabled, onCheckedChange = { vm.toggleGoogleMapping(m.googleTaskListId, it, isProj, m.projectId) })
                                }
                            }
                        } else {
                            if (embeddedGoogleClientId.isBlank()) {
                                NotoInputField(googleClientInput, { googleClientInput = it }, s.gtasksClientIdHint, showClearButton = true)
                                Spacer(Modifier.height(8.dp))
                            }
                            val effGoogle = embeddedGoogleClientId.ifBlank { googleClientInput.trim() }
                            NotoPrimaryButton(
                                text = s.gtasksConnect,
                                enabled = effGoogle.isNotBlank(),
                                icon = Icons.Rounded.Cloud,
                                onClick = { vm.connectGoogleTasksBrowser(effGoogle, googleRedirectUri) },
                                modifier = Modifier.fillMaxWidth(),
                            )
                        }
                    }
                }
            }

            item {
                NotoDivider(inset = 0.dp)
                NotoListItem(title = s.appVersionLabel, rightText = "v$versionName", leadingIcon = Icons.Rounded.Info)
            }
        }
    }

    if (confirmDisconnectGoogle) {
        NotoConfirmDialog(
            title = s.confirmDisconnectTitle,
            message = s.confirmDisconnectMsg,
            confirmText = s.gtasksDisconnect,
            cancelText = s.cancel,
            onConfirm = { confirmDisconnectGoogle = false; vm.disconnectGoogleTasks() },
            onDismiss = { confirmDisconnectGoogle = false },
        )
    }
}
