use crate::drive_client::{AccessTokenSource, DriveClient, DriveEndpoints};
use crate::error::{SyncError, SyncResult};
use crate::google_tasks_client::{GoogleTasksApi, GoogleTasksEndpoints, GoogleTasksHttpClient};
use crate::google_tasks_sync::{
    GoogleTasksSyncConfig, GoogleTasksSyncInput, load_google_tasks_sync_config,
    save_google_tasks_sync_config, sync_google_tasks_two_way,
};
use crate::reconciler::reconcile_tasks_sync_data;
use crate::state::{DirtyTracker, SyncReport, SyncSingleFlight};
use crate::vault_sync::sync_vault_markdown_files;
use chrono::Utc;
use notoplus_auth::{AuthError, AuthSessionManager, GoogleOAuthClientConfig, GoogleOAuthEndpoints};
use notoplus_domain::models::{
    ActiveWorkspaceManifest, LocaleMode, TaskRecord, TasksFileSnapshot, ThemeMode,
};
use notoplus_storage::{
    atomic_write_bytes, default_local_data_root, load_tasks_snapshot, resolve_workspace_from_root,
    save_tasks_snapshot,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug, Clone, Default)]
pub struct ManualSyncEndpoints {
    pub oauth: GoogleOAuthEndpoints,
    pub drive: DriveEndpoints,
    pub google_tasks: GoogleTasksEndpoints,
}

impl ManualSyncEndpoints {
    #[must_use]
    pub fn from_mock_origin(origin: &str) -> Self {
        let base = origin.trim_end_matches('/');
        Self {
            oauth: GoogleOAuthEndpoints {
                auth_url: format!("{base}/auth"),
                token_url: format!("{base}/token"),
                userinfo_url: format!("{base}/userinfo"),
            },
            drive: DriveEndpoints::from_mock_origin(base),
            google_tasks: GoogleTasksEndpoints::from_mock_origin(base),
        }
    }
}

pub struct AuthTokenSourceAdapter {
    auth_manager: Arc<AuthSessionManager>,
    client_cfg: GoogleOAuthClientConfig,
    oauth_endpoints: GoogleOAuthEndpoints,
    http: reqwest::Client,
}

impl AuthTokenSourceAdapter {
    /// Creates an adapter that resolves and refreshes access tokens via `AuthSessionManager`.
    ///
    /// # Errors
    /// Returns `SyncError::Http` if building the internal token HTTP client fails.
    pub fn new(
        auth_manager: Arc<AuthSessionManager>,
        client_cfg: GoogleOAuthClientConfig,
        oauth_endpoints: GoogleOAuthEndpoints,
    ) -> SyncResult<Self> {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(20))
            .build()?;
        Ok(Self {
            auth_manager,
            client_cfg,
            oauth_endpoints,
            http,
        })
    }
}

#[async_trait::async_trait]
impl AccessTokenSource for AuthTokenSourceAdapter {
    async fn access_token(&self, force_refresh: bool) -> SyncResult<String> {
        let res = if force_refresh {
            self.auth_manager
                .force_refresh_access_token_async(
                    &self.http,
                    &self.client_cfg,
                    &self.oauth_endpoints,
                )
                .await
        } else {
            self.auth_manager
                .ensure_fresh_access_token_async(
                    &self.http,
                    &self.client_cfg,
                    &self.oauth_endpoints,
                )
                .await
        };
        match res {
            Ok(tok) => Ok(tok),
            Err(AuthError::Http(err)) if err.is_connect() || err.is_timeout() => {
                Err(SyncError::Offline(err.to_string()))
            }
            Err(other) => Err(SyncError::Auth(other)),
        }
    }
}

pub struct ManualSyncParams<'a> {
    pub vault_dir: &'a Path,
    pub auth_manager: Arc<AuthSessionManager>,
    pub client_cfg: &'a GoogleOAuthClientConfig,
    pub endpoints: &'a ManualSyncEndpoints,
    pub dirty_tracker: &'a DirtyTracker,
    pub single_flight: &'a SyncSingleFlight,
    pub widget_root_override: Option<&'a Path>,
    pub theme: ThemeMode,
    pub locale: LocaleMode,
    pub now_ms: Option<i64>,
    pub force_full_google_tasks_sync: bool,
}

fn sync_widget_workspace_manifest(
    widget_root: Option<&Path>,
    account_id: &str,
    account_name: &str,
    vault_dir: &Path,
    theme: ThemeMode,
    locale: LocaleMode,
    now_ms: i64,
) -> SyncResult<()> {
    let root_buf = match widget_root {
        Some(p) => p.to_path_buf(),
        None => match default_local_data_root() {
            Ok(p) => p,
            Err(_) => return Ok(()),
        },
    };
    let resolved = resolve_workspace_from_root(&root_buf);
    let tasks_path = vault_dir.join("task").join("tasks.json");
    let manifest = ActiveWorkspaceManifest {
        account_id: account_id.to_string(),
        account_name: account_name.to_string(),
        workspace_dir: vault_dir.to_string_lossy().to_string(),
        tasks_path: tasks_path.to_string_lossy().to_string(),
        theme: theme.as_str().to_string(),
        locale: locale.as_str().to_string(),
        updated_at: u64::try_from(now_ms.max(0)).unwrap_or(0),
        extra: std::collections::BTreeMap::new(),
    };
    let json = serde_json::to_string_pretty(&manifest).map_err(|source| SyncError::Json {
        context: "active_workspace.json",
        source,
    })?;
    atomic_write_bytes(&resolved.manifest_path, json.as_bytes())?;
    Ok(())
}

fn count_changed_tasks(before: &[TaskRecord], after: &[TaskRecord]) -> usize {
    let before_map: HashMap<&str, String> = before
        .iter()
        .map(|t| (t.id.as_str(), serde_json::to_string(t).unwrap_or_default()))
        .collect();
    let after_map: HashMap<&str, String> = after
        .iter()
        .map(|t| (t.id.as_str(), serde_json::to_string(t).unwrap_or_default()))
        .collect();

    let mut diff = 0_usize;
    for (id, sig) in &after_map {
        if before_map.get(id) != Some(sig) {
            diff += 1;
        }
    }
    for id in before_map.keys() {
        if !after_map.contains_key(id) {
            diff += 1;
        }
    }
    diff
}

fn merge_gtasks_config_preserving_user_prefs(
    latest_disk: &GoogleTasksSyncConfig,
    synced: &GoogleTasksSyncConfig,
) -> GoogleTasksSyncConfig {
    let synced_last_by_id: HashMap<&str, Option<i64>> = synced
        .mappings
        .iter()
        .map(|m| (m.google_task_list_id.as_str(), m.last_synced_at))
        .collect();
    let mappings = if latest_disk.mappings.is_empty() {
        synced.mappings.clone()
    } else {
        latest_disk
            .mappings
            .iter()
            .cloned()
            .map(|mut m| {
                if let Some(&Some(ts)) = synced_last_by_id.get(m.google_task_list_id.as_str()) {
                    m.last_synced_at = Some(m.last_synced_at.map_or(ts, |prev| prev.max(ts)));
                }
                m
            })
            .collect()
    };
    GoogleTasksSyncConfig {
        is_enabled: latest_disk.is_enabled,
        mappings,
        links: synced.links.clone(),
        last_synced_at: synced.last_synced_at,
    }
}

/// Runs one explicit manual sync pass (never auto-polled): refreshes auth token, pulls Drive v2,
/// runs 4-layer dedup, syncs Google Tasks 2-way if enabled, re-reconciles against fresh disk state
/// to prevent concurrent local edit loss, saves atomically, pushes Drive, and updates Widget manifest.
///
/// # Errors
/// Returns `SyncError` on concurrent sync attempt, auth/offline errors, or API/disk failures.
pub async fn run_manual_sync_async(params: ManualSyncParams<'_>) -> SyncResult<SyncReport> {
    let _guard = params.single_flight.try_acquire()?;
    let start_rev = params.dirty_tracker.current_revision();
    let now_ms = params
        .now_ms
        .unwrap_or_else(|| Utc::now().timestamp_millis());

    let account = params
        .auth_manager
        .active_account()?
        .ok_or(SyncError::Auth(AuthError::NoActiveSession))?;

    let token_adapter = Arc::new(AuthTokenSourceAdapter::new(
        Arc::clone(&params.auth_manager),
        params.client_cfg.clone(),
        params.endpoints.oauth.clone(),
    )?);
    // Validate connectivity and ensure a fresh access token before touching sync state.
    let _ = token_adapter.access_token(false).await?;
    let token_dyn: Arc<dyn AccessTokenSource> = token_adapter;

    let drive = DriveClient::new(params.endpoints.drive.clone(), Arc::clone(&token_dyn))?;
    let gtasks_client = GoogleTasksHttpClient::new(
        params.endpoints.google_tasks.clone(),
        Arc::clone(&token_dyn),
    )?;

    run_manual_sync_with_clients(
        &params,
        &account.google_sub,
        &account.name,
        &drive,
        &gtasks_client,
        now_ms,
        start_rev,
    )
    .await
}

/// Executes manual Drive + Google Tasks sync against injected `DriveClient` and `GoogleTasksApi` clients.
///
/// # Errors
/// Returns `SyncError` on transport, authentication, serialization, or filesystem errors.
pub async fn run_manual_sync_with_clients(
    params: &ManualSyncParams<'_>,
    account_id: &str,
    account_name: &str,
    drive: &DriveClient,
    gtasks_api: &dyn GoogleTasksApi,
    now_ms: i64,
    start_rev: u64,
) -> SyncResult<SyncReport> {
    let tasks_path: PathBuf = params.vault_dir.join("task").join("tasks.json");
    let initial_local = load_tasks_snapshot(&tasks_path)?;

    let remote_drive = drive.pull_tasks_snapshot().await?;
    let first_reconcile = reconcile_tasks_sync_data(&initial_local, remote_drive.as_ref(), now_ms);
    let drive_pulled_count =
        count_changed_tasks(&initial_local.tasks, &first_reconcile.merged.tasks);

    let mut report = SyncReport {
        pulled_tasks: drive_pulled_count,
        deduplicated_count: first_reconcile.deduplicated_count,
        synced_at_ms: now_ms,
        ..SyncReport::default()
    };

    let mut merged = first_reconcile.merged;
    let mut should_push = first_reconcile.should_push_remote;

    let mut gtasks_cfg: GoogleTasksSyncConfig = load_google_tasks_sync_config(params.vault_dir)?;
    let mut gtasks_changed = false;
    if gtasks_cfg.is_enabled && gtasks_cfg.mappings.iter().any(|m| m.is_enabled) {
        let gt_res = sync_google_tasks_two_way(GoogleTasksSyncInput {
            tasks: merged.tasks.clone(),
            tombstones: merged.tombstones.clone(),
            config: gtasks_cfg.clone(),
            api_client: gtasks_api,
            now_ms,
            completed_lookback_ms: None,
            force_full_sync: params.force_full_google_tasks_sync,
        })
        .await?;

        report.google_tasks_pulled = gt_res.stats.pulled_created + gt_res.stats.pulled_updated;
        report.google_tasks_pushed = gt_res.stats.pushed_created + gt_res.stats.pushed_updated;
        report.google_tasks_deleted = gt_res.stats.pushed_deleted + gt_res.stats.pulled_deleted;
        gtasks_cfg.links = gt_res.links;
        gtasks_cfg.mappings = gt_res.mappings;
        gtasks_cfg.last_synced_at = Some(now_ms);
        gtasks_changed = true;
        if gt_res.should_save_local {
            merged.tasks = gt_res.tasks;
            merged.tombstones = Some(gt_res.tombstones);
            merged.updated_at = now_ms.max(merged.updated_at);
            should_push = true;
        }
    }

    // Re-read disk state immediately before atomic save so concurrent Widget/local edits survive.
    let latest_disk: TasksFileSnapshot = load_tasks_snapshot(&tasks_path)?;
    let final_reconcile = reconcile_tasks_sync_data(&latest_disk, Some(&merged), now_ms);
    let final_snapshot = final_reconcile.merged;
    report.deduplicated_count += final_reconcile.deduplicated_count;
    let remote_tasks_before = remote_drive
        .as_ref()
        .map_or(&[][..], |r| r.tasks.as_slice());
    report.pushed_tasks =
        if should_push || final_reconcile.should_push_remote || remote_drive.is_none() {
            count_changed_tasks(remote_tasks_before, &final_snapshot.tasks)
        } else {
            0
        };

    if final_reconcile.should_save_local || !tasks_path.is_file() {
        save_tasks_snapshot(&tasks_path, &final_snapshot)?;
    }
    if gtasks_changed {
        let latest_gt_cfg = load_google_tasks_sync_config(params.vault_dir).unwrap_or_default();
        let merged_gt_cfg = merge_gtasks_config_preserving_user_prefs(&latest_gt_cfg, &gtasks_cfg);
        save_google_tasks_sync_config(params.vault_dir, &merged_gt_cfg)?;
    }
    if should_push || final_reconcile.should_push_remote || remote_drive.is_none() {
        drive.push_tasks_snapshot(&final_snapshot).await?;
    }

    match sync_vault_markdown_files(params.vault_dir, drive, now_ms).await {
        Ok(vault_outcome) => {
            report.vault_files_synced = vault_outcome.total_files;
            for conflict_rel in vault_outcome.conflicts {
                report
                    .warnings
                    .push(format!("Conflict copy saved: {conflict_rel}"));
            }
        }
        Err(err) => {
            log::warn!("Vault manifest Drive sync warning: {err}");
            report.warnings.push(err.to_string());
        }
    }

    if let Err(err) = params.auth_manager.update_last_synced_at(now_ms) {
        log::warn!("Failed to persist last_synced_at into accounts.json: {err}");
        report.warnings.push(err.to_string());
    }
    sync_widget_workspace_manifest(
        params.widget_root_override,
        account_id,
        account_name,
        params.vault_dir,
        params.theme,
        params.locale,
        now_ms,
    )?;

    params.dirty_tracker.mark_synced_up_to(start_rev);
    Ok(report)
}
