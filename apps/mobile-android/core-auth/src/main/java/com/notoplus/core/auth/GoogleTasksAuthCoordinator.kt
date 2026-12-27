package com.notoplus.core.auth

import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.browser.customtabs.CustomTabsIntent
import com.notoplus.core.rust.NotoCoreRuntime
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import uniffi.notoplus_mobile_ffi.GoogleAccountDto

/**
 * Optional Google Tasks-only OAuth2 PKCE launcher (no Google Play Services, no Drive scope).
 */
object GoogleTasksAuthCoordinator {
    suspend fun launchBrowserPkce(
        context: Context,
        clientId: String,
        redirectUri: String,
    ): Result<Unit> = runCatching {
        val cleanId = clientId.trim()
        require(cleanId.isNotEmpty()) { "Missing Google OAuth Client ID" }
        val start = NotoCoreRuntime.onIo {
            NotoCoreRuntime.saveGoogleClientIdOverride(context, cleanId)
            val begun = NotoCoreRuntime.authEngine(context).beginGoogleTasksPkce(cleanId, redirectUri)
            OAuthPendingStore.saveGooglePending(context, cleanId, redirectUri, begun.state, begun.codeVerifier)
            begun
        }
        withContext(Dispatchers.Main) {
            val customTabs = CustomTabsIntent.Builder().setShowTitle(true).build()
            customTabs.intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            customTabs.launchUrl(context, Uri.parse(start.authorizeUrl))
        }
    }

    suspend fun handleCallbackUri(context: Context, callbackUri: Uri): Result<GoogleAccountDto> =
        NotoCoreRuntime.onIo {
            runCatching {
                val pending = OAuthPendingStore.consumeGooglePending(context)
                    ?: error("No pending Google Tasks PKCE session")
                NotoCoreRuntime.authEngine(context).completeGoogleTasksPkce(
                    clientId = pending.clientId,
                    expectedRedirect = pending.redirectUri,
                    callbackUrl = callbackUri.toString(),
                    codeVerifier = pending.codeVerifier,
                    expectedState = pending.state,
                )
            }
        }

    suspend fun disconnect(context: Context): Result<Unit> = NotoCoreRuntime.onIo {
        runCatching { NotoCoreRuntime.authEngine(context).disconnectGoogleTasks() }
    }
}
