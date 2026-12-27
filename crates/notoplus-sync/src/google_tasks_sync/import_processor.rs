use crate::google_tasks_client::{GoogleTaskMutationPayload, GoogleTaskResource};
use crate::google_tasks_mapper::{
    build_task_semantic_fingerprint, find_matching_unlinked_local_task,
    format_local_date_to_google_due, map_remote_fields_to_local_task, normalize_remote_due_key,
    parse_google_due_to_local_schedule, parse_rfc3339_ms,
};
use crate::google_tasks_sync::GoogleTaskLinkEntry;
use crate::google_tasks_sync::list_processor::ReconcileMappingContext;
use crate::google_tasks_sync::push_processor::resolve_target_project_id;
use notoplus_domain::dedup::build_deterministic_google_task_local_id;
use notoplus_domain::models::{ProjectRecord, TaskRecord};
use notoplus_domain::nlp_parser::{
    GoogleTaskEnrichOptions, KnownProjectRef, enrich_imported_google_task,
};
use std::collections::{HashMap, HashSet};

const COMPLETED_TWIN_SKEW_MS: i64 = 60_000;

#[derive(Debug, Clone)]
pub(super) struct RemoteWinnerPair {
    pub(super) local_id: String,
    pub(super) remote_parent: Option<String>,
}

struct LinkedSemanticKeys {
    exact_keys: HashSet<String>,
    completed_at_by_day_key: HashMap<String, i64>,
    active_google_ids: HashSet<String>,
}

fn collect_linked_semantic_keys(
    tasks_by_id: &HashMap<String, TaskRecord>,
    list_id: &str,
) -> LinkedSemanticKeys {
    let mut exact_keys = HashSet::new();
    let mut completed_at_by_day_key: HashMap<String, i64> = HashMap::new();
    let mut active_google_ids = HashSet::new();
    for task in tasks_by_id.values() {
        if task.is_cancelled() {
            continue;
        }
        if let Some(gid) = task.google_task_id.as_deref() {
            active_google_ids.insert(gid.to_string());
        }
        if task.google_task_list_id.as_deref() != Some(list_id) || task.google_task_id.is_none() {
            continue;
        }
        let due_key = format_local_date_to_google_due(task.scheduled_date, task.due_date);
        exact_keys.insert(build_task_semantic_fingerprint(
            &task.title,
            task.description.as_deref(),
            due_key.as_deref(),
            task.completed,
        ));
        if task.completed && due_key.is_some() {
            let day_key = build_task_semantic_fingerprint(
                &task.title,
                task.description.as_deref(),
                due_key.as_deref(),
                true,
            );
            let done_at = task.completed_at.unwrap_or(task.updated_at);
            let entry = completed_at_by_day_key.entry(day_key).or_insert(0);
            *entry = (*entry).max(done_at);
        }
    }
    LinkedSemanticKeys {
        exact_keys,
        completed_at_by_day_key,
        active_google_ids,
    }
}

fn should_skip_remote_candidate(
    ctx: &ReconcileMappingContext<'_>,
    remote: &GoogleTaskResource,
    matched_google_ids: &HashSet<String>,
    min_completed_ms: i64,
) -> bool {
    let list_id = &ctx.mapping.google_task_list_id;
    if matched_google_ids.contains(&remote.id) || remote.deleted.unwrap_or(false) {
        return true;
    }
    if ctx
        .deleted_remote_keys
        .contains(&format!("{list_id}:{}", remote.id))
    {
        return true;
    }
    if remote.status != "completed" {
        return false;
    }
    let completed_ms =
        parse_rfc3339_ms(remote.completed.as_deref().or(remote.updated.as_deref()), 0);
    completed_ms < min_completed_ms
}

fn is_superseded_by_completed_twin(
    remote: &GoogleTaskResource,
    normalized_due: Option<&str>,
    is_completed: bool,
    remote_updated_ms: i64,
    completed_at_by_day_key: &HashMap<String, i64>,
) -> bool {
    if is_completed || normalized_due.is_none() || remote.title.trim().is_empty() {
        return false;
    }
    let done_key = build_task_semantic_fingerprint(
        &remote.title,
        remote.notes.as_deref(),
        normalized_due,
        true,
    );
    completed_at_by_day_key
        .get(&done_key)
        .is_some_and(|&twin_done| remote_updated_ms <= twin_done + COMPLETED_TWIN_SKEW_MS)
}

async fn delete_redundant_remote_task(
    ctx: &mut ReconcileMappingContext<'_>,
    remote_task_id: &str,
) -> crate::SyncResult<()> {
    let list_id = ctx.mapping.google_task_list_id.clone();
    ctx.api_client.delete_task(&list_id, remote_task_id).await?;
    ctx.deleted_remote_keys
        .insert(format!("{list_id}:{remote_task_id}"));
    ctx.stats.pushed_deleted += 1;
    Ok(())
}

fn register_imported_task(
    ctx: &mut ReconcileMappingContext<'_>,
    local_task: TaskRecord,
    remote_task: &GoogleTaskResource,
    remote_updated_ms: i64,
    remote_winner_pairs: &mut Vec<RemoteWinnerPair>,
) {
    let local_id = local_task.id.clone();
    let local_updated = local_task.updated_at;
    ctx.tasks_by_id.insert(local_id.clone(), local_task);
    ctx.links.insert(
        local_id.clone(),
        GoogleTaskLinkEntry {
            google_task_id: remote_task.id.clone(),
            google_task_list_id: ctx.mapping.google_task_list_id.clone(),
            local_updated_ms: local_updated,
            remote_updated_ms,
        },
    );
    remote_winner_pairs.push(RemoteWinnerPair {
        local_id,
        remote_parent: remote_task.parent.clone(),
    });
}

struct ImportPassState<'a> {
    target_project_id: Option<String>,
    adopted_local_ids: HashSet<String>,
    seen_remote_keys: HashSet<String>,
    completed_at_by_day_key: HashMap<String, i64>,
    remote_winner_pairs: &'a mut Vec<RemoteWinnerPair>,
}

async fn process_single_unlinked_remote(
    ctx: &mut ReconcileMappingContext<'_>,
    remote: &GoogleTaskResource,
    state: &mut ImportPassState<'_>,
) -> crate::SyncResult<bool> {
    let list_id = ctx.mapping.google_task_list_id.clone();
    let is_completed = remote.status == "completed";
    let remote_updated_ms = parse_rfc3339_ms(remote.updated.as_deref(), ctx.now_ms);
    let stable_id = build_deterministic_google_task_local_id(&list_id, &remote.id);

    if ctx
        .task_tombstones
        .get(&stable_id)
        .is_some_and(|&ts| ts >= remote_updated_ms)
    {
        delete_redundant_remote_task(ctx, &remote.id).await?;
        return Ok(false);
    }

    let normalized_due = normalize_remote_due_key(remote.due.as_deref());
    if is_superseded_by_completed_twin(
        remote,
        normalized_due.as_deref(),
        is_completed,
        remote_updated_ms,
        &state.completed_at_by_day_key,
    ) {
        delete_redundant_remote_task(ctx, &remote.id).await?;
        let entry = ctx.task_tombstones.entry(stable_id).or_insert(0);
        *entry = (*entry).max(ctx.now_ms);
        return Ok(false);
    }

    let remote_key = build_task_semantic_fingerprint(
        &remote.title,
        remote.notes.as_deref(),
        normalized_due.as_deref(),
        is_completed,
    );
    if let Some(existing) = find_matching_unlinked_local_task(
        ctx.tasks_by_id.values(),
        remote,
        state.target_project_id.as_deref(),
        is_completed,
        &state.adopted_local_ids,
    ) {
        state.adopted_local_ids.insert(existing.id.clone());
        let target_ts = existing.updated_at.max(ctx.now_ms);
        let adopted = map_remote_fields_to_local_task(
            &existing,
            remote,
            &list_id,
            state.target_project_id.as_deref(),
            remote_updated_ms,
            target_ts,
        );
        register_imported_task(
            ctx,
            adopted,
            remote,
            remote_updated_ms,
            state.remote_winner_pairs,
        );
        state.seen_remote_keys.insert(remote_key);
        ctx.stats.pulled_updated += 1;
        return Ok(true);
    }

    if !remote.title.trim().is_empty() && state.seen_remote_keys.contains(&remote_key) {
        delete_redundant_remote_task(ctx, &remote.id).await?;
        return Ok(false);
    }

    let (sched_ms, has_time) =
        parse_google_due_to_local_schedule(remote.due.as_deref(), None, false);
    let created = TaskRecord {
        id: stable_id,
        title: if remote.title.trim().is_empty() {
            "(Untitled)".to_string()
        } else {
            remote.title.clone()
        },
        description: remote.notes.clone().filter(|s| !s.is_empty()),
        completed: is_completed,
        completed_at: is_completed
            .then(|| parse_rfc3339_ms(remote.completed.as_deref(), remote_updated_ms)),
        created_at: remote_updated_ms,
        updated_at: remote_updated_ms,
        scheduled_date: sched_ms,
        has_time: Some(has_time),
        project_id: state.target_project_id.clone(),
        google_task_id: Some(remote.id.clone()),
        google_task_list_id: Some(list_id.clone()),
        google_remote_updated_at: Some(serde_json::json!(remote_updated_ms)),
        google_etag: remote.etag.clone(),
        ..TaskRecord::default()
    };
    let (created, effective_remote_updated_ms) = if !is_completed && !remote.title.trim().is_empty()
    {
        enrich_and_patch_imported_task(ctx, &list_id, remote, created, remote_updated_ms).await
    } else {
        (created, remote_updated_ms)
    };
    register_imported_task(
        ctx,
        created,
        remote,
        effective_remote_updated_ms,
        state.remote_winner_pairs,
    );
    state.seen_remote_keys.insert(remote_key);
    ctx.stats.pulled_created += 1;
    Ok(true)
}

async fn enrich_and_patch_imported_task(
    ctx: &mut ReconcileMappingContext<'_>,
    list_id: &str,
    remote: &GoogleTaskResource,
    mut created: TaskRecord,
    remote_updated_ms: i64,
) -> (TaskRecord, i64) {
    let known_projects: Vec<KnownProjectRef> = ctx
        .projects
        .iter()
        .filter(|p| p.status.as_deref() != Some("archived"))
        .map(|p| KnownProjectRef {
            id: p.id.clone(),
            name: p.name.clone(),
        })
        .collect();
    let enrich_res = enrich_imported_google_task(
        &created,
        &GoogleTaskEnrichOptions {
            default_snooze_minutes: Some(5),
            known_projects,
            now_ms: Some(ctx.now_ms),
        },
    );
    if !enrich_res.was_enriched {
        return (created, remote_updated_ms);
    }
    created = enrich_res.task;
    created.updated_at = ctx.now_ms.max(remote_updated_ms);
    if let Some(new_proj_name) = enrich_res.new_project_name {
        let target_lower = new_proj_name.trim().to_lowercase();
        let pid = if let Some(existing) = ctx.projects.iter().find(|p| {
            p.status.as_deref() != Some("archived") && p.name.trim().to_lowercase() == target_lower
        }) {
            existing.id.clone()
        } else {
            let new_id = uuid::Uuid::new_v4().to_string();
            let order = f64::from(u32::try_from(ctx.projects.len()).unwrap_or(u32::MAX));
            ctx.projects.push(ProjectRecord {
                id: new_id.clone(),
                name: new_proj_name,
                color: Some("#3B82F6".to_string()),
                status: Some("active".to_string()),
                order: Some(order),
                created_at: Some(ctx.now_ms),
                updated_at: Some(ctx.now_ms),
                ..ProjectRecord::default()
            });
            new_id
        };
        created.project_id = Some(pid);
    }
    let mut effective_remote_updated_ms = remote_updated_ms;
    if created.title != remote.title
        && let Ok(patched) = ctx
            .api_client
            .patch_task(
                list_id,
                &remote.id,
                &GoogleTaskMutationPayload {
                    title: Some(created.title.clone()),
                    ..GoogleTaskMutationPayload::default()
                },
            )
            .await
    {
        effective_remote_updated_ms = parse_rfc3339_ms(patched.updated.as_deref(), ctx.now_ms);
        created.google_remote_updated_at = Some(serde_json::json!(effective_remote_updated_ms));
        created.google_etag = patched.etag;
        ctx.stats.pushed_updated += 1;
    }
    (created, effective_remote_updated_ms)
}

pub(super) async fn import_unlinked_remote_tasks(
    ctx: &mut ReconcileMappingContext<'_>,
    remote_tasks: &[GoogleTaskResource],
    matched_google_ids: &HashSet<String>,
    remote_winner_pairs: &mut Vec<RemoteWinnerPair>,
) -> crate::SyncResult<bool> {
    let min_completed_ms = ctx.now_ms - ctx.completed_lookback_ms;
    let semantic = collect_linked_semantic_keys(ctx.tasks_by_id, &ctx.mapping.google_task_list_id);
    let target_project_id = resolve_target_project_id(ctx.mapping).map(ToString::to_string);
    let mut state = ImportPassState {
        target_project_id,
        adopted_local_ids: HashSet::new(),
        seen_remote_keys: semantic.exact_keys,
        completed_at_by_day_key: semantic.completed_at_by_day_key,
        remote_winner_pairs,
    };

    let mut did_import = false;
    for remote in remote_tasks {
        if semantic.active_google_ids.contains(&remote.id) {
            continue;
        }
        if should_skip_remote_candidate(ctx, remote, matched_google_ids, min_completed_ms) {
            continue;
        }
        if process_single_unlinked_remote(ctx, remote, &mut state).await? {
            did_import = true;
        }
    }
    Ok(did_import)
}
