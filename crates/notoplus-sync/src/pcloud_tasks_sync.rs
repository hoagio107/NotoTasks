use crate::drive_client::{DRIVE_DATA_FILE_NAME, LEGACY_DATA_FILE_NAME};
use crate::error::{SyncError, SyncResult};
use crate::google_tasks_client::GoogleTasksApi;
use crate::google_tasks_sync::{
    GoogleTasksSyncConfig, GoogleTasksSyncInput, load_google_tasks_sync_config,
    save_google_tasks_sync_config, sync_google_tasks_two_way,
};
use crate::manual_sync::merge_gtasks_config_preserving_user_prefs;
use crate::pcloud_client::{PCloudClient, PCloudEntry};
use crate::reconciler::reconcile_tasks_sync_data;
use crate::state::{DirtyTracker, SyncReport, SyncSingleFlight};
use chrono::Utc;
use notoplus_domain::models::{TaskRecord, TasksFileSnapshot};
use notoplus_storage::{
    DEFAULT_MAX_TASK_BACKUPS, create_rotating_tasks_backup, ensure_vault_structure,
    load_tasks_snapshot, save_tasks_snapshot,
};
use std::collections::HashMap;
use std::path::Path;

const PCLOUD_TASKS_FOLDER: &str = "tasks";
const MAX_REVISION_RETRIES: u8 = 2;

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

async fn pull_remote_pcloud_tasks(
    pc: &PCloudClient,
) -> SyncResult<(u64, Option<PCloudEntry>, Option<TasksFileSnapshot>, bool)> {
    let folder_id = pc.ensure_subfolder(0, PCLOUD_TASKS_FOLDER).await?;
    let entries = pc.list_folder(folder_id).await?;
    let primary = entries
        .iter()
        .find(|e| !e.is_folder && e.name == DRIVE_DATA_FILE_NAME)
        .cloned();
    let (entry, migrated_from_legacy) = if let Some(found) = primary {
        (Some(found), false)
    } else if let Some(legacy) = entries
        .into_iter()
        .find(|e| !e.is_folder && e.name == LEGACY_DATA_FILE_NAME)
    {
        (Some(legacy), true)
    } else {
        (None, false)
    };
    let remote = if let Some(ref found) = entry {
        let fid = found.file_id.ok_or_else(|| SyncError::InvalidPayload {
            context: "pcloud listfolder",
            detail: format!("remote {} entry missing fileid", found.name),
        })?;
        let raw = pc.download_text(fid).await?;
        Some(
            serde_json::from_str(&raw).map_err(|source| SyncError::Json {
                context: "pcloud nototasks_data.json",
                source,
            })?,
        )
    } else {
        None
    };
    Ok((folder_id, entry, remote, migrated_from_legacy))
}

async fn maybe_run_gtasks_bridge(
    vault_dir: &Path,
    gtasks_client: Option<&dyn GoogleTasksApi>,
    working_snap: &mut TasksFileSnapshot,
    now: i64,
    force_full_gtasks: bool,
    report: &mut SyncReport,
) -> SyncResult<Option<(GoogleTasksSyncConfig, bool)>> {
    let Some(gt_api) = gtasks_client else {
        return Ok(None);
    };
    let mut gt_cfg = load_google_tasks_sync_config(vault_dir).unwrap_or_default();
    if !gt_cfg.is_enabled || !gt_cfg.mappings.iter().any(|m| m.is_enabled) {
        return Ok(None);
    }
    let gt_res = sync_google_tasks_two_way(GoogleTasksSyncInput {
        tasks: working_snap.tasks.clone(),
        projects: working_snap.projects.clone(),
        tombstones: working_snap.tombstones.clone(),
        config: gt_cfg.clone(),
        api_client: gt_api,
        now_ms: now,
        completed_lookback_ms: None,
        force_full_sync: force_full_gtasks,
    })
    .await?;
    report.google_tasks_pulled = gt_res.stats.pulled_created + gt_res.stats.pulled_updated;
    report.google_tasks_pushed = gt_res.stats.pushed_created + gt_res.stats.pushed_updated;
    report.google_tasks_deleted = gt_res.stats.pushed_deleted + gt_res.stats.pulled_deleted;
    gt_cfg.links = gt_res.links;
    gt_cfg.mappings = gt_res.mappings;
    gt_cfg.last_synced_at = Some(now);
    if gt_res.should_save_local {
        working_snap.tasks = gt_res.tasks;
        working_snap.projects = gt_res.projects;
        working_snap.tombstones = Some(gt_res.tombstones);
        working_snap.updated_at = now.max(working_snap.updated_at);
    }
    Ok(Some((gt_cfg, gt_res.should_save_local)))
}

async fn sync_pcloud_snapshot_with_cas(
    vault_dir: &Path,
    tasks_path: &Path,
    pc: &PCloudClient,
    now: i64,
    force_push: bool,
) -> SyncResult<(TasksFileSnapshot, SyncReport)> {
    for attempt in 0..=MAX_REVISION_RETRIES {
        let initial_local = load_tasks_snapshot(tasks_path)?;
        let (folder_id, pulled_entry, remote_opt, migrated_from_legacy) =
            pull_remote_pcloud_tasks(pc).await?;

        let first_rec = reconcile_tasks_sync_data(&initial_local, remote_opt.as_ref(), now);
        let mut report = SyncReport {
            pulled_tasks: count_changed_tasks(&initial_local.tasks, &first_rec.merged.tasks),
            deduplicated_count: first_rec.deduplicated_count,
            synced_at_ms: now,
            ..SyncReport::default()
        };

        let should_push = first_rec.should_push_remote
            || remote_opt.is_none()
            || migrated_from_legacy
            || force_push;

        // Re-read disk immediately before saving so concurrent Widget edits survive.
        let latest_disk = load_tasks_snapshot(tasks_path)?;
        let final_rec = reconcile_tasks_sync_data(&latest_disk, Some(&first_rec.merged), now);
        let mut final_snap = final_rec.merged;
        report.deduplicated_count += final_rec.deduplicated_count;

        let needs_push = should_push || final_rec.should_push_remote;
        if needs_push {
            let current_entry = pc
                .find_file_in_folder(folder_id, DRIVE_DATA_FILE_NAME)
                .await?;
            let expected_sig = if migrated_from_legacy {
                None
            } else {
                pulled_entry.as_ref().map(PCloudEntry::revision_signature)
            };
            let current_sig = current_entry.as_ref().map(PCloudEntry::revision_signature);
            if current_sig != expected_sig {
                if attempt < MAX_REVISION_RETRIES {
                    log::info!(
                        "pCloud revision changed mid-sync (attempt {}); re-pulling and merging",
                        attempt + 1
                    );
                    continue;
                }
                return Err(SyncError::RemoteRevisionConflict {
                    provider: "pCloud",
                    attempts: MAX_REVISION_RETRIES + 1,
                });
            }
        }

        if final_rec.should_save_local || !tasks_path.is_file() {
            final_snap.updated_at = now.max(final_snap.updated_at);
            if tasks_path.is_file()
                && let Err(err) = create_rotating_tasks_backup(vault_dir, DEFAULT_MAX_TASK_BACKUPS)
            {
                log::warn!("Pre-sync pCloud backup warning: {err}");
                report.warnings.push(format!("Backup warning: {err}"));
            }
            save_tasks_snapshot(tasks_path, &final_snap)?;
        }

        if needs_push {
            let remote_before = remote_opt.as_ref().map_or(&[][..], |r| r.tasks.as_slice());
            report.pushed_tasks = count_changed_tasks(remote_before, &final_snap.tasks);
            let json_bytes = serde_json::to_vec(&final_snap).map_err(|source| SyncError::Json {
                context: "serialize nototasks_data.json for pcloud",
                source,
            })?;
            let _ = pc
                .upload_bytes(folder_id, DRIVE_DATA_FILE_NAME, &json_bytes)
                .await?;
        }

        return Ok((final_snap, report));
    }

    Err(SyncError::RemoteRevisionConflict {
        provider: "pCloud",
        attempts: MAX_REVISION_RETRIES + 1,
    })
}

/// Syncs `task/tasks.json` two-way via pCloud App Folder (`/tasks/nototasks_data.json`,
/// migrating from legacy `/tasks/notoplus_data.json` on first pull if present)
/// with rotating local pre-sync backups, optimistic revision-conflict retry,
/// and optional two-way Google Tasks reconciliation in Phase 2 (after pCloud CAS settles).
///
/// # Errors
/// Returns `SyncError` on concurrent sync, revision race, transport, auth, JSON, or disk write failure.
pub async fn sync_tasks_via_pcloud_and_gtasks(
    vault_dir: &Path,
    pcloud: Option<&PCloudClient>,
    gtasks_client: Option<&dyn GoogleTasksApi>,
    dirty_tracker: &DirtyTracker,
    single_flight: &SyncSingleFlight,
    now_ms: Option<i64>,
    force_full_gtasks: bool,
) -> SyncResult<(TasksFileSnapshot, SyncReport)> {
    let _guard = single_flight.try_acquire()?;
    let start_rev = dirty_tracker.current_revision();
    let now = now_ms.unwrap_or_else(|| Utc::now().timestamp_millis());
    ensure_vault_structure(vault_dir)?;
    let tasks_path = vault_dir.join("task").join("tasks.json");

    // Phase 1: Pull -> merge -> CAS-verified push to pCloud (when connected).
    let (mut settled, mut report) = if let Some(pc) = pcloud {
        sync_pcloud_snapshot_with_cas(vault_dir, &tasks_path, pc, now, false).await?
    } else {
        (
            load_tasks_snapshot(&tasks_path)?,
            SyncReport {
                synced_at_ms: now,
                ..SyncReport::default()
            },
        )
    };

    // Phase 2: Run Google Tasks 2-way bridge ONCE after Phase 1 settles, preserving user prefs.
    if let Some((gtasks_cfg, dirty)) = maybe_run_gtasks_bridge(
        vault_dir,
        gtasks_client,
        &mut settled,
        now,
        force_full_gtasks,
        &mut report,
    )
    .await?
    {
        if dirty {
            if tasks_path.is_file()
                && let Err(err) = create_rotating_tasks_backup(vault_dir, DEFAULT_MAX_TASK_BACKUPS)
            {
                log::warn!("Pre-GTasks pCloud backup warning: {err}");
                report.warnings.push(format!("Backup warning: {err}"));
            }
            save_tasks_snapshot(&tasks_path, &settled)?;
            let latest_gt_cfg = load_google_tasks_sync_config(vault_dir).unwrap_or_default();
            let merged_gt_cfg =
                merge_gtasks_config_preserving_user_prefs(&latest_gt_cfg, &gtasks_cfg);
            save_google_tasks_sync_config(vault_dir, &merged_gt_cfg)?;
            if let Some(pc) = pcloud {
                let (pushed_snap, push_rep) =
                    sync_pcloud_snapshot_with_cas(vault_dir, &tasks_path, pc, now, true).await?;
                settled = pushed_snap;
                report.pulled_tasks += push_rep.pulled_tasks;
                report.pushed_tasks += push_rep.pushed_tasks;
                report.deduplicated_count += push_rep.deduplicated_count;
                report.warnings.extend(push_rep.warnings);
            }
        } else {
            let latest_gt_cfg = load_google_tasks_sync_config(vault_dir).unwrap_or_default();
            let merged_gt_cfg =
                merge_gtasks_config_preserving_user_prefs(&latest_gt_cfg, &gtasks_cfg);
            save_google_tasks_sync_config(vault_dir, &merged_gt_cfg)?;
        }
    }

    dirty_tracker.mark_synced_up_to(start_rev);
    Ok((settled, report))
}
