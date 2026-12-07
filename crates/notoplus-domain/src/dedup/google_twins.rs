use crate::dedup::{
    pick_google_twin_winner, record_google_loser_tombstones, remap_survivor_references,
};
use crate::models::TaskRecord;
use crate::recurrence::{local_ms_to_naive_date, to_local_date_key};
use std::collections::HashMap;

const GOOGLE_TWIN_COMPLETION_SKEW_MS: i64 = 60_000;

fn google_same_list_day_key(task: &TaskRecord) -> Option<String> {
    if task.is_cancelled() || task.parent_id.is_some() || task.is_virtual_occurrence() {
        return None;
    }
    let list_id = task
        .google_task_list_id
        .as_deref()
        .filter(|s| !s.is_empty())?;
    let _remote_id = task.google_task_id.as_deref().filter(|s| !s.is_empty())?;
    let clean_title = task.title.trim().to_lowercase();
    if clean_title.is_empty() {
        return None;
    }
    let anchor = task.scheduled_date.or(task.due_date)?;
    let date_key = to_local_date_key(local_ms_to_naive_date(anchor));
    let clean_desc = task
        .description
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    Some(format!("{list_id}|{clean_title}|{clean_desc}|{date_key}"))
}

fn are_google_same_list_twins(a: &TaskRecord, b: &TaskRecord) -> bool {
    if a.completed == b.completed {
        return true;
    }
    let (done, open) = if a.completed { (a, b) } else { (b, a) };
    let done_at = done.completed_at.unwrap_or(done.updated_at);
    let open_created_at = open.created_at;
    open_created_at > 0
        && done_at > 0
        && open_created_at <= done_at + GOOGLE_TWIN_COMPLETION_SKEW_MS
}

pub(super) fn deduplicate_google_same_list_twins(
    tasks: Vec<TaskRecord>,
    tombstones: &mut HashMap<String, i64>,
    now_ms: i64,
) -> (Vec<TaskRecord>, bool) {
    let mut buckets: HashMap<String, Vec<TaskRecord>> = HashMap::new();
    for task in &tasks {
        if let Some(key) = google_same_list_day_key(task) {
            buckets.entry(key).or_default().push(task.clone());
        }
    }

    let mut remap_ids: HashMap<String, String> = HashMap::new();
    let mut replaced_winners: HashMap<String, TaskRecord> = HashMap::new();

    for group in buckets.into_values() {
        if group.len() < 2 {
            continue;
        }
        let mut active: Vec<TaskRecord> = Vec::new();
        for candidate in group {
            let Some(twin_idx) = active
                .iter()
                .position(|existing| are_google_same_list_twins(existing, &candidate))
            else {
                active.push(candidate);
                continue;
            };
            let existing = active[twin_idx].clone();
            let (winner, loser) = pick_google_twin_winner(&existing, &candidate);
            active[twin_idx] = winner.clone();
            remap_ids.insert(loser.id.clone(), winner.id.clone());
            record_google_loser_tombstones(tombstones, &winner, &loser, now_ms);
            replaced_winners.insert(winner.id.clone(), winner);
        }
    }

    if remap_ids.is_empty() {
        return (tasks, false);
    }

    let survivors: Vec<TaskRecord> = tasks
        .into_iter()
        .filter(|task| !remap_ids.contains_key(&task.id))
        .map(|task| replaced_winners.remove(&task.id).unwrap_or(task))
        .collect();
    (remap_survivor_references(survivors, &remap_ids), true)
}
