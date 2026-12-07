mod google_twins;

use crate::models::{TaskRecord, TasksFileSnapshot, TombstonesRecord};
use crate::recurrence::{
    local_ms_to_naive_date, strip_deterministic_series_base, to_local_date_key,
};
use chrono::{Local, TimeZone, Timelike};
use std::collections::HashMap;

#[must_use]
pub fn build_deterministic_google_task_local_id(list_id: &str, remote_task_id: &str) -> String {
    let sanitize = |s: &str| -> String {
        s.chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect()
    };
    format!("gt:{}:{}", sanitize(list_id), sanitize(remote_task_id))
}

fn to_local_clock_slot(ts: Option<i64>, has_time: Option<bool>) -> String {
    if !has_time.unwrap_or(false) {
        return "allday".to_string();
    }
    let Some(ms) = ts else {
        return "allday".to_string();
    };
    let Some(dt) = Local.timestamp_millis_opt(ms).single() else {
        return "allday".to_string();
    };
    format!("{:02}:{:02}", dt.hour(), dt.minute())
}

fn repeat_signature(task: &TaskRecord) -> String {
    let Some(cfg) = task.repeat_config.as_ref() else {
        return "none".to_string();
    };
    let calendar = cfg.calendar_type.as_deref().unwrap_or("solar");
    format!("{:?}:{}:{}", cfg.repeat_unit, cfg.repeat_interval, calendar)
}

fn score_task_richness(task: &TaskRecord) -> u32 {
    let mut score = 0_u32;
    if task
        .google_task_id
        .as_deref()
        .is_some_and(|s| !s.is_empty())
        && task
            .google_task_list_id
            .as_deref()
            .is_some_and(|s| !s.is_empty())
    {
        score += 8;
    }
    if task.repeat_config.is_some() {
        score += 4;
    }
    if task.completed {
        score += 2;
    }
    if task.reminders.as_ref().is_some_and(|r| !r.is_empty()) {
        score += 2;
    }
    if task.tags.as_ref().is_some_and(|t| !t.is_empty()) {
        score += 1;
    }
    if task
        .description
        .as_deref()
        .is_some_and(|d| !d.trim().is_empty())
    {
        score += 1;
    }
    if task.id.starts_with("rec:") {
        score += 1;
    }
    score
}

fn copy_google_link_if_missing(winner: &mut TaskRecord, loser: &TaskRecord) {
    let winner_linked = winner
        .google_task_id
        .as_deref()
        .is_some_and(|s| !s.is_empty())
        && winner
            .google_task_list_id
            .as_deref()
            .is_some_and(|s| !s.is_empty());
    if winner_linked {
        return;
    }
    let loser_linked = loser
        .google_task_id
        .as_deref()
        .is_some_and(|s| !s.is_empty())
        && loser
            .google_task_list_id
            .as_deref()
            .is_some_and(|s| !s.is_empty());
    if !loser_linked {
        return;
    }
    winner.google_task_id.clone_from(&loser.google_task_id);
    winner
        .google_task_list_id
        .clone_from(&loser.google_task_list_id);
    if winner.google_remote_updated_at.is_none() {
        winner
            .google_remote_updated_at
            .clone_from(&loser.google_remote_updated_at);
    }
    if winner.google_etag.is_none() {
        winner.google_etag.clone_from(&loser.google_etag);
    }
}

fn merge_task_winner_with_loser(winner: &TaskRecord, loser: &TaskRecord) -> TaskRecord {
    let mut next = winner.clone();
    copy_google_link_if_missing(&mut next, loser);
    if next.repeat_config.is_none() && !next.completed && loser.repeat_config.is_some() {
        next.repeat_config.clone_from(&loser.repeat_config);
    }
    if next.series_id.is_none() && loser.series_id.is_some() {
        next.series_id.clone_from(&loser.series_id);
    }
    let winner_has_reminders = next.reminders.as_ref().is_some_and(|r| !r.is_empty());
    if !winner_has_reminders && loser.reminders.as_ref().is_some_and(|r| !r.is_empty()) {
        next.reminders.clone_from(&loser.reminders);
    }
    if next.next_occurrence_id.is_none()
        && let Some(loser_next) = loser.next_occurrence_id.as_deref()
        && loser_next != next.id
    {
        next.next_occurrence_id = Some(loser_next.to_string());
    }
    next
}

fn pick_deduplicated_winner(a: &TaskRecord, b: &TaskRecord) -> TaskRecord {
    let score_a = score_task_richness(a);
    let score_b = score_task_richness(b);
    if score_a != score_b {
        let (winner, loser) = if score_a > score_b { (a, b) } else { (b, a) };
        return merge_task_winner_with_loser(winner, loser);
    }
    let ts_a = if a.updated_at > 0 {
        a.updated_at
    } else {
        a.created_at
    };
    let ts_b = if b.updated_at > 0 {
        b.updated_at
    } else {
        b.created_at
    };
    if ts_a != ts_b {
        let (winner, loser) = if ts_a > ts_b { (a, b) } else { (b, a) };
        return merge_task_winner_with_loser(winner, loser);
    }
    let (winner, loser) = if a.id <= b.id { (a, b) } else { (b, a) };
    merge_task_winner_with_loser(winner, loser)
}

pub(super) fn pick_google_twin_winner(a: &TaskRecord, b: &TaskRecord) -> (TaskRecord, TaskRecord) {
    if a.completed != b.completed {
        let (done, open) = if a.completed { (a, b) } else { (b, a) };
        return (merge_task_winner_with_loser(done, open), open.clone());
    }
    let winner = pick_deduplicated_winner(a, b);
    let loser = if winner.id == a.id {
        b.clone()
    } else {
        a.clone()
    };
    (winner, loser)
}

pub(super) fn record_google_loser_tombstones(
    tombstones: &mut HashMap<String, i64>,
    winner: &TaskRecord,
    loser: &TaskRecord,
    now_ms: i64,
) {
    let entry = tombstones.entry(loser.id.clone()).or_insert(0);
    *entry = (*entry).max(now_ms);
    if let (Some(list_id), Some(remote_id)) = (
        loser
            .google_task_list_id
            .as_deref()
            .filter(|s| !s.is_empty()),
        loser.google_task_id.as_deref().filter(|s| !s.is_empty()),
    ) && (loser.google_task_id != winner.google_task_id
        || loser.google_task_list_id != winner.google_task_list_id)
    {
        let gt_key = build_deterministic_google_task_local_id(list_id, remote_id);
        let gt_entry = tombstones.entry(gt_key).or_insert(0);
        *gt_entry = (*gt_entry).max(now_ms);
    }
}

pub(super) fn remap_survivor_references(
    survivors: Vec<TaskRecord>,
    remap_ids: &HashMap<String, String>,
) -> Vec<TaskRecord> {
    survivors
        .into_iter()
        .map(|mut task| {
            if let Some(parent_id) = task.parent_id.as_deref()
                && let Some(mapped) = remap_ids.get(parent_id)
                && mapped != &task.id
            {
                task.parent_id = Some(mapped.clone());
            }
            if let Some(next_id) = task.next_occurrence_id.as_deref()
                && let Some(mapped) = remap_ids.get(next_id)
                && mapped != &task.id
            {
                task.next_occurrence_id = Some(mapped.clone());
            }
            task
        })
        .collect()
}

fn apply_dedup_pass<F>(
    tasks: Vec<TaskRecord>,
    tombstones: &mut HashMap<String, i64>,
    now_ms: i64,
    key_fn: F,
) -> (Vec<TaskRecord>, bool)
where
    F: Fn(&TaskRecord) -> Option<String>,
{
    let mut winner_by_key: HashMap<String, TaskRecord> = HashMap::new();
    for task in &tasks {
        let Some(key) = key_fn(task) else {
            continue;
        };
        let next = match winner_by_key.get(&key) {
            Some(prev) => pick_deduplicated_winner(prev, task),
            None => task.clone(),
        };
        winner_by_key.insert(key, next);
    }

    let mut remap_ids: HashMap<String, String> = HashMap::new();
    let mut survivors = Vec::with_capacity(tasks.len());
    let mut emitted_winners: HashMap<String, bool> = HashMap::new();

    for task in tasks {
        let key = key_fn(&task);
        let winner = key.as_ref().and_then(|k| winner_by_key.get(k));
        if let Some(win) = winner {
            if win.id != task.id {
                remap_ids.insert(task.id.clone(), win.id.clone());
                record_google_loser_tombstones(tombstones, win, &task, now_ms);
                continue;
            }
            if emitted_winners.insert(win.id.clone(), true).is_none() {
                survivors.push(win.clone());
            }
        } else {
            survivors.push(task);
        }
    }

    if remap_ids.is_empty() {
        return (survivors, false);
    }
    (remap_survivor_references(survivors, &remap_ids), true)
}

fn is_tombstoned(task: &TaskRecord, tombstones: &HashMap<String, i64>) -> bool {
    if tombstones
        .get(&task.id)
        .is_some_and(|&tb_ts| tb_ts >= task.updated_at)
    {
        return true;
    }
    if let (Some(list_id), Some(remote_id)) = (
        task.google_task_list_id
            .as_deref()
            .filter(|s| !s.is_empty()),
        task.google_task_id.as_deref().filter(|s| !s.is_empty()),
    ) {
        let gt_key = build_deterministic_google_task_local_id(list_id, remote_id);
        if tombstones
            .get(&gt_key)
            .is_some_and(|&tb_ts| tb_ts >= task.updated_at)
        {
            return true;
        }
    }
    false
}

fn google_link_key(task: &TaskRecord) -> Option<String> {
    let list_id = task
        .google_task_list_id
        .as_deref()
        .filter(|s| !s.is_empty())?;
    let remote_id = task.google_task_id.as_deref().filter(|s| !s.is_empty())?;
    Some(format!("{list_id}:{remote_id}"))
}

fn google_task_id_only_key(task: &TaskRecord) -> Option<String> {
    if task.is_cancelled() {
        return None;
    }
    task.google_task_id
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}

fn recurring_series_day_key(task: &TaskRecord) -> Option<String> {
    if task.is_cancelled() || task.parent_id.is_some() || task.is_virtual_occurrence() {
        return None;
    }
    let series = task.series_id.as_deref().or_else(|| {
        if task.repeat_config.is_some() {
            Some(task.id.as_str())
        } else {
            None
        }
    })?;
    let anchor = task.due_date.or(task.scheduled_date)?;
    let date_key = to_local_date_key(local_ms_to_naive_date(anchor));
    let base_series = strip_deterministic_series_base(series);
    Some(format!("{base_series}|{date_key}"))
}

fn semantic_twin_key(task: &TaskRecord) -> Option<String> {
    if task.is_cancelled() || task.parent_id.is_some() || task.is_virtual_occurrence() {
        return None;
    }
    let clean_title = task.title.trim().to_lowercase();
    if clean_title.is_empty() {
        return None;
    }
    let clean_desc = task
        .description
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let anchor = task.scheduled_date.or(task.due_date);
    let date_key = anchor.map_or_else(String::new, |ms| {
        to_local_date_key(local_ms_to_naive_date(ms))
    });
    let clock_slot = to_local_clock_slot(anchor, task.has_time);
    let completed_flag = if task.completed { "1" } else { "0" };
    let project_key = task.project_id.as_deref().unwrap_or("");
    let repeat_sig = repeat_signature(task);
    Some(format!(
        "{clean_title}|{clean_desc}|{project_key}|{date_key}|{clock_slot}|{completed_flag}|{repeat_sig}"
    ))
}

pub fn sanitize_and_deduplicate_tasks_at(snapshot: &mut TasksFileSnapshot, now_ms: i64) -> bool {
    let mut tombstones: HashMap<String, i64> = snapshot
        .tombstones
        .as_ref()
        .map(|tb| tb.tasks.clone())
        .unwrap_or_default();

    let before_count = snapshot.tasks.len();
    let surviving: Vec<TaskRecord> = snapshot
        .tasks
        .iter()
        .filter(|task| !is_tombstoned(task, &tombstones))
        .cloned()
        .collect();
    let dropped_tombstoned = surviving.len() != before_count;

    let (p0, d0) = apply_dedup_pass(surviving, &mut tombstones, now_ms, |t| Some(t.id.clone()));
    let (p1, d1) = apply_dedup_pass(p0, &mut tombstones, now_ms, google_link_key);
    let (p1b, d1b) = apply_dedup_pass(p1, &mut tombstones, now_ms, google_task_id_only_key);
    let (p2, d2) = apply_dedup_pass(p1b, &mut tombstones, now_ms, recurring_series_day_key);
    let (p3, d3) = apply_dedup_pass(p2, &mut tombstones, now_ms, semantic_twin_key);
    let (p4, d4) = google_twins::deduplicate_google_same_list_twins(p3, &mut tombstones, now_ms);

    snapshot.tasks = p4;
    let did_dedup = d0 || d1 || d1b || d2 || d3 || d4;
    if did_dedup {
        let tb = snapshot
            .tombstones
            .get_or_insert_with(TombstonesRecord::default);
        tb.tasks = tombstones;
    }
    dropped_tombstoned || did_dedup
}

pub fn sanitize_and_deduplicate_tasks(snapshot: &mut TasksFileSnapshot) {
    let now_ms = Local::now().timestamp_millis();
    let _ = sanitize_and_deduplicate_tasks_at(snapshot, now_ms);
}
