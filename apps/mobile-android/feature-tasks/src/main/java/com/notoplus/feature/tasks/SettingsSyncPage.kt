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
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.auth.PCloudSyncSection
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoCard
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoConfirmDialog
import com.notoplus.core.ui.components.NotoDangerButton
import com.notoplus.core.ui.components.NotoPrimaryButton
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.components.NotoSegmentedControl
import com.notoplus.core.ui.components.NotoSettingsControlBlock
import com.notoplus.core.ui.components.NotoSettingsDivider
import com.notoplus.core.ui.components.NotoSettingsGroup
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.MobileCloudProvider

@Composable
internal fun SettingsSyncPage(
    state: TasksUiState,
    vm: TasksViewModel,
    embeddedPCloudClientId: String,
    embeddedGoogleClientId: String,
    pcloudRedirectUri: String,
    googleRedirectUri: String,
) {
    val s = LocalNotoStrings.current
    var confirmDisconnectGoogle by remember { mutableStateOf(false) }

    val lastSyncLabel = remember(state.lastSyncedAtMs, state.dateFormat) {
        if (state.lastSyncedAtMs > 0L) {
            "${TaskDateHelpers.formatDate(state.lastSyncedAtMs, state.dateFormat)} ${TaskDateHelpers.formatTimeHm(state.lastSyncedAtMs)}"
        } else {
            null
        }
    }
    val intervals = listOf(15, 30, 60, 0)
    val providers = listOf(MobileCloudProvider.GOOGLE_DRIVE, MobileCloudProvider.P_CLOUD)
    val effGoogleId = embeddedGoogleClientId.trim()

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(top = 10.dp, bottom = 36.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        item {
            NotoSettingsGroup(title = s.cloudStorageModeLabel) {
                NotoSettingsControlBlock(
                    label = s.cloudStorageModeLabel,
                    subtitle = s.cloudStorageModeDesc,
                ) {
                    NotoSegmentedControl(
                        labels = listOf(s.cloudProviderGoogleDrive, s.cloudProviderPCloud),
                        selectedIndex = providers.indexOf(state.cloudProvider).coerceAtLeast(0),
                        onSelect = { vm.setCloudProvider(providers[it]) },
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
                NotoSettingsDivider(insetStart = 14.dp)
                NotoSettingsControlBlock(
                    label = s.syncIntervalLabel,
                    subtitle = lastSyncLabel?.let { "${s.lastSyncedLabel}: $it" },
                ) {
                    NotoSegmentedControl(
                        labels = intervals.map { if (it == 0) s.syncManualOnly else "${it}m" },
                        selectedIndex = intervals.indexOf(state.syncIntervalMinutes).coerceAtLeast(0),
                        onSelect = { vm.setSyncInterval(intervals[it]) },
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            }
        }

        item {
            Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp), verticalArrangement = Arrangement.spacedBy(14.dp)) {
                if (state.cloudProvider == MobileCloudProvider.GOOGLE_DRIVE) {
                    GoogleDriveStorageCard(
                        state = state,
                        lastSyncLabel = lastSyncLabel,
                        effGoogleId = effGoogleId,
                        onConnect = { vm.connectGoogleTasksBrowser(effGoogleId, googleRedirectUri) },
                        onSyncNow = { vm.syncNow(false) },
                        onDisconnect = { confirmDisconnectGoogle = true },
                    )
                } else {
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
                }

                GoogleTasksBridgeCard(
                    state = state,
                    effGoogleId = effGoogleId,
                    showDisconnect = state.cloudProvider == MobileCloudProvider.P_CLOUD,
                    onConnect = { vm.connectGoogleTasksBrowser(effGoogleId, googleRedirectUri) },
                    onToggleEnabled = { vm.setGoogleTasksEnabled(it) },
                    onRefreshLists = { vm.refreshGoogleTaskLists() },
                    onForceResync = { vm.syncNow(forceFullGtasks = true) },
                    onToggleMapping = { id, en, isProj, pid -> vm.toggleGoogleMapping(id, en, isProj, pid) },
                    onDisconnect = { confirmDisconnectGoogle = true },
                )
            }
        }
    }

    if (confirmDisconnectGoogle) {
        NotoConfirmDialog(
            title = s.confirmDisconnectTitle,
            message = s.confirmDisconnectMsg,
            confirmText = s.gdriveDisconnect,
            cancelText = s.cancel,
            onConfirm = { confirmDisconnectGoogle = false; vm.disconnectGoogleTasks() },
            onDismiss = { confirmDisconnectGoogle = false },
        )
    }
}

@Composable
private fun GoogleDriveStorageCard(
    state: TasksUiState,
    lastSyncLabel: String?,
    effGoogleId: String,
    onConnect: () -> Unit,
    onSyncNow: () -> Unit,
    onDisconnect: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    NotoCard {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(s.gdriveSection, color = c.textPrimary, fontSize = 15.sp, fontWeight = FontWeight.SemiBold)
            NotoBadge("nototasks_data.json", if (state.googleAccount != null) c.success else c.textMuted)
        }
        Spacer(Modifier.height(6.dp))
        Text(s.gdriveSubtitle, color = c.textMuted, fontSize = 12.sp)
        Spacer(Modifier.height(10.dp))
        if (state.googleAccount != null) {
            Text(state.googleAccount.email, color = c.textPrimary, fontSize = 13.sp, fontWeight = FontWeight.Medium)
            if (!lastSyncLabel.isNullOrBlank()) {
                Spacer(Modifier.height(4.dp))
                Text("${s.lastSyncedLabel}: $lastSyncLabel", color = c.textMuted, fontSize = 11.sp)
            }
            if (!state.syncStatusMessage.isNullOrBlank()) {
                Spacer(Modifier.height(4.dp))
                Text(
                    state.syncStatusMessage,
                    color = if (state.isSyncError) c.destructive else c.success,
                    fontSize = 12.sp,
                )
            }
            Spacer(Modifier.height(12.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                NotoPrimaryButton(
                    text = if (state.isSyncing) s.pcloudSyncing else s.gdriveSyncNow,
                    onClick = onSyncNow,
                    loading = state.isSyncing,
                    icon = Icons.Rounded.Sync,
                    modifier = Modifier.weight(1f),
                )
                NotoDangerButton(text = s.pcloudDisconnect, onClick = onDisconnect)
            }
        } else {
            if (effGoogleId.isBlank()) {
                Text(s.gdriveClientNotConfigured, color = c.warning, fontSize = 12.sp)
                Spacer(Modifier.height(8.dp))
            }
            NotoPrimaryButton(
                text = s.gdriveConnect,
                enabled = effGoogleId.isNotBlank(),
                icon = Icons.Rounded.Cloud,
                onClick = onConnect,
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
}

@Composable
private fun GoogleTasksBridgeCard(
    state: TasksUiState,
    effGoogleId: String,
    showDisconnect: Boolean,
    onConnect: () -> Unit,
    onToggleEnabled: (Boolean) -> Unit,
    onRefreshLists: () -> Unit,
    onForceResync: () -> Unit,
    onToggleMapping: (String, Boolean, Boolean, String?) -> Unit,
    onDisconnect: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val enabled = state.googleConfig?.isEnabled == true
    NotoCard {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Column(Modifier.weight(1f).padding(end = 8.dp)) {
                Text(s.gtasksSection, color = c.textPrimary, fontSize = 15.sp, fontWeight = FontWeight.SemiBold)
                Text(s.gtasksBridgeDesc, color = c.textMuted, fontSize = 12.sp)
            }
            if (state.googleAccount != null) {
                Switch(checked = enabled, onCheckedChange = onToggleEnabled)
            }
        }
        Spacer(Modifier.height(8.dp))
        if (state.googleAccount != null) {
            Text(state.googleAccount.email, color = c.textMuted, fontSize = 12.sp)
            if (enabled) {
                Spacer(Modifier.height(8.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    NotoSecondaryButton(s.gtasksRefreshLists, onRefreshLists, icon = Icons.Rounded.Refresh)
                    NotoSecondaryButton(s.gtasksForceResync, onForceResync, icon = Icons.Rounded.Sync)
                }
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
                                onClick = { onToggleMapping(m.googleTaskListId, m.isEnabled, !isProj, m.projectId) },
                            )
                        }
                        Switch(checked = m.isEnabled, onCheckedChange = { onToggleMapping(m.googleTaskListId, it, isProj, m.projectId) })
                    }
                }
            }
            if (showDisconnect) {
                Spacer(Modifier.height(10.dp))
                NotoDangerButton(s.gtasksDisconnect, onDisconnect, modifier = Modifier.fillMaxWidth())
            }
        } else {
            Text(s.gtasksSignInRequiredHint, color = c.textMuted, fontSize = 12.sp)
            Spacer(Modifier.height(8.dp))
            if (effGoogleId.isBlank()) {
                Text(s.gdriveClientNotConfigured, color = c.warning, fontSize = 12.sp)
                Spacer(Modifier.height(6.dp))
            }
            NotoPrimaryButton(
                text = s.gtasksConnect,
                enabled = effGoogleId.isNotBlank(),
                icon = Icons.Rounded.Cloud,
                onClick = onConnect,
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
}
