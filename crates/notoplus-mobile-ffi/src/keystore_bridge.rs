use crate::error::MobileError;
use notoplus_platform::{CredentialStore, PlatformError, PlatformResult};
use std::sync::Arc;

/// Hardware-backed Android Keystore callback interface implemented by Kotlin `:core-rust`.
#[uniffi::export(callback_interface)]
pub trait AndroidSecretBridge: Send + Sync {
    /// Encrypts and persists `secret` under `service` + `account` inside Android Keystore.
    ///
    /// # Errors
    /// Returns `MobileError` if Android Keystore fails to encrypt or persist the secret.
    fn save_secret(
        &self,
        service: String,
        account: String,
        secret: String,
    ) -> Result<(), MobileError>;

    /// Loads and decrypts the secret for `service` + `account`, returning `None` if absent.
    ///
    /// # Errors
    /// Returns `MobileError` if Android Keystore fails to decrypt.
    fn load_secret(&self, service: String, account: String) -> Result<Option<String>, MobileError>;

    /// Deletes the encrypted secret entry for `service` + `account`.
    ///
    /// # Errors
    /// Returns `MobileError` if deletion fails.
    fn delete_secret(&self, service: String, account: String) -> Result<(), MobileError>;
}

/// Bridges the `UniFFI` `AndroidSecretBridge` callback into `notoplus_platform::CredentialStore`.
pub struct AndroidCredentialStoreAdapter {
    bridge: Arc<dyn AndroidSecretBridge>,
}

impl AndroidCredentialStoreAdapter {
    #[must_use]
    pub fn new(bridge: Arc<dyn AndroidSecretBridge>) -> Self {
        Self { bridge }
    }
}

impl CredentialStore for AndroidCredentialStoreAdapter {
    fn save_secret(&self, service: &str, account: &str, secret: &str) -> PlatformResult<()> {
        self.bridge
            .save_secret(service.to_string(), account.to_string(), secret.to_string())
            .map_err(|err| PlatformError::Operation {
                operation: "android_keystore_save_secret",
                detail: err.to_string(),
            })
    }

    fn load_secret(&self, service: &str, account: &str) -> PlatformResult<Option<String>> {
        self.bridge
            .load_secret(service.to_string(), account.to_string())
            .map_err(|err| PlatformError::Operation {
                operation: "android_keystore_load_secret",
                detail: err.to_string(),
            })
    }

    fn delete_secret(&self, service: &str, account: &str) -> PlatformResult<()> {
        self.bridge
            .delete_secret(service.to_string(), account.to_string())
            .map_err(|err| PlatformError::Operation {
                operation: "android_keystore_delete_secret",
                detail: err.to_string(),
            })
    }
}
