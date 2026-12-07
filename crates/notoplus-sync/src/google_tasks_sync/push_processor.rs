use crate::google_tasks_client::GoogleTaskResource;
use crate::google_tasks_mapper::{
    build_google_task_payload_from_local, build_task_semantic_fingerprint,
    format_local_date_to_google_due, parse_rfc3339_ms,
};
use crate::google_tasks_sync::list_processor::ReconcileMappingContext;
use crate::google_tasks_sync::{GoogleTaskLinkEntry, GoogleTaskListMapping};
use notoplus_domain::models::TaskRecord;
use std::collections::{HashMap, HashSet};

pub(super) fn resolve_target_project_id(mapping: &GoogleTaskListMapping) -> Option<&str> {
    if mapping.target_type == super::GoogleTaskTargetType::Project {
        mapping.project_id.as_deref()
    } else {
        None
    }
}

pub(super) async fn patch_local_winner_to_remote(
    ctx: &mut ReconcileMappingContext<'_>,
    local_id: &str,
    local_task: &TaskRecord,
    google_task_id: &str,
    remote_by_id: &mut HashMap<String, GoogleTaskResource>,
    local_winner_ids: &mut HashSet<String>,
) -> crate::SyncResult<()> {
    let list_id = ctx.mapping.google_task_list_id.clone();
    let target_project_id = if ctx.mapping.target_type == super::GoogleTaskTargetType::Inbox
        && local_task.project_id.is_some()
    {
        local_task.project_id.clone()
    } else {
        resolve_target_project_id(ctx.mapping).map(ToString::to_string)
    };
    let payload = build_google_task_payload_from_local(local_task);
    let patched = ctx
        .api_client
        .patch_task(&list_id, google_task_id, &payload)
        .await?;
    let patched_ms = parse_rfc3339_ms(patched.updated.as_deref(), ctx.now_ms);
    let mut updated = local_task.clone();
    updated.project_id = target_project_id;
    updated.google_remote_updated_at = Some(serde_json::json!(patched_ms));
    updated.google_etag.clone_from(&patched.etag);
    remote_by_id.insert(patched.id.clone(), patched);

    ctx.tasks_by_id.insert(local_id.to_string(), updated);
    ctx.links.insert(
        local_id.to_string(),
        GoogleTaskLinkEntry {
            google_task_id: google_task_id.to_string(),
            google_task_list_id: list_id,
            local_updated_ms: local_task.updated_at,
            remote_updated_ms: patched_ms,
        },
    );
    local_winner_ids.insert(local_id.to_string());
    ctx.stats.pushed_updated += 1;
    Ok(())
}

pub(super) fn resolve_top_level_parent_google_id(
    task: &TaskRecord,
    tasks_by_id: &HashMap<String, TaskRecord>,
    list_id: &str,
) -> Option<String> {
    let mut current = tasks_by_id.get(task.parent_id.as_deref()?)?;
    for _ in 0..10 {
        let Some(parent_id) = current.parent_id.as_deref() else {
            break;
        };
        let Some(upper) = tasks_by_id.get(parent_id) else {
            break;
        };
        current = upper;
    }
    if current.google_task_list_id.as_deref() == Some(list_id) {
        current.google_task_id.clone()
    } else {
        None
    }
}

pub(super) async fn push_new_local_tasks(
    ctx: &mut ReconcileMappingContext<'_>,
) -> crate::SyncResult<bool> {
    if !ctx.is_primary_for_target {
        return Ok(false);
    }
    let list_id = ctx.mapping.google_task_list_id.clone();
    let target_project_id = resolve_target_project_id(ctx.mapping).map(ToString::to_string);

    let mut existing_semantic_keys = HashSet::new();
    for t in ctx.tasks_by_id.values() {
        if t.is_cancelled()
            || t.google_task_list_id.as_deref() != Some(&list_id)
            || t.google_task_id.is_none()
        {
            continue;
        }
        let due_key = format_local_date_to_google_due(t.scheduled_date, t.due_date);
        existing_semantic_keys.insert(build_task_semantic_fingerprint(
            &t.title,
            t.description.as_deref(),
            due_key.as_deref(),
            t.completed,
        ));
    }

    let mut unlinked_local: Vec<TaskRecord> = ctx
        .tasks_by_id
        .values()
        .filter(|t| {
            if t.google_task_id.is_some() || t.is_virtual_occurrence() || t.is_cancelled() {
                return false;
            }
            if ctx.mapping.target_type == super::GoogleTaskTargetType::Inbox {
                t.project_id.is_none()
            } else {
                t.project_id == target_project_id
            }
        })
        .cloned()
        .collect();
    unlinked_local.sort_by_key(|t| u8::from(t.parent_id.is_some()));

    let mut did_push = false;
    for local_task in unlinked_local {
        let due_key =
            format_local_date_to_google_due(local_task.scheduled_date, local_task.due_date);
        let semantic_key = build_task_semantic_fingerprint(
            &local_task.title,
            local_task.description.as_deref(),
            due_key.as_deref(),
            local_task.completed,
        );
        if local_task.parent_id.is_none()
            && !local_task.title.trim().is_empty()
            && existing_semantic_keys.contains(&semantic_key)
        {
            continue;
        }
        let parent_google_id =
            resolve_top_level_parent_google_id(&local_task, ctx.tasks_by_id, &list_id);
        let payload = build_google_task_payload_from_local(&local_task);
        let inserted = ctx
            .api_client
            .insert_task(&list_id, &payload, parent_google_id.as_deref())
            .await?;
        let inserted_ms = parse_rfc3339_ms(inserted.updated.as_deref(), ctx.now_ms);
        let linked_updated_at = local_task.updated_at.max(ctx.now_ms);
        let mut linked = local_task.clone();
        linked.updated_at = linked_updated_at;
        linked.google_task_id = Some(inserted.id.clone());
        linked.google_task_list_id = Some(list_id.clone());
        linked.google_remote_updated_at = Some(serde_json::json!(inserted_ms));
        linked.google_etag.clone_from(&inserted.etag);
        ctx.tasks_by_id.insert(linked.id.clone(), linked);
        ctx.links.insert(
            local_task.id.clone(),
            GoogleTaskLinkEntry {
                google_task_id: inserted.id,
                google_task_list_id: list_id.clone(),
                local_updated_ms: linked_updated_at,
                remote_updated_ms: inserted_ms,
            },
        );
        if local_task.parent_id.is_none() && !local_task.title.trim().is_empty() {
            existing_semantic_keys.insert(semantic_key);
        }
        ctx.stats.pushed_created += 1;
        did_push = true;
    }
    Ok(did_push)
}

pub(super) async fn sync_local_parent_moves(
    ctx: &mut ReconcileMappingContext<'_>,
    remote_by_id: &HashMap<String, GoogleTaskResource>,
    local_winner_ids: &HashSet<String>,
) -> crate::SyncResult<()> {
    let list_id = ctx.mapping.google_task_list_id.clone();
    for local_id in local_winner_ids {
        let Some(local_task) = ctx.tasks_by_id.get(local_id).cloned() else {
            continue;
        };
        let Some(google_task_id) = local_task.google_task_id.as_deref() else {
            continue;
        };
        let Some(remote_task) = remote_by_id.get(google_task_id) else {
            continue;
        };
        let desired_parent =
            resolve_top_level_parent_google_id(&local_task, ctx.tasks_by_id, &list_id);
        let remote_parent = remote_task.parent.as_deref().filter(|s| !s.is_empty());
        if remote_parent == desired_parent.as_deref() {
            continue;
        }
        let moved = ctx
            .api_client
            .move_task(&list_id, google_task_id, desired_parent.as_deref())
            .await?;
        let moved_ms = parse_rfc3339_ms(moved.updated.as_deref(), ctx.now_ms);
        let mut updated = local_task.clone();
        updated.google_remote_updated_at = Some(serde_json::json!(moved_ms));
        updated.google_etag.clone_from(&moved.etag);
        ctx.tasks_by_id.insert(local_id.clone(), updated);
        ctx.links.insert(
            local_id.clone(),
            GoogleTaskLinkEntry {
                google_task_id: google_task_id.to_string(),
                google_task_list_id: list_id.clone(),
                local_updated_ms: local_task.updated_at,
                remote_updated_ms: moved_ms,
            },
        );
    }
    Ok(())
}
