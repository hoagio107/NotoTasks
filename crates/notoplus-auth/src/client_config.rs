use crate::error::{AuthError, AuthResult};
use notoplus_platform::CredentialStore;
use notoplus_storage::atomic_write_bytes;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const GOOGLE_OAUTH_SCOPES: &str = "openid email profile https://www.googleapis.com/auth/drive.file https://www.googleapis.com/auth/tasks";
const OAUTH_CLIENT_FILE: &str = "oauth_client.json";
const CRED_CLIENT_SERVICE: &str = "notoplus-oauth-client";
const CRED_CLIENT_ACCOUNT: &str = "desktop-secret";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientConfigSource {
    RuntimeEnv,
    UserStored,
    EmbeddedBuild,
    Unconfigured,
}

#[derive(Clone, PartialEq, Eq)]
pub struct GoogleOAuthClientConfig {
    pub client_id: String,
    pub client_secret: Option<String>,
}

impl std::fmt::Debug for GoogleOAuthClientConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GoogleOAuthClientConfig")
            .field("client_id", &self.client_id)
            .field(
                "client_secret",
                &self.client_secret.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct StoredOAuthClientPublicFile {
    #[serde(default)]
    client_id: String,
}

fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn read_runtime_env_config() -> Option<GoogleOAuthClientConfig> {
    let client_id = non_empty_env("NOTOPLUS_GOOGLE_CLIENT_ID")
        .or_else(|| non_empty_env("VITE_GOOGLE_DESKTOP_CLIENT_ID"))?;
    let client_secret = non_empty_env("NOTOPLUS_GOOGLE_CLIENT_SECRET")
        .or_else(|| non_empty_env("VITE_GOOGLE_DESKTOP_CLIENT_SECRET"));

    Some(GoogleOAuthClientConfig {
        client_id,
        client_secret,
    })
}

fn read_embedded_backend_config() -> Option<GoogleOAuthClientConfig> {
    let client_id = option_env!("NOTOPLUS_EMBEDDED_GOOGLE_CLIENT_ID")
        .or(option_env!("NOTOPLUS_GOOGLE_CLIENT_ID"))
        .or(option_env!("VITE_GOOGLE_DESKTOP_CLIENT_ID"))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)?;
    let client_secret = option_env!("NOTOPLUS_EMBEDDED_GOOGLE_CLIENT_SECRET")
        .or(option_env!("NOTOPLUS_GOOGLE_CLIENT_SECRET"))
        .or(option_env!("VITE_GOOGLE_DESKTOP_CLIENT_SECRET"))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    Some(GoogleOAuthClientConfig {
        client_id,
        client_secret,
    })
}

fn load_stored_client_config(
    data_dir: &Path,
    store: &dyn CredentialStore,
) -> AuthResult<Option<GoogleOAuthClientConfig>> {
    let path = data_dir.join(OAUTH_CLIENT_FILE);
    if !path.is_file() {
        return Ok(None);
    }
    let raw = std::fs::read_to_string(&path)?;
    if raw.trim().is_empty() {
        return Ok(None);
    }
    let parsed: StoredOAuthClientPublicFile =
        serde_json::from_str(&raw).map_err(|source| AuthError::Json {
            context: "oauth_client.json",
            source,
        })?;
    let client_id = parsed.client_id.trim().to_string();
    if client_id.is_empty() {
        return Ok(None);
    }
    let client_secret = store
        .load_secret(CRED_CLIENT_SERVICE, CRED_CLIENT_ACCOUNT)?
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    Ok(Some(GoogleOAuthClientConfig {
        client_id,
        client_secret,
    }))
}

/// Loads OAuth desktop client configuration:
/// 1) runtime environment variables (`NOTOPLUS_GOOGLE_CLIENT_ID`),
/// 2) per-profile `oauth_client.json` + OS credential store,
/// 3) backend build-time embedded configuration (`build.rs` + `.env.local`).
///
/// # Errors
/// Returns `AuthError` if reading metadata JSON or the credential store fails.
pub fn load_client_config(
    data_dir: &Path,
    store: &dyn CredentialStore,
) -> AuthResult<Option<GoogleOAuthClientConfig>> {
    if let Some(cfg) = read_runtime_env_config() {
        return Ok(Some(cfg));
    }
    if let Some(cfg) = load_stored_client_config(data_dir, store)? {
        return Ok(Some(cfg));
    }
    Ok(read_embedded_backend_config())
}

/// Saves OAuth desktop client configuration, storing only the public `client_id` on disk and the optional `client_secret` in the OS credential store.
///
/// # Errors
/// Returns `AuthError` on empty client ID, filesystem write error, or credential store failure.
pub fn save_client_config(
    data_dir: &Path,
    store: &dyn CredentialStore,
    client_id: &str,
    client_secret: Option<&str>,
) -> AuthResult<()> {
    let trimmed_id = client_id.trim();
    if trimmed_id.is_empty() {
        return Err(AuthError::MissingClientId);
    }

    let file_data = StoredOAuthClientPublicFile {
        client_id: trimmed_id.to_string(),
    };
    let json = serde_json::to_string_pretty(&file_data).map_err(|source| AuthError::Json {
        context: "oauth_client.json",
        source,
    })?;
    atomic_write_bytes(&data_dir.join(OAUTH_CLIENT_FILE), json.as_bytes())?;

    if let Some(secret) = client_secret.map(str::trim).filter(|s| !s.is_empty()) {
        store.save_secret(CRED_CLIENT_SERVICE, CRED_CLIENT_ACCOUNT, secret)?;
    } else {
        store.delete_secret(CRED_CLIENT_SERVICE, CRED_CLIENT_ACCOUNT)?;
    }
    Ok(())
}

/// Detects where the effective Google OAuth client configuration originates.
///
/// # Errors
/// Returns `AuthError` if reading `oauth_client.json` or the OS credential store fails.
pub fn detect_client_config_source(
    data_dir: &Path,
    store: &dyn CredentialStore,
) -> AuthResult<ClientConfigSource> {
    if read_runtime_env_config().is_some() {
        return Ok(ClientConfigSource::RuntimeEnv);
    }
    if load_stored_client_config(data_dir, store)?.is_some() {
        return Ok(ClientConfigSource::UserStored);
    }
    if read_embedded_backend_config().is_some() {
        return Ok(ClientConfigSource::EmbeddedBuild);
    }
    Ok(ClientConfigSource::Unconfigured)
}

/// Removes user-stored `oauth_client.json` and deletes any OS-stored desktop OAuth secret.
///
/// # Errors
/// Returns `AuthError` if removing the metadata file or clearing the credential store fails.
pub fn clear_client_config(data_dir: &Path, store: &dyn CredentialStore) -> AuthResult<()> {
    let path = data_dir.join(OAUTH_CLIENT_FILE);
    if path.is_file() {
        std::fs::remove_file(&path)?;
    }
    store.delete_secret(CRED_CLIENT_SERVICE, CRED_CLIENT_ACCOUNT)?;
    Ok(())
}
