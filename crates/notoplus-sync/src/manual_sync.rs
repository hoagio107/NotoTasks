pub use crate::drive_client::AuthTokenSourceAdapter;
use crate::drive_client::{
    AccessTokenSource, DRIVE_DATA_FILE_NAME, DriveClient, DriveEndpoints, DriveFileMeta,
};
use crate::error::{SyncError, SyncResult};
use crate::google_tasks_client::{GoogleTasksApi, GoogleTasksEndpoints, GoogleTasksHttpClient};
use crate::google_tasks_sync::{
    GoogleTasksSyncConfig, GoogleTasksSyncInput, load_google_tasks_sync_config,
    save_google_tasks_sync_config, sync_google_tasks_two_way,
};
use crate::reconciler::reconcile_tasks_sync_data;
use crate::state::{DirtyTracker, SyncReport, SyncSingleFlight};
use chrono::Utc;
use notoplus_auth::{AuthError, AuthSessionManager, GoogleOAuthClientConfig, GoogleOAuthEndpoints};
use notoplus_domain::models::{LocaleMode, TaskRecord, TasksFileSnapshot, ThemeMode};
use notoplus_storage::{
    DEFAULT_MAX_TASK_BACKUPS, WorkspaceManifestInput, create_rotating_tasks_backup,
    load_tasks_snapshot, save_tasks_snapshot, write_active_workspace_manifest,
};

const MAX_REVISION_RETRIES: u8 = 2;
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

pub(crate) fn merge_gtasks_config_preserving_user_prefs(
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

async fn maybe_run_manual_gtasks(
    params: &ManualSyncParams<'_>,
    gtasks_api: &dyn GoogleTasksApi,
    merged: &mut TasksFileSnapshot,
    now_ms: i64,
    report: &mut SyncReport,
) -> SyncResult<Option<(GoogleTasksSyncConfig, bool)>> {
    let mut gtasks_cfg: GoogleTasksSyncConfig = load_google_tasks_sync_config(params.vault_dir)?;
    if !gtasks_cfg.is_enabled || !gtasks_cfg.mappings.iter().any(|m| m.is_enabled) {
        return Ok(None);
    }
    let gt_res = sync_google_tasks_two_way(GoogleTasksSyncInput {
        tasks: merged.tasks.clone(),
        projects: merged.projects.clone(),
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
    if gt_res.should_save_local {
        merged.tasks = gt_res.tasks;
        merged.projects = gt_res.projects;
        merged.tombstones = Some(gt_res.tombstones);
        merged.updated_at = now_ms.max(merged.updated_at);
    }
    Ok(Some((gtasks_cfg, gt_res.should_save_local)))
}

async fn sync_drive_snapshot_with_cas(
    vault_dir: &Path,
    tasks_path: &Path,
    drive: &DriveClient,
    now_ms: i64,
    force_push: bool,
) -> SyncResult<(TasksFileSnapshot, SyncReport)> {
    for attempt in 0..=MAX_REVISION_RETRIES {
        let initial_local = load_tasks_snapshot(tasks_path)?;
        let (remote_drive, pulled_meta, migrated_from_legacy) =
            drive.pull_tasks_snapshot_with_revision().await?;
        let first_reconcile =
            reconcile_tasks_sync_data(&initial_local, remote_drive.as_ref(), now_ms);

        let mut report = SyncReport {
            pulled_tasks: count_changed_tasks(&initial_local.tasks, &first_reconcile.merged.tasks),
            deduplicated_count: first_reconcile.deduplicated_count,
            synced_at_ms: now_ms,
            ..SyncReport::default()
        };

        let should_push = first_reconcile.should_push_remote || migrated_from_legacy || force_push;
        let latest_disk: TasksFileSnapshot = load_tasks_snapshot(tasks_path)?;
        let final_reconcile =
            reconcile_tasks_sync_data(&latest_disk, Some(&first_reconcile.merged), now_ms);
        let final_snapshot = final_reconcile.merged;
        report.deduplicated_count += final_reconcile.deduplicated_count;
        let needs_push =
            should_push || final_reconcile.should_push_remote || remote_drive.is_none();
        let remote_tasks_before = remote_drive
            .as_ref()
            .map_or(&[][..], |r| r.tasks.as_slice());
        report.pushed_tasks = if needs_push {
            count_changed_tasks(remote_tasks_before, &final_snapshot.tasks)
        } else {
            0
        };

        let mut target_drive_id = (!migrated_from_legacy)
            .then(|| pulled_meta.as_ref().map(|m| m.id.clone()))
            .flatten();
        if needs_push {
            let current_meta = drive.find_file(DRIVE_DATA_FILE_NAME).await?;
            let expected_sig = (!migrated_from_legacy)
                .then(|| pulled_meta.as_ref().map(DriveFileMeta::revision_signature))
                .flatten();
            if current_meta.as_ref().map(DriveFileMeta::revision_signature) != expected_sig {
                if attempt < MAX_REVISION_RETRIES {
                    log::info!(
                        "Google Drive revision changed mid-sync (attempt {}); re-pulling and merging",
                        attempt + 1
                    );
                    continue;
                }
                return Err(SyncError::RemoteRevisionConflict {
                    provider: "Google Drive",
                    attempts: MAX_REVISION_RETRIES + 1,
                });
            }
            target_drive_id = current_meta.map(|m| m.id);
        }

        if final_reconcile.should_save_local || !tasks_path.is_file() {
            if tasks_path.is_file()
                && let Err(err) = create_rotating_tasks_backup(vault_dir, DEFAULT_MAX_TASK_BACKUPS)
            {
                log::warn!("Pre-sync Drive backup warning: {err}");
                report.warnings.push(format!("Backup warning: {err}"));
            }
            save_tasks_snapshot(tasks_path, &final_snapshot)?;
        }
        if needs_push {
            drive
                .push_tasks_snapshot_with_id(target_drive_id.as_deref(), &final_snapshot)
                .await?;
        }
        return Ok((final_snapshot, report));
    }

    Err(SyncError::RemoteRevisionConflict {
        provider: "Google Drive",
        attempts: MAX_REVISION_RETRIES + 1,
    })
}

/// Executes manual Drive + Google Tasks sync against injected `DriveClient` and `GoogleTasksApi` clients.
///
/// Phase 1 commits the Google Drive snapshot with optimistic CAS retries (zero Google Tasks side effects).
/// Phase 2 runs Google Tasks two-way reconciliation ONCE against the committed snapshot and pushes any
/// Google Tasks updates back to Drive, preventing dropped pulls or remote deletions on revision conflicts.
///
/// # Errors
/// Returns `SyncError` on transport, authentication, revision conflict, serialization, or filesystem errors.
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

    // Phase 1: Pull -> merge -> CAS-verified push to Google Drive.
    let (mut settled, mut report) =
        sync_drive_snapshot_with_cas(params.vault_dir, &tasks_path, drive, now_ms, false).await?;

    // Phase 2: Run optional Google Tasks 2-way bridge ONCE after Drive snapshot is settled.
    if let Some((gtasks_cfg, dirty)) =
        maybe_run_manual_gtasks(params, gtasks_api, &mut settled, now_ms, &mut report).await?
    {
        if dirty {
            if tasks_path.is_file()
                && let Err(err) =
                    create_rotating_tasks_backup(params.vault_dir, DEFAULT_MAX_TASK_BACKUPS)
            {
                log::warn!("Pre-GTasks Drive backup warning: {err}");
                report.warnings.push(format!("Backup warning: {err}"));
            }
            save_tasks_snapshot(&tasks_path, &settled)?;
            let latest_gt_cfg = load_google_tasks_sync_config(params.vault_dir).unwrap_or_default();
            let merged_gt_cfg =
                merge_gtasks_config_preserving_user_prefs(&latest_gt_cfg, &gtasks_cfg);
            save_google_tasks_sync_config(params.vault_dir, &merged_gt_cfg)?;
            let (_, push_rep) =
                sync_drive_snapshot_with_cas(params.vault_dir, &tasks_path, drive, now_ms, true)
                    .await?;
            report.pulled_tasks += push_rep.pulled_tasks;
            report.pushed_tasks += push_rep.pushed_tasks;
            report.deduplicated_count += push_rep.deduplicated_count;
            report.warnings.extend(push_rep.warnings);
        } else {
            let latest_gt_cfg = load_google_tasks_sync_config(params.vault_dir).unwrap_or_default();
            let merged_gt_cfg =
                merge_gtasks_config_preserving_user_prefs(&latest_gt_cfg, &gtasks_cfg);
            save_google_tasks_sync_config(params.vault_dir, &merged_gt_cfg)?;
        }
    }

    if let Err(err) = params.auth_manager.update_last_synced_at(now_ms) {
        log::warn!("Failed to persist last_synced_at into accounts.json: {err}");
        report.warnings.push(err.to_string());
    }
    write_active_workspace_manifest(&WorkspaceManifestInput {
        widget_root: params.widget_root_override,
        account_id,
        account_name,
        vault_dir: params.vault_dir,
        theme: params.theme,
        locale: params.locale,
        now_ms,
    })?;

    params.dirty_tracker.mark_synced_up_to(start_rev);
    Ok(report)
}
