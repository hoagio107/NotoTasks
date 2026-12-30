use notoplus_domain::dedup::sanitize_and_deduplicate_tasks_at;
use notoplus_domain::models::{
    FocusSessionRecord, HabitLogRecord, HabitRecord, ProjectRecord, ProjectSectionRecord,
    TagRecord, TaskRecord, TasksFileSnapshot, TombstonesRecord,
};
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap};

pub const TOMBSTONE_TTL_MS: i64 = 90 * 86_400_000;

#[derive(Debug, Clone)]
pub struct DriveReconcileResult {
    pub merged: TasksFileSnapshot,
    pub should_push_remote: bool,
    pub should_save_local: bool,
    pub deduplicated_count: usize,
}

trait SyncEntity {
    fn entity_id(&self) -> &str;
    fn entity_ts(&self) -> i64;
    fn entity_order(&self) -> f64;
    fn entity_created(&self) -> i64;
    fn merge_with_loser(&mut self, loser: &Self);
}

impl SyncEntity for TaskRecord {
    fn entity_id(&self) -> &str {
        &self.id
    }

    fn entity_ts(&self) -> i64 {
        if self.updated_at > 0 {
            self.updated_at
        } else {
            self.created_at
        }
    }

    fn entity_order(&self) -> f64 {
        self.order.unwrap_or(f64::MAX)
    }

    fn entity_created(&self) -> i64 {
        self.created_at
    }

    fn merge_with_loser(&mut self, loser: &Self) {
        // When both sides share the exact same updated_at timestamp and one completed the task,
        // prefer completion so a tie never resurrects a completed task.
        if !self.completed && loser.completed && self.updated_at == loser.updated_at {
            self.completed = true;
            self.completed_at = loser.completed_at;
        }
        // Any completed task must keep its reminders dismissed so stale snooze/constant flags
        // from another device never keep ringing after sync.
        if self.completed
            && let Some(rems) = self.reminders.as_mut()
        {
            for rem in rems.iter_mut() {
                rem.snoozed_until = None;
                rem.status = Some("dismissed".to_string());
            }
        }

        // Preserve cloud attachment upload IDs from the losing side when the winning task has the
        // same attachment IDs without cloud links yet (e.g. device A uploaded while device B edited title).
        if let (Some(win_atts), Some(lose_atts)) =
            (self.attachments.as_mut(), loser.attachments.as_ref())
        {
            for att in win_atts.iter_mut() {
                if att.cloud_file_id.is_none()
                    && let Some(other) = lose_atts
                        .iter()
                        .find(|o| o.id == att.id && o.cloud_file_id.is_some())
                {
                    att.cloud_file_id.clone_from(&other.cloud_file_id);
                    if att.cloud_provider.is_none() {
                        att.cloud_provider.clone_from(&other.cloud_provider);
                    }
                }
            }
        }

        let self_linked = self
            .google_task_id
            .as_deref()
            .is_some_and(|s| !s.is_empty());
        if self.is_cancelled() || self_linked {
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
        self.google_task_id.clone_from(&loser.google_task_id);
        self.google_task_list_id
            .clone_from(&loser.google_task_list_id);
        if self.google_remote_updated_at.is_none() {
            self.google_remote_updated_at
                .clone_from(&loser.google_remote_updated_at);
        }
        if self.google_etag.is_none() {
            self.google_etag.clone_from(&loser.google_etag);
        }
    }
}

impl SyncEntity for ProjectRecord {
    fn entity_id(&self) -> &str {
        &self.id
    }

    fn entity_ts(&self) -> i64 {
        self.updated_at.or(self.created_at).unwrap_or(0)
    }

    fn entity_order(&self) -> f64 {
        self.order.unwrap_or(f64::MAX)
    }

    fn entity_created(&self) -> i64 {
        self.created_at.unwrap_or(0)
    }

    fn merge_with_loser(&mut self, _loser: &Self) {}
}

impl SyncEntity for TagRecord {
    fn entity_id(&self) -> &str {
        &self.id
    }

    fn entity_ts(&self) -> i64 {
        if self.updated_at > 0 {
            self.updated_at
        } else {
            self.created_at
        }
    }

    fn entity_order(&self) -> f64 {
        f64::MAX
    }

    fn entity_created(&self) -> i64 {
        self.created_at
    }

    fn merge_with_loser(&mut self, _loser: &Self) {}
}

impl SyncEntity for ProjectSectionRecord {
    fn entity_id(&self) -> &str {
        &self.id
    }

    fn entity_ts(&self) -> i64 {
        self.updated_at.or(self.created_at).unwrap_or(0)
    }

    fn entity_order(&self) -> f64 {
        self.order.unwrap_or(f64::MAX)
    }

    fn entity_created(&self) -> i64 {
        self.created_at.unwrap_or(0)
    }

    fn merge_with_loser(&mut self, _loser: &Self) {}
}

impl SyncEntity for HabitRecord {
    fn entity_id(&self) -> &str {
        &self.id
    }

    fn entity_ts(&self) -> i64 {
        if self.updated_at > 0 {
            self.updated_at
        } else {
            self.created_at
        }
    }

    fn entity_order(&self) -> f64 {
        self.order.unwrap_or(f64::MAX)
    }

    fn entity_created(&self) -> i64 {
        self.created_at
    }

    fn merge_with_loser(&mut self, _loser: &Self) {}
}

impl SyncEntity for HabitLogRecord {
    fn entity_id(&self) -> &str {
        &self.id
    }

    fn entity_ts(&self) -> i64 {
        if self.updated_at > 0 {
            self.updated_at
        } else {
            self.created_at
        }
    }

    fn entity_order(&self) -> f64 {
        f64::MAX
    }

    fn entity_created(&self) -> i64 {
        self.created_at
    }

    fn merge_with_loser(&mut self, _loser: &Self) {}
}

impl SyncEntity for FocusSessionRecord {
    fn entity_id(&self) -> &str {
        &self.id
    }

    fn entity_ts(&self) -> i64 {
        self.ended_at_ms.max(self.started_at_ms)
    }

    fn entity_order(&self) -> f64 {
        f64::MAX
    }

    fn entity_created(&self) -> i64 {
        self.started_at_ms
    }

    fn merge_with_loser(&mut self, _loser: &Self) {}
}

fn canonicalize_json_value(value: Value) -> Value {
    match value {
        Value::Array(items) => {
            Value::Array(items.into_iter().map(canonicalize_json_value).collect())
        }
        Value::Object(map) => {
            let mut entries: Vec<(String, Value)> = map.into_iter().collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            let mut sorted = Map::new();
            for (k, v) in entries {
                sorted.insert(k, canonicalize_json_value(v));
            }
            Value::Object(sorted)
        }
        other => other,
    }
}

fn stable_stringify<T: Serialize>(val: &T) -> String {
    let raw = serde_json::to_value(val).unwrap_or(Value::Null);
    canonicalize_json_value(raw).to_string()
}

fn pick_winning_entity<T: SyncEntity + Clone + Serialize>(a: &T, b: &T) -> T {
    let ts_a = a.entity_ts();
    let ts_b = b.entity_ts();
    let (winner, loser) = if ts_a != ts_b {
        if ts_a > ts_b { (a, b) } else { (b, a) }
    } else if stable_stringify(a) >= stable_stringify(b) {
        (a, b)
    } else {
        (b, a)
    };
    let mut merged = winner.clone();
    merged.merge_with_loser(loser);
    merged
}

fn merge_tombstone_map(
    local: Option<&HashMap<String, i64>>,
    remote: Option<&HashMap<String, i64>>,
    cutoff_ms: i64,
) -> HashMap<String, i64> {
    let mut merged = HashMap::new();
    for source in [local, remote].into_iter().flatten() {
        for (id, &deleted_at) in source {
            if deleted_at < cutoff_ms {
                continue;
            }
            let slot = merged.entry(id.clone()).or_insert(0);
            *slot = (*slot).max(deleted_at);
        }
    }
    merged
}

fn reconcile_collection<T: SyncEntity + Clone + Serialize>(
    local: &[T],
    remote: &[T],
    tombstones: &mut HashMap<String, i64>,
) -> Vec<T> {
    let mut by_id: HashMap<String, T> = HashMap::new();
    for item in local.iter().chain(remote.iter()) {
        let id = item.entity_id();
        if id.is_empty() {
            continue;
        }
        let next = match by_id.get(id) {
            Some(prev) => pick_winning_entity(prev, item),
            None => item.clone(),
        };
        by_id.insert(id.to_string(), next);
    }

    let mut survivors = Vec::with_capacity(by_id.len());
    for (id, candidate) in by_id {
        let entity_ts = candidate.entity_ts();
        if let Some(&deleted_at) = tombstones.get(&id) {
            if deleted_at >= entity_ts {
                continue;
            }
            tombstones.remove(&id);
        }
        survivors.push(candidate);
    }

    survivors.sort_by(|a, b| {
        a.entity_order()
            .total_cmp(&b.entity_order())
            .then_with(|| a.entity_created().cmp(&b.entity_created()))
            .then_with(|| a.entity_id().cmp(b.entity_id()))
    });
    survivors
}

fn normalized_signature(snap: &TasksFileSnapshot, cutoff_ms: i64) -> String {
    let mut t_tasks =
        merge_tombstone_map(snap.tombstones.as_ref().map(|t| &t.tasks), None, cutoff_ms);
    let mut t_proj = merge_tombstone_map(
        snap.tombstones.as_ref().map(|t| &t.projects),
        None,
        cutoff_ms,
    );
    let mut t_tags =
        merge_tombstone_map(snap.tombstones.as_ref().map(|t| &t.tags), None, cutoff_ms);
    let mut t_sections = merge_tombstone_map(
        snap.tombstones.as_ref().map(|t| &t.sections),
        None,
        cutoff_ms,
    );
    let mut t_habits =
        merge_tombstone_map(snap.tombstones.as_ref().map(|t| &t.habits), None, cutoff_ms);
    let mut t_habit_logs = merge_tombstone_map(
        snap.tombstones.as_ref().map(|t| &t.habit_logs),
        None,
        cutoff_ms,
    );
    let mut t_focus_sessions = merge_tombstone_map(
        snap.tombstones.as_ref().map(|t| &t.focus_sessions),
        None,
        cutoff_ms,
    );

    let tasks = reconcile_collection(&snap.tasks, &[], &mut t_tasks);
    let projects = reconcile_collection(&snap.projects, &[], &mut t_proj);
    let tags = reconcile_collection(&snap.tags, &[], &mut t_tags);
    let sections = reconcile_collection(&snap.sections, &[], &mut t_sections);
    let habits = reconcile_collection(&snap.habits, &[], &mut t_habits);
    let habit_logs = reconcile_collection(&snap.habit_logs, &[], &mut t_habit_logs);
    let focus_sessions = reconcile_collection(&snap.focus_sessions, &[], &mut t_focus_sessions);

    let normalized = TasksFileSnapshot {
        schema_version: 2,
        tasks,
        projects,
        tags,
        sections,
        habits,
        habit_logs,
        focus_sessions,
        tombstones: Some(TombstonesRecord {
            tasks: t_tasks,
            projects: t_proj,
            tags: t_tags,
            sections: t_sections,
            habits: t_habits,
            habit_logs: t_habit_logs,
            focus_sessions: t_focus_sessions,
            extra: snap.tombstones.as_ref().map_or_default(|t| t.extra.clone()),
        }),
        updated_at: 0,
        extra: snap.extra.clone(),
    };
    stable_stringify(&normalized)
}

fn merge_extra_maps(
    local: Option<&BTreeMap<String, Value>>,
    remote: Option<&BTreeMap<String, Value>>,
    remote_wins: bool,
) -> BTreeMap<String, Value> {
    let mut merged = BTreeMap::new();
    let (first, second) = if remote_wins {
        (local, remote)
    } else {
        (remote, local)
    };
    if let Some(m) = first {
        for (k, v) in m {
            merged.insert(k.clone(), v.clone());
        }
    }
    if let Some(m) = second {
        for (k, v) in m {
            merged.insert(k.clone(), v.clone());
        }
    }
    merged
}

/// Reconciles local and Google Drive v2 snapshots with LWW timestamps, 90-day tombstone TTL,
/// and 4-layer task deduplication.
#[must_use]
pub fn reconcile_tasks_sync_data(
    local: &TasksFileSnapshot,
    remote: Option<&TasksFileSnapshot>,
    now_ms: i64,
) -> DriveReconcileResult {
    let cutoff_ms = now_ms.saturating_sub(TOMBSTONE_TTL_MS);
    let remote_wins_extra = remote.is_some_and(|r| r.updated_at > local.updated_at);

    let mut merged_tasks_tomb = merge_tombstone_map(
        local.tombstones.as_ref().map(|t| &t.tasks),
        remote.and_then(|r| r.tombstones.as_ref().map(|t| &t.tasks)),
        cutoff_ms,
    );
    let mut merged_proj_tomb = merge_tombstone_map(
        local.tombstones.as_ref().map(|t| &t.projects),
        remote.and_then(|r| r.tombstones.as_ref().map(|t| &t.projects)),
        cutoff_ms,
    );
    let mut merged_tags_tomb = merge_tombstone_map(
        local.tombstones.as_ref().map(|t| &t.tags),
        remote.and_then(|r| r.tombstones.as_ref().map(|t| &t.tags)),
        cutoff_ms,
    );
    let mut merged_sections_tomb = merge_tombstone_map(
        local.tombstones.as_ref().map(|t| &t.sections),
        remote.and_then(|r| r.tombstones.as_ref().map(|t| &t.sections)),
        cutoff_ms,
    );
    let mut merged_habits_tomb = merge_tombstone_map(
        local.tombstones.as_ref().map(|t| &t.habits),
        remote.and_then(|r| r.tombstones.as_ref().map(|t| &t.habits)),
        cutoff_ms,
    );
    let mut merged_habit_logs_tomb = merge_tombstone_map(
        local.tombstones.as_ref().map(|t| &t.habit_logs),
        remote.and_then(|r| r.tombstones.as_ref().map(|t| &t.habit_logs)),
        cutoff_ms,
    );
    let mut merged_focus_tomb = merge_tombstone_map(
        local.tombstones.as_ref().map(|t| &t.focus_sessions),
        remote.and_then(|r| r.tombstones.as_ref().map(|t| &t.focus_sessions)),
        cutoff_ms,
    );

    let remote_tasks = remote.map_or(&[][..], |r| r.tasks.as_slice());
    let remote_proj = remote.map_or(&[][..], |r| r.projects.as_slice());
    let remote_tags = remote.map_or(&[][..], |r| r.tags.as_slice());
    let remote_sections = remote.map_or(&[][..], |r| r.sections.as_slice());
    let remote_habits = remote.map_or(&[][..], |r| r.habits.as_slice());
    let remote_habit_logs = remote.map_or(&[][..], |r| r.habit_logs.as_slice());
    let remote_focus = remote.map_or(&[][..], |r| r.focus_sessions.as_slice());

    let raw_tasks = reconcile_collection(&local.tasks, remote_tasks, &mut merged_tasks_tomb);
    let pre_dedup_len = raw_tasks.len();

    let mut temp_snap = TasksFileSnapshot {
        schema_version: 2,
        tasks: raw_tasks,
        projects: reconcile_collection(&local.projects, remote_proj, &mut merged_proj_tomb),
        tags: reconcile_collection(&local.tags, remote_tags, &mut merged_tags_tomb),
        sections: reconcile_collection(&local.sections, remote_sections, &mut merged_sections_tomb),
        habits: reconcile_collection(&local.habits, remote_habits, &mut merged_habits_tomb),
        habit_logs: reconcile_collection(
            &local.habit_logs,
            remote_habit_logs,
            &mut merged_habit_logs_tomb,
        ),
        focus_sessions: reconcile_collection(
            &local.focus_sessions,
            remote_focus,
            &mut merged_focus_tomb,
        ),
        tombstones: Some(TombstonesRecord {
            tasks: merged_tasks_tomb,
            projects: merged_proj_tomb,
            tags: merged_tags_tomb,
            sections: merged_sections_tomb,
            habits: merged_habits_tomb,
            habit_logs: merged_habit_logs_tomb,
            focus_sessions: merged_focus_tomb,
            extra: merge_extra_maps(
                local.tombstones.as_ref().map(|t| &t.extra),
                remote.and_then(|r| r.tombstones.as_ref().map(|t| &t.extra)),
                remote_wins_extra,
            ),
        }),
        updated_at: 0,
        extra: merge_extra_maps(
            Some(&local.extra),
            remote.map(|r| &r.extra),
            remote_wins_extra,
        ),
    };

    let _ = sanitize_and_deduplicate_tasks_at(&mut temp_snap, now_ms);
    let deduplicated_count = pre_dedup_len.saturating_sub(temp_snap.tasks.len());
    temp_snap.tasks.sort_by(|a, b| {
        a.entity_order()
            .total_cmp(&b.entity_order())
            .then_with(|| a.entity_created().cmp(&b.entity_created()))
            .then_with(|| a.entity_id().cmp(b.entity_id()))
    });

    let merged_sig = stable_stringify(&temp_snap);
    let local_sig = normalized_signature(local, cutoff_ms);
    let remote_sig = remote.map(|r| normalized_signature(r, cutoff_ms));

    let should_save_local = merged_sig != local_sig;
    let should_push_remote = remote_sig.is_none_or(|sig| merged_sig != sig);
    let highest_ts = local.updated_at.max(remote.map_or(0, |r| r.updated_at));
    temp_snap.updated_at = if should_save_local || should_push_remote {
        now_ms.max(highest_ts)
    } else {
        highest_ts.max(1)
    };

    DriveReconcileResult {
        merged: temp_snap,
        should_push_remote,
        should_save_local,
        deduplicated_count,
    }
}
