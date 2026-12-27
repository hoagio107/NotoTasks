use crate::drive_client::{DRIVE_DATA_FILE_NAME, LEGACY_DATA_FILE_NAME};
use crate::error::SyncResult;
use crate::google_tasks_client::GoogleTasksApi;
use crate::google_tasks_sync::{
    GoogleTasksSyncInput, load_google_tasks_sync_config, save_google_tasks_sync_config,
    sync_google_tasks_two_way,
};
use crate::pcloud_client::PCloudClient;
use crate::reconciler::reconcile_tasks_sync_data;
use crate::state::{DirtyTracker, SyncReport, SyncSingleFlight};
use chrono::Utc;
use notoplus_domain::models::{TaskRecord, TasksFileSnapshot};
use notoplus_storage::{ensure_vault_structure, load_tasks_snapshot, save_tasks_snapshot};
use std::collections::HashMap;
use std::path::Path;

const PCLOUD_TASKS_FOLDER: &str = "tasks";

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
) -> SyncResult<(u64, Option<TasksFileSnapshot>, bool)> {
    let folder_id = pc.ensure_subfolder(0, PCLOUD_TASKS_FOLDER).await?;
    let (entry, migrated_from_legacy) = if let Some(found) = pc
        .find_file_in_folder(folder_id, DRIVE_DATA_FILE_NAME)
        .await?
    {
        (Some(found), false)
    } else if let Some(legacy) = pc
        .find_file_in_folder(folder_id, LEGACY_DATA_FILE_NAME)
        .await?
    {
        (Some(legacy), true)
    } else {
        (None, false)
    };
    let remote = if let Some(entry) = entry
        && let Some(fid) = entry.file_id
    {
        let raw = pc.download_text(fid).await?;
        Some(
            serde_json::from_str(&raw).map_err(|source| crate::error::SyncError::Json {
                context: "pcloud nototasks_data.json",
                source,
            })?,
        )
    } else {
        None
    };
    Ok((folder_id, remote, migrated_from_legacy))
}

/// Syncs `task/tasks.json` two-way via pCloud App Folder (`/tasks/nototasks_data.json`,
/// migrating from legacy `/tasks/notoplus_data.json` on first pull if present)
/// and optionally runs two-way Google Tasks reconciliation in the same pass.
///
/// # Errors
/// Returns `SyncError` on concurrent sync, transport, auth, JSON, or disk write failure.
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
    let initial_local = load_tasks_snapshot(&tasks_path)?;

    let mut report = SyncReport {
        synced_at_ms: now,
        ..SyncReport::default()
    };

    let (tasks_folder_id, remote_opt, migrated_from_legacy) = if let Some(pc) = pcloud {
        let (fid, rem, migrated) = pull_remote_pcloud_tasks(pc).await?;
        (Some(fid), rem, migrated)
    } else {
        (None, None, false)
    };

    let first_rec = reconcile_tasks_sync_data(&initial_local, remote_opt.as_ref(), now);
    report.pulled_tasks = count_changed_tasks(&initial_local.tasks, &first_rec.merged.tasks);
    report.deduplicated_count = first_rec.deduplicated_count;

    let mut working_snap = first_rec.merged;
    let mut should_push =
        first_rec.should_push_remote || remote_opt.is_none() || migrated_from_legacy;

    if let Some(gt_api) = gtasks_client {
        let mut gt_cfg = load_google_tasks_sync_config(vault_dir).unwrap_or_default();
        if gt_cfg.is_enabled && gt_cfg.mappings.iter().any(|m| m.is_enabled) {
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
            save_google_tasks_sync_config(vault_dir, &gt_cfg)?;
            if gt_res.should_save_local {
                working_snap.tasks = gt_res.tasks;
                working_snap.projects = gt_res.projects;
                working_snap.tombstones = Some(gt_res.tombstones);
                working_snap.updated_at = now.max(working_snap.updated_at);
                should_push = true;
            }
        }
    }

    // Re-read disk immediately before saving so concurrent Widget edits survive.
    let latest_disk = load_tasks_snapshot(&tasks_path)?;
    let final_rec = reconcile_tasks_sync_data(&latest_disk, Some(&working_snap), now);
    let mut final_snap = final_rec.merged;
    report.deduplicated_count += final_rec.deduplicated_count;
    final_snap.updated_at = now.max(final_snap.updated_at);
    save_tasks_snapshot(&tasks_path, &final_snap)?;

    let remote_before = remote_opt.as_ref().map_or(&[][..], |r| r.tasks.as_slice());
    if let (Some(pc), Some(folder_id)) = (pcloud, tasks_folder_id)
        && (should_push || final_rec.should_push_remote)
    {
        report.pushed_tasks = count_changed_tasks(remote_before, &final_snap.tasks);
        let json_bytes =
            serde_json::to_vec(&final_snap).map_err(|source| crate::error::SyncError::Json {
                context: "serialize nototasks_data.json for pcloud",
                source,
            })?;
        let _ = pc
            .upload_bytes(folder_id, DRIVE_DATA_FILE_NAME, &json_bytes)
            .await?;
    }

    dirty_tracker.mark_synced_up_to(start_rev);
    Ok((final_snap, report))
}
