mod import_processor;
mod list_processor;
mod push_processor;

use crate::error::{SyncError, SyncResult};
use crate::google_tasks_client::{
    GoogleListTasksOptions, GoogleTaskListResource, GoogleTaskResource, GoogleTasksApi,
};
use list_processor::{ReconcileMappingContext, reconcile_single_mapping};
use notoplus_domain::dedup::{
    build_deterministic_google_task_local_id, sanitize_and_deduplicate_tasks_at,
};
use notoplus_domain::models::{ProjectRecord, TaskRecord, TasksFileSnapshot, TombstonesRecord};
use notoplus_storage::atomic_write_bytes;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;

pub const GOOGLE_TASKS_COMPLETED_LOOKBACK_MS: i64 = 30 * 86_400_000;
const INCREMENTAL_SKEW_BUFFER_MS: i64 = 60_000;
const SYNC_CONFIG_REL: &str = ".localnote/google_tasks_sync.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum GoogleTaskTargetType {
    #[default]
    Inbox,
    Project,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleTaskListMapping {
    pub google_task_list_id: String,
    pub google_task_list_title: String,
    #[serde(default)]
    pub is_enabled: bool,
    #[serde(default)]
    pub target_type: GoogleTaskTargetType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_synced_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleTaskLinkEntry {
    pub google_task_id: String,
    pub google_task_list_id: String,
    pub local_updated_ms: i64,
    pub remote_updated_ms: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleTasksSyncConfig {
    #[serde(default)]
    pub is_enabled: bool,
    #[serde(default)]
    pub mappings: Vec<GoogleTaskListMapping>,
    #[serde(default)]
    pub links: HashMap<String, GoogleTaskLinkEntry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_synced_at: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleTasksSyncStats {
    pub pulled_created: usize,
    pub pulled_updated: usize,
    pub pulled_deleted: usize,
    pub pushed_created: usize,
    pub pushed_updated: usize,
    pub pushed_deleted: usize,
}

pub struct GoogleTasksSyncInput<'a> {
    pub tasks: Vec<TaskRecord>,
    pub projects: Vec<ProjectRecord>,
    pub tombstones: Option<TombstonesRecord>,
    pub config: GoogleTasksSyncConfig,
    pub api_client: &'a dyn GoogleTasksApi,
    pub now_ms: i64,
    pub completed_lookback_ms: Option<i64>,
    pub force_full_sync: bool,
}

#[derive(Debug, Clone)]
pub struct GoogleTasksSyncResult {
    pub tasks: Vec<TaskRecord>,
    pub projects: Vec<ProjectRecord>,
    pub tombstones: TombstonesRecord,
    pub links: HashMap<String, GoogleTaskLinkEntry>,
    pub mappings: Vec<GoogleTaskListMapping>,
    pub should_save_local: bool,
    pub stats: GoogleTasksSyncStats,
}

/// Loads `.localnote/google_tasks_sync.json` from `vault_dir`, returning defaults if missing.
///
/// # Errors
/// Returns `SyncError::Io` or `SyncError::Json` if the file exists but cannot be read or parsed.
pub fn load_google_tasks_sync_config(vault_dir: &Path) -> SyncResult<GoogleTasksSyncConfig> {
    let path = vault_dir.join(SYNC_CONFIG_REL);
    if !path.is_file() {
        return Ok(GoogleTasksSyncConfig::default());
    }
    let raw = std::fs::read_to_string(path)?;
    if raw.trim().is_empty() {
        return Ok(GoogleTasksSyncConfig::default());
    }
    serde_json::from_str(&raw).map_err(|source| SyncError::Json {
        context: "google_tasks_sync.json",
        source,
    })
}

/// Atomically persists Google Tasks mappings and link metadata to `.localnote/google_tasks_sync.json`.
///
/// # Errors
/// Returns `SyncError::Json` or `SyncError::Storage` if serialization or atomic write fails.
pub fn save_google_tasks_sync_config(
    vault_dir: &Path,
    config: &GoogleTasksSyncConfig,
) -> SyncResult<()> {
    let path = vault_dir.join(SYNC_CONFIG_REL);
    let json = serde_json::to_string_pretty(config).map_err(|source| SyncError::Json {
        context: "google_tasks_sync.json serialize",
        source,
    })?;
    atomic_write_bytes(&path, json.as_bytes())?;
    Ok(())
}

/// Merges newly discovered Google Task Lists into saved mappings while auto-matching projects
/// whose `google_task_list_id` matches the list ID.
#[must_use]
pub fn merge_discovered_google_lists(
    existing: &[GoogleTaskListMapping],
    remote_lists: &[GoogleTaskListResource],
    projects: &[ProjectRecord],
) -> Vec<GoogleTaskListMapping> {
    let by_list_id: HashMap<&str, &GoogleTaskListMapping> = existing
        .iter()
        .map(|m| (m.google_task_list_id.as_str(), m))
        .collect();
    let project_by_list_id: HashMap<&str, &ProjectRecord> = projects
        .iter()
        .filter_map(|p| {
            p.google_task_list_id
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(|gid| (gid, p))
        })
        .collect();

    remote_lists
        .iter()
        .map(|remote| {
            if let Some(prev) = by_list_id.get(remote.id.as_str()) {
                let mut next = (*prev).clone();
                next.google_task_list_title.clone_from(&remote.title);
                if next.project_id.is_none()
                    && let Some(proj) = project_by_list_id.get(remote.id.as_str())
                {
                    next.target_type = GoogleTaskTargetType::Project;
                    next.project_id = Some(proj.id.clone());
                }
                next
            } else if let Some(proj) = project_by_list_id.get(remote.id.as_str()) {
                GoogleTaskListMapping {
                    google_task_list_id: remote.id.clone(),
                    google_task_list_title: remote.title.clone(),
                    is_enabled: false,
                    target_type: GoogleTaskTargetType::Project,
                    project_id: Some(proj.id.clone()),
                    last_synced_at: None,
                }
            } else {
                GoogleTaskListMapping {
                    google_task_list_id: remote.id.clone(),
                    google_task_list_title: remote.title.clone(),
                    is_enabled: false,
                    target_type: GoogleTaskTargetType::Inbox,
                    project_id: None,
                    last_synced_at: None,
                }
            }
        })
        .collect()
}

struct PrimaryDestinationMap {
    inbox_list_id: Option<String>,
    project_to_list_id: HashMap<String, String>,
}

fn build_primary_destination_map(enabled: &[GoogleTaskListMapping]) -> PrimaryDestinationMap {
    let mut inbox_list_id = None;
    let mut project_to_list_id = HashMap::new();
    for m in enabled {
        if m.target_type == GoogleTaskTargetType::Inbox {
            if inbox_list_id.is_none() {
                inbox_list_id = Some(m.google_task_list_id.clone());
            }
        } else if let Some(pid) = m.project_id.as_deref() {
            project_to_list_id
                .entry(pid.to_string())
                .or_insert_with(|| m.google_task_list_id.clone());
        }
    }
    PrimaryDestinationMap {
        inbox_list_id,
        project_to_list_id,
    }
}

fn resolve_desired_list<'a>(task: &TaskRecord, dest: &'a PrimaryDestinationMap) -> Option<&'a str> {
    match task.project_id.as_deref() {
        None => dest.inbox_list_id.as_deref(),
        Some(pid) => dest.project_to_list_id.get(pid).map(String::as_str),
    }
}

fn deduplicate_local_linked_tasks(
    tasks_by_id: &mut HashMap<String, TaskRecord>,
    task_tombstones: &mut HashMap<String, i64>,
    links: &mut HashMap<String, GoogleTaskLinkEntry>,
    now_ms: i64,
) -> bool {
    let mut winner_by_remote: HashMap<String, TaskRecord> = HashMap::new();
    let mut losers: Vec<String> = Vec::new();
    let mut all_tasks: Vec<TaskRecord> = tasks_by_id.values().cloned().collect();
    all_tasks.sort_by(|a, b| a.id.cmp(&b.id));

    for task in all_tasks {
        let (Some(gid), Some(list_id)) = (
            task.google_task_id.as_deref(),
            task.google_task_list_id.as_deref(),
        ) else {
            continue;
        };
        if task.is_cancelled() {
            continue;
        }
        let remote_key = format!("{list_id}:{gid}");
        match winner_by_remote.get(&remote_key) {
            None => {
                winner_by_remote.insert(remote_key, task);
            }
            Some(prev) => {
                let candidate_rank = (u8::from(task.completed), task.updated_at, &task.id);
                let prev_rank = (u8::from(prev.completed), prev.updated_at, &prev.id);
                if candidate_rank > prev_rank {
                    losers.push(prev.id.clone());
                    winner_by_remote.insert(remote_key, task);
                } else {
                    losers.push(task.id.clone());
                }
            }
        }
    }

    let did_mutate = !losers.is_empty();
    for loser_id in losers {
        tasks_by_id.remove(&loser_id);
        links.remove(&loser_id);
        let entry = task_tombstones.entry(loser_id).or_insert(0);
        *entry = (*entry).max(now_ms);
    }
    did_mutate
}

async fn flush_deleted_local_links(
    tasks_by_id: &HashMap<String, TaskRecord>,
    links: &mut HashMap<String, GoogleTaskLinkEntry>,
    task_tombstones: &mut HashMap<String, i64>,
    api_client: &dyn GoogleTasksApi,
    stats: &mut GoogleTasksSyncStats,
    now_ms: i64,
) -> SyncResult<HashSet<String>> {
    let mut active_remote_keys = HashSet::new();
    for task in tasks_by_id.values() {
        if !task.is_cancelled()
            && let (Some(list_id), Some(gid)) = (
                task.google_task_list_id.as_deref(),
                task.google_task_id.as_deref(),
            )
        {
            active_remote_keys.insert(format!("{list_id}:{gid}"));
        }
    }

    let snapshot_links: Vec<(String, GoogleTaskLinkEntry)> =
        links.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    let mut deleted_remote_keys = HashSet::new();

    for (local_id, link) in snapshot_links {
        if tasks_by_id
            .get(&local_id)
            .is_some_and(|t| !t.is_cancelled())
        {
            continue;
        }
        let remote_key = format!("{}:{}", link.google_task_list_id, link.google_task_id);
        // Never delete a remote task if another surviving local twin still owns the same link.
        if active_remote_keys.contains(&remote_key) {
            links.remove(&local_id);
            continue;
        }
        api_client
            .delete_task(&link.google_task_list_id, &link.google_task_id)
            .await?;
        deleted_remote_keys.insert(remote_key);
        let gt_tomb = build_deterministic_google_task_local_id(
            &link.google_task_list_id,
            &link.google_task_id,
        );
        let entry = task_tombstones.entry(gt_tomb).or_insert(0);
        *entry = (*entry).max(now_ms);
        links.remove(&local_id);
        stats.pushed_deleted += 1;
    }
    Ok(deleted_remote_keys)
}

async fn flush_cross_list_moves(
    tasks_by_id: &mut HashMap<String, TaskRecord>,
    links: &mut HashMap<String, GoogleTaskLinkEntry>,
    enabled_list_ids: &HashSet<String>,
    destinations: &PrimaryDestinationMap,
    deleted_remote_keys: &mut HashSet<String>,
    api_client: &dyn GoogleTasksApi,
    stats: &mut GoogleTasksSyncStats,
) -> SyncResult<bool> {
    let candidates: Vec<(String, TaskRecord)> = tasks_by_id
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let mut did_mutate = false;

    for (local_id, mut task) in candidates {
        if task.is_virtual_occurrence() || task.is_cancelled() {
            continue;
        }
        let (Some(gid), Some(cur_list)) = (
            task.google_task_id.as_deref().map(ToString::to_string),
            task.google_task_list_id.as_deref().map(ToString::to_string),
        ) else {
            continue;
        };
        if !enabled_list_ids.contains(&cur_list) {
            continue;
        }
        let Some(desired_list) = resolve_desired_list(&task, destinations) else {
            continue;
        };
        if desired_list == cur_list {
            continue;
        }
        api_client.delete_task(&cur_list, &gid).await?;
        deleted_remote_keys.insert(format!("{cur_list}:{gid}"));
        links.remove(&local_id);
        task.google_task_id = None;
        task.google_task_list_id = None;
        task.google_remote_updated_at = None;
        task.google_etag = None;
        tasks_by_id.insert(local_id, task);
        stats.pushed_deleted += 1;
        did_mutate = true;
    }
    Ok(did_mutate)
}

fn is_primary_mapping_for_target(
    mapping: &GoogleTaskListMapping,
    destinations: &PrimaryDestinationMap,
) -> bool {
    match mapping.target_type {
        GoogleTaskTargetType::Inbox => {
            destinations.inbox_list_id.as_deref() == Some(&mapping.google_task_list_id)
        }
        GoogleTaskTargetType::Project => mapping.project_id.as_deref().is_some_and(|pid| {
            destinations.project_to_list_id.get(pid).map(String::as_str)
                == Some(&mapping.google_task_list_id)
        }),
    }
}

fn has_unlinked_local_for_mapping(
    tasks_by_id: &HashMap<String, TaskRecord>,
    mapping: &GoogleTaskListMapping,
    is_primary: bool,
) -> bool {
    if !is_primary {
        return false;
    }
    let target_proj = if mapping.target_type == GoogleTaskTargetType::Project {
        mapping.project_id.as_deref()
    } else {
        None
    };
    tasks_by_id.values().any(|t| {
        t.google_task_id.is_none()
            && !t.is_virtual_occurrence()
            && !t.is_cancelled()
            && if mapping.target_type == GoogleTaskTargetType::Inbox {
                t.project_id.is_none()
            } else {
                t.project_id.as_deref() == target_proj
            }
    })
}

async fn prefetch_remote_task_batches(
    enabled_mappings: &[GoogleTaskListMapping],
    destinations: &PrimaryDestinationMap,
    tasks_by_id: &HashMap<String, TaskRecord>,
    api_client: &dyn GoogleTasksApi,
    force_full_sync: bool,
) -> SyncResult<Vec<(GoogleTaskListMapping, bool, bool, Vec<GoogleTaskResource>)>> {
    let mut fetched = Vec::with_capacity(enabled_mappings.len());
    for mapping in enabled_mappings {
        let is_primary = is_primary_mapping_for_target(mapping, destinations);
        let must_full =
            force_full_sync || has_unlinked_local_for_mapping(tasks_by_id, mapping, is_primary);
        let updated_min_ms = if must_full {
            None
        } else {
            mapping
                .last_synced_at
                .filter(|&ts| ts > INCREMENTAL_SKEW_BUFFER_MS)
                .map(|ts| ts - INCREMENTAL_SKEW_BUFFER_MS)
        };
        let remote_tasks = api_client
            .list_tasks(
                &mapping.google_task_list_id,
                GoogleListTasksOptions {
                    show_completed: true,
                    show_hidden: true,
                    show_deleted: true,
                    updated_min_ms,
                },
            )
            .await?;
        fetched.push((
            mapping.clone(),
            is_primary,
            updated_min_ms.is_some(),
            remote_tasks,
        ));
    }
    Ok(fetched)
}

/// Runs bidirectional Google Tasks synchronization across all enabled list mappings.
///
/// # Errors
/// Returns `SyncError` if any Google Tasks HTTP call fails cleanly (never mutating disk prematurely).
pub async fn sync_google_tasks_two_way(
    input: GoogleTasksSyncInput<'_>,
) -> SyncResult<GoogleTasksSyncResult> {
    let now_ms = input.now_ms;
    let lookback_ms = input
        .completed_lookback_ms
        .unwrap_or(GOOGLE_TASKS_COMPLETED_LOOKBACK_MS);
    let mut stats = GoogleTasksSyncStats::default();
    let mut next_links = input.config.links.clone();
    let mut tombstones = input.tombstones.unwrap_or_default();

    let enabled_mappings: Vec<GoogleTaskListMapping> = if input.config.is_enabled {
        input
            .config
            .mappings
            .iter()
            .filter(|m| m.is_enabled)
            .cloned()
            .collect()
    } else {
        Vec::new()
    };

    if enabled_mappings.is_empty() {
        return Ok(GoogleTasksSyncResult {
            tasks: input.tasks,
            projects: input.projects,
            tombstones,
            links: next_links,
            mappings: input.config.mappings,
            should_save_local: false,
            stats,
        });
    }

    let mut tasks_by_id: HashMap<String, TaskRecord> =
        input.tasks.into_iter().map(|t| (t.id.clone(), t)).collect();
    let mut projects = input.projects;
    let enabled_ids: HashSet<String> = enabled_mappings
        .iter()
        .map(|m| m.google_task_list_id.clone())
        .collect();
    let destinations = build_primary_destination_map(&enabled_mappings);

    let mut should_save_local = deduplicate_local_linked_tasks(
        &mut tasks_by_id,
        &mut tombstones.tasks,
        &mut next_links,
        now_ms,
    );

    let mut deleted_remote_keys = flush_deleted_local_links(
        &tasks_by_id,
        &mut next_links,
        &mut tombstones.tasks,
        input.api_client,
        &mut stats,
        now_ms,
    )
    .await?;

    if flush_cross_list_moves(
        &mut tasks_by_id,
        &mut next_links,
        &enabled_ids,
        &destinations,
        &mut deleted_remote_keys,
        input.api_client,
        &mut stats,
    )
    .await?
    {
        should_save_local = true;
    }

    let fetched = prefetch_remote_task_batches(
        &enabled_mappings,
        &destinations,
        &tasks_by_id,
        input.api_client,
        input.force_full_sync,
    )
    .await?;

    for (mapping, is_primary, is_incremental, remote_tasks) in fetched {
        let mut ctx = ReconcileMappingContext {
            mapping: &mapping,
            is_primary_for_target: is_primary,
            is_incremental,
            prefetched_remote_tasks: remote_tasks,
            tasks_by_id: &mut tasks_by_id,
            projects: &mut projects,
            task_tombstones: &mut tombstones.tasks,
            links: &mut next_links,
            deleted_remote_keys: &mut deleted_remote_keys,
            api_client: input.api_client,
            now_ms,
            completed_lookback_ms: lookback_ms,
            stats: &mut stats,
        };
        if reconcile_single_mapping(&mut ctx).await? {
            should_save_local = true;
        }
    }

    Ok(finalize_google_tasks_sync(
        tasks_by_id,
        projects,
        tombstones,
        next_links,
        input.config.mappings,
        &enabled_ids,
        now_ms,
        should_save_local,
        stats,
    ))
}

#[expect(
    clippy::too_many_arguments,
    reason = "Internal finalizer collects reconciled maps into GoogleTasksSyncResult"
)]
fn finalize_google_tasks_sync(
    tasks_by_id: HashMap<String, TaskRecord>,
    projects: Vec<ProjectRecord>,
    tombstones: TombstonesRecord,
    mut next_links: HashMap<String, GoogleTaskLinkEntry>,
    mappings: Vec<GoogleTaskListMapping>,
    enabled_ids: &HashSet<String>,
    now_ms: i64,
    mut should_save_local: bool,
    stats: GoogleTasksSyncStats,
) -> GoogleTasksSyncResult {
    let mut snap = TasksFileSnapshot {
        schema_version: 2,
        tasks: tasks_by_id.into_values().collect(),
        tombstones: Some(tombstones),
        ..TasksFileSnapshot::default()
    };
    if sanitize_and_deduplicate_tasks_at(&mut snap, now_ms) {
        should_save_local = true;
        let surviving: HashSet<String> = snap.tasks.iter().map(|t| t.id.clone()).collect();
        next_links.retain(|id, _| surviving.contains(id));
    }

    let next_mappings = mappings
        .into_iter()
        .map(|mut m| {
            if enabled_ids.contains(&m.google_task_list_id) {
                m.last_synced_at = Some(now_ms);
            }
            m
        })
        .collect();

    GoogleTasksSyncResult {
        tasks: snap.tasks,
        projects,
        tombstones: snap.tombstones.unwrap_or_default(),
        links: next_links,
        mappings: next_mappings,
        should_save_local,
        stats,
    }
}
