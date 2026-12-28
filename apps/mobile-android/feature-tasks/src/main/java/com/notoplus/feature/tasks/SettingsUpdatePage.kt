package com.notoplus.feature.tasks

import android.content.Intent
import android.net.Uri
import android.os.Build
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.ErrorOutline
import androidx.compose.material.icons.rounded.Info
import androidx.compose.material.icons.rounded.OpenInBrowser
import androidx.compose.material.icons.rounded.Security
import androidx.compose.material.icons.rounded.SystemUpdate
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoBanner
import com.notoplus.core.ui.components.NotoPrimaryButton
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.components.NotoSettingsDivider
import com.notoplus.core.ui.components.NotoSettingsGroup
import com.notoplus.core.ui.components.NotoSettingsRow
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import kotlinx.coroutines.launch
import uniffi.notoplus_mobile_ffi.MobileApkDownloadInputDto
import uniffi.notoplus_mobile_ffi.MobileUpdateCheckDto
import uniffi.notoplus_mobile_ffi.checkAndroidGithubUpdate
import uniffi.notoplus_mobile_ffi.downloadAndVerifyAndroidApk
import java.io.File
import java.util.Locale

@Composable
internal fun SettingsUpdatePage(
    versionName: String,
    updateHandler: AppUpdateHandler,
    onToast: (String) -> Unit,
) {
    val context = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current
    val scope = rememberCoroutineScope()
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val preferredAbi = remember { Build.SUPPORTED_ABIS.firstOrNull().orEmpty().ifBlank { "arm64-v8a" } }

    var checking by remember { mutableStateOf(false) }
    var downloading by remember { mutableStateOf(false) }
    var checkResult by remember { mutableStateOf<MobileUpdateCheckDto?>(null) }
    var errorMessage by remember { mutableStateOf<String?>(null) }
    var canInstall by remember { mutableStateOf(updateHandler.canInstallPackages(context)) }

    DisposableEffect(lifecycleOwner) {
        val obs = LifecycleEventObserver { _, ev ->
            if (ev == Lifecycle.Event.ON_RESUME) {
                canInstall = updateHandler.canInstallPackages(context)
            }
        }
        lifecycleOwner.lifecycle.addObserver(obs)
        onDispose { lifecycleOwner.lifecycle.removeObserver(obs) }
    }

    val runCheck: () -> Unit = {
        if (!checking && !downloading && updateHandler.isGitHubUpdaterEnabled) {
            checking = true
            errorMessage = null
            scope.launch {
                val res = runCatching {
                    NotoCoreRuntime.onIo {
                        checkAndroidGithubUpdate(
                            repo = updateHandler.githubUpdateRepo,
                            currentVersion = versionName,
                            preferredAbi = preferredAbi,
                        )
                    }
                }
                checking = false
                res.onSuccess { dto ->
                    checkResult = dto
                    if (!dto.isAvailable) onToast(s.updateUpToDate)
                }.onFailure { err ->
                    errorMessage = err.message ?: err.javaClass.simpleName
                }
            }
        }
    }

    val runDownloadAndInstall: (MobileUpdateCheckDto) -> Unit = { release ->
        if (!canInstall) {
            updateHandler.openUnknownSourcesSettings(context)
        } else if (!downloading && !checking) {
            downloading = true
            errorMessage = null
            scope.launch {
                val destDir = File(context.cacheDir, "updates").apply { mkdirs() }
                val res = runCatching {
                    NotoCoreRuntime.onIo {
                        downloadAndVerifyAndroidApk(
                            MobileApkDownloadInputDto(
                                tagName = release.tagName,
                                version = release.latestVersion,
                                htmlUrl = release.htmlUrl,
                                assetName = release.assetName,
                                assetDownloadUrl = release.assetDownloadUrl,
                                assetSizeBytes = release.assetSizeBytes,
                                checksumsUrl = release.checksumsUrl,
                                currentVersion = versionName,
                                destDir = destDir.absolutePath,
                            ),
                        )
                    }
                }
                downloading = false
                res.onSuccess { staged ->
                    onToast(s.updateSha256Verified)
                    if (!updateHandler.launchApkInstaller(context, staged.filePath)) {
                        errorMessage = "Could not open Android package installer."
                    }
                }.onFailure { err ->
                    errorMessage = err.message ?: err.javaClass.simpleName
                }
            }
        }
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(top = 10.dp, bottom = 36.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        if (updateHandler.isGitHubUpdaterEnabled && !canInstall) {
            item {
                Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp)) {
                    NotoBanner(
                        text = s.updateUnknownSourcesBanner,
                        toneColor = c.warning,
                        icon = Icons.Rounded.Security,
                        actionLabel = s.updateGrantPermission,
                        onAction = { updateHandler.openUnknownSourcesSettings(context) },
                    )
                }
            }
        }

        errorMessage?.let { err ->
            item {
                Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp)) {
                    NotoBanner(
                        text = err,
                        toneColor = c.destructive,
                        icon = Icons.Rounded.ErrorOutline,
                    )
                }
            }
        }

        item {
            NotoSettingsGroup(title = s.settingsCatUpdates) {
                NotoSettingsRow(
                    title = s.appVersionLabel,
                    subtitle = "${s.updateChannelGitHub} · ${updateHandler.githubUpdateRepo} ($preferredAbi)",
                    icon = Icons.Rounded.Info,
                    iconTint = c.primary,
                    valueText = "v$versionName",
                )
                NotoSettingsDivider()
                Column(
                    modifier = Modifier.fillMaxWidth().padding(14.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    NotoPrimaryButton(
                        text = if (checking) s.updateChecking else s.updateCheckNow,
                        onClick = runCheck,
                        enabled = !checking && !downloading,
                        loading = checking,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    val releasesUrl = checkResult?.htmlUrl?.takeIf { it.startsWith("https://") }
                        ?: "https://github.com/${updateHandler.githubUpdateRepo}/releases"
                    NotoSecondaryButton(
                        text = s.updateOpenReleases,
                        onClick = {
                            runCatching {
                                context.startActivity(
                                    Intent(Intent.ACTION_VIEW, Uri.parse(releasesUrl))
                                        .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
                                )
                            }
                        },
                        icon = Icons.Rounded.OpenInBrowser,
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            }
        }

        checkResult?.let { dto ->
            item {
                UpdateCheckResultCard(
                    dto = dto,
                    downloading = downloading,
                    canInstall = canInstall,
                    onDownload = { runDownloadAndInstall(dto) },
                )
            }
        }
    }
}

@Composable
private fun UpdateCheckResultCard(
    dto: MobileUpdateCheckDto,
    downloading: Boolean,
    canInstall: Boolean,
    onDownload: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    if (!dto.isAvailable) {
        Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp)) {
            NotoBanner(
                text = "${s.updateUpToDate} (v${dto.latestVersion})",
                toneColor = c.success,
                icon = Icons.Rounded.CheckCircle,
            )
        }
        return
    }
    val sizeMb = String.format(Locale.US, "%.2f MB", dto.assetSizeBytes.toDouble() / (1024.0 * 1024.0))
    NotoSettingsGroup(title = "${dto.tagName} · $sizeMb") {
        NotoSettingsRow(
            title = dto.assetName,
            subtitle = s.updateSha256Verified,
            icon = Icons.Rounded.SystemUpdate,
            iconTint = c.primary,
            trailingContent = { NotoBadge(text = s.updateAvailableBadge, toneColor = c.primary) },
        )
        if (dto.releaseNotes.isNotBlank()) {
            NotoSettingsDivider(insetStart = 14.dp)
            Text(
                text = dto.releaseNotes.lineSequence().take(8).joinToString("\n"),
                color = c.textMuted,
                fontSize = 12.sp,
                lineHeight = 18.sp,
                modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 10.dp),
            )
        }
        NotoSettingsDivider(insetStart = 14.dp)
        Row(modifier = Modifier.fillMaxWidth().padding(14.dp)) {
            NotoPrimaryButton(
                text = when {
                    downloading -> s.updateDownloading
                    !canInstall -> s.updateGrantPermission
                    else -> s.updateDownloadAndInstall
                },
                onClick = onDownload,
                enabled = !downloading,
                loading = downloading,
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
}
