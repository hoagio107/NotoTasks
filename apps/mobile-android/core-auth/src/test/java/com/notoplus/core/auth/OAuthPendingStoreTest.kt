package com.notoplus.core.auth

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class OAuthPendingStoreTest {
    @Test
    fun pcloudPendingSessionRequiresClientIdStateAndValidTtl() {
        val now = 1_700_000_000_000L
        val valid = OAuthPendingStore.validatePCloudSession("pc_client", "csrf_123", now - 60_000L, now)
        assertNotNull(valid)
        assertEquals("pc_client", valid?.clientId)
        assertEquals("csrf_123", valid?.state)

        // Blank state or client ID must be rejected to prevent CSRF bypass
        assertNull(OAuthPendingStore.validatePCloudSession("pc_client", "", now - 1_000L, now))
        assertNull(OAuthPendingStore.validatePCloudSession("", "csrf_123", now - 1_000L, now))

        // Expired past 15-minute TTL must be rejected
        val expiredAt = now - OAuthPendingStore.PENDING_TTL_MS - 1L
        assertNull(OAuthPendingStore.validatePCloudSession("pc_client", "csrf_123", expiredAt, now))

        // Future timestamp (clock skew) must be rejected
        assertNull(OAuthPendingStore.validatePCloudSession("pc_client", "csrf_123", now + 5_000L, now))
    }

    @Test
    fun googlePkceSessionRequiresAllFourFieldsAndValidTtl() {
        val now = 1_700_000_000_000L
        val valid = OAuthPendingStore.validateGoogleSession(
            clientId = "g_client",
            redirectUri = "com.nototasks:/oauth2redirect",
            state = "pkce_state",
            verifier = "verifier_43_chars_minimum_test_value_1234567890",
            createdAtMs = now - 5_000L,
            nowMs = now,
        )
        assertNotNull(valid)
        assertEquals("pkce_state", valid?.state)

        assertNull(OAuthPendingStore.validateGoogleSession("g_client", "uri", "st", "", now - 5_000L, now))
        assertNull(OAuthPendingStore.validateGoogleSession("g_client", "", "st", "ver", now - 5_000L, now))
        assertTrue(OAuthPendingStore.isExpired(0L, now))
        assertFalse(OAuthPendingStore.isExpired(now - OAuthPendingStore.PENDING_TTL_MS, now))
    }
}
