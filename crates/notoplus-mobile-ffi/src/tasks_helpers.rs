use crate::dto_tasks::{
    AttachmentDto, FilteredTasksViewDto, MatrixViewDto, MobileTaskViewMode, RecurringChildDto,
    RecurringSeriesItemDto, ScheduledAlarmDto, SubtaskDto, TaskCreateInputDto, TaskDetailDto,
    TaskFilterQueryDto, TaskRowDto, TaskUpdatePatchDto,
};
use crate::error::{MobileError, MobileResult};
use crate::runtime::parse_locale;
use chrono::{Datelike, Local, NaiveDate};
use notoplus_domain::filters::{
    apply_task_view_filters_and_sort, filter_tasks_for_view, is_task_overdue,
    project_all_root_tasks, project_color_hex,
};
use notoplus_domain::i18n::strings_for;
use notoplus_domain::models::{
    LocaleMode, ProjectRecord, ReminderMode, RepeatConfig, TaskRecord, TaskViewPrefs,
    TasksFileSnapshot, WidgetViewMode,
};
use notoplus_domain::recurrence::{
    compute_reminder_timestamp, format_repeat_summary, local_hh_mm, local_ms_to_naive_date,
    naive_date_to_local_midnight_ms, normalize_signed_reminder_offset, to_local_date_key,
};
use notoplus_domain::tasks_analytics::collect_recurring_series_snapshot;
use notoplus_domain::tasks_ops::{
    MatrixQuadrant, NewTaskInput, TaskPatch, classify_matrix_quadrant,
    parse_task_description_display, trashed_root_tasks,
};
use std::collections::HashMap;
use std::path::Path;

const DEFAULT_SNOOZE_MINS: i32 = 10;

pub(crate) fn parse_optional_repeat_json(
    raw: Option<String>,
) -> MobileResult<Option<RepeatConfig>> {
    let Some(text) = raw.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    serde_json::from_str::<RepeatConfig>(&text)
        .map(Some)
        .map_err(|err| MobileError::Validation {
            detail: format!("Invalid repeatConfig JSON: {err}"),
        })
}

pub(crate) fn build_new_task_input(dto: TaskCreateInputDto) -> MobileResult<NewTaskInput> {
    let repeat_config = parse_optional_repeat_json(dto.repeat_config_json)?;
    let reminders = if dto.reminders.is_empty() {
        None
    } else {
        Some(
            dto.reminders
                .into_iter()
                .map(crate::dto_tasks::ReminderDto::into_record)
                .collect(),
        )
    };
    Ok(NewTaskInput {
        title: dto.title,
        description: dto.description,
        scheduled_date: dto.scheduled_date_ms,
        due_date: dto.due_date_ms,
        has_time: dto.has_time,
        duration: dto.duration_minutes,
        priority: dto.priority.into(),
        project_id: dto.project_id,
        section_id: dto.section_id,
        tags: dto.tags,
        repeat_config,
        reminders,
        attachments: None,
    })
}

pub(crate) fn build_task_patch(dto: TaskUpdatePatchDto) -> MobileResult<TaskPatch> {
    let scheduled_date = if dto.clear_scheduled_date {
        Some(None)
    } else {
        dto.scheduled_date_ms.map(Some)
    };
    let due_date = if dto.clear_due_date {
        Some(None)
    } else {
        dto.due_date_ms.map(Some)
    };
    let duration = if dto.clear_duration {
        Some(None)
    } else {
        dto.duration_minutes.map(Some)
    };
    let project_id = if dto.clear_project {
        Some(None)
    } else {
        dto.project_id.map(Some)
    };
    let section_id = if dto.clear_section {
        Some(None)
    } else {
        dto.section_id.map(Some)
    };
    let repeat_config = if dto.clear_repeat_config {
        Some(None)
    } else if dto.repeat_config_json.is_some() {
        Some(parse_optional_repeat_json(dto.repeat_config_json)?)
    } else {
        None
    };
    let reminders = dto.reminders.map(|list| {
        if list.is_empty() {
            None
        } else {
            Some(
                list.into_iter()
                    .map(crate::dto_tasks::ReminderDto::into_record)
                    .collect(),
            )
        }
    });
    Ok(TaskPatch {
        title: dto.title,
        description: dto.description.map(Some),
        scheduled_date,
        due_date,
        has_time: dto.has_time,
        duration,
        priority: dto.priority.map(Into::into),
        project_id,
        section_id,
        tags: dto.tags,
        repeat_config,
        reminders,
        attachments: None,
    })
}

#[must_use]
pub(crate) fn build_task_detail_dto(
    snapshot: &TasksFileSnapshot,
    task_id: &str,
    locale: LocaleMode,
    vault_dir: &Path,
) -> Option<TaskDetailDto> {
    let task = snapshot.tasks.iter().find(|t| t.id == task_id)?;
    let mut subtasks: Vec<SubtaskDto> = snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id.as_deref() == Some(task_id))
        .map(|sub| SubtaskDto {
            id: sub.id.clone(),
            parent_id: task_id.to_string(),
            title: sub.title.clone(),
            completed: sub.completed,
            order: sub.order.unwrap_or(0.0),
        })
        .collect();
    subtasks.sort_by(|a, b| a.order.total_cmp(&b.order));
    let repeat_summary = task
        .repeat_config
        .as_ref()
        .map_or_default(|cfg| format_repeat_summary(cfg, locale));
    Some(TaskDetailDto::from_record(
        task,
        subtasks,
        repeat_summary,
        vault_dir,
    ))
}

#[must_use]
pub(crate) fn query_tasks_in_snapshot(
    snap: &TasksFileSnapshot,
    query: TaskFilterQueryDto,
    now: i64,
    vault_dir: &Path,
) -> FilteredTasksViewDto {
    let locale = parse_locale(&query.locale);
    let strings = strings_for(locale);
    let today = Local::now().date_naive();
    let selected_date = local_ms_to_naive_date(if query.selected_date_ms > 0 {
        query.selected_date_ms
    } else {
        now
    });
    let mut prefs = TaskViewPrefs {
        show_completed: query.show_completed,
        sort_by: query.sort_by.into(),
        filter_priorities: query
            .filter_priorities
            .into_iter()
            .map(Into::into)
            .collect(),
        filter_project_ids: query.filter_project_ids,
        filter_tags: query.filter_tags,
        filter_overdue: query.filter_overdue,
        ..TaskViewPrefs::default()
    };
    if let Some(pid) = query.project_id.as_deref().filter(|p| !p.trim().is_empty())
        && query.view_mode != MobileTaskViewMode::Project
        && !prefs.filter_project_ids.iter().any(|x| x == pid)
    {
        prefs.filter_project_ids.push(pid.to_string());
    }
    if let Some(tag) = query.tag_name.filter(|t| !t.trim().is_empty())
        && !prefs
            .filter_tags
            .iter()
            .any(|x| x.eq_ignore_ascii_case(&tag))
    {
        prefs.filter_tags.push(tag);
    }

    let filtered = match query.view_mode {
        MobileTaskViewMode::Upcoming | MobileTaskViewMode::Tag | MobileTaskViewMode::All => {
            project_all_root_tasks(snap, !query.show_completed, today, now, strings)
        }
        MobileTaskViewMode::Timeline
        | MobileTaskViewMode::Inbox
        | MobileTaskViewMode::Overdue
        | MobileTaskViewMode::Project => {
            let view_mode: WidgetViewMode = query.view_mode.into();
            filter_tasks_for_view(
                snap,
                view_mode,
                selected_date,
                query.project_id.as_deref(),
                !query.show_completed,
                today,
                now,
                strings,
            )
        }
    };

    let by_id: HashMap<&str, &notoplus_domain::models::TaskRecord> =
        snap.tasks.iter().map(|t| (t.id.as_str(), t)).collect();
    let active_rows =
        apply_task_view_filters_and_sort(filtered.active, &query.search_query, &prefs);
    let completed_rows =
        apply_task_view_filters_and_sort(filtered.completed, &query.search_query, &prefs);
    let active = active_rows
        .iter()
        .filter(|row| {
            query.view_mode != MobileTaskViewMode::Upcoming
                || (row.sort_time_ms > 0
                    && row.sort_time_ms < i64::MAX
                    && local_ms_to_naive_date(row.sort_time_ms) >= today)
        })
        .map(|r| {
            TaskRowDto::from_projected(r, by_id.get(r.source_task_id.as_str()).copied(), vault_dir)
        })
        .collect();
    let completed = completed_rows
        .iter()
        .filter(|row| {
            query.view_mode != MobileTaskViewMode::Upcoming
                || (row.sort_time_ms > 0
                    && row.sort_time_ms < i64::MAX
                    && local_ms_to_naive_date(row.sort_time_ms) >= today)
        })
        .map(|r| {
            TaskRowDto::from_projected(r, by_id.get(r.source_task_id.as_str()).copied(), vault_dir)
        })
        .collect();
    let trash_count = i32::try_from(trashed_root_tasks(snap).len()).unwrap_or(i32::MAX);
    FilteredTasksViewDto {
        active,
        completed,
        timeline_today_count: filtered.timeline_today_count,
        inbox_count: filtered.inbox_count,
        overdue_count: filtered.overdue_count,
        trash_count,
    }
}

#[must_use]
pub(crate) fn build_recurring_series_item_dto(
    snap: &TasksFileSnapshot,
    head_task: &TaskRecord,
    today: NaiveDate,
    now_ms: i64,
    locale: LocaleMode,
    vault_dir: &Path,
) -> Option<RecurringSeriesItemDto> {
    let head = build_task_detail_dto(snap, &head_task.id, locale, vault_dir)?;
    let series = collect_recurring_series_snapshot(snap, head_task, today, 3);
    let mut children =
        Vec::with_capacity(series.upcoming_dates.len() + series.concrete_occurrences.len());
    for &up_date in &series.upcoming_dates {
        children.push(RecurringChildDto {
            id: format!("virtual:{}:{}", head_task.id, to_local_date_key(up_date)),
            source_task_id: head_task.id.clone(),
            date_ms: naive_date_to_local_midnight_ms(up_date),
            completed: false,
            cancelled: false,
            is_overdue: false,
            is_virtual: true,
            is_current_head: false,
        });
    }
    for occ in &series.concrete_occurrences {
        let occ_ms = occ
            .due_date
            .or(occ.scheduled_date)
            .unwrap_or(occ.created_at);
        children.push(RecurringChildDto {
            id: occ.id.clone(),
            source_task_id: occ.id.clone(),
            date_ms: occ_ms,
            completed: occ.completed,
            cancelled: occ.is_cancelled(),
            is_overdue: is_task_overdue(occ, today, now_ms),
            is_virtual: false,
            is_current_head: occ.id == head_task.id,
        });
    }
    Some(RecurringSeriesItemDto {
        head,
        series_id: series.series_id,
        completed_count: u32::try_from(series.completed_count).unwrap_or(u32::MAX),
        total_spawned_count: u32::try_from(series.total_spawned_count).unwrap_or(u32::MAX),
        end_occurrences: head_task
            .repeat_config
            .as_ref()
            .and_then(|c| c.end_occurrences),
        children,
    })
}

#[must_use]
pub(crate) fn build_trashed_task_rows(
    snap: &TasksFileSnapshot,
    locale: LocaleMode,
    vault_dir: &Path,
) -> Vec<TaskRowDto> {
    let strings = strings_for(locale);
    let projects_by_id: HashMap<&str, &ProjectRecord> =
        snap.projects.iter().map(|p| (p.id.as_str(), p)).collect();
    trashed_root_tasks(snap)
        .into_iter()
        .map(|t| {
            let proj = t
                .project_id
                .as_deref()
                .and_then(|pid| projects_by_id.get(pid).copied());
            let (project_name, project_color) = proj.map_or_else(
                || (strings.inbox.to_string(), "#64748B".to_string()),
                |p| (p.name.clone(), project_color_hex(p)),
            );
            let date_ms = t.due_date.or(t.scheduled_date);
            let date_label = date_ms.map_or_else(String::new, |ms| {
                let d = local_ms_to_naive_date(ms);
                format!("{:02}/{:02}", d.day(), d.month())
            });
            let (time_label, hour_of_day) = if t.has_time.unwrap_or(false)
                && let Some(ms) = date_ms
            {
                let (h, m) = local_hh_mm(ms);
                (format!("{h:02}:{m:02}"), Some(h))
            } else {
                (String::new(), None)
            };
            let has_alarm = t
                .reminders
                .as_ref()
                .is_some_and(|rems| rems.iter().any(|r| r.is_alarm.unwrap_or(false)));
            TaskRowDto {
                id: t.id.clone(),
                source_task_id: t.id.clone(),
                title: t.title.clone(),
                description: t
                    .description
                    .as_deref()
                    .map(parse_task_description_display)
                    .filter(|s| !s.trim().is_empty()),
                completed: t.completed,
                cancelled: t.is_cancelled(),
                is_overdue: false,
                is_virtual: false,
                priority: t.priority.unwrap_or_default().into(),
                time_label,
                hour_of_day,
                date_label,
                project_id: t.project_id.clone(),
                section_id: t.section_id.clone(),
                project_name,
                project_color,
                tags: t.tags.clone().unwrap_or_default(),
                duration_minutes: t.duration,
                subtask_summary: String::new(),
                has_repeat: t.repeat_config.is_some(),
                has_reminder: t.reminders.as_ref().is_some_and(|r| !r.is_empty()),
                has_alarm,
                attachments: t.attachments.as_ref().map_or_else(Vec::new, |list| {
                    list.iter()
                        .map(|att| AttachmentDto::from_record(att, vault_dir))
                        .collect()
                }),
                sort_time_ms: t.deleted_at.unwrap_or(t.updated_at),
                sort_order: t.order.unwrap_or(0.0),
            }
        })
        .collect()
}

#[must_use]
pub(crate) fn build_matrix_view_dto(
    snap: &TasksFileSnapshot,
    today: NaiveDate,
    now_ms: i64,
    locale: LocaleMode,
    vault_dir: &Path,
) -> MatrixViewDto {
    let strings = strings_for(locale);
    let projected = project_all_root_tasks(snap, true, today, now_ms, strings);
    let by_id: HashMap<&str, &TaskRecord> = snap.tasks.iter().map(|t| (t.id.as_str(), t)).collect();
    let mut q1 = Vec::new();
    let mut q2 = Vec::new();
    let mut q3 = Vec::new();
    let mut q4 = Vec::new();
    for row in &projected.active {
        if row.is_virtual() {
            continue;
        }
        let Some(&src) = by_id.get(row.source_task_id.as_str()) else {
            continue;
        };
        let dto = TaskRowDto::from_projected(row, Some(src), vault_dir);
        match classify_matrix_quadrant(src, today) {
            MatrixQuadrant::UrgentImportant => q1.push(dto),
            MatrixQuadrant::NotUrgentImportant => q2.push(dto),
            MatrixQuadrant::UrgentNotImportant => q3.push(dto),
            MatrixQuadrant::NotUrgentNotImportant => q4.push(dto),
        }
    }
    MatrixViewDto {
        urgent_important: q1,
        not_urgent_important: q2,
        urgent_not_important: q3,
        not_urgent_not_important: q4,
    }
}

/// Computes upcoming Android `AlarmManager` schedules within `horizon_hours` from `now_ms`.
#[must_use]
pub(crate) fn compute_upcoming_android_alarms(
    snapshot: &TasksFileSnapshot,
    now_ms: i64,
    horizon_hours: u32,
) -> Vec<ScheduledAlarmDto> {
    let horizon_end = now_ms.saturating_add(i64::from(horizon_hours.max(1)) * 3_600_000);
    let mut out = Vec::new();
    for task in &snapshot.tasks {
        if task.completed || task.is_cancelled() || task.parent_id.is_some() {
            continue;
        }
        let anchor_ms = task.scheduled_date.or(task.due_date);
        let has_time = task.has_time.unwrap_or(false);
        let Some(reminders) = task.reminders.as_ref() else {
            continue;
        };
        for rem in reminders {
            if matches!(rem.status.as_deref(), Some("triggered" | "dismissed")) {
                continue;
            }
            let is_relative = rem.reminder_mode == Some(ReminderMode::Relative)
                || (rem.reminder_mode.is_none() && rem.offset_minutes.is_some());
            let trigger_ms = if let Some(snooze_ms) = rem.snoozed_until.filter(|&ms| ms > now_ms) {
                snooze_ms
            } else if is_relative && let Some(due_ms) = anchor_ms {
                let offset = normalize_signed_reminder_offset(rem, Some(due_ms));
                compute_reminder_timestamp(due_ms, offset, has_time)
            } else if rem.time > 0 {
                rem.time
            } else if let Some(due_ms) = anchor_ms {
                let offset = normalize_signed_reminder_offset(rem, Some(due_ms));
                compute_reminder_timestamp(due_ms, offset, has_time)
            } else {
                continue;
            };
            if trigger_ms < now_ms.saturating_sub(60_000) || trigger_ms > horizon_end {
                continue;
            }
            let snooze = rem
                .snooze_minutes
                .and_then(|v| i32::try_from(v).ok())
                .filter(|&v| v > 0)
                .unwrap_or(DEFAULT_SNOOZE_MINS);
            out.push(ScheduledAlarmDto {
                alarm_id: format!("{}::{}", task.id, rem.id),
                task_id: task.id.clone(),
                reminder_id: rem.id.clone(),
                title: task.title.clone(),
                trigger_at_ms: trigger_ms,
                is_alarm: rem.is_alarm.unwrap_or(false) || rem.constant.unwrap_or(false),
                snooze_minutes: snooze,
                ringtone_uri: rem.ringtone_path.clone(),
            });
        }
    }
    crate::habits_helpers::append_upcoming_habit_android_alarms(
        snapshot,
        now_ms,
        horizon_hours,
        &mut out,
    );
    out.sort_by_key(|a| a.trigger_at_ms);
    out
}

/// Applies direct lockscreen alarm action (`DISMISS`, `SNOOZE`, `COMPLETE`, or `MARK_TRIGGERED`) without JS runtime.
pub(crate) fn apply_alarm_action_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    alarm_id: &str,
    action: &str,
    snooze_minutes: i32,
    now_ms: i64,
) -> bool {
    if let Some(handled) =
        crate::habits_helpers::apply_habit_alarm_action(snapshot, alarm_id, action, now_ms)
    {
        return handled;
    }
    let (task_id, rem_id) = alarm_id
        .split_once("::")
        .map_or((alarm_id, ""), |(tid, rid)| (tid, rid));
    if action.eq_ignore_ascii_case("COMPLETE") {
        let already_done = snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .is_some_and(|t| t.completed);
        if already_done {
            return notoplus_domain::tasks_ops::dismiss_task_alarm_in_snapshot(
                snapshot, task_id, None, now_ms,
            );
        }
        return notoplus_domain::recurrence::toggle_task_completion(snapshot, task_id, now_ms)
            .is_ok();
    }
    let rem_filter = (!rem_id.is_empty()).then_some(rem_id);
    if action.eq_ignore_ascii_case("SNOOZE") {
        return notoplus_domain::tasks_ops::snooze_task_alarm_in_snapshot(
            snapshot,
            task_id,
            rem_filter,
            i64::from(snooze_minutes.max(1)),
            now_ms,
        );
    }
    if action.eq_ignore_ascii_case("DISMISS") {
        return notoplus_domain::tasks_ops::dismiss_task_alarm_in_snapshot(
            snapshot, task_id, rem_filter, now_ms,
        );
    }
    let Some(task) = snapshot.tasks.iter_mut().find(|t| t.id == task_id) else {
        return false;
    };
    let Some(rems) = task.reminders.as_mut() else {
        return false;
    };
    let mut changed = false;
    for rem in rems.iter_mut() {
        if !rem_id.is_empty() && rem.id != rem_id {
            continue;
        }
        rem.snoozed_until = None;
        rem.status = Some("triggered".to_string());
        changed = true;
    }
    if changed {
        snapshot.updated_at = now_ms;
    }
    changed
}
