package com.notoplus.core.rust

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.KeyProperties
import android.util.Base64
import android.util.Log
import uniffi.notoplus_mobile_ffi.AndroidSecretBridge
import uniffi.notoplus_mobile_ffi.MobileException
import java.nio.charset.StandardCharsets
import java.security.KeyStore
import java.security.UnrecoverableKeyException
import javax.crypto.AEADBadTagException
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Hardware-backed Android Keystore (AES-256-GCM) credential store bridged into Rust via UniFFI.
 * Secrets are never written in plaintext to SharedPreferences or logs, and transient Keystore
 * errors never destroy persisted ciphertexts.
 */
class AndroidKeystoreVault(context: Context) : AndroidSecretBridge {
    private val prefs = context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    private val lock = Any()

    override fun saveSecret(service: String, account: String, secret: String) {
        synchronized(lock) {
            try {
                val encrypted = encryptWithRecovery(secret)
                val ok = prefs.edit().putString(entryKey(service, account), encrypted).commit()
                if (!ok) {
                    throw MobileException.Storage("Failed to flush encrypted secret to disk")
                }
            } catch (err: MobileException) {
                throw err
            } catch (err: Exception) {
                Log.e(TAG, "Keystore encryption failed for service=$service", err)
                throw MobileException.Auth("Keystore encryption failed: ${err.message ?: "unknown"}")
            }
        }
    }

    override fun loadSecret(service: String, account: String): String? {
        synchronized(lock) {
            val key = entryKey(service, account)
            val encoded = prefs.getString(key, null) ?: return null
            return try {
                val combined = Base64.decode(encoded, Base64.NO_WRAP)
                if (combined.size < MIN_PAYLOAD_BYTES) {
                    prefs.edit().remove(key).commit()
                    return null
                }
                val ivLen = combined[0].toInt() and 0xFF
                if (ivLen < MIN_IV_BYTES || combined.size <= 1 + ivLen) {
                    prefs.edit().remove(key).commit()
                    return null
                }
                val iv = combined.copyOfRange(1, 1 + ivLen)
                val ciphertext = combined.copyOfRange(1 + ivLen, combined.size)
                val cipher = Cipher.getInstance(TRANSFORMATION)
                cipher.init(Cipher.DECRYPT_MODE, getOrCreateSecretKey(), GCMParameterSpec(GCM_TAG_BITS, iv))
                String(cipher.doFinal(ciphertext), StandardCharsets.UTF_8)
            } catch (corrupt: AEADBadTagException) {
                Log.w(TAG, "Corrupt ciphertext detected for service=$service; clearing invalid entry", corrupt)
                prefs.edit().remove(key).commit()
                null
            } catch (badBase64: IllegalArgumentException) {
                Log.w(TAG, "Malformed secret encoding for service=$service; clearing invalid entry", badBase64)
                prefs.edit().remove(key).commit()
                null
            } catch (transientErr: Exception) {
                Log.e(TAG, "Transient Keystore read error for service=$service (preserving ciphertext)", transientErr)
                throw MobileException.Auth("Keystore temporarily unavailable: ${transientErr.message ?: "unknown"}")
            }
        }
    }

    override fun deleteSecret(service: String, account: String) {
        synchronized(lock) {
            prefs.edit().remove(entryKey(service, account)).commit()
        }
    }

    private fun encryptWithRecovery(secret: String): String {
        return try {
            encryptBytes(getOrCreateSecretKey(), secret)
        } catch (_: KeyPermanentlyInvalidatedException) {
            resetKeystoreAlias()
            encryptBytes(getOrCreateSecretKey(), secret)
        } catch (_: UnrecoverableKeyException) {
            resetKeystoreAlias()
            encryptBytes(getOrCreateSecretKey(), secret)
        }
    }

    private fun encryptBytes(key: SecretKey, secret: String): String {
        val cipher = Cipher.getInstance(TRANSFORMATION)
        cipher.init(Cipher.ENCRYPT_MODE, key)
        val iv = cipher.iv
        val encrypted = cipher.doFinal(secret.toByteArray(StandardCharsets.UTF_8))
        val combined = ByteArray(1 + iv.size + encrypted.size)
        combined[0] = iv.size.toByte()
        System.arraycopy(iv, 0, combined, 1, iv.size)
        System.arraycopy(encrypted, 0, combined, 1 + iv.size, encrypted.size)
        return Base64.encodeToString(combined, Base64.NO_WRAP)
    }

    private fun entryKey(service: String, account: String): String = "$service::$account"

    private fun resetKeystoreAlias() {
        runCatching {
            val ks = KeyStore.getInstance(ANDROID_KEYSTORE).apply { load(null) }
            if (ks.containsAlias(KEY_ALIAS)) {
                ks.deleteEntry(KEY_ALIAS)
            }
        }
    }

    private fun getOrCreateSecretKey(): SecretKey {
        val ks = KeyStore.getInstance(ANDROID_KEYSTORE).apply { load(null) }
        val existing = ks.getKey(KEY_ALIAS, null) as? SecretKey
        if (existing != null) return existing
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, ANDROID_KEYSTORE)
        val spec = KeyGenParameterSpec.Builder(
            KEY_ALIAS,
            KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT,
        )
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .build()
        generator.init(spec)
        return generator.generateKey()
    }

    private companion object {
        const val TAG = "NotoKeystoreVault"
        const val ANDROID_KEYSTORE = "AndroidKeyStore"
        const val KEY_ALIAS = "notoplus_mobile_aes_gcm_v1"
        const val PREFS_NAME = "notoplus_encrypted_secrets_v1"
        const val TRANSFORMATION = "AES/GCM/NoPadding"
        const val GCM_TAG_BITS = 128
        const val MIN_IV_BYTES = 12
        const val MIN_PAYLOAD_BYTES = 14
    }
}
