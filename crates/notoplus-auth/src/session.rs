use crate::client_config::{
    ClientConfigSource, GoogleOAuthClientConfig, clear_client_config, detect_client_config_source,
    load_client_config, save_client_config,
};
use crate::error::{AuthError, AuthResult};
use crate::oauth::{
    GoogleOAuthEndpoints, GoogleUserInfo, StoredOAuthTokens, await_loopback_callback_async,
    build_google_auth_url, exchange_code_for_tokens_async, refresh_access_token_async,
    start_loopback_listener,
};
use crate::pkce::{generate_oauth_state, generate_pkce_pair};
use crate::workspace::{
    DEFAULT_WORKSPACE_COLORS, UserWorkspace, same_vault_path, sanitize_workspace_slug,
    vault_has_existing_data,
};
use chrono::Utc;
use notoplus_domain::models::{LocaleMode, ThemeMode};
use notoplus_platform::{CredentialStore, open_external_url, resolve_desktop_app_data_root};
use notoplus_storage::{
    VaultProfileKey, WorkspaceManifestInput, atomic_write_bytes, default_local_data_root,
    ensure_vault_structure, vault_dir_for_profile, write_active_workspace_manifest,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const GOOGLE_CRED_SERVICE: &str = "notoplus-google";
const ACCOUNTS_FILE: &str = "accounts.json";
const TOKEN_REFRESH_SKEW_MS: i64 = 60_000;
const OAUTH_TIMEOUT_SECS: u64 = 185;
pub const LOCAL_PROFILE_SUB: &str = "local-offline";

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_workspace_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountSummary {
    pub account: PublicGoogleAccount,
    pub is_active: bool,
    pub has_credentials: bool,
    pub workspace_count: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountsMetadataFile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_sub: Option<String>,
    #[serde(default)]
    pub accounts: Vec<PublicGoogleAccount>,
    #[serde(default)]
    pub workspaces: Vec<UserWorkspace>,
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
        if account.google_sub == LOCAL_PROFILE_SUB {
            return Ok(Some(account));
        }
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

    /// Activates a pure local-only profile (zero Google OAuth credentials required).
    ///
    /// # Errors
    /// Returns `AuthError` if reading/saving metadata or creating the local vault directory fails.
    pub fn sign_in_local_offline(
        &self,
        theme: ThemeMode,
        locale: LocaleMode,
    ) -> AuthResult<PublicGoogleAccount> {
        let mut meta = self.load_metadata()?;
        let existing = meta
            .accounts
            .iter()
            .find(|a| a.google_sub == LOCAL_PROFILE_SUB)
            .cloned();
        let resolved_vault = existing.as_ref().map_or_else(
            || vault_dir_for_profile(&self.data_dir, &VaultProfileKey::Local),
            |a| PathBuf::from(&a.vault_dir),
        );
        std::fs::create_dir_all(&resolved_vault)?;
        let display_name = match locale {
            LocaleMode::Vi => "Hồ sơ cục bộ",
            LocaleMode::En => "Local Profile",
        };
        let account = PublicGoogleAccount {
            google_sub: LOCAL_PROFILE_SUB.to_string(),
            email: "local@offline".to_string(),
            name: display_name.to_string(),
            picture_url: None,
            avatar_cache_path: None,
            vault_dir: resolved_vault.to_string_lossy().to_string(),
            last_synced_at: existing.as_ref().and_then(|a| a.last_synced_at),
            active_workspace_id: existing.and_then(|a| a.active_workspace_id),
        };
        if let Some(slot) = meta
            .accounts
            .iter_mut()
            .find(|a| a.google_sub == LOCAL_PROFILE_SUB)
        {
            *slot = account.clone();
        } else {
            meta.accounts.push(account.clone());
        }
        meta.active_sub = Some(LOCAL_PROFILE_SUB.to_string());
        self.save_metadata(&meta)?;
        self.sync_widget_manifest(&account, theme, locale)?;
        Ok(account)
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
            .unwrap_or_else(|| {
                vault_dir_for_profile(
                    &self.data_dir,
                    &VaultProfileKey::Google(userinfo.sub.clone()),
                )
            });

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
            active_workspace_id: meta
                .accounts
                .iter()
                .find(|a| a.google_sub == userinfo.sub)
                .and_then(|a| a.active_workspace_id.clone()),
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

    /// Updates the Local Vault path for the active Google account (and active workspace, if any) and syncs the widget manifest.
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
        let vault_str = vault_dir.to_string_lossy().to_string();
        let now_ms = Utc::now().timestamp_millis();
        let (updated, active_ws_id) = {
            let acc = meta
                .accounts
                .iter_mut()
                .find(|a| a.google_sub == sub)
                .ok_or(AuthError::NoActiveSession)?;
            acc.vault_dir.clone_from(&vault_str);
            (acc.clone(), acc.active_workspace_id.clone())
        };
        if let Some(ws_id) = active_ws_id
            && let Some(ws) = meta
                .workspaces
                .iter_mut()
                .find(|w| w.id == ws_id && w.owner_sub == sub)
        {
            ws.vault_dir = vault_str;
            ws.updated_at = now_ms;
        }
        self.save_metadata(&meta)?;
        self.sync_widget_manifest(&updated, theme, locale)?;
        Ok(updated)
    }

    /// Lists all known accounts (active first) with credential availability and workspace counts.
    ///
    /// # Errors
    /// Returns `AuthError` if reading `accounts.json` or querying the OS credential store fails.
    pub fn list_accounts(&self) -> AuthResult<Vec<AccountSummary>> {
        let meta = self.load_metadata()?;
        let active_sub = meta.active_sub.as_deref();
        let mut summaries = Vec::with_capacity(meta.accounts.len());
        for acc in meta.accounts {
            let is_active = active_sub == Some(acc.google_sub.as_str());
            let has_credentials = if acc.google_sub == LOCAL_PROFILE_SUB {
                true
            } else {
                self.cred_store
                    .load_secret(GOOGLE_CRED_SERVICE, &acc.google_sub)?
                    .is_some()
            };
            let workspace_count = meta
                .workspaces
                .iter()
                .filter(|ws| ws.owner_sub == acc.google_sub)
                .count();
            summaries.push(AccountSummary {
                account: acc,
                is_active,
                has_credentials,
                workspace_count,
            });
        }
        summaries.sort_by(|a, b| {
            b.is_active
                .cmp(&a.is_active)
                .then_with(|| a.account.email.cmp(&b.account.email))
        });
        Ok(summaries)
    }

    /// Switches active session to another saved account without deleting the previous account's keyring tokens.
    ///
    /// # Errors
    /// Returns `AuthError::AccountNotFound`, `AuthError::AccountCredentialsExpired`, or I/O/JSON errors.
    pub fn switch_account(
        &self,
        google_sub: &str,
        theme: ThemeMode,
        locale: LocaleMode,
    ) -> AuthResult<PublicGoogleAccount> {
        let mut meta = self.load_metadata()?;
        let target = meta
            .accounts
            .iter()
            .find(|a| a.google_sub == google_sub)
            .cloned()
            .ok_or_else(|| AuthError::AccountNotFound(google_sub.to_string()))?;
        if target.google_sub != LOCAL_PROFILE_SUB
            && self
                .cred_store
                .load_secret(GOOGLE_CRED_SERVICE, &target.google_sub)?
                .is_none()
        {
            return Err(AuthError::AccountCredentialsExpired(target.email));
        }
        std::fs::create_dir_all(Path::new(&target.vault_dir))?;
        meta.active_sub = Some(target.google_sub.clone());
        self.save_metadata(&meta)?;
        self.sync_widget_manifest(&target, theme, locale)?;
        Ok(target)
    }

    /// Removes a saved account and its workspace metadata (and deletes its OS keyring secret),
    /// preserving all local Vault files on disk. Returns the newly active account if one remains valid.
    ///
    /// # Errors
    /// Returns `AuthError` if deleting keyring secrets or updating `accounts.json` fails.
    pub fn remove_account(
        &self,
        google_sub: &str,
        theme: ThemeMode,
        locale: LocaleMode,
    ) -> AuthResult<Option<PublicGoogleAccount>> {
        let mut meta = self.load_metadata()?;
        if !meta.accounts.iter().any(|a| a.google_sub == google_sub) {
            return Err(AuthError::AccountNotFound(google_sub.to_string()));
        }
        let avatar_to_remove = meta
            .accounts
            .iter()
            .find(|a| a.google_sub == google_sub)
            .and_then(|a| a.avatar_cache_path.clone());
        if google_sub != LOCAL_PROFILE_SUB {
            self.cred_store
                .delete_secret(GOOGLE_CRED_SERVICE, google_sub)?;
        }
        if let Some(avatar_path) = avatar_to_remove {
            let _ = std::fs::remove_file(avatar_path);
        }
        meta.accounts.retain(|a| a.google_sub != google_sub);
        meta.workspaces.retain(|w| w.owner_sub != google_sub);
        let was_active = meta.active_sub.as_deref() == Some(google_sub);
        if was_active {
            meta.active_sub = None;
            for candidate in &meta.accounts {
                let has_creds = candidate.google_sub == LOCAL_PROFILE_SUB
                    || self
                        .cred_store
                        .load_secret(GOOGLE_CRED_SERVICE, &candidate.google_sub)?
                        .is_some();
                if has_creds {
                    meta.active_sub = Some(candidate.google_sub.clone());
                    break;
                }
            }
        }
        let next_active = meta
            .active_sub
            .as_deref()
            .and_then(|sub| meta.accounts.iter().find(|a| a.google_sub == sub).cloned());
        self.save_metadata(&meta)?;
        if let Some(acc) = next_active.as_ref() {
            self.sync_widget_manifest(acc, theme, locale)?;
        }
        Ok(next_active)
    }

    /// Saves a user-provided BYO Google OAuth Desktop client ID (and optional secret to OS keyring).
    ///
    /// # Errors
    /// Returns `AuthError` on empty client ID or persistence/keyring failure.
    pub fn configure_oauth_client(
        &self,
        client_id: &str,
        oauth_secret: Option<&str>,
    ) -> AuthResult<GoogleOAuthClientConfig> {
        save_client_config(
            &self.data_dir,
            self.cred_store.as_ref(),
            client_id,
            oauth_secret,
        )?;
        load_client_config(&self.data_dir, self.cred_store.as_ref())?
            .ok_or(AuthError::MissingClientId)
    }

    /// Clears user-configured BYO OAuth client metadata and its OS keyring secret.
    ///
    /// # Errors
    /// Returns `AuthError` if deleting the file or keyring entry fails.
    pub fn clear_oauth_client(&self) -> AuthResult<()> {
        clear_client_config(&self.data_dir, self.cred_store.as_ref())
    }

    /// Returns the active source of Google OAuth client configuration.
    ///
    /// # Errors
    /// Returns `AuthError` if reading metadata or querying keyring fails.
    pub fn client_config_source(&self) -> AuthResult<ClientConfigSource> {
        detect_client_config_source(&self.data_dir, self.cred_store.as_ref())
    }

    /// Lists all workspaces owned by `owner_sub`, sorted with the most recently updated first.
    ///
    /// # Errors
    /// Returns `AuthError` if reading `accounts.json` fails.
    pub fn list_workspaces_for_user(&self, owner_sub: &str) -> AuthResult<Vec<UserWorkspace>> {
        let meta = self.load_metadata()?;
        let mut list: Vec<UserWorkspace> = meta
            .workspaces
            .into_iter()
            .filter(|ws| ws.owner_sub == owner_sub)
            .collect();
        list.sort_by_key(|a| std::cmp::Reverse(a.updated_at));
        Ok(list)
    }

    /// Creates a new workspace (or activates an existing workspace pointing to `custom_vault_dir`) owned by the active Google user.
    ///
    /// # Errors
    /// Returns `AuthError` if no session is active, `name` is empty, or disk persistence fails.
    pub fn create_workspace_for_active(
        &self,
        name: &str,
        color_hex: &str,
        custom_vault_dir: Option<&Path>,
        theme: ThemeMode,
        locale: LocaleMode,
    ) -> AuthResult<(PublicGoogleAccount, UserWorkspace)> {
        self.create_workspace_with_icon_for_active(
            name,
            color_hex,
            None,
            custom_vault_dir,
            theme,
            locale,
        )
    }

    /// Creates a new workspace with an optional icon key owned by the active Google user.
    ///
    /// # Errors
    /// Returns `AuthError` if no session is active, `name` is empty, or disk persistence fails.
    pub fn create_workspace_with_icon_for_active(
        &self,
        name: &str,
        color_hex: &str,
        icon_name: Option<&str>,
        custom_vault_dir: Option<&Path>,
        theme: ThemeMode,
        locale: LocaleMode,
    ) -> AuthResult<(PublicGoogleAccount, UserWorkspace)> {
        let trimmed_name = name.trim();
        if trimmed_name.is_empty() {
            return Err(AuthError::EmptyWorkspaceName);
        }
        let mut meta = self.load_metadata()?;
        let sub = meta
            .active_sub
            .as_deref()
            .ok_or(AuthError::NoActiveSession)?
            .to_string();

        if let Some(dir) = custom_vault_dir
            && let Some(existing_id) = meta
                .workspaces
                .iter()
                .find(|ws| ws.owner_sub == sub && same_vault_path(Path::new(&ws.vault_dir), dir))
                .map(|ws| ws.id.clone())
        {
            return self.select_workspace_for_active(&existing_id, theme, locale);
        }

        let ws_id = uuid::Uuid::new_v4().to_string();
        let short_suffix: String = ws_id.chars().filter(|c| *c != '-').take(8).collect();
        let vault_path = custom_vault_dir.map_or_else(
            || {
                self.data_dir.join("Workspaces").join(format!(
                    "{}-{short_suffix}",
                    sanitize_workspace_slug(trimmed_name)
                ))
            },
            Path::to_path_buf,
        );
        ensure_vault_structure(&vault_path)?;

        let now_ms = Utc::now().timestamp_millis();
        let resolved_color = if color_hex.trim().is_empty() {
            DEFAULT_WORKSPACE_COLORS[0].to_string()
        } else {
            color_hex.trim().to_string()
        };
        let resolved_icon = icon_name
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let workspace = UserWorkspace {
            id: ws_id.clone(),
            owner_sub: sub.clone(),
            name: trimmed_name.to_string(),
            color_hex: resolved_color,
            icon_name: resolved_icon,
            vault_dir: vault_path.to_string_lossy().to_string(),
            created_at: now_ms,
            updated_at: now_ms,
        };
        meta.workspaces.push(workspace.clone());
        let updated_acc = {
            let acc = meta
                .accounts
                .iter_mut()
                .find(|a| a.google_sub == sub)
                .ok_or(AuthError::NoActiveSession)?;
            acc.active_workspace_id = Some(ws_id);
            acc.vault_dir.clone_from(&workspace.vault_dir);
            acc.clone()
        };
        self.save_metadata(&meta)?;
        self.sync_widget_manifest(&updated_acc, theme, locale)?;
        Ok((updated_acc, workspace))
    }

    /// Selects an existing workspace owned by the active Google user and syncs the widget manifest.
    ///
    /// # Errors
    /// Returns `AuthError` if no session is active, `workspace_id` does not belong to the active user, or persistence fails.
    pub fn select_workspace_for_active(
        &self,
        workspace_id: &str,
        theme: ThemeMode,
        locale: LocaleMode,
    ) -> AuthResult<(PublicGoogleAccount, UserWorkspace)> {
        let mut meta = self.load_metadata()?;
        let sub = meta
            .active_sub
            .as_deref()
            .ok_or(AuthError::NoActiveSession)?
            .to_string();
        let now_ms = Utc::now().timestamp_millis();
        let workspace = {
            let ws = meta
                .workspaces
                .iter_mut()
                .find(|w| w.id == workspace_id && w.owner_sub == sub)
                .ok_or_else(|| AuthError::WorkspaceNotFound(workspace_id.to_string()))?;
            ws.updated_at = now_ms;
            ws.clone()
        };
        ensure_vault_structure(Path::new(&workspace.vault_dir))?;
        let updated_acc = {
            let acc = meta
                .accounts
                .iter_mut()
                .find(|a| a.google_sub == sub)
                .ok_or(AuthError::NoActiveSession)?;
            acc.active_workspace_id = Some(workspace.id.clone());
            acc.vault_dir.clone_from(&workspace.vault_dir);
            acc.clone()
        };
        self.save_metadata(&meta)?;
        self.sync_widget_manifest(&updated_acc, theme, locale)?;
        Ok((updated_acc, workspace))
    }

    /// Updates a workspace's name, badge color, and optional icon for the active account.
    ///
    /// # Errors
    /// Returns `AuthError` on empty name, missing session, missing workspace, or disk failure.
    pub fn update_workspace_for_active(
        &self,
        workspace_id: &str,
        name: &str,
        color_hex: &str,
        icon_name: Option<&str>,
        theme: ThemeMode,
        locale: LocaleMode,
    ) -> AuthResult<(PublicGoogleAccount, UserWorkspace)> {
        let trimmed_name = name.trim();
        if trimmed_name.is_empty() {
            return Err(AuthError::EmptyWorkspaceName);
        }
        let mut meta = self.load_metadata()?;
        let sub = meta
            .active_sub
            .as_deref()
            .ok_or(AuthError::NoActiveSession)?
            .to_string();
        let now_ms = Utc::now().timestamp_millis();
        let workspace = {
            let ws = meta
                .workspaces
                .iter_mut()
                .find(|w| w.id == workspace_id && w.owner_sub == sub)
                .ok_or_else(|| AuthError::WorkspaceNotFound(workspace_id.to_string()))?;
            ws.name = trimmed_name.to_string();
            if !color_hex.trim().is_empty() {
                ws.color_hex = color_hex.trim().to_string();
            }
            ws.icon_name = icon_name
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            ws.updated_at = now_ms;
            ws.clone()
        };
        let acc = meta
            .accounts
            .iter()
            .find(|a| a.google_sub == sub)
            .cloned()
            .ok_or(AuthError::NoActiveSession)?;
        self.save_metadata(&meta)?;
        self.sync_widget_manifest(&acc, theme, locale)?;
        Ok((acc, workspace))
    }

    /// Removes a workspace from `accounts.json` metadata ONLY (never deletes files in the vault directory).
    /// If the removed workspace was active, activates the most recently updated remaining workspace if any.
    ///
    /// # Errors
    /// Returns `AuthError` if there is no active session, workspace does not exist, or saving metadata fails.
    pub fn delete_workspace_for_active(
        &self,
        workspace_id: &str,
        theme: ThemeMode,
        locale: LocaleMode,
    ) -> AuthResult<(PublicGoogleAccount, Option<UserWorkspace>)> {
        let mut meta = self.load_metadata()?;
        let sub = meta
            .active_sub
            .as_deref()
            .ok_or(AuthError::NoActiveSession)?
            .to_string();
        let prev_len = meta.workspaces.len();
        meta.workspaces
            .retain(|w| !(w.id == workspace_id && w.owner_sub == sub));
        if meta.workspaces.len() == prev_len {
            return Err(AuthError::WorkspaceNotFound(workspace_id.to_string()));
        }
        let next_ws = meta
            .workspaces
            .iter()
            .filter(|w| w.owner_sub == sub)
            .max_by_key(|w| w.updated_at)
            .cloned();
        let updated_acc = {
            let acc = meta
                .accounts
                .iter_mut()
                .find(|a| a.google_sub == sub)
                .ok_or(AuthError::NoActiveSession)?;
            if acc.active_workspace_id.as_deref() == Some(workspace_id) {
                if let Some(ref fallback) = next_ws {
                    acc.active_workspace_id = Some(fallback.id.clone());
                    acc.vault_dir.clone_from(&fallback.vault_dir);
                } else {
                    acc.active_workspace_id = None;
                }
            }
            acc.clone()
        };
        self.save_metadata(&meta)?;
        self.sync_widget_manifest(&updated_acc, theme, locale)?;
        Ok((updated_acc, next_ws))
    }

    /// Auto-registers a pre-existing legacy Vault directory as a workspace if it already holds data and the user has no workspaces yet.
    ///
    /// # Errors
    /// Returns `AuthError` if loading or updating `accounts.json` fails.
    pub fn ensure_legacy_workspace_if_needed(
        &self,
        theme: ThemeMode,
        locale: LocaleMode,
    ) -> AuthResult<Option<UserWorkspace>> {
        let Some(acc) = self.active_account()? else {
            return Ok(None);
        };
        let existing = self.list_workspaces_for_user(&acc.google_sub)?;
        if !existing.is_empty() {
            return Ok(None);
        }
        let vault_path = PathBuf::from(&acc.vault_dir);
        if !vault_has_existing_data(&vault_path) {
            return Ok(None);
        }
        let folder_name = vault_path
            .file_name()
            .and_then(|n| n.to_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("NotoPlus Vault");
        let (_updated, ws) = self.create_workspace_for_active(
            folder_name,
            DEFAULT_WORKSPACE_COLORS[0],
            Some(&vault_path),
            theme,
            locale,
        )?;
        Ok(Some(ws))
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

    /// Updates cached local avatar path for an account and persists `accounts.json`.
    ///
    /// # Errors
    /// Returns `AuthError` if loading or saving `accounts.json` fails.
    pub fn update_avatar_cache_path(
        &self,
        google_sub: &str,
        cache_path: &str,
    ) -> AuthResult<PublicGoogleAccount> {
        let mut meta = self.load_metadata()?;
        let updated = {
            let acc = meta
                .accounts
                .iter_mut()
                .find(|a| a.google_sub == google_sub)
                .ok_or(AuthError::NoActiveSession)?;
            acc.avatar_cache_path = Some(cache_path.to_string());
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
        if let Some(sub) = meta.active_sub.take()
            && sub != LOCAL_PROFILE_SUB
        {
            self.cred_store.delete_secret(GOOGLE_CRED_SERVICE, &sub)?;
        }
        self.save_metadata(&meta)?;
        Ok(())
    }

    /// Re-writes `active_workspace.json` for the currently active account with updated theme/locale.
    ///
    /// # Errors
    /// Returns `AuthError` if reading metadata or writing the widget manifest fails.
    pub fn sync_widget_manifest_for_active(
        &self,
        theme: ThemeMode,
        locale: LocaleMode,
    ) -> AuthResult<()> {
        if let Some(account) = self.active_account()? {
            self.sync_widget_manifest(&account, theme, locale)?;
        }
        Ok(())
    }

    fn sync_widget_manifest(
        &self,
        account: &PublicGoogleAccount,
        theme: ThemeMode,
        locale: LocaleMode,
    ) -> AuthResult<()> {
        let Some(widget_root) = self.widget_root_dir.as_deref() else {
            return Ok(());
        };
        let vault_path = Path::new(&account.vault_dir);
        write_active_workspace_manifest(&WorkspaceManifestInput {
            widget_root: Some(widget_root),
            account_id: &account.google_sub,
            account_name: &account.name,
            vault_dir: vault_path,
            theme,
            locale,
            now_ms: Utc::now().timestamp_millis(),
        })?;
        Ok(())
    }
}

async fn cache_google_avatar_async(
    http: &reqwest::Client,
    data_dir: &Path,
    google_sub: &str,
    picture_url: Option<&str>,
) -> Option<String> {
    let url = picture_url
        .map(str::trim)
        .filter(|u| u.starts_with("https://"))?;
    let resp = http
        .get(url)
        .timeout(Duration::from_secs(6))
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    let ext = if content_type.contains("png") {
        "png"
    } else if content_type.contains("webp") {
        "webp"
    } else {
        "jpg"
    };
    let bytes = resp.bytes().await.ok()?;
    if bytes.is_empty() || bytes.len() > 2_097_152 {
        return None;
    }
    let safe_sub: String = google_sub
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(48)
        .collect();
    let filename = format!(
        "{}.{ext}",
        if safe_sub.is_empty() {
            "avatar"
        } else {
            &safe_sub
        }
    );
    let path = data_dir.join("avatars").join(filename);
    atomic_write_bytes(&path, &bytes).ok()?;
    Some(path.to_string_lossy().to_string())
}

/// Parameters for running the Google `OAuth2` Authorization Code + PKCE loopback flow.
pub struct GoogleSignInParams<'a> {
    pub manager: &'a AuthSessionManager,
    pub cfg: &'a GoogleOAuthClientConfig,
    pub endpoints: &'a GoogleOAuthEndpoints,
    pub preferred_vault_dir: Option<&'a Path>,
    pub locale: LocaleMode,
    pub theme: ThemeMode,
    pub cancel_flag: Arc<AtomicBool>,
}

/// Runs the Google `OAuth2` Authorization Code + PKCE loopback flow with injectable endpoints & browser launcher.
///
/// # Errors
/// Returns `AuthError` on missing client ID, browser launch failure, cancellation, timeout, state mismatch, or token exchange error.
pub async fn run_google_pkce_sign_in_with_launcher_async<F>(
    params: GoogleSignInParams<'_>,
    launch_browser: F,
) -> AuthResult<PublicGoogleAccount>
where
    F: FnOnce(&str) -> AuthResult<()>,
{
    let (listener, port) = start_loopback_listener().await?;
    let redirect_uri = format!("http://127.0.0.1:{port}/oauth2callback");
    let pkce = generate_pkce_pair();
    let state = generate_oauth_state();
    let auth_url = build_google_auth_url(
        &params.cfg.client_id,
        &redirect_uri,
        &state,
        &pkce.challenge,
        params.endpoints,
    )?;
    launch_browser(&auth_url)?;

    let code = await_loopback_callback_async(
        listener,
        &state,
        Duration::from_secs(OAUTH_TIMEOUT_SECS),
        &params.cancel_flag,
        params.locale,
    )
    .await?;

    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()?;
    let (tokens, userinfo) = exchange_code_for_tokens_async(
        &http,
        params.cfg,
        &code,
        &pkce.verifier,
        &redirect_uri,
        params.endpoints,
    )
    .await?;

    let account = params.manager.complete_login(
        &userinfo,
        &tokens,
        params.preferred_vault_dir,
        params.theme,
        params.locale,
    )?;
    if let Some(cache_path) = cache_google_avatar_async(
        &http,
        params.manager.data_dir(),
        &account.google_sub,
        account.picture_url.as_deref(),
    )
    .await
        && let Ok(updated) = params
            .manager
            .update_avatar_cache_path(&account.google_sub, &cache_path)
    {
        return Ok(updated);
    }
    Ok(account)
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
    run_google_pkce_sign_in_with_launcher_async(
        GoogleSignInParams {
            manager,
            cfg,
            endpoints: &endpoints,
            preferred_vault_dir,
            locale,
            theme,
            cancel_flag,
        },
        |url| open_external_url(url).map_err(AuthError::Platform),
    )
    .await
}
