package com.notoplus.core.auth

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Cloud
import androidx.compose.material.icons.rounded.Sync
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
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoCard
import com.notoplus.core.ui.components.NotoConfirmDialog
import com.notoplus.core.ui.components.NotoDangerButton
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoPrimaryButton
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.PCloudAccountDto

@Composable
fun PCloudSyncSection(
    account: PCloudAccountDto?,
    embeddedClientId: String,
    redirectUri: String,
    isSyncing: Boolean,
    statusMessage: String?,
    isStatusError: Boolean = false,
    lastSyncedLabel: String? = null,
    onConnectBrowser: (String) -> Unit,
    onConnectPastedUrl: (String, String) -> Unit,
    onSyncNow: () -> Unit,
    onDisconnect: () -> Unit,
) {
    val context = LocalContext.current
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val hasEmbedded = embeddedClientId.isNotBlank()
    var typedClientId by remember { mutableStateOf("") }
    var pastedUrl by remember { mutableStateOf("") }
    var showDisconnectConfirm by remember { mutableStateOf(false) }

    LaunchedEffect(Unit) {
        if (!hasEmbedded) {
            typedClientId = NotoCoreRuntime.onIo { NotoCoreRuntime.readPCloudClientIdOverride(context) }
        }
    }
    LaunchedEffect(account?.uid) {
        if (account != null) {
            pastedUrl = ""
        }
    }

    NotoCard {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(s.pcloudSection, color = c.textPrimary, fontSize = 15.sp, fontWeight = FontWeight.SemiBold)
            if (account != null) {
                val region = if (account.locationId.toInt() == 2) s.pcloudRegionEu else s.pcloudRegionUs
                NotoBadge(region, c.success)
            }
        }
        Spacer(Modifier.height(10.dp))

        if (account != null) {
            Text(
                "${account.email} • ${account.apiHostname}",
                color = c.textMuted,
                fontSize = 13.sp,
            )
            if (!lastSyncedLabel.isNullOrBlank()) {
                Spacer(Modifier.height(4.dp))
                Text("${s.lastSyncedLabel}: $lastSyncedLabel", color = c.textMuted, fontSize = 11.sp)
            }
            Spacer(Modifier.height(12.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                NotoPrimaryButton(
                    text = if (isSyncing) s.pcloudSyncing else s.pcloudSyncNow,
                    onClick = onSyncNow,
                    loading = isSyncing,
                    icon = Icons.Rounded.Sync,
                    modifier = Modifier.weight(1f),
                )
                NotoDangerButton(
                    text = s.pcloudDisconnect,
                    onClick = { showDisconnectConfirm = true },
                )
            }
        } else {
            val effectiveId = if (hasEmbedded) embeddedClientId.trim() else typedClientId.trim()
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                if (!hasEmbedded) {
                    NotoInputField(
                        value = typedClientId,
                        onValueChange = { typedClientId = it },
                        placeholder = s.pcloudClientIdHint,
                        showClearButton = true,
                    )
                }
                NotoPrimaryButton(
                    text = s.pcloudConnect,
                    enabled = effectiveId.isNotBlank(),
                    onClick = { onConnectBrowser(effectiveId) },
                    icon = Icons.Rounded.Cloud,
                    modifier = Modifier.fillMaxWidth(),
                )
                Text("${s.redirectUriLabel}: $redirectUri", color = c.textMuted, fontSize = 11.sp)
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    NotoInputField(
                        value = pastedUrl,
                        onValueChange = { pastedUrl = it },
                        placeholder = s.pcloudPasteCallbackHint,
                        showClearButton = true,
                        modifier = Modifier.weight(1f),
                    )
                    NotoSecondaryButton(
                        text = s.pcloudPasteConnect,
                        enabled = effectiveId.isNotBlank() && pastedUrl.isNotBlank(),
                        onClick = { onConnectPastedUrl(effectiveId, pastedUrl) },
                    )
                }
            }
        }

        if (!statusMessage.isNullOrBlank()) {
            Spacer(Modifier.height(8.dp))
            Text(
                text = statusMessage,
                color = if (isStatusError) c.destructive else c.info,
                fontSize = 12.sp,
            )
        }
    }

    if (showDisconnectConfirm) {
        NotoConfirmDialog(
            title = s.confirmDisconnectTitle,
            message = s.confirmDisconnectMsg,
            confirmText = s.pcloudDisconnect,
            cancelText = s.cancel,
            onConfirm = {
                showDisconnectConfirm = false
                onDisconnect()
            },
            onDismiss = { showDisconnectConfirm = false },
        )
    }
}
