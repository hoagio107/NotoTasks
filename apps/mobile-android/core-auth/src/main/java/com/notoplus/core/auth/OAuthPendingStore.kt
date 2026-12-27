package com.notoplus.core.auth

import android.content.Context

data class PendingPCloudSession(
    val clientId: String,
    val state: String,
)

data class PendingGooglePkceSession(
    val clientId: String,
    val redirectUri: String,
    val state: String,
    val codeVerifier: String,
)

/**
 * Persists ephemeral OAuth state/PKCE verifier across Chrome Custom Tabs process recreation
 * with synchronous commit, thread safety, and a strict 15-minute expiration TTL.
 */
object OAuthPendingStore {
    private const val PREFS_NAME = "notoplus_oauth_pending_v1"
    private const val K_PC_CLIENT = "pc_client"
    private const val K_PC_STATE = "pc_state"
    private const val K_PC_CREATED_AT = "pc_created_at"
    private const val K_GT_CLIENT = "gt_client"
    private const val K_GT_REDIRECT = "gt_redirect"
    private const val K_GT_STATE = "gt_state"
    private const val K_GT_VERIFIER = "gt_verifier"
    private const val K_GT_CREATED_AT = "gt_created_at"
    internal const val PENDING_TTL_MS = 15L * 60L * 1000L

    private fun prefs(context: Context) =
        context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    @Synchronized
    fun savePCloudPending(
        context: Context,
        clientId: String,
        state: String,
        nowMs: Long = System.currentTimeMillis(),
    ) {
        prefs(context).edit()
            .putString(K_PC_CLIENT, clientId.trim())
            .putString(K_PC_STATE, state.trim())
            .putLong(K_PC_CREATED_AT, nowMs)
            .commit()
    }

    @Synchronized
    fun consumePCloudPending(
        context: Context,
        nowMs: Long = System.currentTimeMillis(),
    ): PendingPCloudSession? {
        val p = prefs(context)
        val clientId = p.getString(K_PC_CLIENT, null)?.trim().orEmpty()
        val state = p.getString(K_PC_STATE, null)?.trim().orEmpty()
        val createdAt = p.getLong(K_PC_CREATED_AT, 0L)
        p.edit()
            .remove(K_PC_CLIENT)
            .remove(K_PC_STATE)
            .remove(K_PC_CREATED_AT)
            .commit()
        return validatePCloudSession(clientId, state, createdAt, nowMs)
    }

    @Synchronized
    fun saveGooglePending(
        context: Context,
        clientId: String,
        redirectUri: String,
        state: String,
        codeVerifier: String,
        nowMs: Long = System.currentTimeMillis(),
    ) {
        prefs(context).edit()
            .putString(K_GT_CLIENT, clientId.trim())
            .putString(K_GT_REDIRECT, redirectUri.trim())
            .putString(K_GT_STATE, state.trim())
            .putString(K_GT_VERIFIER, codeVerifier.trim())
            .putLong(K_GT_CREATED_AT, nowMs)
            .commit()
    }

    @Synchronized
    fun consumeGooglePending(
        context: Context,
        nowMs: Long = System.currentTimeMillis(),
    ): PendingGooglePkceSession? {
        val p = prefs(context)
        val clientId = p.getString(K_GT_CLIENT, null)?.trim().orEmpty()
        val redirectUri = p.getString(K_GT_REDIRECT, null)?.trim().orEmpty()
        val state = p.getString(K_GT_STATE, null)?.trim().orEmpty()
        val verifier = p.getString(K_GT_VERIFIER, null)?.trim().orEmpty()
        val createdAt = p.getLong(K_GT_CREATED_AT, 0L)
        p.edit()
            .remove(K_GT_CLIENT)
            .remove(K_GT_REDIRECT)
            .remove(K_GT_STATE)
            .remove(K_GT_VERIFIER)
            .remove(K_GT_CREATED_AT)
            .commit()
        return validateGoogleSession(clientId, redirectUri, state, verifier, createdAt, nowMs)
    }

    internal fun validatePCloudSession(
        clientId: String,
        state: String,
        createdAtMs: Long,
        nowMs: Long,
    ): PendingPCloudSession? {
        if (clientId.isEmpty() || state.isEmpty()) return null
        if (isExpired(createdAtMs, nowMs)) return null
        return PendingPCloudSession(clientId, state)
    }

    internal fun validateGoogleSession(
        clientId: String,
        redirectUri: String,
        state: String,
        verifier: String,
        createdAtMs: Long,
        nowMs: Long,
    ): PendingGooglePkceSession? {
        if (clientId.isEmpty() || redirectUri.isEmpty() || state.isEmpty() || verifier.isEmpty()) return null
        if (isExpired(createdAtMs, nowMs)) return null
        return PendingGooglePkceSession(clientId, redirectUri, state, verifier)
    }

    internal fun isExpired(createdAtMs: Long, nowMs: Long): Boolean {
        if (createdAtMs <= 0L) return true
        val elapsed = nowMs - createdAtMs
        return elapsed < 0L || elapsed > PENDING_TTL_MS
    }
}
