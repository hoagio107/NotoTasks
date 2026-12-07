use crate::error::PlatformResult;

/// OS-backed or in-memory secret store for OAuth tokens and sensitive credentials.
pub trait CredentialStore: Send + Sync {
    /// Stores `secret` under `service` + `account` (overwriting any previous value).
    ///
    /// # Errors
    /// Returns `PlatformError` if the underlying OS credential manager rejects the write.
    fn save_secret(&self, service: &str, account: &str, secret: &str) -> PlatformResult<()>;

    /// Reads the stored secret for `service` + `account`, returning `None` if not present.
    ///
    /// # Errors
    /// Returns `PlatformError` if the OS credential lookup fails unexpectedly.
    fn load_secret(&self, service: &str, account: &str) -> PlatformResult<Option<String>>;

    /// Deletes any secret stored under `service` + `account` (succeeds if already absent).
    ///
    /// # Errors
    /// Returns `PlatformError` if the OS credential delete call fails.
    fn delete_secret(&self, service: &str, account: &str) -> PlatformResult<()>;
}

/// Production Windows Credential Manager implementation of `CredentialStore`.
#[derive(Debug, Default, Clone, Copy)]
pub struct OsCredentialStore;

impl CredentialStore for OsCredentialStore {
    fn save_secret(&self, service: &str, account: &str, secret: &str) -> PlatformResult<()> {
        #[cfg(target_os = "windows")]
        {
            crate::win32_creds::cred_write(service, account, secret)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (service, account, secret);
            Err(crate::error::PlatformError::Operation {
                operation: "save_secret",
                detail: "OS credential store only implemented on Windows".to_string(),
            })
        }
    }

    fn load_secret(&self, service: &str, account: &str) -> PlatformResult<Option<String>> {
        #[cfg(target_os = "windows")]
        {
            crate::win32_creds::cred_read(service, account)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (service, account);
            Ok(None)
        }
    }

    fn delete_secret(&self, service: &str, account: &str) -> PlatformResult<()> {
        #[cfg(target_os = "windows")]
        {
            crate::win32_creds::cred_delete(service, account)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (service, account);
            Ok(())
        }
    }
}
