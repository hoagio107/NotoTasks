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
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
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
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.components.NotoCard
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoConfirmDialog
import com.notoplus.core.ui.components.NotoDangerButton
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoPrimaryButton
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.components.NotoSegmentedControl
import com.notoplus.core.ui.components.NotoSettingsControlBlock
import com.notoplus.core.ui.components.NotoSettingsGroup
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens

@Composable
internal fun SettingsSyncPage(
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

    LaunchedEffect(Unit) {
        val savedG = NotoCoreRuntime.onIo { NotoCoreRuntime.readGoogleClientIdOverride(context) }
        if (googleClientInput.isBlank() && savedG.isNotBlank()) googleClientInput = savedG
    }

    val lastSyncLabel = remember(state.lastSyncedAtMs, state.dateFormat) {
        if (state.lastSyncedAtMs > 0L) {
            "${TaskDateHelpers.formatDate(state.lastSyncedAtMs, state.dateFormat)} ${TaskDateHelpers.formatTimeHm(state.lastSyncedAtMs)}"
        } else {
            null
        }
    }
    val intervals = listOf(15, 30, 60, 0)

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(top = 10.dp, bottom = 36.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        item {
            NotoSettingsGroup(title = s.syncIntervalLabel) {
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
                        Spacer(Modifier.height(8.dp))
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
