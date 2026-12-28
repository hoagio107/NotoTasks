package com.hoagio107.nototasks

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.Settings
import android.util.Log
import androidx.core.content.FileProvider
import com.notoplus.feature.tasks.AppUpdateHandler
import java.io.File

/**
 * GitHub Release distribution flavor handler: verifies the downloaded APK resides inside
 * `cacheDir/updates` and hands it off to the Android package installer via scoped `FileProvider`.
 */
object FlavorUpdateHandler : AppUpdateHandler {
    private const val TAG = "GitHubUpdateHandler"
    private const val APK_MIME = "application/vnd.android.package-archive"

    override val isGitHubUpdaterEnabled: Boolean = BuildConfig.ENABLE_GITHUB_UPDATER
    override val distributionChannel: String = BuildConfig.DISTRIBUTION_CHANNEL
    override val githubUpdateRepo: String = BuildConfig.GITHUB_UPDATE_REPO

    override fun canInstallPackages(context: Context): Boolean =
        runCatching { context.packageManager.canRequestPackageInstalls() }.getOrDefault(false)

    override fun openUnknownSourcesSettings(context: Context) {
        val intent = Intent(
            Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
            Uri.parse("package:${context.packageName}"),
        ).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        runCatching { context.startActivity(intent) }
            .onFailure { Log.w(TAG, "Failed opening unknown sources settings: ${it.message}") }
    }

    override fun launchApkInstaller(context: Context, apkPath: String): Boolean {
        val updatesRoot = File(context.cacheDir, "updates").canonicalFile
        val apkFile = File(apkPath).canonicalFile
        if (!apkFile.isFile || !apkFile.path.startsWith(updatesRoot.path + File.separator)) {
            Log.w(TAG, "Rejected APK path outside scoped updates cache directory")
            return false
        }
        return runCatching {
            val uri = FileProvider.getUriForFile(
                context,
                "${context.packageName}.update_provider",
                apkFile,
            )
            val intent = Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(uri, APK_MIME)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            context.startActivity(intent)
            true
        }.getOrElse { err ->
            Log.w(TAG, "Failed launching APK installer: ${err.message}")
            false
        }
    }
}
