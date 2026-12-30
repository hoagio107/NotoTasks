pub mod workspace_ops;

pub use workspace_ops::{
    MatrixQuadrant, apply_matrix_drop_in_snapshot, classify_matrix_quadrant,
    create_section_in_snapshot, delete_section_in_snapshot, empty_trash_in_snapshot,
    move_task_to_section_in_snapshot, purge_task_permanently_in_snapshot,
    rename_section_in_snapshot, restore_task_from_trash_in_snapshot, sections_for_project,
    soft_delete_task_in_snapshot, trashed_root_tasks,
};

use crate::attachments::MAX_ATTACHMENTS_PER_TASK;
use crate::error::{DomainError, DomainResult};
use crate::filters::task_appears_on_date;
use crate::models::{
    AttachmentRecord, Priority, ProjectRecord, ReminderMode, ReminderRecord, RepeatConfig,
    TagRecord, TaskRecord, TasksFileSnapshot, TombstonesRecord,
};
use crate::recurrence::{
    compute_reminder_timestamp, local_ms_to_naive_date, naive_date_to_local_midnight_ms,
    preserve_time_of_day,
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
    pub duration: Option<i64>,
    pub priority: Priority,
    pub project_id: Option<String>,
    pub section_id: Option<String>,
    pub tags: Vec<String>,
    pub repeat_config: Option<RepeatConfig>,
    pub reminders: Option<Vec<ReminderRecord>>,
    pub attachments: Option<Vec<AttachmentRecord>>,
}

#[derive(Debug, Clone, Default)]
pub struct TaskPatch {
    pub title: Option<String>,
    pub description: Option<Option<String>>,
    pub scheduled_date: Option<Option<i64>>,
    pub due_date: Option<Option<i64>>,
    pub has_time: Option<bool>,
    pub duration: Option<Option<i64>>,
    pub priority: Option<Priority>,
    pub project_id: Option<Option<String>>,
    pub section_id: Option<Option<String>>,
    pub tags: Option<Vec<String>>,
    pub repeat_config: Option<Option<RepeatConfig>>,
    pub reminders: Option<Option<Vec<ReminderRecord>>>,
    pub attachments: Option<Option<Vec<AttachmentRecord>>>,
}

/// Converts legacy `BlockNote` JSON array descriptions into clean multi-line plain text.
#[must_use]
pub fn parse_task_description_display(raw: &str) -> String {
    let trimmed = raw.trim();
    if !trimmed.starts_with('[') {
        return raw.to_string();
    }
    let Ok(serde_json::Value::Array(blocks)) = serde_json::from_str::<serde_json::Value>(trimmed)
    else {
        return raw.to_string();
    };
    blocks
        .iter()
        .map(|block| {
            block
                .get("content")
                .and_then(serde_json::Value::as_array)
                .map_or_else(String::new, |items| {
                    items
                        .iter()
                        .filter_map(|c| c.get("text").and_then(serde_json::Value::as_str))
                        .collect::<String>()
                })
        })
        .collect::<Vec<_>>()
        .join("\n")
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
        duration: input.duration.filter(|&d| d > 0),
        priority: Some(input.priority),
        project_id: input.project_id,
        section_id: input.section_id,
        tags,
        repeat_config: input.repeat_config,
        reminders: input.reminders,
        attachments: input.attachments.filter(|list| !list.is_empty()),
        series_id,
        ..TaskRecord::default()
    };
    snapshot.tasks.push(task);
    snapshot.updated_at = now_ms;
    Ok(id)
}

enum ProjectCascade {
    Keep,
    Set(Option<String>),
}

fn recalculate_relative_reminders(task: &mut TaskRecord, now_ms: i64) {
    let Some(anchor_ms) = task.scheduled_date.or(task.due_date) else {
        return;
    };
    let has_time = task.has_time.unwrap_or(false);
    let Some(reminders) = task.reminders.as_mut() else {
        return;
    };
    for rem in reminders.iter_mut() {
        let is_relative = rem.reminder_mode == Some(ReminderMode::Relative)
            || (rem.reminder_mode.is_none() && rem.offset_minutes.is_some());
        if !is_relative {
            continue;
        }
        let raw_offset = rem.offset_minutes.unwrap_or(0);
        let signed_offset = if has_time && raw_offset > 0 {
            -raw_offset
        } else {
            raw_offset
        };
        let next_time = compute_reminder_timestamp(anchor_ms, signed_offset, has_time);
        rem.offset_minutes = Some(signed_offset);
        rem.time = next_time;
        if next_time > now_ms && rem.status.as_deref() == Some("triggered") {
            rem.status = None;
            rem.snoozed_until = None;
        }
    }
}

fn apply_task_patch_fields(
    task: &mut TaskRecord,
    patch: TaskPatch,
    now_ms: i64,
) -> DomainResult<ProjectCascade> {
    let mut cascade = ProjectCascade::Keep;
    let schedule_changed =
        patch.scheduled_date.is_some() || patch.due_date.is_some() || patch.has_time.is_some();
    let reminders_explicitly_patched = patch.reminders.is_some();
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
    if let Some(duration) = patch.duration {
        task.duration = duration.filter(|&d| d > 0);
    }
    if let Some(priority) = patch.priority {
        task.priority = Some(priority);
    }
    if let Some(project_id) = patch.project_id {
        if task.project_id != project_id {
            task.section_id = None;
        }
        cascade = ProjectCascade::Set(project_id.clone());
        task.project_id = project_id;
    }
    if let Some(section_id) = patch.section_id {
        task.section_id = section_id;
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
    } else if schedule_changed && !reminders_explicitly_patched {
        recalculate_relative_reminders(task, now_ms);
    }
    if let Some(atts) = patch.attachments {
        task.attachments = atts.filter(|list| !list.is_empty());
    }
    task.updated_at = now_ms;
    Ok(cascade)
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
    let cascade_project = {
        let task = find_task_mut(snapshot, task_id)?;
        apply_task_patch_fields(task, patch, now_ms)?
    };

    if let ProjectCascade::Set(next_proj) = cascade_project {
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
    recalculate_relative_reminders(task, now_ms);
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
        .filter(|t| t.parent_id.as_deref() == Some(task_id) && !t.is_cancelled() && !t.is_trashed())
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
            .filter(|t| {
                t.parent_id.as_deref() == Some(old_parent.as_str())
                    && !t.is_cancelled()
                    && !t.is_trashed()
            })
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
    let color_trimmed = color_class.trim();
    let hex_color = color_trimmed
        .starts_with('#')
        .then(|| color_trimmed.to_string());
    snapshot.projects.push(ProjectRecord {
        id: id.clone(),
        name: trimmed.to_string(),
        color_class: color_trimmed.to_string(),
        color: hex_color,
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
            task.section_id = None;
            task.updated_at = now_ms;
        }
    }
    let mut removed_section_ids = Vec::new();
    snapshot.sections.retain(|s| {
        if s.project_id == project_id {
            removed_section_ids.push(s.id.clone());
            false
        } else {
            true
        }
    });
    let tombstones = snapshot
        .tombstones
        .get_or_insert_with(TombstonesRecord::default);
    tombstones.projects.insert(project_id.to_string(), now_ms);
    for sid in removed_section_ids {
        tombstones.sections.insert(sid, now_ms);
    }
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
    pub is_alarm: bool,
    pub constant: bool,
    pub snooze_minutes: u32,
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
        if task.completed
            || task.is_cancelled()
            || task.is_trashed()
            || task.is_virtual_occurrence()
        {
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
                let raw_offset = rem.offset_minutes.unwrap_or(0);
                let signed_offset = if task.has_time.unwrap_or(false) && raw_offset > 0 {
                    -raw_offset
                } else {
                    raw_offset
                };
                let offset_ms = signed_offset.saturating_mul(60_000);
                base_ms.saturating_add(offset_ms)
            } else {
                continue;
            };
            if effective_ms >= min_due_ms && effective_ms <= now_ms {
                let is_constant = rem.constant.unwrap_or(false);
                let snooze_mins_i64 = rem.snooze_minutes.unwrap_or(5).clamp(1, 1440);
                if is_constant {
                    let snooze_ms = snooze_mins_i64 * 60_000;
                    rem.snoozed_until = Some(now_ms.saturating_add(snooze_ms));
                } else {
                    rem.status = Some("triggered".to_string());
                }
                any_changed = true;
                let (hh, mm) = crate::recurrence::local_hh_mm(effective_ms);
                alerts.push(DueReminderAlert {
                    task_id: task.id.clone(),
                    reminder_id: rem.id.clone(),
                    title: task.title.clone(),
                    project_label: project_label.clone(),
                    time_label: format!("{hh:02}:{mm:02}"),
                    is_alarm: rem.is_alarm.unwrap_or(false) || is_constant,
                    constant: is_constant,
                    snooze_minutes: u32::try_from(snooze_mins_i64).unwrap_or(5),
                });
            }
        }
        // NOTE: Do NOT bump `task.updated_at` on passive local reminder delivery/auto-snooze!
        // Bumping `task.updated_at` here would let an un-synced background daemon tick beat a
        // real task completion made on another device during LWW cloud reconciliation.
    }
    if any_changed {
        snapshot.updated_at = now_ms;
    }
    alerts
}

/// Dismisses one or all reminders on a task (clearing `snoozed_until` and setting `status = "dismissed"`).
/// Updates `task.updated_at` because this is an explicit user action that should sync across devices.
pub fn dismiss_task_alarm_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    reminder_id: Option<&str>,
    now_ms: i64,
) -> bool {
    let Some(task) = snapshot.tasks.iter_mut().find(|t| t.id == task_id) else {
        return false;
    };
    let Some(rems) = task.reminders.as_mut() else {
        return false;
    };
    let mut changed = false;
    for rem in rems.iter_mut() {
        if let Some(target_rid) = reminder_id.filter(|s| !s.is_empty())
            && rem.id != target_rid
        {
            continue;
        }
        if rem.status.as_deref() != Some("dismissed") || rem.snoozed_until.is_some() {
            rem.snoozed_until = None;
            rem.status = Some("dismissed".to_string());
            changed = true;
        }
    }
    if changed {
        task.updated_at = now_ms;
        snapshot.updated_at = now_ms;
    }
    changed
}

/// Snoozes one or all reminders on a task by `snooze_minutes` from `now_ms`.
/// Updates `task.updated_at` because this is an explicit user action that should sync across devices.
pub fn snooze_task_alarm_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    reminder_id: Option<&str>,
    snooze_minutes: i64,
    now_ms: i64,
) -> bool {
    let Some(task) = snapshot.tasks.iter_mut().find(|t| t.id == task_id) else {
        return false;
    };
    let Some(rems) = task.reminders.as_mut() else {
        return false;
    };
    let mins = snooze_minutes.clamp(1, 1440);
    let next_ms = now_ms.saturating_add(mins * 60_000);
    let mut changed = false;
    for rem in rems.iter_mut() {
        if let Some(target_rid) = reminder_id.filter(|s| !s.is_empty())
            && rem.id != target_rid
        {
            continue;
        }
        rem.snoozed_until = Some(next_ms);
        rem.status = Some("snoozed".to_string());
        changed = true;
    }
    if changed {
        task.updated_at = now_ms;
        snapshot.updated_at = now_ms;
    }
    changed
}

/// Scans timed tasks with no explicit reminders whose clock time fell due within the recent lookback window.
#[must_use]
pub fn collect_due_timed_task_fallbacks<S: std::hash::BuildHasher>(
    snapshot: &TasksFileSnapshot,
    now_ms: i64,
    already_fired_keys: &std::collections::HashSet<String, S>,
) -> Vec<DueReminderAlert> {
    const DUE_FALLBACK_WINDOW_MS: i64 = 120_000;
    let project_names: std::collections::HashMap<String, String> = snapshot
        .projects
        .iter()
        .map(|p| (p.id.clone(), p.name.clone()))
        .collect();
    let min_ms = now_ms.saturating_sub(DUE_FALLBACK_WINDOW_MS);
    let mut alerts = Vec::new();
    for task in &snapshot.tasks {
        if task.completed
            || task.is_cancelled()
            || task.is_trashed()
            || task.is_virtual_occurrence()
            || !task.has_time.unwrap_or(false)
        {
            continue;
        }
        if task.reminders.as_ref().is_some_and(|r| !r.is_empty()) {
            continue;
        }
        let Some(due_ms) = task.scheduled_date.or(task.due_date) else {
            continue;
        };
        if due_ms < min_ms || due_ms > now_ms {
            continue;
        }
        let dedup_key = format!("due:{}:{due_ms}", task.id);
        if already_fired_keys.contains(&dedup_key) {
            continue;
        }
        let (hh, mm) = crate::recurrence::local_hh_mm(due_ms);
        let project_label = task
            .project_id
            .as_deref()
            .and_then(|pid| project_names.get(pid))
            .cloned()
            .unwrap_or_else(|| "Inbox".to_string());
        alerts.push(DueReminderAlert {
            task_id: task.id.clone(),
            reminder_id: dedup_key,
            title: task.title.clone(),
            project_label,
            time_label: format!("{hh:02}:{mm:02}"),
            is_alarm: false,
            constant: false,
            snooze_minutes: 5,
        });
    }
    alerts
}

/// Counts `(today_pending, overdue_pending)` root tasks for Daily Digest notifications.
#[must_use]
pub fn compute_daily_digest_counts(
    snapshot: &TasksFileSnapshot,
    today: chrono::NaiveDate,
) -> (usize, usize) {
    let mut today_pending = 0usize;
    let mut overdue_pending = 0usize;
    for task in &snapshot.tasks {
        if task.completed || task.is_cancelled() || task.is_trashed() || task.parent_id.is_some() {
            continue;
        }
        if task_appears_on_date(task, today) {
            today_pending += 1;
        } else if let Some(end_ms) = task.due_date.or(task.scheduled_date)
            && local_ms_to_naive_date(end_ms) < today
        {
            overdue_pending += 1;
        }
    }
    (today_pending, overdue_pending)
}

/// Updates an existing project's name, hex color, and optional icon in `snapshot`.
///
/// # Errors
/// Returns `DomainError::Validation` if the name is empty or project does not exist.
pub fn update_project_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    project_id: &str,
    name: &str,
    color_hex: &str,
    icon: Option<&str>,
    now_ms: i64,
) -> DomainResult<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(DomainError::Validation(
            "Project name cannot be empty".to_string(),
        ));
    }
    let proj = snapshot
        .projects
        .iter_mut()
        .find(|p| p.id == project_id)
        .ok_or_else(|| DomainError::Validation(format!("Project not found: {project_id}")))?;
    proj.name = trimmed.to_string();
    let clean_col = color_hex.trim();
    if !clean_col.is_empty() {
        proj.color = Some(clean_col.to_string());
    }
    proj.icon = icon
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    proj.updated_at = Some(now_ms);
    snapshot.updated_at = now_ms;
    Ok(())
}

/// Sets or clears a project's planned `start_date` / `end_date` timestamps (clamping `end >= start`).
///
/// # Errors
/// Returns `DomainError::Validation` if the project does not exist.
pub fn set_project_dates_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    project_id: &str,
    start_date: Option<i64>,
    end_date: Option<i64>,
    now_ms: i64,
) -> DomainResult<()> {
    let proj = snapshot
        .projects
        .iter_mut()
        .find(|p| p.id == project_id)
        .ok_or_else(|| DomainError::Validation(format!("Project not found: {project_id}")))?;
    let (norm_start, norm_end) = match (start_date, end_date) {
        (Some(s), Some(e)) if e < s => (Some(s), Some(s)),
        pair => pair,
    };
    proj.start_date = norm_start;
    proj.end_date = norm_end;
    proj.updated_at = Some(now_ms);
    snapshot.updated_at = now_ms;
    Ok(())
}

/// Returns a task's inclusive local `(start_day, end_day)` date range, normalized so `start <= end`.
#[must_use]
pub fn task_date_span(task: &TaskRecord) -> Option<(NaiveDate, NaiveDate)> {
    let s = task.scheduled_date.map(local_ms_to_naive_date);
    let d = task.due_date.map(local_ms_to_naive_date);
    match (s, d) {
        (Some(a), Some(b)) => Some((a.min(b), a.max(b))),
        (Some(a), None) => Some((a, a)),
        (None, Some(b)) => Some((b, b)),
        (None, None) => None,
    }
}

/// Resolves a project's `(start_day, end_day, is_explicit)` timeline span.
/// Uses explicit `start_date`/`end_date` when configured; otherwise infers from its child tasks.
#[must_use]
pub fn project_date_span(
    project: &ProjectRecord,
    tasks: &[&TaskRecord],
) -> Option<(NaiveDate, NaiveDate, bool)> {
    let s = project.start_date.map(local_ms_to_naive_date);
    let e = project.end_date.map(local_ms_to_naive_date);
    match (s, e) {
        (Some(a), Some(b)) => return Some((a.min(b), a.max(b), true)),
        (Some(a), None) => {
            let max_task = tasks
                .iter()
                .filter_map(|t| task_date_span(t).map(|(_, end)| end))
                .max()
                .unwrap_or(a);
            return Some((a, max_task.max(a), true));
        }
        (None, Some(b)) => {
            let min_task = tasks
                .iter()
                .filter_map(|t| task_date_span(t).map(|(start, _)| start))
                .min()
                .unwrap_or(b);
            return Some((min_task.min(b), b, true));
        }
        (None, None) => {}
    }
    let mut min_d: Option<NaiveDate> = None;
    let mut max_d: Option<NaiveDate> = None;
    for t in tasks {
        if let Some((ts, te)) = task_date_span(t) {
            min_d = Some(min_d.map_or(ts, |cur| cur.min(ts)));
            max_d = Some(max_d.map_or(te, |cur| cur.max(te)));
        }
    }
    min_d.zip(max_d).map(|(a, b)| (a, b, false))
}

/// Updates `ProjectRecord.order` sequentially based on `ordered_ids`.
pub fn reorder_projects_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    ordered_ids: &[String],
    now_ms: i64,
) {
    let mut changed = false;
    for (idx, pid) in ordered_ids.iter().enumerate() {
        if let Some(proj) = snapshot.projects.iter_mut().find(|p| &p.id == pid) {
            proj.order = Some(f64::from(u32::try_from(idx).unwrap_or(u32::MAX)));
            proj.updated_at = Some(now_ms);
            changed = true;
        }
    }
    if changed {
        snapshot.updated_at = now_ms;
    }
}

/// Updates a global tag color or creates a `TagRecord` with that color if only inline so far.
///
/// # Errors
/// Returns `DomainError::Validation` if `tag_name` is empty.
pub fn update_tag_color_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    tag_name: &str,
    color_hex: &str,
    now_ms: i64,
) -> DomainResult<()> {
    let clean = tag_name.trim().trim_start_matches('#');
    if clean.is_empty() {
        return Err(DomainError::Validation(
            "Tag name cannot be empty".to_string(),
        ));
    }
    if let Some(existing) = snapshot
        .tags
        .iter_mut()
        .find(|t| tags_match_ci(&t.name, clean))
    {
        existing.color = color_hex.to_string();
        existing.updated_at = now_ms;
    } else {
        snapshot.tags.push(TagRecord {
            id: uuid::Uuid::new_v4().to_string(),
            name: clean.to_string(),
            color: color_hex.to_string(),
            created_at: now_ms,
            updated_at: now_ms,
            ..TagRecord::default()
        });
    }
    snapshot.updated_at = now_ms;
    Ok(())
}

/// Renames a subtask inline inside `snapshot`.
///
/// # Errors
/// Returns `DomainError::Validation` on empty title or `DomainError::TaskNotFound`.
pub fn rename_subtask_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    subtask_id: &str,
    title: &str,
    now_ms: i64,
) -> DomainResult<()> {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return Err(DomainError::Validation(
            "Subtask title cannot be empty".to_string(),
        ));
    }
    let task = find_task_mut(snapshot, subtask_id)?;
    task.title = trimmed.to_string();
    task.updated_at = now_ms;
    snapshot.updated_at = now_ms;
    Ok(())
}

/// Reorders sibling tasks/subtasks by assigning dense fractional `order` values.
pub fn reorder_tasks_by_ids(snapshot: &mut TasksFileSnapshot, ordered_ids: &[String], now_ms: i64) {
    let mut changed = false;
    for (idx, tid) in ordered_ids.iter().enumerate() {
        if let Some(task) = snapshot.tasks.iter_mut().find(|t| &t.id == tid) {
            task.order = Some(f64::from(u32::try_from(idx).unwrap_or(u32::MAX)));
            task.updated_at = now_ms;
            changed = true;
        }
    }
    if changed {
        snapshot.updated_at = now_ms;
    }
}

/// Finds an existing active project linked to `google_task_list_id` (or matching `name` case-insensitively),
/// links `google_task_list_id` onto it, or creates a new project when none exists. Returns the project ID.
///
/// # Errors
/// Returns `DomainError::Validation` if `name` is empty.
pub fn create_or_link_project_for_google_list_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    google_task_list_id: &str,
    name: &str,
    now_ms: i64,
) -> DomainResult<String> {
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() {
        return Err(DomainError::Validation(
            "Project name cannot be empty".to_string(),
        ));
    }
    let clean_list_id = google_task_list_id.trim();
    if !clean_list_id.is_empty()
        && let Some(existing) = snapshot.projects.iter_mut().find(|p| {
            p.status.as_deref() != Some("archived")
                && p.google_task_list_id.as_deref() == Some(clean_list_id)
        })
    {
        return Ok(existing.id.clone());
    }
    let target_lower = trimmed_name.to_lowercase();
    if let Some(existing) = snapshot.projects.iter_mut().find(|p| {
        p.status.as_deref() != Some("archived") && p.name.trim().to_lowercase() == target_lower
    }) {
        if !clean_list_id.is_empty() {
            existing.google_task_list_id = Some(clean_list_id.to_string());
            existing.updated_at = Some(now_ms);
            snapshot.updated_at = now_ms;
        }
        return Ok(existing.id.clone());
    }
    let new_id = uuid::Uuid::new_v4().to_string();
    let order = f64::from(u32::try_from(snapshot.projects.len()).unwrap_or(u32::MAX));
    snapshot.projects.push(ProjectRecord {
        id: new_id.clone(),
        name: trimmed_name.to_string(),
        color: Some("#3B82F6".to_string()),
        icon: None,
        status: Some("active".to_string()),
        order: Some(order),
        created_at: Some(now_ms),
        updated_at: Some(now_ms),
        google_task_list_id: (!clean_list_id.is_empty()).then(|| clean_list_id.to_string()),
        ..ProjectRecord::default()
    });
    snapshot.updated_at = now_ms;
    Ok(new_id)
}

/// Appends an `AttachmentRecord` to a task in `snapshot` (deduplicating by `id`, enforcing cap).
///
/// # Errors
/// Returns `DomainError::TaskNotFound` if the task is absent, or `DomainError::Validation` if the cap is reached.
pub fn add_attachment_to_task_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    attachment: AttachmentRecord,
    now_ms: i64,
) -> DomainResult<()> {
    let task = find_task_mut(snapshot, task_id)?;
    let list = task.attachments.get_or_insert_with(Vec::new);
    if let Some(existing) = list.iter_mut().find(|a| a.id == attachment.id) {
        *existing = attachment;
    } else {
        if list.len() >= MAX_ATTACHMENTS_PER_TASK {
            return Err(DomainError::Validation(format!(
                "Maximum {MAX_ATTACHMENTS_PER_TASK} attachments per task reached"
            )));
        }
        list.push(attachment);
    }
    task.updated_at = now_ms;
    snapshot.updated_at = now_ms;
    Ok(())
}

/// Removes an attachment by `attachment_id` from a task in `snapshot`, returning the removed record if present.
///
/// # Errors
/// Returns `DomainError::TaskNotFound` if the task is absent.
pub fn remove_attachment_from_task_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    attachment_id: &str,
    now_ms: i64,
) -> DomainResult<Option<AttachmentRecord>> {
    let task = find_task_mut(snapshot, task_id)?;
    let mut removed = None;
    if let Some(list) = task.attachments.as_mut()
        && let Some(pos) = list.iter().position(|a| a.id == attachment_id)
    {
        removed = Some(list.remove(pos));
        if list.is_empty() {
            task.attachments = None;
        }
    }
    if removed.is_some() {
        task.updated_at = now_ms;
        snapshot.updated_at = now_ms;
    }
    Ok(removed)
}
