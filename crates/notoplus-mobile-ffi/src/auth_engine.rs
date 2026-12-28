use crate::dto_auth::{
    GoogleAccountDto, GooglePkceStartDto, GoogleTaskListMappingDto, GoogleTasksConfigDto,
    MobileCloudProvider, PCloudAccountDto, PCloudAuthStartDto,
};
use crate::error::{MobileError, MobileResult};
use crate::keystore_bridge::{AndroidCredentialStoreAdapter, AndroidSecretBridge};
use crate::runtime::shared_mobile_runtime;
use notoplus_auth::{
    AuthSessionManager, GOOGLE_OAUTH_SCOPES, GoogleOAuthClientConfig, GoogleOAuthEndpoints,
    LOCAL_PROFILE_SUB, PCloudAccountMeta, build_pcloud_auth_url,
    connect_pcloud_from_redirect_url_verified_async, disconnect_pcloud,
    exchange_code_for_tokens_async, generate_oauth_state, generate_pkce_pair,
    load_active_pcloud_bearer, load_pcloud_account_meta,
};
use notoplus_platform::CredentialStore;
use notoplus_storage::{
    VaultProfileKey, claim_legacy_vault_if_unowned, clear_pending_onboarding_marker,
    load_pending_onboarding_marker, vault_dir_for_profile,
};
use notoplus_sync::{
    AccessTokenSource, AuthTokenSourceAdapter, GoogleTaskListMapping, GoogleTaskTargetType,
    GoogleTasksApi as _, GoogleTasksEndpoints, GoogleTasksHttpClient,
    load_google_tasks_sync_config, merge_discovered_google_lists, save_google_tasks_sync_config,
};
use parking_lot::RwLock;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use url::Url;

const GOOGLE_CLIENT_ID_FILE: &str = "google_mobile_client_id.txt";
const CLOUD_PROVIDER_FILE: &str = "cloud_provider.txt";

fn extract_code_and_state(redirect_url: &str) -> MobileResult<(String, String)> {
    let parsed = Url::parse(redirect_url.trim()).map_err(|err| MobileError::Auth {
        detail: format!("Invalid redirect URL: {err}"),
    })?;
    let params: HashMap<String, String> = parsed.query_pairs().into_owned().collect();
    if let Some(err) = params.get("error").filter(|s| !s.trim().is_empty()) {
        return Err(MobileError::Auth {
            detail: err.clone(),
        });
    }
    let code = params
        .get("code")
        .filter(|s| !s.trim().is_empty())
        .cloned()
        .ok_or_else(|| MobileError::Auth {
            detail: "Missing authorization code in Google redirect".to_string(),
        })?;
    let state = params.get("state").cloned().unwrap_or_default();
    Ok((code, state))
}

fn load_saved_google_client_id(data_dir: &Path) -> Option<String> {
    std::fs::read_to_string(data_dir.join(GOOGLE_CLIENT_ID_FILE))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn resolve_mobile_profile_key(
    provider: MobileCloudProvider,
    google_acct: Option<&GoogleAccountDto>,
    pcloud_meta: Option<&PCloudAccountMeta>,
) -> (VaultProfileKey, String, MobileCloudProvider) {
    match provider {
        MobileCloudProvider::GoogleDrive => {
            if let Some(g) = google_acct {
                (
                    VaultProfileKey::Google(g.sub.clone()),
                    g.email.clone(),
                    MobileCloudProvider::GoogleDrive,
                )
            } else if let Some(p) = pcloud_meta {
                (
                    VaultProfileKey::PCloud(p.uid),
                    p.email.clone(),
                    MobileCloudProvider::PCloud,
                )
            } else {
                (
                    VaultProfileKey::Local,
                    "Local".to_string(),
                    MobileCloudProvider::GoogleDrive,
                )
            }
        }
        MobileCloudProvider::PCloud => {
            if let Some(p) = pcloud_meta {
                (
                    VaultProfileKey::PCloud(p.uid),
                    p.email.clone(),
                    MobileCloudProvider::PCloud,
                )
            } else if let Some(g) = google_acct {
                (
                    VaultProfileKey::Google(g.sub.clone()),
                    g.email.clone(),
                    MobileCloudProvider::GoogleDrive,
                )
            } else {
                (
                    VaultProfileKey::Local,
                    "Local".to_string(),
                    MobileCloudProvider::PCloud,
                )
            }
        }
    }
}

#[derive(uniffi::Object)]
pub struct MobileAuthEngine {
    data_dir: PathBuf,
    active_vault_dir: RwLock<PathBuf>,
    active_profile_key: RwLock<VaultProfileKey>,
    cred_store: Arc<dyn CredentialStore>,
    session_manager: Arc<AuthSessionManager>,
}

impl MobileAuthEngine {
    #[must_use]
    pub fn pcloud_meta(&self) -> Option<PCloudAccountMeta> {
        load_pcloud_account_meta(&self.data_dir)
    }

    #[must_use]
    pub(crate) fn current_vault_dir(&self) -> PathBuf {
        self.active_vault_dir.read().clone()
    }

    #[must_use]
    pub(crate) fn current_profile_key(&self) -> VaultProfileKey {
        self.active_profile_key.read().clone()
    }

    pub(crate) fn set_active_profile(&self, key: VaultProfileKey, vault_dir: PathBuf) {
        *self.active_profile_key.write() = key;
        *self.active_vault_dir.write() = vault_dir;
    }

    #[must_use]
    pub(crate) fn desired_profile_from_auth(
        &self,
    ) -> (VaultProfileKey, String, MobileCloudProvider) {
        let provider = self.get_cloud_provider();
        let google = self.get_google_account();
        let pcloud = self.pcloud_meta();
        resolve_mobile_profile_key(provider, google.as_ref(), pcloud.as_ref())
    }

    #[must_use]
    pub(crate) fn provider_profile_key(
        &self,
        provider: MobileCloudProvider,
    ) -> Option<VaultProfileKey> {
        match provider {
            MobileCloudProvider::GoogleDrive => self
                .get_google_account()
                .map(|g| VaultProfileKey::Google(g.sub)),
            MobileCloudProvider::PCloud => {
                self.pcloud_meta().map(|p| VaultProfileKey::PCloud(p.uid))
            }
        }
    }

    /// Loads the active pCloud account's UID-isolated bearer token from Android Keystore.
    ///
    /// # Errors
    /// Returns `MobileError::Auth` if keystore lookup fails.
    pub fn load_pcloud_token(&self) -> MobileResult<Option<String>> {
        load_active_pcloud_bearer(&self.data_dir, self.cred_store.as_ref()).map_err(Into::into)
    }

    #[must_use]
    pub fn build_google_tasks_client(&self) -> Option<GoogleTasksHttpClient> {
        let acct = self.session_manager.active_account().ok()??;
        if acct.google_sub == LOCAL_PROFILE_SUB {
            return None;
        }
        let client_id = load_saved_google_client_id(&self.data_dir)?;
        let cfg = GoogleOAuthClientConfig {
            client_id,
            client_secret: None,
        };
        let adapter = Arc::new(
            AuthTokenSourceAdapter::new(
                Arc::clone(&self.session_manager),
                cfg,
                GoogleOAuthEndpoints::default(),
            )
            .ok()?,
        );
        let token_src: Arc<dyn AccessTokenSource> = adapter;
        GoogleTasksHttpClient::new(GoogleTasksEndpoints::default(), token_src).ok()
    }

    #[must_use]
    pub(crate) fn google_drive_sync_context(
        &self,
    ) -> Option<(Arc<AuthSessionManager>, GoogleOAuthClientConfig)> {
        let acct = self.session_manager.active_account().ok()??;
        if acct.google_sub == LOCAL_PROFILE_SUB {
            return None;
        }
        let client_id = load_saved_google_client_id(&self.data_dir)?;
        Some((
            Arc::clone(&self.session_manager),
            GoogleOAuthClientConfig {
                client_id,
                client_secret: None,
            },
        ))
    }

    fn auto_enable_gtasks_for_pcloud_mode(&self, google_sub: &str) -> MobileResult<()> {
        if self.get_cloud_provider() != MobileCloudProvider::PCloud {
            return Ok(());
        }
        let target_vault = match self.pcloud_meta() {
            Some(meta) => vault_dir_for_profile(&self.data_dir, &VaultProfileKey::PCloud(meta.uid)),
            None => vault_dir_for_profile(
                &self.data_dir,
                &VaultProfileKey::Google(google_sub.to_string()),
            ),
        };
        let mut gcfg = load_google_tasks_sync_config(&target_vault).unwrap_or_default();
        if !gcfg.is_enabled {
            gcfg.is_enabled = true;
            save_google_tasks_sync_config(&target_vault, &gcfg)?;
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn complete_google_tasks_pkce_with_endpoints(
        &self,
        client_id: &str,
        expected_redirect: &str,
        callback_url: &str,
        code_verifier: &str,
        expected_state: &str,
        endpoints: &GoogleOAuthEndpoints,
    ) -> MobileResult<GoogleAccountDto> {
        let (code, got_state) = extract_code_and_state(callback_url)?;
        if expected_state.trim().is_empty() || got_state != expected_state {
            return Err(MobileError::Auth {
                detail: "Google OAuth state mismatch".to_string(),
            });
        }
        let trimmed_id = client_id.trim().to_string();
        let cfg = GoogleOAuthClientConfig {
            client_id: trimmed_id.clone(),
            client_secret: None,
        };
        let rt = shared_mobile_runtime()?;
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(20))
            .build()
            .map_err(|err| MobileError::Auth {
                detail: err.to_string(),
            })?;
        let (tokens, info) = rt.block_on(exchange_code_for_tokens_async(
            &http,
            &cfg,
            &code,
            code_verifier,
            expected_redirect,
            endpoints,
        ))?;
        notoplus_storage::atomic_write_bytes(
            &self.data_dir.join(GOOGLE_CLIENT_ID_FILE),
            trimmed_id.as_bytes(),
        )?;
        self.session_manager.complete_login(
            &info,
            &tokens,
            None,
            notoplus_domain::models::ThemeMode::System,
            notoplus_domain::models::LocaleMode::Vi,
        )?;
        self.auto_enable_gtasks_for_pcloud_mode(&info.sub)?;
        Ok(GoogleAccountDto {
            sub: info.sub,
            email: info.email,
            name: info.name,
            picture_url: info.picture_url,
        })
    }

    #[cfg(test)]
    pub(crate) fn complete_pcloud_auth_with_api_base(
        &self,
        client_id: &str,
        redirect_url: &str,
        expected_state: Option<&str>,
        api_base_override: Option<&str>,
    ) -> MobileResult<PCloudAccountDto> {
        let rt = shared_mobile_runtime()?;
        let meta = rt.block_on(connect_pcloud_from_redirect_url_verified_async(
            &self.data_dir,
            self.cred_store.as_ref(),
            client_id,
            redirect_url,
            expected_state,
            api_base_override,
        ))?;
        Ok(PCloudAccountDto::from(&meta))
    }
    pub(crate) fn data_dir_path(&self) -> &std::path::Path {
        &self.data_dir
    }
}

#[uniffi::export]
impl MobileAuthEngine {
    /// Initializes the mobile authentication engine backed by `AndroidSecretBridge`.
    ///
    /// # Errors
    /// Returns `MobileError::Storage` if creating `data_dir` or `vault_dir` fails.
    #[uniffi::constructor]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI constructors require owned String/Box parameters across the FFI boundary"
    )]
    pub fn new(
        data_dir: String,
        vault_dir: String,
        secret_bridge: Box<dyn AndroidSecretBridge>,
    ) -> MobileResult<Self> {
        let data_path = PathBuf::from(&data_dir);
        let legacy_vault_path = PathBuf::from(&vault_dir);
        std::fs::create_dir_all(&data_path).map_err(|err| MobileError::Storage {
            detail: err.to_string(),
        })?;
        let bridge_arc: Arc<dyn AndroidSecretBridge> = Arc::from(secret_bridge);
        let cred_store: Arc<dyn CredentialStore> =
            Arc::new(AndroidCredentialStoreAdapter::new(bridge_arc));
        let session_manager = Arc::new(AuthSessionManager::with_paths(
            data_path.clone(),
            Some(data_path.clone()),
            Arc::clone(&cred_store),
        ));
        let provider = match std::fs::read_to_string(data_path.join(CLOUD_PROVIDER_FILE))
            .ok()
            .as_deref()
            .map(str::trim)
        {
            Some("gdrive" | "googledrive") => MobileCloudProvider::GoogleDrive,
            _ => MobileCloudProvider::PCloud,
        };
        let initial_google = session_manager
            .active_account()
            .ok()
            .flatten()
            .filter(|a| a.google_sub != LOCAL_PROFILE_SUB)
            .map(|a| GoogleAccountDto {
                sub: a.google_sub,
                email: a.email,
                name: a.name,
                picture_url: a.picture_url,
            });
        let initial_pcloud = load_pcloud_account_meta(&data_path);
        let (desired_key, _, _) =
            resolve_mobile_profile_key(provider, initial_google.as_ref(), initial_pcloud.as_ref());
        let (initial_key, isolated_vault) =
            if let Some(marker) = load_pending_onboarding_marker(&data_path) {
                if marker.target_key == desired_key && desired_key != VaultProfileKey::Local {
                    (VaultProfileKey::Local, marker.local_vault_dir)
                } else {
                    if let Err(err) = clear_pending_onboarding_marker(&data_path) {
                        log::warn!("Failed clearing stale mobile onboarding marker: {err}");
                    }
                    let vault = vault_dir_for_profile(&data_path, &desired_key);
                    (desired_key, vault)
                }
            } else {
                let vault = vault_dir_for_profile(&data_path, &desired_key);
                (desired_key, vault)
            };
        if let Err(err) = claim_legacy_vault_if_unowned(
            &legacy_vault_path,
            &isolated_vault,
            &initial_key.owner_tag(),
        ) {
            log::warn!(
                "Failed migrating legacy mobile vault into {}: {err}",
                isolated_vault.display()
            );
        }
        std::fs::create_dir_all(&isolated_vault).map_err(|err| MobileError::Storage {
            detail: err.to_string(),
        })?;
        Ok(Self {
            data_dir: data_path,
            active_vault_dir: RwLock::new(isolated_vault),
            active_profile_key: RwLock::new(initial_key),
            cred_store,
            session_manager,
        })
    }

    /// Returns the currently active per-account isolated vault path on disk.
    #[must_use]
    pub fn get_active_vault_dir(&self) -> String {
        self.current_vault_dir().to_string_lossy().to_string()
    }

    /// Starts the pCloud `OAuth2` Token Flow (`response_type=token`, zero `client_secret`).
    ///
    /// # Errors
    /// Returns `MobileError::Auth` if `client_id` is blank or URL construction fails.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn begin_pcloud_auth(
        &self,
        client_id: String,
        redirect_uri: String,
    ) -> MobileResult<PCloudAuthStartDto> {
        let state = generate_oauth_state();
        let authorize_url = build_pcloud_auth_url(&client_id, &redirect_uri, &state)?;
        Ok(PCloudAuthStartDto {
            authorize_url,
            state,
        })
    }

    /// Validates the pCloud callback redirect URL, verifies `/userinfo`, and stores the bearer token in Android Keystore.
    ///
    /// # Errors
    /// Returns `MobileError::Auth` if state mismatch, host outside US/EU allowlist, or API rejection occurs.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn complete_pcloud_auth(
        &self,
        client_id: String,
        redirect_url: String,
        expected_state: Option<String>,
    ) -> MobileResult<PCloudAccountDto> {
        let verified_state = match expected_state {
            Some(s) if s.trim().is_empty() => {
                return Err(MobileError::Auth {
                    detail: "pCloud OAuth expected state cannot be empty".to_string(),
                });
            }
            Some(s) => Some(s),
            None => None,
        };
        let rt = shared_mobile_runtime()?;
        let meta = rt.block_on(connect_pcloud_from_redirect_url_verified_async(
            &self.data_dir,
            self.cred_store.as_ref(),
            &client_id,
            &redirect_url,
            verified_state.as_deref(),
            None,
        ))?;
        Ok(PCloudAccountDto::from(&meta))
    }

    #[must_use]
    pub fn get_pcloud_account(&self) -> Option<PCloudAccountDto> {
        load_pcloud_account_meta(&self.data_dir).map(|m| PCloudAccountDto::from(&m))
    }

    /// Signs out of pCloud and purges the encrypted token from Android Keystore.
    ///
    /// # Errors
    /// Returns `MobileError::Auth` if keystore deletion fails.
    pub fn disconnect_pcloud(&self) -> MobileResult<()> {
        disconnect_pcloud(&self.data_dir, self.cred_store.as_ref())?;
        Ok(())
    }

    /// Returns the user's selected primary cloud storage provider (`GoogleDrive` or `PCloud`).
    #[must_use]
    pub fn get_cloud_provider(&self) -> MobileCloudProvider {
        match std::fs::read_to_string(self.data_dir.join(CLOUD_PROVIDER_FILE))
            .ok()
            .as_deref()
            .map(str::trim)
        {
            Some("gdrive" | "googledrive") => MobileCloudProvider::GoogleDrive,
            _ => MobileCloudProvider::PCloud,
        }
    }

    /// Persists the user's primary cloud storage provider (`GoogleDrive` or `PCloud`).
    ///
    /// # Errors
    /// Returns `MobileError::Storage` if writing the preference file fails.
    pub fn set_cloud_provider(
        &self,
        provider: MobileCloudProvider,
    ) -> MobileResult<MobileCloudProvider> {
        let wire = match provider {
            MobileCloudProvider::GoogleDrive => "gdrive",
            MobileCloudProvider::PCloud => "pcloud",
        };
        notoplus_storage::atomic_write_bytes(
            &self.data_dir.join(CLOUD_PROVIDER_FILE),
            wire.as_bytes(),
        )?;
        Ok(provider)
    }

    /// Starts Google `OAuth2` PKCE flow (`drive.file` for own-file Drive backup + optional `tasks` API).
    ///
    /// # Errors
    /// Returns `MobileError::Auth` if `client_id` is blank or URL fails.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn begin_google_tasks_pkce(
        &self,
        client_id: String,
        redirect_uri: String,
    ) -> MobileResult<GooglePkceStartDto> {
        let trimmed = client_id.trim();
        if trimmed.is_empty() {
            return Err(MobileError::Auth {
                detail: "Google OAuth Client ID is required".to_string(),
            });
        }
        let pkce = generate_pkce_pair();
        let state = generate_oauth_state();
        let endpoints = GoogleOAuthEndpoints::default();
        let mut url = Url::parse(&endpoints.auth_url).map_err(|err| MobileError::Auth {
            detail: err.to_string(),
        })?;
        url.query_pairs_mut()
            .append_pair("client_id", trimmed)
            .append_pair("redirect_uri", redirect_uri.trim())
            .append_pair("response_type", "code")
            .append_pair("scope", GOOGLE_OAUTH_SCOPES)
            .append_pair("code_challenge", &pkce.challenge)
            .append_pair("code_challenge_method", "S256")
            .append_pair("access_type", "offline")
            .append_pair("prompt", "consent")
            .append_pair("state", &state);
        Ok(GooglePkceStartDto {
            authorize_url: url.to_string(),
            state,
            code_verifier: pkce.verifier,
        })
    }

    /// Completes Google Tasks PKCE code exchange and saves encrypted tokens in Android Keystore.
    ///
    /// # Errors
    /// Returns `MobileError::Auth` if state mismatches or token exchange fails.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn complete_google_tasks_pkce(
        &self,
        client_id: String,
        expected_redirect: String,
        callback_url: String,
        code_verifier: String,
        expected_state: String,
    ) -> MobileResult<GoogleAccountDto> {
        let (code, got_state) = extract_code_and_state(&callback_url)?;
        if expected_state.trim().is_empty() || got_state != expected_state {
            return Err(MobileError::Auth {
                detail: "Google OAuth state mismatch".to_string(),
            });
        }
        let trimmed_id = client_id.trim().to_string();
        let cfg = GoogleOAuthClientConfig {
            client_id: trimmed_id.clone(),
            client_secret: None,
        };
        let rt = shared_mobile_runtime()?;
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(20))
            .build()
            .map_err(|err| MobileError::Auth {
                detail: err.to_string(),
            })?;
        let (tokens, info) = rt.block_on(exchange_code_for_tokens_async(
            &http,
            &cfg,
            &code,
            &code_verifier,
            &expected_redirect,
            &GoogleOAuthEndpoints::default(),
        ))?;
        notoplus_storage::atomic_write_bytes(
            &self.data_dir.join(GOOGLE_CLIENT_ID_FILE),
            trimmed_id.as_bytes(),
        )?;
        self.session_manager.complete_login(
            &info,
            &tokens,
            None,
            notoplus_domain::models::ThemeMode::System,
            notoplus_domain::models::LocaleMode::Vi,
        )?;
        // Keep Google Tasks sync independent: only auto-enable on initial connect when in pCloud mode.
        self.auto_enable_gtasks_for_pcloud_mode(&info.sub)?;
        Ok(GoogleAccountDto {
            sub: info.sub,
            email: info.email,
            name: info.name,
            picture_url: info.picture_url,
        })
    }

    #[must_use]
    pub fn get_google_account(&self) -> Option<GoogleAccountDto> {
        let acct = self.session_manager.active_account().ok()??;
        if acct.google_sub == LOCAL_PROFILE_SUB {
            return None;
        }
        Some(GoogleAccountDto {
            sub: acct.google_sub,
            email: acct.email,
            name: acct.name,
            picture_url: acct.picture_url,
        })
    }

    /// Signs out Google Tasks and deletes its tokens from Android Keystore.
    ///
    /// # Errors
    /// Returns `MobileError::Auth` if keystore removal fails.
    pub fn disconnect_google_tasks(&self) -> MobileResult<()> {
        if let Ok(Some(acct)) = self.session_manager.active_account()
            && acct.google_sub != LOCAL_PROFILE_SUB
        {
            self.session_manager.sign_out_active()?;
        }
        let cur_vault = self.current_vault_dir();
        let mut gcfg = load_google_tasks_sync_config(&cur_vault).unwrap_or_default();
        gcfg.is_enabled = false;
        save_google_tasks_sync_config(&cur_vault, &gcfg)?;
        Ok(())
    }

    /// Enables or pauses Google Tasks sync without signing out the account.
    ///
    /// # Errors
    /// Returns `MobileError::Sync` if persisting config fails.
    pub fn set_google_tasks_enabled(&self, enabled: bool) -> MobileResult<GoogleTasksConfigDto> {
        let cur_vault = self.current_vault_dir();
        let mut gcfg = load_google_tasks_sync_config(&cur_vault).unwrap_or_default();
        gcfg.is_enabled = enabled;
        save_google_tasks_sync_config(&cur_vault, &gcfg)?;
        Ok(self.get_google_tasks_config())
    }

    #[must_use]
    pub fn get_google_tasks_config(&self) -> GoogleTasksConfigDto {
        let cur_vault = self.current_vault_dir();
        let cfg = load_google_tasks_sync_config(&cur_vault).unwrap_or_default();
        GoogleTasksConfigDto {
            is_enabled: cfg.is_enabled,
            last_synced_at_ms: cfg.last_synced_at,
            mappings: cfg
                .mappings
                .iter()
                .map(GoogleTaskListMappingDto::from)
                .collect(),
        }
    }

    /// Refreshes Google Task Lists from Google API and merges them into local mappings.
    ///
    /// # Errors
    /// Returns `MobileError::Auth` or `MobileError::Sync` if unauthenticated or HTTP fails.
    pub fn refresh_google_task_lists(&self) -> MobileResult<GoogleTasksConfigDto> {
        let client = self
            .build_google_tasks_client()
            .ok_or_else(|| MobileError::Auth {
                detail: "Google Tasks not connected".to_string(),
            })?;
        let rt = shared_mobile_runtime()?;
        let lists = rt.block_on(client.list_task_lists())?;
        let cur_vault = self.current_vault_dir();
        let mut cfg = load_google_tasks_sync_config(&cur_vault).unwrap_or_default();
        let snap = notoplus_storage::load_tasks_snapshot(&cur_vault.join("task/tasks.json"))?;
        cfg.mappings = merge_discovered_google_lists(&cfg.mappings, &lists, &snap.projects);
        save_google_tasks_sync_config(&cur_vault, &cfg)?;
        Ok(self.get_google_tasks_config())
    }

    /// Updates a single Google Task list mapping (enable flag & Inbox vs Project target).
    ///
    /// # Errors
    /// Returns `MobileError::Sync` if persisting config fails.
    pub fn update_google_task_mapping(
        &self,
        list_id: String,
        is_enabled: bool,
        target_is_project: bool,
        project_id: Option<String>,
    ) -> MobileResult<GoogleTasksConfigDto> {
        let cur_vault = self.current_vault_dir();
        let mut cfg = load_google_tasks_sync_config(&cur_vault).unwrap_or_default();
        if let Some(m) = cfg
            .mappings
            .iter_mut()
            .find(|m| m.google_task_list_id == list_id)
        {
            m.is_enabled = is_enabled;
            m.target_type = if target_is_project {
                GoogleTaskTargetType::Project
            } else {
                GoogleTaskTargetType::Inbox
            };
            m.project_id = if target_is_project { project_id } else { None };
        } else {
            cfg.mappings.push(GoogleTaskListMapping {
                google_task_list_id: list_id.clone(),
                google_task_list_title: list_id,
                is_enabled,
                target_type: if target_is_project {
                    GoogleTaskTargetType::Project
                } else {
                    GoogleTaskTargetType::Inbox
                },
                project_id: if target_is_project { project_id } else { None },
                last_synced_at: None,
            });
        }
        save_google_tasks_sync_config(&cur_vault, &cfg)?;
        Ok(self.get_google_tasks_config())
    }
}
