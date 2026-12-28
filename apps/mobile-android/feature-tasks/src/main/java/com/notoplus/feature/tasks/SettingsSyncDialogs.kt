package com.notoplus.feature.tasks

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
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
import androidx.compose.ui.window.DialogProperties
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoPrimaryButton
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.AccountVaultTransitionDto
import uniffi.notoplus_mobile_ffi.MobileCloudProvider

@Composable
internal fun AccountVaultOnboardingDialog(
    transition: AccountVaultTransitionDto,
    onMergeLocal: () -> Unit,
    onKeepSeparate: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val providerLabel = if (transition.provider == MobileCloudProvider.GOOGLE_DRIVE) {
        s.cloudProviderGoogleDrive
    } else {
        s.cloudProviderPCloud
    }
    val counts = buildString {
        append(transition.localTasksCount).append(' ').append(s.vaultUnitTasks)
        if (transition.localProjectsCount > 0u) append(" • ").append(transition.localProjectsCount).append(' ').append(s.vaultUnitProjects)
        if (transition.localHabitsCount > 0u) append(" • ").append(transition.localHabitsCount).append(' ').append(s.vaultUnitHabits)
        if (transition.localFocusCount > 0u) append(" • ").append(transition.localFocusCount).append(' ').append(s.vaultUnitFocus)
    }

    AlertDialog(
        onDismissRequest = {},
        properties = DialogProperties(dismissOnBackPress = false, dismissOnClickOutside = false),
        containerColor = c.popover,
        titleContentColor = c.textPrimary,
        textContentColor = c.textMuted,
        title = { Text(s.vaultOnboardingTitle, fontWeight = FontWeight.SemiBold) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    NotoBadge(providerLabel, c.primary)
                    Text(
                        transition.accountLabel,
                        color = c.textPrimary,
                        fontSize = 13.sp,
                        fontWeight = FontWeight.Medium,
                    )
                }
                Text(counts, color = c.primary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                Text(s.vaultOnboardingBody, color = c.textMuted, fontSize = 13.sp)
                Spacer(Modifier.height(2.dp))
                NotoPrimaryButton(
                    text = s.vaultOnboardingMergeBtn,
                    onClick = onMergeLocal,
                    modifier = Modifier.fillMaxWidth(),
                )
                NotoSecondaryButton(
                    text = s.vaultOnboardingSeparateBtn,
                    onClick = onKeepSeparate,
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        },
        confirmButton = {},
    )
}

@Composable
internal fun CloudDisconnectDialog(
    title: String,
    message: String,
    confirmText: String,
    onConfirm: (wipeLocalCache: Boolean) -> Unit,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var wipeCache by remember { mutableStateOf(false) }

    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = c.popover,
        titleContentColor = c.textPrimary,
        textContentColor = c.textMuted,
        title = { Text(title, fontWeight = FontWeight.SemiBold) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(message, fontSize = 14.sp)
                Row(
                    modifier = Modifier.fillMaxWidth().padding(top = 4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(Modifier.weight(1f).padding(end = 10.dp)) {
                        Text(s.vaultWipeCacheToggle, color = c.textPrimary, fontSize = 13.sp, fontWeight = FontWeight.Medium)
                        Text(s.vaultWipeCacheDesc, color = c.textMuted, fontSize = 11.sp)
                    }
                    Switch(checked = wipeCache, onCheckedChange = { wipeCache = it })
                }
            }
        },
        confirmButton = {
            TextButton(onClick = { onConfirm(wipeCache) }) {
                Text(confirmText, color = c.destructive, fontWeight = FontWeight.SemiBold)
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text(s.cancel, color = c.textMuted)
            }
        },
    )
}
