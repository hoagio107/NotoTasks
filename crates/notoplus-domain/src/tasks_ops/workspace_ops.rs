use crate::error::{DomainError, DomainResult};
use crate::models::{
    Priority, ProjectSectionRecord, TaskRecord, TasksFileSnapshot, TombstonesRecord,
};
use crate::recurrence::{
    delete_task_with_cascade, local_ms_to_naive_date, naive_date_to_local_midnight_ms,
    parse_virtual_task_id, split_recurring_task,
};
use crate::tasks_ops::reschedule_task_to_date;
use chrono::{Days, NaiveDate};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MatrixQuadrant {
    UrgentImportant,
    NotUrgentImportant,
    UrgentNotImportant,
    NotUrgentNotImportant,
}

impl MatrixQuadrant {
    pub const ALL: [Self; 4] = [
        Self::UrgentImportant,
        Self::NotUrgentImportant,
        Self::UrgentNotImportant,
        Self::NotUrgentNotImportant,
    ];
}

fn collect_descendant_ids(tasks: &[TaskRecord], root_ids: &HashSet<String>) -> HashSet<String> {
    let mut all = root_ids.clone();
    loop {
        let before = all.len();
        let next_children: Vec<String> = tasks
            .iter()
            .filter(|t| {
                t.parent_id.as_deref().is_some_and(|pid| all.contains(pid)) && !all.contains(&t.id)
            })
            .map(|t| t.id.clone())
            .collect();
        all.extend(next_children);
        if all.len() == before {
            break;
        }
    }
    all
}

/// Soft-deletes a task (or entire recurring series) by setting `deleted_at = Some(now_ms)` on the
/// task and its descendants so it can be restored from Trash or undone cleanly.
///
/// # Errors
/// Returns `DomainError::TaskNotFound` if `task_id` does not exist.
pub fn soft_delete_task_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    delete_series: bool,
    now_ms: i64,
) -> DomainResult<usize> {
    if let Some((source_id, target_date)) = parse_virtual_task_id(task_id) {
        let source_owned = source_id.to_string();
        if delete_series {
            return soft_delete_task_in_snapshot(snapshot, &source_owned, true, now_ms);
        }
        let target_day_ms = naive_date_to_local_midnight_ms(target_date);
        let idx = snapshot
            .tasks
            .iter()
            .position(|t| t.id == source_owned)
            .ok_or_else(|| DomainError::TaskNotFound(source_owned.clone()))?;
        if let Some(cfg) = snapshot.tasks[idx].repeat_config.as_mut() {
            let excluded = cfg.excluded_dates.get_or_insert_with(Vec::new);
            if !excluded
                .iter()
                .any(|&ts| local_ms_to_naive_date(ts) == target_date)
            {
                excluded.push(target_day_ms);
            }
        }
        snapshot.tasks[idx].updated_at = now_ms;
        snapshot.updated_at = now_ms;
        return Ok(1);
    }

    let target = snapshot
        .tasks
        .iter()
        .find(|t| t.id == task_id)
        .cloned()
        .ok_or_else(|| DomainError::TaskNotFound(task_id.to_string()))?;

    if !delete_series && target.repeat_config.is_some() && !target.completed && !target.is_trashed()
    {
        let _ = split_recurring_task(snapshot, task_id, now_ms)?;
    }

    let target_series = target.series_id.as_deref().unwrap_or(target.id.as_str());
    let roots: HashSet<String> =
        if delete_series && (target.series_id.is_some() || target.repeat_config.is_some()) {
            snapshot
                .tasks
                .iter()
                .filter(|t| t.id == task_id || t.series_id.as_deref() == Some(target_series))
                .map(|t| t.id.clone())
                .collect()
        } else {
            HashSet::from([task_id.to_string()])
        };

    let all_ids = collect_descendant_ids(&snapshot.tasks, &roots);
    let mut trashed = 0usize;
    for task in &mut snapshot.tasks {
        if all_ids.contains(&task.id) && !task.is_trashed() {
            task.deleted_at = Some(now_ms);
            task.updated_at = now_ms;
            trashed += 1;
        }
    }
    if trashed > 0 {
        snapshot.updated_at = now_ms;
    }
    Ok(trashed)
}

/// Restores a soft-deleted task and its trashed descendants from Trash.
///
/// # Errors
/// Returns `DomainError::TaskNotFound` if `task_id` does not exist.
pub fn restore_task_from_trash_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    now_ms: i64,
) -> DomainResult<usize> {
    let target = snapshot
        .tasks
        .iter()
        .find(|t| t.id == task_id)
        .cloned()
        .ok_or_else(|| DomainError::TaskNotFound(task_id.to_string()))?;
    let parent_still_trashed = target.parent_id.as_deref().is_some_and(|pid| {
        snapshot
            .tasks
            .iter()
            .find(|t| t.id == pid)
            .is_none_or(TaskRecord::is_trashed)
    });
    let all_ids = collect_descendant_ids(&snapshot.tasks, &HashSet::from([task_id.to_string()]));
    let mut restored = 0usize;
    for task in &mut snapshot.tasks {
        if all_ids.contains(&task.id) && task.is_trashed() {
            task.deleted_at = None;
            if task.id == task_id && parent_still_trashed {
                task.parent_id = None;
            }
            task.updated_at = now_ms;
            restored += 1;
        }
    }
    if restored > 0 {
        snapshot.updated_at = now_ms;
    }
    Ok(restored)
}

/// Permanently deletes a single task (and its descendants), recording sync tombstones.
///
/// # Errors
/// Returns `DomainError::TaskNotFound` if `task_id` does not exist.
pub fn purge_task_permanently_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    now_ms: i64,
) -> DomainResult<()> {
    delete_task_with_cascade(snapshot, task_id, false, now_ms)
}

/// Permanently purges every soft-deleted task in Trash and writes tombstones for sync.
pub fn empty_trash_in_snapshot(snapshot: &mut TasksFileSnapshot, now_ms: i64) -> usize {
    let trashed_ids: Vec<String> = snapshot
        .tasks
        .iter()
        .filter(|t| t.is_trashed())
        .map(|t| t.id.clone())
        .collect();
    if trashed_ids.is_empty() {
        return 0;
    }
    let id_set: HashSet<String> = trashed_ids.iter().cloned().collect();
    let tombstones = snapshot
        .tombstones
        .get_or_insert_with(TombstonesRecord::default);
    for id in &trashed_ids {
        tombstones.tasks.insert(id.clone(), now_ms);
    }
    snapshot.tasks.retain(|t| !id_set.contains(&t.id));
    snapshot.updated_at = now_ms;
    trashed_ids.len()
}

/// Returns root soft-deleted tasks sorted newest-trashed first.
#[must_use]
pub fn trashed_root_tasks(snapshot: &TasksFileSnapshot) -> Vec<TaskRecord> {
    let trashed_ids: HashSet<&str> = snapshot
        .tasks
        .iter()
        .filter(|t| t.is_trashed())
        .map(|t| t.id.as_str())
        .collect();
    let mut rows: Vec<TaskRecord> = snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.is_trashed()
                && t.parent_id
                    .as_deref()
                    .is_none_or(|pid| !trashed_ids.contains(pid))
        })
        .cloned()
        .collect();
    rows.sort_by_key(|t| std::cmp::Reverse(t.deleted_at.unwrap_or(t.updated_at)));
    rows
}

/// Lists custom sections for `project_id`, sorted by `order` then `created_at`.
#[must_use]
pub fn sections_for_project(
    snapshot: &TasksFileSnapshot,
    project_id: &str,
) -> Vec<ProjectSectionRecord> {
    let mut list: Vec<ProjectSectionRecord> = snapshot
        .sections
        .iter()
        .filter(|s| s.project_id == project_id)
        .cloned()
        .collect();
    list.sort_by(|a, b| {
        a.order
            .unwrap_or(f64::INFINITY)
            .total_cmp(&b.order.unwrap_or(f64::INFINITY))
            .then_with(|| a.created_at.unwrap_or(0).cmp(&b.created_at.unwrap_or(0)))
            .then_with(|| a.name.cmp(&b.name))
    });
    list
}

/// Creates a new custom Kanban section under `project_id` and returns its UUID.
///
/// # Errors
/// Returns `DomainError::Validation` if name is empty or project does not exist.
pub fn create_section_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    project_id: &str,
    name: &str,
    now_ms: i64,
) -> DomainResult<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(DomainError::Validation(
            "Section name cannot be empty".to_string(),
        ));
    }
    if !snapshot.projects.iter().any(|p| p.id == project_id) {
        return Err(DomainError::Validation(format!(
            "Project not found: {project_id}"
        )));
    }
    let count = snapshot
        .sections
        .iter()
        .filter(|s| s.project_id == project_id)
        .count();
    let id = uuid::Uuid::new_v4().to_string();
    snapshot.sections.push(ProjectSectionRecord {
        id: id.clone(),
        project_id: project_id.to_string(),
        name: trimmed.to_string(),
        order: Some(f64::from(u32::try_from(count).unwrap_or(u32::MAX))),
        collapsed: Some(false),
        created_at: Some(now_ms),
        updated_at: Some(now_ms),
        ..ProjectSectionRecord::default()
    });
    snapshot.updated_at = now_ms;
    Ok(id)
}

/// Renames an existing custom project section.
///
/// # Errors
/// Returns `DomainError::Validation` if name is empty or section is missing.
pub fn rename_section_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    section_id: &str,
    name: &str,
    now_ms: i64,
) -> DomainResult<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(DomainError::Validation(
            "Section name cannot be empty".to_string(),
        ));
    }
    let section = snapshot
        .sections
        .iter_mut()
        .find(|s| s.id == section_id)
        .ok_or_else(|| DomainError::Validation(format!("Section not found: {section_id}")))?;
    section.name = trimmed.to_string();
    section.updated_at = Some(now_ms);
    snapshot.updated_at = now_ms;
    Ok(())
}

/// Deletes a custom section, records a section tombstone, and moves its tasks back to unsectioned.
///
/// # Errors
/// Returns `DomainError::Validation` if `section_id` does not exist.
pub fn delete_section_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    section_id: &str,
    now_ms: i64,
) -> DomainResult<()> {
    let before = snapshot.sections.len();
    snapshot.sections.retain(|s| s.id != section_id);
    if snapshot.sections.len() == before {
        return Err(DomainError::Validation(format!(
            "Section not found: {section_id}"
        )));
    }
    for task in &mut snapshot.tasks {
        if task.section_id.as_deref() == Some(section_id) {
            task.section_id = None;
            task.updated_at = now_ms;
        }
    }
    let tombstones = snapshot
        .tombstones
        .get_or_insert_with(TombstonesRecord::default);
    tombstones.sections.insert(section_id.to_string(), now_ms);
    snapshot.updated_at = now_ms;
    Ok(())
}

/// Moves a task into `section_id` (or unsectioned when `None`).
///
/// # Errors
/// Returns `DomainError::TaskNotFound` if `task_id` is absent.
pub fn move_task_to_section_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    section_id: Option<&str>,
    now_ms: i64,
) -> DomainResult<()> {
    let task = snapshot
        .tasks
        .iter_mut()
        .find(|t| t.id == task_id)
        .ok_or_else(|| DomainError::TaskNotFound(task_id.to_string()))?;
    task.section_id = section_id.map(str::to_string);
    task.updated_at = now_ms;
    snapshot.updated_at = now_ms;
    Ok(())
}

/// Classifies an open root task into one of the 4 Eisenhower Matrix quadrants relative to `today`.
#[must_use]
pub fn classify_matrix_quadrant(task: &TaskRecord, today: NaiveDate) -> MatrixQuadrant {
    let prio = task.priority.unwrap_or(Priority::None);
    let is_important = matches!(prio, Priority::Urgent | Priority::High);
    let due_day = task
        .due_date
        .or(task.scheduled_date)
        .map(local_ms_to_naive_date);
    let is_urgent =
        due_day.is_some_and(|d| d <= today) || (prio == Priority::Urgent && due_day.is_none());

    match (is_important, is_urgent) {
        (true, true) => MatrixQuadrant::UrgentImportant,
        (true, false) => MatrixQuadrant::NotUrgentImportant,
        (false, true) => MatrixQuadrant::UrgentNotImportant,
        (false, false) => MatrixQuadrant::NotUrgentNotImportant,
    }
}

/// Updates a task's priority and schedule so that it cleanly belongs to `target` Eisenhower quadrant.
///
/// # Errors
/// Returns `DomainError::TaskNotFound` if `task_id` is absent.
pub fn apply_matrix_drop_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    target: MatrixQuadrant,
    today: NaiveDate,
    now_ms: i64,
) -> DomainResult<()> {
    let (cur_prio, cur_day) = {
        let task = snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .ok_or_else(|| DomainError::TaskNotFound(task_id.to_string()))?;
        (
            task.priority.unwrap_or(Priority::None),
            task.due_date
                .or(task.scheduled_date)
                .map(local_ms_to_naive_date),
        )
    };

    let (next_prio, next_date) = match target {
        MatrixQuadrant::UrgentImportant => {
            let p = if cur_prio == Priority::High {
                Priority::High
            } else {
                Priority::Urgent
            };
            let d = match cur_day {
                Some(day) if day <= today => Some(day),
                _ => Some(today),
            };
            (p, d)
        }
        MatrixQuadrant::NotUrgentImportant => {
            let d = match cur_day {
                Some(day) if day > today => Some(day),
                _ => Some(today + Days::new(2)),
            };
            (Priority::High, d)
        }
        MatrixQuadrant::UrgentNotImportant => {
            let p = match cur_prio {
                Priority::Urgent | Priority::High => Priority::Medium,
                other => other,
            };
            let d = match cur_day {
                Some(day) if day <= today => Some(day),
                _ => Some(today),
            };
            (p, d)
        }
        MatrixQuadrant::NotUrgentNotImportant => {
            let p = match cur_prio {
                Priority::Urgent | Priority::High => Priority::None,
                other => other,
            };
            let d = match cur_day {
                Some(day) if day > today => Some(day),
                _ => None,
            };
            (p, d)
        }
    };

    if let Some(task) = snapshot.tasks.iter_mut().find(|t| t.id == task_id) {
        task.priority = Some(next_prio);
        task.updated_at = now_ms;
    }
    reschedule_task_to_date(snapshot, task_id, next_date, now_ms)
}
