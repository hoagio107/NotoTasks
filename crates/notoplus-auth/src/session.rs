use crate::client_config::GoogleOAuthClientConfig;
use crate::error::{AuthError, AuthResult};
use crate::oauth::{
    GoogleOAuthEndpoints, GoogleUserInfo, StoredOAuthTokens, await_loopback_callback_async,
    build_google_auth_url, exchange_code_for_tokens_async, refresh_access_token_async,
    start_loopback_listener,
};
use crate::pkce::{generate_oauth_state, generate_pkce_pair};
use chrono::Utc;
use notoplus_domain::models::{ActiveWorkspaceManifest, LocaleMode, ThemeMode};
use notoplus_platform::{CredentialStore, open_external_url, resolve_desktop_app_data_root};
use notoplus_storage::{atomic_write_bytes, default_local_data_root, resolve_workspace_from_root};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const GOOGLE_CRED_SERVICE: &str = "notoplus-google";
const ACCOUNTS_FILE: &str = "accounts.json";
const TOKEN_REFRESH_SKEW_MS: i64 = 60_000;
const OAUTH_TIMEOUT_SECS: u64 = 185;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicGoogleAccount {
    pub google_sub: String,
    pub email: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_cache_path: Option<String>,
    pub vault_dir: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_synced_at: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountsMetadataFile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_sub: Option<String>,
    #[serde(default)]
    pub accounts: Vec<PublicGoogleAccount>,
}

pub struct AuthSessionManager {
    data_dir: PathBuf,
    widget_root_dir: Option<PathBuf>,
    cred_store: Arc<dyn CredentialStore>,
}

impl AuthSessionManager {
    #[must_use]
    pub fn with_paths(
        data_dir: PathBuf,
        widget_root_dir: Option<PathBuf>,
        cred_store: Arc<dyn CredentialStore>,
    ) -> Self {
        Self {
            data_dir,
            widget_root_dir,
            cred_store,
        }
    }

    /// Creates a production `AuthSessionManager` rooted at `%LOCALAPPDATA%\NotoPlus`.
    ///
    /// # Errors
    /// Returns `AuthError` if the local application data folder cannot be resolved.
    pub fn from_default_env(cred_store: Arc<dyn CredentialStore>) -> AuthResult<Self> {
        let data_dir = resolve_desktop_app_data_root()?;
        let widget_root_dir = default_local_data_root().ok();
        Ok(Self {
            data_dir,
            widget_root_dir,
            cred_store,
        })
    }

    #[must_use]
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    #[must_use]
    pub fn credential_store(&self) -> &dyn CredentialStore {
        self.cred_store.as_ref()
    }

    #[must_use]
    pub fn default_vault_dir(&self) -> PathBuf {
        self.data_dir.join("Vault")
    }

    fn accounts_path(&self) -> PathBuf {
        self.data_dir.join(ACCOUNTS_FILE)
    }

    /// Reads `accounts.json` locally (works offline without any network call).
    ///
    /// # Errors
    /// Returns `AuthError` if the file exists but cannot be read or parsed.
    pub fn load_metadata(&self) -> AuthResult<AccountsMetadataFile> {
        let path = self.accounts_path();
        if !path.is_file() {
            return Ok(AccountsMetadataFile::default());
        }
        let raw = std::fs::read_to_string(&path)?;
        if raw.trim().is_empty() {
            return Ok(AccountsMetadataFile::default());
        }
        serde_json::from_str::<AccountsMetadataFile>(&raw).map_err(|source| AuthError::Json {
            context: "accounts.json",
            source,
        })
    }

    fn save_metadata(&self, meta: &AccountsMetadataFile) -> AuthResult<()> {
        let json = serde_json::to_string_pretty(meta).map_err(|source| AuthError::Json {
            context: "accounts.json serialize",
            source,
        })?;
        atomic_write_bytes(&self.accounts_path(), json.as_bytes())?;
        Ok(())
    }

    /// Returns the currently selected public Google account, if signed in.
    ///
    /// # Errors
    /// Returns `AuthError` if `accounts.json` is malformed.
    pub fn active_account(&self) -> AuthResult<Option<PublicGoogleAccount>> {
        let meta = self.load_metadata()?;
        let Some(sub) = meta.active_sub.as_deref() else {
            return Ok(None);
        };
        Ok(meta.accounts.into_iter().find(|a| a.google_sub == sub))
    }

    /// Checks offline whether the active account exists and still has OS-stored OAuth credentials.
    ///
    /// # Errors
    /// Returns `AuthError` if reading metadata or checking the credential store fails.
    pub fn load_offline_active_session(&self) -> AuthResult<Option<PublicGoogleAccount>> {
        let Some(account) = self.active_account()? else {
            return Ok(None);
        };
        let has_tokens = self
            .cred_store
            .load_secret(GOOGLE_CRED_SERVICE, &account.google_sub)?
            .is_some();
        if has_tokens {
            Ok(Some(account))
        } else {
            Ok(None)
        }
    }

    fn store_tokens(&self, google_sub: &str, tokens: &StoredOAuthTokens) -> AuthResult<()> {
        let serialized = serde_json::to_string(tokens).map_err(|source| AuthError::Json {
            context: "oauth tokens serialize",
            source,
        })?;
        self.cred_store
            .save_secret(GOOGLE_CRED_SERVICE, google_sub, &serialized)?;
        Ok(())
    }

    fn load_tokens(&self, google_sub: &str) -> AuthResult<Option<StoredOAuthTokens>> {
        let Some(raw) = self
            .cred_store
            .load_secret(GOOGLE_CRED_SERVICE, google_sub)?
        else {
            return Ok(None);
        };
        let parsed: StoredOAuthTokens =
            serde_json::from_str(&raw).map_err(|source| AuthError::Json {
                context: "oauth tokens deserialize",
                source,
            })?;
        Ok(Some(parsed))
    }

    /// Persists a completed Google OAuth login (secrets to OS keyring, metadata to `accounts.json`, and syncs widget manifest).
    ///
    /// # Errors
    /// Returns `AuthError` if saving credentials, writing metadata, or syncing manifest fails.
    pub fn complete_login(
        &self,
        userinfo: &GoogleUserInfo,
        tokens: &StoredOAuthTokens,
        preferred_vault_dir: Option<&Path>,
        theme: ThemeMode,
        locale: LocaleMode,
    ) -> AuthResult<PublicGoogleAccount> {
        let mut meta = self.load_metadata()?;
        let existing_vault = meta
            .accounts
            .iter()
            .find(|a| a.google_sub == userinfo.sub)
            .map(|a| PathBuf::from(&a.vault_dir));
        let resolved_vault = preferred_vault_dir
            .map(Path::to_path_buf)
            .or(existing_vault)
            .unwrap_or_else(|| self.default_vault_dir());

        std::fs::create_dir_all(&resolved_vault)?;
        let mut merged_tokens = tokens.clone();
        if merged_tokens.refresh_token.is_none()
            && let Ok(Some(prev)) = self.load_tokens(&userinfo.sub)
        {
            merged_tokens.refresh_token = prev.refresh_token;
        }
        self.store_tokens(&userinfo.sub, &merged_tokens)?;

        let account = PublicGoogleAccount {
            google_sub: userinfo.sub.clone(),
            email: userinfo.email.clone(),
            name: userinfo.name.clone(),
            picture_url: userinfo.picture_url.clone(),
            avatar_cache_path: meta
                .accounts
                .iter()
                .find(|a| a.google_sub == userinfo.sub)
                .and_then(|a| a.avatar_cache_path.clone()),
            vault_dir: resolved_vault.to_string_lossy().to_string(),
            last_synced_at: meta
                .accounts
                .iter()
                .find(|a| a.google_sub == userinfo.sub)
                .and_then(|a| a.last_synced_at),
        };

        if let Some(slot) = meta
            .accounts
            .iter_mut()
            .find(|a| a.google_sub == userinfo.sub)
        {
            *slot = account.clone();
        } else {
            meta.accounts.push(account.clone());
        }
        meta.active_sub = Some(userinfo.sub.clone());
        self.save_metadata(&meta)?;
        self.sync_widget_manifest(&account, theme, locale)?;
        Ok(account)
    }

    /// Updates the Local Vault path for the active Google account and syncs the widget manifest.
    ///
    /// # Errors
    /// Returns `AuthError` if there is no active session or saving metadata fails.
    pub fn set_active_vault_dir(
        &self,
        vault_dir: &Path,
        theme: ThemeMode,
        locale: LocaleMode,
    ) -> AuthResult<PublicGoogleAccount> {
        std::fs::create_dir_all(vault_dir)?;
        let mut meta = self.load_metadata()?;
        let sub = meta
            .active_sub
            .as_deref()
            .ok_or(AuthError::NoActiveSession)?
            .to_string();
        let updated = {
            let acc = meta
                .accounts
                .iter_mut()
                .find(|a| a.google_sub == sub)
                .ok_or(AuthError::NoActiveSession)?;
            acc.vault_dir = vault_dir.to_string_lossy().to_string();
            acc.clone()
        };
        self.save_metadata(&meta)?;
        self.sync_widget_manifest(&updated, theme, locale)?;
        Ok(updated)
    }

    /// Returns a fresh `access_token`, automatically refreshing via `refresh_token` if expiring within 60s.
    ///
    /// # Errors
    /// Returns `AuthError` if not signed in, refresh token is absent, or Google's token endpoint rejects the request.
    pub async fn ensure_fresh_access_token_async(
        &self,
        http: &reqwest::Client,
        cfg: &GoogleOAuthClientConfig,
        endpoints: &GoogleOAuthEndpoints,
    ) -> AuthResult<String> {
        self.resolve_access_token_async(http, cfg, endpoints, false)
            .await
    }

    /// Forces a refresh of the active user's `access_token` via `refresh_token` (e.g. after HTTP 401).
    ///
    /// # Errors
    /// Returns `AuthError` if not signed in, refresh token is absent, or Google's token endpoint rejects the request.
    pub async fn force_refresh_access_token_async(
        &self,
        http: &reqwest::Client,
        cfg: &GoogleOAuthClientConfig,
        endpoints: &GoogleOAuthEndpoints,
    ) -> AuthResult<String> {
        self.resolve_access_token_async(http, cfg, endpoints, true)
            .await
    }

    async fn resolve_access_token_async(
        &self,
        http: &reqwest::Client,
        cfg: &GoogleOAuthClientConfig,
        endpoints: &GoogleOAuthEndpoints,
        force_refresh: bool,
    ) -> AuthResult<String> {
        let account = self.active_account()?.ok_or(AuthError::NoActiveSession)?;
        let mut tokens = self
            .load_tokens(&account.google_sub)?
            .ok_or(AuthError::NoActiveSession)?;
        let now_ms = Utc::now().timestamp_millis();
        if !force_refresh
            && now_ms + TOKEN_REFRESH_SKEW_MS < tokens.expires_at_ms
            && !tokens.access_token.is_empty()
        {
            return Ok(tokens.access_token);
        }

        let refresh = tokens
            .refresh_token
            .as_deref()
            .ok_or(AuthError::MissingRefreshToken)?;
        let (new_access, new_expires_at) =
            refresh_access_token_async(http, cfg, refresh, endpoints).await?;
        tokens.access_token.clone_from(&new_access);
        tokens.expires_at_ms = new_expires_at;
        self.store_tokens(&account.google_sub, &tokens)?;
        Ok(new_access)
    }

    /// Persists the latest successful sync timestamp onto the active account's public metadata.
    ///
    /// # Errors
    /// Returns `AuthError` if there is no active account or writing `accounts.json` fails.
    pub fn update_last_synced_at(&self, synced_at_ms: i64) -> AuthResult<PublicGoogleAccount> {
        let mut meta = self.load_metadata()?;
        let sub = meta
            .active_sub
            .as_deref()
            .ok_or(AuthError::NoActiveSession)?
            .to_string();
        let updated = {
            let acc = meta
                .accounts
                .iter_mut()
                .find(|a| a.google_sub == sub)
                .ok_or(AuthError::NoActiveSession)?;
            acc.last_synced_at = Some(synced_at_ms);
            acc.clone()
        };
        self.save_metadata(&meta)?;
        Ok(updated)
    }

    /// Signs out the active Google user by deleting OS keyring tokens while preserving all local Vault files.
    ///
    /// # Errors
    /// Returns `AuthError` if deleting keyring secrets or updating `accounts.json` fails.
    pub fn sign_out_active(&self) -> AuthResult<()> {
        let mut meta = self.load_metadata()?;
        if let Some(sub) = meta.active_sub.take() {
            self.cred_store.delete_secret(GOOGLE_CRED_SERVICE, &sub)?;
        }
        self.save_metadata(&meta)?;
        Ok(())
    }

    fn sync_widget_manifest(
        &self,
        account: &PublicGoogleAccount,
        theme: ThemeMode,
        locale: LocaleMode,
    ) -> AuthResult<()> {
        let Some(widget_root) = self.widget_root_dir.as_ref() else {
            return Ok(());
        };
        let resolved = resolve_workspace_from_root(widget_root);
        let tasks_path = PathBuf::from(&account.vault_dir)
            .join("task")
            .join("tasks.json");
        let manifest = ActiveWorkspaceManifest {
            account_id: account.google_sub.clone(),
            account_name: account.name.clone(),
            workspace_dir: account.vault_dir.clone(),
            tasks_path: tasks_path.to_string_lossy().to_string(),
            theme: theme.as_str().to_string(),
            locale: locale.as_str().to_string(),
            updated_at: u64::try_from(Utc::now().timestamp_millis().max(0)).unwrap_or(0),
            extra: std::collections::BTreeMap::new(),
        };
        let json = serde_json::to_string_pretty(&manifest).map_err(|source| AuthError::Json {
            context: "active_workspace.json serialize",
            source,
        })?;
        atomic_write_bytes(&resolved.manifest_path, json.as_bytes())?;
        Ok(())
    }
}

/// Runs the full interactive Google `OAuth2` Authorization Code + PKCE flow via system browser and loopback listener.
///
/// # Errors
/// Returns `AuthError` on missing client ID, browser launch failure, cancellation, timeout, state mismatch, or token exchange error.
pub async fn run_google_pkce_sign_in_async(
    manager: &AuthSessionManager,
    cfg: &GoogleOAuthClientConfig,
    preferred_vault_dir: Option<&Path>,
    locale: LocaleMode,
    theme: ThemeMode,
    cancel_flag: Arc<AtomicBool>,
) -> AuthResult<PublicGoogleAccount> {
    let endpoints = GoogleOAuthEndpoints::default();
    let (listener, port) = start_loopback_listener().await?;
    let redirect_uri = format!("http://127.0.0.1:{port}/oauth2callback");
    let pkce = generate_pkce_pair();
    let state = generate_oauth_state();
    let auth_url = build_google_auth_url(
        &cfg.client_id,
        &redirect_uri,
        &state,
        &pkce.challenge,
        &endpoints,
    )?;
    open_external_url(&auth_url)?;

    let code = await_loopback_callback_async(
        listener,
        &state,
        Duration::from_secs(OAUTH_TIMEOUT_SECS),
        &cancel_flag,
        locale,
    )
    .await?;

    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()?;
    let (tokens, userinfo) = exchange_code_for_tokens_async(
        &http,
        cfg,
        &code,
        &pkce.verifier,
        &redirect_uri,
        &endpoints,
    )
    .await?;

    manager.complete_login(&userinfo, &tokens, preferred_vault_dir, theme, locale)
}
