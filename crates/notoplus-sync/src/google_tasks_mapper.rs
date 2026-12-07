use crate::google_tasks_client::{GoogleTaskMutationPayload, GoogleTaskResource};
use chrono::{DateTime, Datelike, Local, NaiveDate, NaiveDateTime, TimeZone};
use notoplus_domain::models::TaskRecord;
use notoplus_domain::recurrence::naive_date_to_local_midnight_ms;

/// Parses an RFC3339 string to epoch milliseconds, falling back to `fallback_ms`.
#[must_use]
pub fn parse_rfc3339_ms(iso: Option<&str>, fallback_ms: i64) -> i64 {
    iso.and_then(|s| DateTime::parse_from_rfc3339(s.trim()).ok())
        .map_or(fallback_ms, |dt| dt.timestamp_millis())
}

/// Parses either a numeric JSON epoch value or an RFC3339 string into epoch milliseconds.
#[must_use]
pub fn parse_remote_updated_value(val: Option<&serde_json::Value>) -> i64 {
    let Some(v) = val else {
        return 0;
    };
    if let Some(n) = v.as_i64() {
        return n;
    }
    if let Some(s) = v.as_str() {
        return parse_rfc3339_ms(Some(s), 0);
    }
    0
}

/// Extracts the leading `YYYY-MM-DD` date prefix from a Google Tasks `due` field without UTC timezone shift.
#[must_use]
pub fn extract_iso_naive_date(due_iso: Option<&str>) -> Option<NaiveDate> {
    let raw = due_iso?.trim();
    let date_part = raw.get(..10)?;
    NaiveDate::parse_from_str(date_part, "%Y-%m-%d").ok()
}

#[must_use]
pub fn normalize_remote_due_key(due_iso: Option<&str>) -> Option<String> {
    let date = extract_iso_naive_date(due_iso)?;
    Some(format!(
        "{:04}-{:02}-{:02}T00:00:00.000Z",
        date.year(),
        date.month(),
        date.day()
    ))
}

#[must_use]
pub fn format_local_date_to_google_due(
    scheduled_date: Option<i64>,
    due_date: Option<i64>,
) -> Option<String> {
    let ts = scheduled_date.or(due_date)?;
    let dt = Local.timestamp_millis_opt(ts).single()?;
    let d = dt.date_naive();
    Some(format!(
        "{:04}-{:02}-{:02}T00:00:00.000Z",
        d.year(),
        d.month(),
        d.day()
    ))
}

/// Maps Google Tasks' date-only `due` ISO string to a local timestamp while preserving local `HH:MM:SS`
/// when the local task already has `has_time == true`.
#[must_use]
pub fn parse_google_due_to_local_schedule(
    due_iso: Option<&str>,
    existing_local_ts: Option<i64>,
    has_existing_time: bool,
) -> (Option<i64>, bool) {
    let Some(date) = extract_iso_naive_date(due_iso) else {
        return (None, false);
    };
    if has_existing_time
        && let Some(prev_ts) = existing_local_ts
        && let Some(prev_dt) = Local.timestamp_millis_opt(prev_ts).single()
    {
        let combined = NaiveDateTime::new(date, prev_dt.time());
        let resolved = combined.and_local_timezone(Local).earliest().map_or_else(
            || naive_date_to_local_midnight_ms(date),
            |dt| dt.timestamp_millis(),
        );
        return (Some(resolved), true);
    }
    (Some(naive_date_to_local_midnight_ms(date)), false)
}

#[must_use]
pub fn build_google_task_payload_from_local(task: &TaskRecord) -> GoogleTaskMutationPayload {
    let trimmed = task.title.trim();
    let clean_title = if trimmed.is_empty() {
        "(Untitled)".to_string()
    } else {
        trimmed.to_string()
    };
    let completed = if task.completed {
        let done_ms = task.completed_at.unwrap_or(task.updated_at);
        let iso = DateTime::from_timestamp_millis(done_ms).map(|dt| dt.to_rfc3339());
        Some(iso)
    } else {
        Some(None)
    };
    let due_val = format_local_date_to_google_due(task.scheduled_date, task.due_date);
    GoogleTaskMutationPayload {
        title: Some(clean_title),
        notes: Some(task.description.clone().unwrap_or_default()),
        status: Some(
            if task.completed {
                "completed"
            } else {
                "needsAction"
            }
            .to_string(),
        ),
        due: Some(due_val),
        completed,
    }
}

#[must_use]
pub fn has_semantic_diff_between_local_and_remote(
    local: &TaskRecord,
    remote: &GoogleTaskResource,
) -> bool {
    let local_title = if local.title.trim().is_empty() {
        "(Untitled)"
    } else {
        local.title.trim()
    };
    let remote_title = if remote.title.trim().is_empty() {
        "(Untitled)"
    } else {
        remote.title.trim()
    };
    if local_title != remote_title {
        return true;
    }
    let local_notes = local.description.as_deref().unwrap_or("");
    let remote_notes = remote.notes.as_deref().unwrap_or("");
    if local_notes != remote_notes {
        return true;
    }
    let remote_completed = remote.status == "completed";
    if local.completed != remote_completed {
        return true;
    }
    let local_due = format_local_date_to_google_due(local.scheduled_date, local.due_date);
    let remote_due = normalize_remote_due_key(remote.due.as_deref());
    local_due != remote_due
}

#[must_use]
pub fn build_task_semantic_fingerprint(
    title: &str,
    notes: Option<&str>,
    due_key: Option<&str>,
    is_completed: bool,
) -> String {
    let clean_title = title.trim().to_lowercase();
    let clean_notes = notes.unwrap_or("").trim().to_lowercase();
    let due_str = due_key.unwrap_or("");
    let flag = if is_completed { "1" } else { "0" };
    format!("{clean_title}|{clean_notes}|{due_str}|{flag}")
}

#[must_use]
pub fn map_remote_fields_to_local_task(
    local_task: &TaskRecord,
    remote_task: &GoogleTaskResource,
    list_id: &str,
    target_project_id: Option<&str>,
    remote_updated_ms: i64,
    now_ms: i64,
) -> TaskRecord {
    let is_completed = remote_task.status == "completed";
    let completed_at = if is_completed {
        Some(parse_rfc3339_ms(
            remote_task.completed.as_deref(),
            local_task.completed_at.unwrap_or(remote_updated_ms),
        ))
    } else {
        None
    };
    let (sched_ms, has_time) = parse_google_due_to_local_schedule(
        remote_task.due.as_deref(),
        local_task.scheduled_date.or(local_task.due_date),
        local_task.has_time.unwrap_or(false),
    );
    let mut updated = local_task.clone();
    if !remote_task.title.trim().is_empty() {
        updated.title.clone_from(&remote_task.title);
    }
    updated.description = remote_task.notes.clone().filter(|s| !s.is_empty());
    updated.completed = is_completed;
    updated.completed_at = completed_at;
    updated.scheduled_date = sched_ms;
    updated.due_date = local_task.due_date.and(sched_ms);
    updated.has_time = Some(has_time);
    updated.project_id = target_project_id.map(ToString::to_string);
    updated.updated_at = remote_updated_ms.max(now_ms);
    updated.google_task_id = Some(remote_task.id.clone());
    updated.google_task_list_id = Some(list_id.to_string());
    updated.google_remote_updated_at = Some(serde_json::json!(remote_updated_ms));
    updated.google_etag.clone_from(&remote_task.etag);
    updated
}

#[must_use]
pub fn find_matching_unlinked_local_task<'a, S: std::hash::BuildHasher>(
    tasks: impl Iterator<Item = &'a TaskRecord>,
    remote_task: &GoogleTaskResource,
    target_project_id: Option<&str>,
    is_completed: bool,
    adopted_ids: &std::collections::HashSet<String, S>,
) -> Option<TaskRecord> {
    let remote_title = remote_task.title.trim().to_lowercase();
    if remote_title.is_empty() {
        return None;
    }
    let remote_due = normalize_remote_due_key(remote_task.due.as_deref());
    let mut candidates: Vec<&TaskRecord> = tasks
        .filter(|t| {
            t.google_task_id.is_none()
                && !t.is_virtual_occurrence()
                && !t.is_cancelled()
                && !adopted_ids.contains(&t.id)
                && t.project_id.as_deref() == target_project_id
                && t.title.trim().to_lowercase() == remote_title
                && format_local_date_to_google_due(t.scheduled_date, t.due_date) == remote_due
        })
        .collect();

    candidates.sort_by(|a, b| {
        let a_match = u8::from(a.completed == is_completed);
        let b_match = u8::from(b.completed == is_completed);
        b_match
            .cmp(&a_match)
            .then_with(|| a.created_at.cmp(&b.created_at))
            .then_with(|| a.id.cmp(&b.id))
    });
    candidates.first().map(|t| (*t).clone())
}
