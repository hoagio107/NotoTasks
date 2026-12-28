use crate::drive_client::{DRIVE_DATA_FILE_NAME, LEGACY_DATA_FILE_NAME};
use crate::error::{SyncError, SyncResult};
use crate::google_tasks_client::GoogleTasksApi;
use crate::google_tasks_sync::{
    GoogleTasksSyncConfig, GoogleTasksSyncInput, load_google_tasks_sync_config,
    save_google_tasks_sync_config, sync_google_tasks_two_way,
};
use crate::manual_sync::{
    merge_gtasks_config_preserving_user_prefs, should_persist_gtasks_config_on_noop,
};
use crate::pcloud_client::{PCloudClient, PCloudEntry};
use crate::reconciler::reconcile_tasks_sync_data;
use crate::state::{
    CachedSyncOutcome, DirtyTracker, SyncRemoteCache, SyncReport, SyncSingleFlight,
    tasks_file_stamp,
};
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

async fn resolve_pcloud_folder_and_entries(
    vault_dir: &Path,
    pc: &PCloudClient,
    remote_cache: Option<&SyncRemoteCache>,
) -> SyncResult<(u64, Vec<PCloudEntry>)> {
    if let Some(cache) = remote_cache
        && let Some(cached_id) = cache.pcloud_folder_id(vault_dir, pc.api_base())
    {
        match pc.list_folder(cached_id).await {
            Ok(entries) => return Ok((cached_id, entries)),
            Err(SyncError::HttpStatus { .. }) => {
                // Self-heal if `/tasks` folder was recreated or removed remotely.
                cache.clear_pcloud_folder_id(vault_dir);
            }
            Err(other) => return Err(other),
        }
    }
    let folder_id = pc.ensure_subfolder(0, PCLOUD_TASKS_FOLDER).await?;
    if let Some(cache) = remote_cache {
        cache.set_pcloud_folder_id(vault_dir, pc.api_base(), folder_id);
    }
    let entries = pc.list_folder(folder_id).await?;
    Ok((folder_id, entries))
}

async fn pull_remote_pcloud_tasks(
    vault_dir: &Path,
    pc: &PCloudClient,
    remote_cache: Option<&SyncRemoteCache>,
) -> SyncResult<(u64, Option<PCloudEntry>, Option<TasksFileSnapshot>, bool)> {
    let (folder_id, entries) =
        resolve_pcloud_folder_and_entries(vault_dir, pc, remote_cache).await?;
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
) -> SyncResult<Option<(GoogleTasksSyncConfig, GoogleTasksSyncConfig, bool)>> {
    let Some(gt_api) = gtasks_client else {
        return Ok(None);
    };
    let prev_cfg = load_google_tasks_sync_config(vault_dir).unwrap_or_default();
    if !prev_cfg.is_enabled || !prev_cfg.mappings.iter().any(|m| m.is_enabled) {
        return Ok(None);
    }
    let mut gt_cfg = prev_cfg.clone();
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
    Ok(Some((prev_cfg, gt_cfg, gt_res.should_save_local)))
}

async fn sync_pcloud_snapshot_with_cas(
    vault_dir: &Path,
    tasks_path: &Path,
    pc: &PCloudClient,
    now: i64,
    force_push: bool,
    remote_cache: Option<&SyncRemoteCache>,
) -> SyncResult<(TasksFileSnapshot, SyncReport)> {
    for attempt in 0..=MAX_REVISION_RETRIES {
        let initial_local = load_tasks_snapshot(tasks_path)?;
        let (folder_id, pulled_entry, remote_opt, migrated_from_legacy) =
            pull_remote_pcloud_tasks(vault_dir, pc, remote_cache).await?;

        let first_rec = reconcile_tasks_sync_data(&initial_local, remote_opt.as_ref(), now);
        let should_push = first_rec.should_push_remote
            || remote_opt.is_none()
            || migrated_from_legacy
            || force_push;

        // Re-read disk immediately before saving so concurrent Widget edits survive.
        let latest_disk = load_tasks_snapshot(tasks_path)?;
        let final_rec = reconcile_tasks_sync_data(&latest_disk, Some(&first_rec.merged), now);
        let mut final_snap = final_rec.merged;

        let needs_push = should_push || final_rec.should_push_remote;
        let mut report = SyncReport {
            pulled_tasks: if first_rec.should_save_local {
                count_changed_tasks(&initial_local.tasks, &first_rec.merged.tasks)
            } else {
                0
            },
            deduplicated_count: first_rec.deduplicated_count + final_rec.deduplicated_count,
            synced_at_ms: now,
            ..SyncReport::default()
        };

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

        let post_entry = if needs_push {
            let remote_before = remote_opt.as_ref().map_or(&[][..], |r| r.tasks.as_slice());
            report.pushed_tasks = count_changed_tasks(remote_before, &final_snap.tasks);
            let json_bytes = serde_json::to_vec(&final_snap).map_err(|source| SyncError::Json {
                context: "serialize nototasks_data.json for pcloud",
                source,
            })?;
            pc.upload_bytes_with_meta(folder_id, DRIVE_DATA_FILE_NAME, &json_bytes)
                .await?
        } else if !migrated_from_legacy {
            pulled_entry
        } else {
            None
        };

        if let (Some(cache), Some(entry)) = (remote_cache, post_entry) {
            cache.record_pcloud_synced(
                vault_dir,
                folder_id,
                entry.revision_signature(),
                tasks_file_stamp(tasks_path),
            );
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
    let outcome = sync_tasks_via_pcloud_and_gtasks_cached(
        vault_dir,
        pcloud,
        gtasks_client,
        dirty_tracker,
        single_flight,
        now_ms,
        force_full_gtasks,
        None,
    )
    .await?;
    let snap = match outcome.snapshot {
        Some(s) => s,
        None => load_tasks_snapshot(&vault_dir.join("task").join("tasks.json"))?,
    };
    Ok((snap, outcome.report))
}

async fn run_pcloud_phase2_gtasks(
    vault_dir: &Path,
    pcloud: Option<&PCloudClient>,
    gtasks_client: Option<&dyn GoogleTasksApi>,
    now: i64,
    force_full_gtasks: bool,
    remote_cache: Option<&SyncRemoteCache>,
    pcloud_skipped_unchanged: bool,
    outcome: &mut CachedSyncOutcome,
) -> SyncResult<()> {
    let gtasks_enabled = gtasks_client.is_some()
        && load_google_tasks_sync_config(vault_dir)
            .is_ok_and(|c| c.is_enabled && c.mappings.iter().any(|m| m.is_enabled));
    if !gtasks_enabled {
        return Ok(());
    }
    let tasks_path = vault_dir.join("task").join("tasks.json");
    let mut working = match outcome.snapshot.take() {
        Some(s) => s,
        None => load_tasks_snapshot(&tasks_path)?,
    };
    let Some((prev_cfg, gtasks_cfg, dirty)) = maybe_run_gtasks_bridge(
        vault_dir,
        gtasks_client,
        &mut working,
        now,
        force_full_gtasks,
        &mut outcome.report,
    )
    .await?
    else {
        if !pcloud_skipped_unchanged {
            outcome.snapshot = Some(working);
        }
        return Ok(());
    };
    if dirty {
        if tasks_path.is_file()
            && let Err(err) = create_rotating_tasks_backup(vault_dir, DEFAULT_MAX_TASK_BACKUPS)
        {
            log::warn!("Pre-GTasks pCloud backup warning: {err}");
            outcome
                .report
                .warnings
                .push(format!("Backup warning: {err}"));
        }
        save_tasks_snapshot(&tasks_path, &working)?;
        let latest_gt_cfg = load_google_tasks_sync_config(vault_dir).unwrap_or_default();
        let merged_gt_cfg = merge_gtasks_config_preserving_user_prefs(&latest_gt_cfg, &gtasks_cfg);
        save_google_tasks_sync_config(vault_dir, &merged_gt_cfg)?;
        if let Some(pc) = pcloud {
            let (pushed_snap, push_rep) =
                sync_pcloud_snapshot_with_cas(vault_dir, &tasks_path, pc, now, true, remote_cache)
                    .await?;
            outcome.snapshot = Some(pushed_snap);
            outcome.report.pulled_tasks += push_rep.pulled_tasks;
            outcome.report.pushed_tasks += push_rep.pushed_tasks;
            outcome.report.deduplicated_count += push_rep.deduplicated_count;
            outcome.report.warnings.extend(push_rep.warnings);
        } else {
            outcome.snapshot = Some(working);
        }
    } else {
        if should_persist_gtasks_config_on_noop(&prev_cfg, &gtasks_cfg, now) {
            let latest_gt_cfg = load_google_tasks_sync_config(vault_dir).unwrap_or_default();
            let merged_gt_cfg =
                merge_gtasks_config_preserving_user_prefs(&latest_gt_cfg, &gtasks_cfg);
            save_google_tasks_sync_config(vault_dir, &merged_gt_cfg)?;
        }
        if !pcloud_skipped_unchanged {
            outcome.snapshot = Some(working);
        }
    }
    Ok(())
}

/// Cache-aware pCloud + Google Tasks sync pass. When `remote_cache` is supplied and both the local
/// `tasks.json` file fingerprint and the remote pCloud `nototasks_data.json` revision signature are
/// unchanged, skips downloading the remote file, skips JSON DOM reconciliation, and avoids writing
/// untouched files to disk.
///
/// # Errors
/// Returns `SyncError` on concurrent sync, revision race, transport, auth, JSON, or disk write failure.
pub async fn sync_tasks_via_pcloud_and_gtasks_cached(
    vault_dir: &Path,
    pcloud: Option<&PCloudClient>,
    gtasks_client: Option<&dyn GoogleTasksApi>,
    dirty_tracker: &DirtyTracker,
    single_flight: &SyncSingleFlight,
    now_ms: Option<i64>,
    force_full_gtasks: bool,
    remote_cache: Option<&SyncRemoteCache>,
) -> SyncResult<CachedSyncOutcome> {
    let _guard = single_flight.try_acquire()?;
    let start_rev = dirty_tracker.current_revision();
    let now = now_ms.unwrap_or_else(|| Utc::now().timestamp_millis());
    ensure_vault_structure(vault_dir)?;
    let tasks_path = vault_dir.join("task").join("tasks.json");

    // Fast path: check lightweight folder listing first when local state is clean.
    let mut pcloud_skipped_unchanged = false;
    let mut outcome = CachedSyncOutcome {
        snapshot: None,
        report: SyncReport {
            synced_at_ms: now,
            ..SyncReport::default()
        },
    };

    if let (Some(pc), Some(cache)) = (pcloud, remote_cache)
        && dirty_tracker.pending_changes() == 0
        && !force_full_gtasks
        && tasks_path.is_file()
    {
        let (folder_id, entries) =
            resolve_pcloud_folder_and_entries(vault_dir, pc, Some(cache)).await?;
        if let Some(primary) = entries
            .iter()
            .find(|e| !e.is_folder && e.name == DRIVE_DATA_FILE_NAME)
            && cache.is_pcloud_unchanged(
                vault_dir,
                folder_id,
                &primary.revision_signature(),
                tasks_file_stamp(&tasks_path),
            )
        {
            pcloud_skipped_unchanged = true;
        }
    }

    if let Some(pc) = pcloud {
        if !pcloud_skipped_unchanged {
            let (settled, phase1_report) =
                sync_pcloud_snapshot_with_cas(vault_dir, &tasks_path, pc, now, false, remote_cache)
                    .await?;
            outcome.snapshot = Some(settled);
            outcome.report = phase1_report;
        }
    } else {
        outcome.snapshot = Some(load_tasks_snapshot(&tasks_path)?);
    }

    run_pcloud_phase2_gtasks(
        vault_dir,
        pcloud,
        gtasks_client,
        now,
        force_full_gtasks,
        remote_cache,
        pcloud_skipped_unchanged,
        &mut outcome,
    )
    .await?;

    dirty_tracker.mark_synced_up_to(start_rev);
    Ok(outcome)
}
