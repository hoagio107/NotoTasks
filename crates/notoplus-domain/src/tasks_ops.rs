use crate::error::{DomainError, DomainResult};
use crate::models::{
    Priority, ProjectRecord, ReminderRecord, RepeatConfig, TagRecord, TaskRecord,
    TasksFileSnapshot, TombstonesRecord,
};
use crate::recurrence::{
    local_ms_to_naive_date, naive_date_to_local_midnight_ms, preserve_time_of_day,
};
use chrono::NaiveDate;
use std::collections::HashSet;

#[derive(Debug, Clone, Default)]
pub struct NewTaskInput {
    pub title: String,
    pub description: Option<String>,
    pub scheduled_date: Option<i64>,
    pub due_date: Option<i64>,
    pub has_time: bool,
    pub priority: Priority,
    pub project_id: Option<String>,
    pub tags: Vec<String>,
    pub repeat_config: Option<RepeatConfig>,
    pub reminders: Option<Vec<ReminderRecord>>,
}

#[derive(Debug, Clone, Default)]
pub struct TaskPatch {
    pub title: Option<String>,
    pub description: Option<Option<String>>,
    pub scheduled_date: Option<Option<i64>>,
    pub due_date: Option<Option<i64>>,
    pub has_time: Option<bool>,
    pub priority: Option<Priority>,
    pub project_id: Option<Option<String>>,
    pub tags: Option<Vec<String>>,
    pub repeat_config: Option<Option<RepeatConfig>>,
    pub reminders: Option<Option<Vec<ReminderRecord>>>,
}

fn tags_match_ci(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

fn find_task_mut<'a>(
    snapshot: &'a mut TasksFileSnapshot,
    task_id: &str,
) -> DomainResult<&'a mut TaskRecord> {
    snapshot
        .tasks
        .iter_mut()
        .find(|t| t.id == task_id)
        .ok_or_else(|| DomainError::TaskNotFound(task_id.to_string()))
}

/// Creates a new root `TaskRecord` in `snapshot` and returns its generated UUID.
///
/// # Errors
/// Returns `DomainError::Validation` if the trimmed title is empty.
pub fn create_task_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    input: NewTaskInput,
    now_ms: i64,
) -> DomainResult<String> {
    let trimmed = input.title.trim();
    if trimmed.is_empty() {
        return Err(DomainError::Validation(
            "Task title cannot be empty".to_string(),
        ));
    }
    let id = uuid::Uuid::new_v4().to_string();
    let series_id = input.repeat_config.as_ref().map(|_| id.clone());
    let tags = (!input.tags.is_empty()).then_some(input.tags);
    let task = TaskRecord {
        id: id.clone(),
        title: trimmed.to_string(),
        description: input.description.filter(|d| !d.trim().is_empty()),
        completed: false,
        created_at: now_ms,
        updated_at: now_ms,
        scheduled_date: input.scheduled_date,
        due_date: input.due_date.or(input.scheduled_date),
        has_time: Some(input.has_time),
        priority: Some(input.priority),
        project_id: input.project_id,
        tags,
        repeat_config: input.repeat_config,
        reminders: input.reminders,
        series_id,
        ..TaskRecord::default()
    };
    snapshot.tasks.push(task);
    snapshot.updated_at = now_ms;
    Ok(id)
}

/// Applies a partial metadata/content update to an existing task in `snapshot`.
///
/// # Errors
/// Returns `DomainError::TaskNotFound` if missing or `DomainError::Validation` on empty title.
pub fn update_task_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    patch: TaskPatch,
    now_ms: i64,
) -> DomainResult<()> {
    let mut cascade_project: Option<Option<String>> = None;
    {
        let task = find_task_mut(snapshot, task_id)?;
        if let Some(title) = patch.title {
            let trimmed = title.trim();
            if trimmed.is_empty() {
                return Err(DomainError::Validation(
                    "Task title cannot be empty".to_string(),
                ));
            }
            task.title = trimmed.to_string();
        }
        if let Some(desc) = patch.description {
            task.description = desc.filter(|s| !s.trim().is_empty());
        }
        if let Some(sched) = patch.scheduled_date {
            task.scheduled_date = sched;
        }
        if let Some(due) = patch.due_date {
            task.due_date = due;
        }
        if let Some(has_time) = patch.has_time {
            task.has_time = Some(has_time);
        }
        if let Some(priority) = patch.priority {
            task.priority = Some(priority);
        }
        if let Some(project_id) = patch.project_id {
            cascade_project = Some(project_id.clone());
            task.project_id = project_id;
        }
        if let Some(tags) = patch.tags {
            task.tags = (!tags.is_empty()).then_some(tags);
        }
        if let Some(repeat_opt) = patch.repeat_config {
            if repeat_opt.is_some() && task.series_id.is_none() {
                task.series_id = Some(task.id.clone());
            } else if repeat_opt.is_none() && !task.completed {
                task.series_id = None;
            }
            task.repeat_config = repeat_opt;
        }
        if let Some(rem) = patch.reminders {
            task.reminders = rem.filter(|list| !list.is_empty());
        }
        task.updated_at = now_ms;
    }

    if let Some(next_proj) = cascade_project {
        let mut queue = vec![task_id.to_string()];
        let mut seen = HashSet::new();
        while let Some(parent) = queue.pop() {
            if !seen.insert(parent.clone()) {
                continue;
            }
            for child in &mut snapshot.tasks {
                if child.parent_id.as_deref() == Some(parent.as_str()) {
                    child.project_id.clone_from(&next_proj);
                    child.updated_at = now_ms;
                    queue.push(child.id.clone());
                }
            }
        }
    }

    snapshot.updated_at = now_ms;
    Ok(())
}

/// Moves a task's scheduled/due date to `target_date`, optionally preserving existing time of day.
///
/// # Errors
/// Returns `DomainError::TaskNotFound` if `task_id` does not exist.
pub fn reschedule_task_to_date(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    target_date: Option<NaiveDate>,
    now_ms: i64,
) -> DomainResult<()> {
    let task = find_task_mut(snapshot, task_id)?;
    let Some(date) = target_date else {
        task.scheduled_date = None;
        task.due_date = None;
        task.has_time = Some(false);
        task.updated_at = now_ms;
        snapshot.updated_at = now_ms;
        return Ok(());
    };
    let keep_time = task.has_time.unwrap_or(false);
    let next_sched = match (keep_time, task.scheduled_date.or(task.due_date)) {
        (true, Some(prev_ms)) => preserve_time_of_day(prev_ms, date),
        _ => naive_date_to_local_midnight_ms(date),
    };
    let next_due = match (keep_time, task.due_date.or(task.scheduled_date)) {
        (true, Some(prev_ms)) => {
            if local_ms_to_naive_date(prev_ms) == date {
                preserve_time_of_day(prev_ms, date)
            } else {
                next_sched
            }
        }
        _ => next_sched,
    };
    task.scheduled_date = Some(next_sched);
    task.due_date = Some(next_due);
    task.updated_at = now_ms;
    snapshot.updated_at = now_ms;
    Ok(())
}

/// Duplicates a root task cleanly with fresh UUID and no remote Google Tasks sync link.
///
/// # Errors
/// Returns `DomainError::TaskNotFound` if `task_id` is absent.
pub fn duplicate_task_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    now_ms: i64,
) -> DomainResult<String> {
    let source = snapshot
        .tasks
        .iter()
        .find(|t| t.id == task_id)
        .cloned()
        .ok_or_else(|| DomainError::TaskNotFound(task_id.to_string()))?;
    let new_id = uuid::Uuid::new_v4().to_string();
    let mut copy = source;
    copy.id.clone_from(&new_id);
    copy.completed = false;
    copy.completed_at = None;
    copy.created_at = now_ms;
    copy.updated_at = now_ms;
    copy.next_occurrence_id = None;
    copy.series_id = copy.repeat_config.as_ref().map(|_| new_id.clone());
    copy.google_task_id = None;
    copy.google_task_list_id = None;
    copy.google_remote_updated_at = None;
    copy.google_etag = None;
    snapshot.tasks.push(copy);

    let level1: Vec<TaskRecord> = snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id.as_deref() == Some(task_id) && !t.is_cancelled())
        .cloned()
        .collect();
    let mut id_remap: Vec<(String, String)> = Vec::with_capacity(level1.len());
    for sub in level1 {
        let old_sub_id = sub.id.clone();
        let new_sub_id = format!("{new_id}__sub__{}", uuid::Uuid::new_v4().simple());
        let mut sub_copy = sub;
        sub_copy.id.clone_from(&new_sub_id);
        sub_copy.parent_id = Some(new_id.clone());
        sub_copy.completed = false;
        sub_copy.completed_at = None;
        sub_copy.created_at = now_ms;
        sub_copy.updated_at = now_ms;
        sub_copy.google_task_id = None;
        sub_copy.google_task_list_id = None;
        sub_copy.google_remote_updated_at = None;
        sub_copy.google_etag = None;
        snapshot.tasks.push(sub_copy);
        id_remap.push((old_sub_id, new_sub_id));
    }
    for (old_parent, new_parent) in &id_remap {
        let level2: Vec<TaskRecord> = snapshot
            .tasks
            .iter()
            .filter(|t| t.parent_id.as_deref() == Some(old_parent.as_str()) && !t.is_cancelled())
            .cloned()
            .collect();
        for sub2 in level2 {
            let new_sub2_id = format!("{new_parent}__sub__{}", uuid::Uuid::new_v4().simple());
            let mut sub2_copy = sub2;
            sub2_copy.id = new_sub2_id;
            sub2_copy.parent_id = Some(new_parent.clone());
            sub2_copy.completed = false;
            sub2_copy.completed_at = None;
            sub2_copy.created_at = now_ms;
            sub2_copy.updated_at = now_ms;
            sub2_copy.google_task_id = None;
            sub2_copy.google_task_list_id = None;
            sub2_copy.google_remote_updated_at = None;
            sub2_copy.google_etag = None;
            snapshot.tasks.push(sub2_copy);
        }
    }

    snapshot.updated_at = now_ms;
    Ok(new_id)
}

/// Adds a subtask under `parent_id` and returns the created subtask ID.
///
/// # Errors
/// Returns `DomainError::TaskNotFound` or `DomainError::Validation`.
pub fn add_subtask_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    parent_id: &str,
    title: &str,
    now_ms: i64,
) -> DomainResult<String> {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return Err(DomainError::Validation(
            "Subtask title cannot be empty".to_string(),
        ));
    }
    let parent_proj = snapshot
        .tasks
        .iter()
        .find(|t| t.id == parent_id)
        .map(|t| t.project_id.clone())
        .ok_or_else(|| DomainError::TaskNotFound(parent_id.to_string()))?;
    let child_id = format!("{parent_id}__sub__{}", uuid::Uuid::new_v4().simple());
    snapshot.tasks.push(TaskRecord {
        id: child_id.clone(),
        title: trimmed.to_string(),
        parent_id: Some(parent_id.to_string()),
        project_id: parent_proj,
        created_at: now_ms,
        updated_at: now_ms,
        ..TaskRecord::default()
    });
    snapshot.updated_at = now_ms;
    Ok(child_id)
}

/// Creates a new project and returns its generated ID.
///
/// # Errors
/// Returns `DomainError::Validation` if name is empty.
pub fn create_project_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    name: &str,
    color_class: &str,
    now_ms: i64,
) -> DomainResult<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(DomainError::Validation(
            "Project name cannot be empty".to_string(),
        ));
    }
    let id = uuid::Uuid::new_v4().to_string();
    let order = f64::from(u32::try_from(snapshot.projects.len()).unwrap_or(u32::MAX));
    snapshot.projects.push(ProjectRecord {
        id: id.clone(),
        name: trimmed.to_string(),
        color_class: color_class.to_string(),
        status: Some("active".to_string()),
        created_at: Some(now_ms),
        updated_at: Some(now_ms),
        order: Some(order),
        ..ProjectRecord::default()
    });
    snapshot.updated_at = now_ms;
    Ok(id)
}

/// Archives or restores a project cleanly.
///
/// # Errors
/// Returns `DomainError::Validation` if `project_id` is missing.
pub fn toggle_archive_project_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    project_id: &str,
    now_ms: i64,
) -> DomainResult<bool> {
    let proj = snapshot
        .projects
        .iter_mut()
        .find(|p| p.id == project_id)
        .ok_or_else(|| DomainError::Validation(format!("Project not found: {project_id}")))?;
    let next_archived = proj.status.as_deref() != Some("archived");
    proj.status = Some(if next_archived { "archived" } else { "active" }.to_string());
    proj.updated_at = Some(now_ms);
    snapshot.updated_at = now_ms;
    Ok(next_archived)
}

/// Deletes a project, records a tombstone, and detaches orphaned tasks back to Inbox.
///
/// # Errors
/// Returns `DomainError::Validation` if `project_id` is missing.
pub fn delete_project_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    project_id: &str,
    now_ms: i64,
) -> DomainResult<()> {
    let before = snapshot.projects.len();
    snapshot.projects.retain(|p| p.id != project_id);
    if snapshot.projects.len() == before {
        return Err(DomainError::Validation(format!(
            "Project not found: {project_id}"
        )));
    }
    for task in &mut snapshot.tasks {
        if task.project_id.as_deref() == Some(project_id) {
            task.project_id = None;
            task.updated_at = now_ms;
        }
    }
    let tombstones = snapshot
        .tombstones
        .get_or_insert_with(TombstonesRecord::default);
    tombstones.projects.insert(project_id.to_string(), now_ms);
    snapshot.updated_at = now_ms;
    Ok(())
}

/// Creates a global tag if not already present (case-insensitive) and returns its ID.
///
/// # Errors
/// Returns `DomainError::Validation` if name is empty.
pub fn create_tag_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    name: &str,
    color: &str,
    now_ms: i64,
) -> DomainResult<String> {
    let clean = name.trim().trim_start_matches('#');
    if clean.is_empty() {
        return Err(DomainError::Validation(
            "Tag name cannot be empty".to_string(),
        ));
    }
    if let Some(existing) = snapshot.tags.iter().find(|t| tags_match_ci(&t.name, clean)) {
        return Ok(existing.id.clone());
    }
    let id = uuid::Uuid::new_v4().to_string();
    snapshot.tags.push(TagRecord {
        id: id.clone(),
        name: clean.to_string(),
        color: color.to_string(),
        created_at: now_ms,
        updated_at: now_ms,
        ..TagRecord::default()
    });
    snapshot.updated_at = now_ms;
    Ok(id)
}

/// Renames a global tag case-insensitively across `snapshot.tags` and all tasks.
///
/// # Errors
/// Returns `DomainError::Validation` if target name is empty.
pub fn rename_tag_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    old_name: &str,
    new_name: &str,
    now_ms: i64,
) -> DomainResult<()> {
    let clean_new = new_name.trim().trim_start_matches('#');
    if clean_new.is_empty() {
        return Err(DomainError::Validation(
            "New tag name cannot be empty".to_string(),
        ));
    }
    for tag in &mut snapshot.tags {
        if tags_match_ci(&tag.name, old_name) {
            tag.name = clean_new.to_string();
            tag.updated_at = now_ms;
        }
    }
    for task in &mut snapshot.tasks {
        if let Some(tags) = task.tags.as_mut() {
            let mut changed = false;
            let mut seen = HashSet::new();
            let mut next_tags = Vec::with_capacity(tags.len());
            for t in tags.iter() {
                let candidate = if tags_match_ci(t, old_name) {
                    changed = true;
                    clean_new
                } else {
                    t.as_str()
                };
                if seen.insert(candidate.to_lowercase()) {
                    next_tags.push(candidate.to_string());
                }
            }
            if changed {
                *tags = next_tags;
                task.updated_at = now_ms;
            }
        }
    }
    snapshot.updated_at = now_ms;
    Ok(())
}

/// Deletes a tag from `snapshot.tags` (recording tombstones) and strips it from every task.
pub fn delete_tag_in_snapshot(snapshot: &mut TasksFileSnapshot, tag_name: &str, now_ms: i64) {
    let mut removed_ids = Vec::new();
    snapshot.tags.retain(|t| {
        if tags_match_ci(&t.name, tag_name) {
            removed_ids.push(t.id.clone());
            false
        } else {
            true
        }
    });
    for task in &mut snapshot.tasks {
        if let Some(tags) = task.tags.as_mut() {
            let before = tags.len();
            tags.retain(|t| !tags_match_ci(t, tag_name));
            if tags.len() != before {
                task.updated_at = now_ms;
            }
        }
        if task.tags.as_ref().is_some_and(Vec::is_empty) {
            task.tags = None;
        }
    }
    if !removed_ids.is_empty() {
        let tombstones = snapshot
            .tombstones
            .get_or_insert_with(TombstonesRecord::default);
        for id in removed_ids {
            tombstones.tags.insert(id, now_ms);
        }
    }
    snapshot.updated_at = now_ms;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueReminderAlert {
    pub task_id: String,
    pub reminder_id: String,
    pub title: String,
    pub project_label: String,
    pub time_label: String,
}

const REMINDER_LOOKBACK_WINDOW_MS: i64 = 86_400_000;

/// Scans pending reminders due on or before `now_ms`, marks them `triggered`, and returns alert payloads.
#[must_use]
pub fn mark_due_reminders_triggered(
    snapshot: &mut TasksFileSnapshot,
    now_ms: i64,
) -> Vec<DueReminderAlert> {
    let project_names: std::collections::HashMap<String, String> = snapshot
        .projects
        .iter()
        .map(|p| (p.id.clone(), p.name.clone()))
        .collect();
    let min_due_ms = now_ms.saturating_sub(REMINDER_LOOKBACK_WINDOW_MS);
    let mut alerts = Vec::new();
    let mut any_changed = false;

    for task in &mut snapshot.tasks {
        if task.completed || task.is_cancelled() || task.is_virtual_occurrence() {
            continue;
        }
        let anchor_ms = task.scheduled_date.or(task.due_date);
        let project_label = task
            .project_id
            .as_deref()
            .and_then(|pid| project_names.get(pid))
            .cloned()
            .unwrap_or_else(|| "Inbox".to_string());
        let Some(reminders) = task.reminders.as_mut() else {
            continue;
        };
        let mut task_dirty = false;
        for rem in reminders.iter_mut() {
            let status = rem.status.as_deref().unwrap_or("");
            if matches!(status, "triggered" | "dismissed") {
                continue;
            }
            let effective_ms = if let Some(snoozed) = rem.snoozed_until.filter(|&v| v > 0) {
                snoozed
            } else if rem.time > 0 {
                rem.time
            } else if let Some(base_ms) = anchor_ms {
                let offset_ms = rem.offset_minutes.unwrap_or(0).saturating_mul(60_000);
                base_ms.saturating_sub(offset_ms)
            } else {
                continue;
            };
            if effective_ms >= min_due_ms && effective_ms <= now_ms {
                rem.status = Some("triggered".to_string());
                task_dirty = true;
                any_changed = true;
                let (hh, mm) = crate::recurrence::local_hh_mm(effective_ms);
                alerts.push(DueReminderAlert {
                    task_id: task.id.clone(),
                    reminder_id: rem.id.clone(),
                    title: task.title.clone(),
                    project_label: project_label.clone(),
                    time_label: format!("{hh:02}:{mm:02}"),
                });
            }
        }
        if task_dirty {
            task.updated_at = now_ms;
        }
    }
    if any_changed {
        snapshot.updated_at = now_ms;
    }
    alerts
}
