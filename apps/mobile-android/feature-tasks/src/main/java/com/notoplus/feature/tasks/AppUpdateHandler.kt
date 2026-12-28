package com.notoplus.feature.tasks

import android.content.Context

/**
 * Distribution-channel update boundary injected by `:app-nototasks` product flavors:
 * - `github` flavor enables Rust-verified GitHub Release APK download & Android installer handoff.
 * - `play` flavor is a pure no-op stub with zero `REQUEST_INSTALL_PACKAGES` or APK install code.
 */
interface AppUpdateHandler {
    val isGitHubUpdaterEnabled: Boolean
    val distributionChannel: String
    val githubUpdateRepo: String

    fun canInstallPackages(context: Context): Boolean
    fun openUnknownSourcesSettings(context: Context)
    fun launchApkInstaller(context: Context, apkPath: String): Boolean
}

object PlayStubUpdateHandler : AppUpdateHandler {
    override val isGitHubUpdaterEnabled: Boolean = false
    override val distributionChannel: String = "play"
    override val githubUpdateRepo: String = ""

    override fun canInstallPackages(context: Context): Boolean = false
    override fun openUnknownSourcesSettings(context: Context) = Unit
    override fun launchApkInstaller(context: Context, apkPath: String): Boolean = false
}
