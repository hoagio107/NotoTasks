use crate::google_tasks_client::{GoogleTaskResource, GoogleTasksApi};
use crate::google_tasks_mapper::{
    has_semantic_diff_between_local_and_remote, map_remote_fields_to_local_task,
    parse_remote_updated_value, parse_rfc3339_ms,
};
use crate::google_tasks_sync::import_processor::{RemoteWinnerPair, import_unlinked_remote_tasks};
use crate::google_tasks_sync::push_processor::{
    patch_local_winner_to_remote, push_new_local_tasks, resolve_target_project_id,
    sync_local_parent_moves,
};
use crate::google_tasks_sync::{
    GoogleTaskLinkEntry, GoogleTaskListMapping, GoogleTaskTargetType, GoogleTasksSyncStats,
};
use notoplus_domain::dedup::build_deterministic_google_task_local_id;
use notoplus_domain::models::{ProjectRecord, TaskRecord};
use std::collections::{HashMap, HashSet};

pub(super) struct ReconcileMappingContext<'a> {
    pub(super) mapping: &'a GoogleTaskListMapping,
    pub(super) is_primary_for_target: bool,
    pub(super) is_incremental: bool,
    pub(super) prefetched_remote_tasks: Vec<GoogleTaskResource>,
    pub(super) tasks_by_id: &'a mut HashMap<String, TaskRecord>,
    pub(super) projects: &'a mut Vec<ProjectRecord>,
    pub(super) task_tombstones: &'a mut HashMap<String, i64>,
    pub(super) links: &'a mut HashMap<String, GoogleTaskLinkEntry>,
    pub(super) deleted_remote_keys: &'a mut HashSet<String>,
    pub(super) api_client: &'a dyn GoogleTasksApi,
    pub(super) now_ms: i64,
    pub(super) completed_lookback_ms: i64,
    pub(super) stats: &'a mut GoogleTasksSyncStats,
}

fn resolve_effective_project_id(
    mapping: &GoogleTaskListMapping,
    local_task: &TaskRecord,
) -> Option<String> {
    if mapping.target_type == GoogleTaskTargetType::Inbox && local_task.project_id.is_some() {
        return local_task.project_id.clone();
    }
    resolve_target_project_id(mapping).map(ToString::to_string)
}

fn should_local_win_conflict(
    local_task: &TaskRecord,
    remote_updated_ms: i64,
    prev_link: Option<&GoogleTaskLinkEntry>,
) -> bool {
    let has_remote_changed = prev_link.map_or_else(
        || {
            remote_updated_ms
                > parse_remote_updated_value(local_task.google_remote_updated_at.as_ref())
        },
        |l| remote_updated_ms > l.remote_updated_ms,
    );
    let has_local_changed = prev_link.map_or(local_task.updated_at >= remote_updated_ms, |l| {
        local_task.updated_at > l.local_updated_ms
    });
    has_local_changed && (!has_remote_changed || local_task.updated_at >= remote_updated_ms)
}

async fn handle_missing_remote_in_incremental(
    ctx: &mut ReconcileMappingContext<'_>,
    local_id: &str,
    local_task: &TaskRecord,
    remote_by_id: &mut HashMap<String, GoogleTaskResource>,
    local_winner_ids: &mut HashSet<String>,
) -> crate::SyncResult<bool> {
    let target_project_id = resolve_effective_project_id(ctx.mapping, local_task);
    let prev_link = ctx.links.get(local_id);
    let has_local_changed = prev_link.map_or_else(
        || {
            local_task.updated_at
                > parse_remote_updated_value(local_task.google_remote_updated_at.as_ref())
        },
        |l| local_task.updated_at > l.local_updated_ms,
    );
    if has_local_changed && let Some(gid) = local_task.google_task_id.as_deref() {
        patch_local_winner_to_remote(
            ctx,
            local_id,
            local_task,
            gid,
            remote_by_id,
            local_winner_ids,
        )
        .await?;
        return Ok(true);
    }
    if local_task.project_id != target_project_id {
        let mut updated = local_task.clone();
        updated.project_id = target_project_id;
        updated.updated_at = ctx.now_ms;
        ctx.tasks_by_id.insert(local_id.to_string(), updated);
        return Ok(true);
    }
    Ok(false)
}

fn record_task_deletion_tombstones(
    task_tombstones: &mut HashMap<String, i64>,
    local_id: &str,
    list_id: &str,
    remote_id: Option<&str>,
    ts: i64,
) {
    let slot = task_tombstones.entry(local_id.to_string()).or_insert(0);
    *slot = (*slot).max(ts);
    if let Some(gid) = remote_id.filter(|s| !s.is_empty()) {
        let gt_key = build_deterministic_google_task_local_id(list_id, gid);
        let gt_slot = task_tombstones.entry(gt_key).or_insert(0);
        *gt_slot = (*gt_slot).max(ts);
    }
}

async fn sync_linked_pair(
    ctx: &mut ReconcileMappingContext<'_>,
    local_id: &str,
    local_task: &TaskRecord,
    remote_by_id: &mut HashMap<String, GoogleTaskResource>,
    local_winner_ids: &mut HashSet<String>,
    remote_winner_pairs: &mut Vec<RemoteWinnerPair>,
) -> crate::SyncResult<bool> {
    let list_id = ctx.mapping.google_task_list_id.clone();
    let target_project_id = resolve_effective_project_id(ctx.mapping, local_task);
    let remote_opt = local_task
        .google_task_id
        .as_deref()
        .and_then(|gid| remote_by_id.get(gid))
        .cloned();

    let Some(remote_task) = remote_opt else {
        if ctx.is_incremental {
            return handle_missing_remote_in_incremental(
                ctx,
                local_id,
                local_task,
                remote_by_id,
                local_winner_ids,
            )
            .await;
        }
        ctx.tasks_by_id.remove(local_id);
        record_task_deletion_tombstones(
            ctx.task_tombstones,
            local_id,
            &list_id,
            local_task.google_task_id.as_deref(),
            ctx.now_ms,
        );
        ctx.links.remove(local_id);
        ctx.stats.pulled_deleted += 1;
        return Ok(true);
    };

    if remote_task.deleted.unwrap_or(false) {
        ctx.tasks_by_id.remove(local_id);
        let ts = parse_rfc3339_ms(remote_task.updated.as_deref(), ctx.now_ms);
        record_task_deletion_tombstones(
            ctx.task_tombstones,
            local_id,
            &list_id,
            Some(&remote_task.id),
            ts,
        );
        ctx.links.remove(local_id);
        ctx.stats.pulled_deleted += 1;
        return Ok(true);
    }

    let remote_updated_ms = parse_rfc3339_ms(remote_task.updated.as_deref(), ctx.now_ms);
    let prev_link = ctx.links.get(local_id).cloned();

    if !has_semantic_diff_between_local_and_remote(local_task, &remote_task) {
        let mut did_change = false;
        if local_task.project_id != target_project_id {
            let mut updated = local_task.clone();
            updated.project_id = target_project_id;
            updated.updated_at = ctx.now_ms;
            ctx.tasks_by_id.insert(local_id.to_string(), updated);
            did_change = true;
        }
        ctx.links.insert(
            local_id.to_string(),
            GoogleTaskLinkEntry {
                google_task_id: remote_task.id.clone(),
                google_task_list_id: list_id,
                local_updated_ms: local_task.updated_at,
                remote_updated_ms,
            },
        );
        if prev_link
            .as_ref()
            .is_some_and(|l| local_task.updated_at > l.local_updated_ms)
        {
            local_winner_ids.insert(local_id.to_string());
        } else {
            remote_winner_pairs.push(RemoteWinnerPair {
                local_id: local_id.to_string(),
                remote_parent: remote_task.parent,
            });
        }
        return Ok(did_change);
    }

    if should_local_win_conflict(local_task, remote_updated_ms, prev_link.as_ref()) {
        patch_local_winner_to_remote(
            ctx,
            local_id,
            local_task,
            &remote_task.id,
            remote_by_id,
            local_winner_ids,
        )
        .await?;
        return Ok(true);
    }

    let updated_local = map_remote_fields_to_local_task(
        local_task,
        &remote_task,
        &list_id,
        target_project_id.as_deref(),
        remote_updated_ms,
        ctx.now_ms,
    );
    let new_local_ts = updated_local.updated_at;
    ctx.tasks_by_id.insert(local_id.to_string(), updated_local);
    ctx.links.insert(
        local_id.to_string(),
        GoogleTaskLinkEntry {
            google_task_id: remote_task.id,
            google_task_list_id: list_id,
            local_updated_ms: new_local_ts,
            remote_updated_ms,
        },
    );
    remote_winner_pairs.push(RemoteWinnerPair {
        local_id: local_id.to_string(),
        remote_parent: remote_task.parent,
    });
    ctx.stats.pulled_updated += 1;
    Ok(true)
}

fn apply_remote_parent_links(
    tasks_by_id: &mut HashMap<String, TaskRecord>,
    list_id: &str,
    remote_winner_pairs: &[RemoteWinnerPair],
) -> bool {
    let mut google_to_local: HashMap<String, String> = HashMap::new();
    for (id, t) in tasks_by_id.iter() {
        if t.google_task_list_id.as_deref() == Some(list_id)
            && let Some(gid) = t.google_task_id.as_deref()
        {
            google_to_local.insert(gid.to_string(), id.clone());
        }
    }
    let mut did_change = false;
    for pair in remote_winner_pairs {
        let Some(task) = tasks_by_id.get(&pair.local_id).cloned() else {
            continue;
        };
        let resolved_parent = pair
            .remote_parent
            .as_deref()
            .and_then(|p| google_to_local.get(p))
            .filter(|pid| *pid != &task.id)
            .cloned();
        if task.parent_id != resolved_parent {
            let mut next = task;
            next.parent_id = resolved_parent;
            tasks_by_id.insert(pair.local_id.clone(), next);
            did_change = true;
        }
    }
    did_change
}

pub(super) async fn reconcile_single_mapping(
    ctx: &mut ReconcileMappingContext<'_>,
) -> crate::SyncResult<bool> {
    let list_id = ctx.mapping.google_task_list_id.clone();
    let remote_tasks = std::mem::take(&mut ctx.prefetched_remote_tasks);
    let mut remote_by_id: HashMap<String, GoogleTaskResource> = remote_tasks
        .iter()
        .cloned()
        .map(|r| (r.id.clone(), r))
        .collect();

    let mut matched_google_ids = HashSet::new();
    let mut local_winner_ids = HashSet::new();
    let mut remote_winner_pairs = Vec::new();
    let mut did_change_local = false;

    let linked_locals: Vec<(String, TaskRecord)> = ctx
        .tasks_by_id
        .iter()
        .filter(|(_, t)| {
            t.google_task_list_id.as_deref() == Some(&list_id) && t.google_task_id.is_some()
        })
        .map(|(id, t)| (id.clone(), t.clone()))
        .collect();

    for (local_id, local_task) in linked_locals {
        if let Some(gid) = local_task.google_task_id.as_deref() {
            matched_google_ids.insert(gid.to_string());
        }
        if sync_linked_pair(
            ctx,
            &local_id,
            &local_task,
            &mut remote_by_id,
            &mut local_winner_ids,
            &mut remote_winner_pairs,
        )
        .await?
        {
            did_change_local = true;
        }
    }

    if import_unlinked_remote_tasks(
        ctx,
        &remote_tasks,
        &matched_google_ids,
        &mut remote_winner_pairs,
    )
    .await?
    {
        did_change_local = true;
    }

    if apply_remote_parent_links(ctx.tasks_by_id, &list_id, &remote_winner_pairs) {
        did_change_local = true;
    }

    if push_new_local_tasks(ctx).await? {
        did_change_local = true;
    }

    sync_local_parent_moves(ctx, &remote_by_id, &local_winner_ids).await?;
    Ok(did_change_local)
}
