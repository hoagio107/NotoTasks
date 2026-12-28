package com.hoagio107.nototasks

import android.content.Context
import com.notoplus.feature.tasks.AppUpdateHandler

/**
 * Google Play distribution flavor handler: pure no-op stub with zero sideload permissions
 * or direct installer handoff code.
 */
object FlavorUpdateHandler : AppUpdateHandler {
    override val isGitHubUpdaterEnabled: Boolean = BuildConfig.ENABLE_GITHUB_UPDATER
    override val distributionChannel: String = BuildConfig.DISTRIBUTION_CHANNEL
    override val githubUpdateRepo: String = BuildConfig.GITHUB_UPDATE_REPO

    override fun canInstallPackages(context: Context): Boolean = false
    override fun openUnknownSourcesSettings(context: Context) = Unit
    override fun launchApkInstaller(context: Context, apkPath: String): Boolean = false
}
