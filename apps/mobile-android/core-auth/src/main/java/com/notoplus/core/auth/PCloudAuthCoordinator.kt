package com.notoplus.core.auth

import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.browser.customtabs.CustomTabsIntent
import com.notoplus.core.rust.NotoCoreRuntime
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import uniffi.notoplus_mobile_ffi.PCloudAccountDto

/**
 * Coordinates pCloud OAuth2 Token Flow (zero client_secret) via Chrome Custom Tabs + Rust Core.
 * Enforces strict CSRF state verification on every BROWSABLE deep-link callback.
 */
object PCloudAuthCoordinator {
    fun resolveEffectiveClientId(context: Context, embeddedClientId: String, typedInput: String): String {
        val embedded = embeddedClientId.trim()
        if (embedded.isNotEmpty()) return embedded
        val typed = typedInput.trim()
        if (typed.isNotEmpty()) return typed
        return NotoCoreRuntime.readPCloudClientIdOverride(context)
    }

    suspend fun launchBrowserAuth(
        context: Context,
        clientId: String,
        redirectUri: String,
        isEmbedded: Boolean,
    ): Result<Unit> = runCatching {
        val cleanId = clientId.trim()
        require(cleanId.isNotEmpty()) { "Missing pCloud Client ID" }
        val start = NotoCoreRuntime.onIo {
            if (!isEmbedded) {
                NotoCoreRuntime.savePCloudClientIdOverride(context, cleanId)
            }
            val begun = NotoCoreRuntime.authEngine(context).beginPcloudAuth(cleanId, redirectUri)
            OAuthPendingStore.savePCloudPending(context, cleanId, begun.state)
            begun
        }
        withContext(Dispatchers.Main) {
            val customTabs = CustomTabsIntent.Builder().setShowTitle(true).build()
            customTabs.intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            customTabs.launchUrl(context, Uri.parse(start.authorizeUrl))
        }
    }

    suspend fun handleCallbackUri(
        context: Context,
        callbackUri: Uri,
        @Suppress("UNUSED_PARAMETER") embeddedClientId: String,
    ): Result<PCloudAccountDto> = NotoCoreRuntime.onIo {
        runCatching {
            val pending = OAuthPendingStore.consumePCloudPending(context)
                ?: error("OAuth session expired or invalid; please initiate sign-in again")
            NotoCoreRuntime.authEngine(context).completePcloudAuth(
                clientId = pending.clientId,
                redirectUrl = callbackUri.toString(),
                expectedState = pending.state,
            )
        }
    }

    suspend fun connectFromPastedUrl(
        context: Context,
        clientId: String,
        pastedUrl: String,
    ): Result<PCloudAccountDto> = NotoCoreRuntime.onIo {
        runCatching {
            val cleanId = clientId.trim()
            val cleanUrl = pastedUrl.trim()
            require(cleanId.isNotEmpty()) { "Missing pCloud Client ID" }
            require(cleanUrl.isNotEmpty()) { "Missing callback URL" }
            NotoCoreRuntime.authEngine(context).completePcloudAuth(
                clientId = cleanId,
                redirectUrl = cleanUrl,
                expectedState = null,
            )
        }
    }

    suspend fun disconnect(context: Context): Result<Unit> = NotoCoreRuntime.onIo {
        runCatching { NotoCoreRuntime.authEngine(context).disconnectPcloud() }
    }
}
