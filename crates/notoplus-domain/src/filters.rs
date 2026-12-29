use crate::i18n::WidgetStrings;
use crate::lunar::format_lunar_badge;
use crate::models::{
    AttachmentRecord, Priority, ProjectRecord, TaskRecord, TaskSortOption, TaskViewPrefs,
    TasksFileSnapshot, WidgetViewMode,
};
use crate::recurrence::{
    get_occurrences_between, has_explicit_time, local_hh_mm, local_ms_to_naive_date,
    naive_date_to_local_midnight_ms,
};
use crate::tasks_ops::parse_task_description_display;
use chrono::{Datelike, Days, NaiveDate, Weekday};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Calendar cell flags encode orthogonal today/selected/current-month/tasks UI states"
)]
pub struct WeekDayCell {
    pub date: NaiveDate,
    pub weekday_label: &'static str,
    pub solar_day: i32,
    pub lunar_label: String,
    pub is_today: bool,
    pub is_selected: bool,
    pub is_current_month: bool,
    pub has_tasks: bool,
    pub task_count: i32,
    pub virtual_count: i32,
}

impl WeekDayCell {
    #[must_use]
    pub const fn has_virtual_recurring(&self) -> bool {
        self.virtual_count > 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowOrigin {
    Concrete { is_overdue: bool },
    Virtual,
}

#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Projected task row carries orthogonal completion, repeat, reminder, and alarm UI flags"
)]
pub struct ProjectedTaskRow {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub completed: bool,
    pub origin: RowOrigin,
    pub source_task_id: String,
    pub priority: Priority,
    pub time_label: String,
    pub hour_of_day: Option<u32>,
    pub date_label: String,
    pub project_id: Option<String>,
    pub project_name: String,
    pub project_color: String,
    pub tags: Vec<String>,
    pub duration_minutes: Option<i64>,
    pub subtask_summary: String,
    pub has_repeat: bool,
    pub has_reminder: bool,
    pub has_alarm: bool,
    pub attachments: Vec<AttachmentRecord>,
    pub sort_time_ms: i64,
    pub sort_order: f64,
    pub created_at: i64,
}

impl ProjectedTaskRow {
    #[must_use]
    pub const fn is_virtual(&self) -> bool {
        matches!(self.origin, RowOrigin::Virtual)
    }

    #[must_use]
    pub const fn is_overdue(&self) -> bool {
        matches!(self.origin, RowOrigin::Concrete { is_overdue: true })
    }
}

pub struct FilteredTasksView {
    pub active: Vec<ProjectedTaskRow>,
    pub completed: Vec<ProjectedTaskRow>,
    pub timeline_today_count: i32,
    pub inbox_count: i32,
    pub overdue_count: i32,
}

#[must_use]
pub fn is_task_overdue(task: &TaskRecord, today: NaiveDate, now_ms: i64) -> bool {
    if task.completed || task.is_cancelled() || task.is_trashed() || task.parent_id.is_some() {
        return false;
    }
    let Some(effective_ms) = task.due_date.or(task.scheduled_date) else {
        return false;
    };
    if has_explicit_time(effective_ms) {
        effective_ms < now_ms
    } else {
        local_ms_to_naive_date(effective_ms) < today
    }
}

#[must_use]
pub fn monday_of_week(date: NaiveDate) -> NaiveDate {
    let offset = u64::from(date.weekday().num_days_from_monday());
    date - Days::new(offset)
}

const fn weekday_short_label(wd: Weekday, strings: &WidgetStrings) -> &'static str {
    match wd {
        Weekday::Mon => strings.weekday_mon,
        Weekday::Tue => strings.weekday_tue,
        Weekday::Wed => strings.weekday_wed,
        Weekday::Thu => strings.weekday_thu,
        Weekday::Fri => strings.weekday_fri,
        Weekday::Sat => strings.weekday_sat,
        Weekday::Sun => strings.weekday_sun,
    }
}

#[must_use]
pub fn active_projects(snapshot: &TasksFileSnapshot) -> Vec<ProjectRecord> {
    let mut list: Vec<ProjectRecord> = snapshot
        .projects
        .iter()
        .filter(|p| p.status.as_deref() != Some("archived"))
        .cloned()
        .collect();
    list.sort_by(|a, b| {
        a.order
            .unwrap_or(f64::INFINITY)
            .total_cmp(&b.order.unwrap_or(f64::INFINITY))
            .then_with(|| a.name.cmp(&b.name))
    });
    list
}

pub fn task_appears_on_date(task: &TaskRecord, target_date: NaiveDate) -> bool {
    let sched_date = task.scheduled_date.map(local_ms_to_naive_date);
    let due_date = task.due_date.map(local_ms_to_naive_date);
    match (sched_date, due_date) {
        (Some(s), Some(d)) if d >= s => target_date >= s && target_date <= d,
        (Some(s), Some(d)) => target_date == d || target_date == s,
        (Some(s), None) => target_date == s,
        (None, Some(d)) => target_date == d,
        (None, None) => false,
    }
}

#[must_use]
pub fn collect_virtual_recurring_matches(
    root_tasks: &[&TaskRecord],
    start_date: NaiveDate,
    end_date: NaiveDate,
    today: NaiveDate,
) -> HashMap<NaiveDate, Vec<String>> {
    let mut concrete_keys: HashSet<String> = HashSet::new();
    for task in root_tasks {
        if let Some(series) = task.series_id.as_deref()
            && let Some(date_ms) = task.due_date.or(task.scheduled_date)
        {
            let dk = local_ms_to_naive_date(date_ms);
            concrete_keys.insert(format!("{series}:{}", dk.format("%Y-%m-%d")));
        }
    }

    let mut per_day: HashMap<NaiveDate, Vec<String>> = HashMap::new();
    let search_start = start_date.max(today);
    if end_date < search_start {
        return per_day;
    }

    for task in root_tasks {
        if task.completed || task.next_occurrence_id.is_some() {
            continue;
        }
        let (Some(cfg), Some(anchor_ms)) =
            (&task.repeat_config, task.due_date.or(task.scheduled_date))
        else {
            continue;
        };
        let anchor_date = local_ms_to_naive_date(anchor_ms);
        let series_id = task.series_id.as_deref().unwrap_or(task.id.as_str());
        for occ_date in get_occurrences_between(cfg, anchor_ms, search_start, end_date) {
            if occ_date <= anchor_date {
                continue;
            }
            let key = format!("{series_id}:{}", occ_date.format("%Y-%m-%d"));
            if !concrete_keys.contains(&key) {
                per_day.entry(occ_date).or_default().push(task.id.clone());
            }
        }
    }
    per_day
}

#[must_use]
pub fn build_week_strip(
    snapshot: &TasksFileSnapshot,
    selected_date: NaiveDate,
    today: NaiveDate,
    strings: &WidgetStrings,
) -> Vec<WeekDayCell> {
    let week_start = monday_of_week(selected_date);
    let week_end = week_start + Days::new(6);
    let root_tasks: Vec<&TaskRecord> = snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id.is_none() && !t.is_cancelled() && !t.is_trashed())
        .collect();
    let virtual_map = collect_virtual_recurring_matches(&root_tasks, week_start, week_end, today);

    (0..7_u64)
        .map(|offset| {
            let date = week_start + Days::new(offset);
            let concrete_count = root_tasks
                .iter()
                .filter(|t| !t.completed && task_appears_on_date(t, date))
                .count();
            let virtual_count = virtual_map.get(&date).map_or(0, Vec::len);
            let total_count = i32::try_from(concrete_count + virtual_count).unwrap_or(99);
            WeekDayCell {
                date,
                weekday_label: weekday_short_label(date.weekday(), strings),
                solar_day: i32::try_from(date.day()).unwrap_or(1),
                lunar_label: format_lunar_badge(date),
                is_today: date == today,
                is_selected: date == selected_date,
                is_current_month: date.month() == selected_date.month()
                    && date.year() == selected_date.year(),
                has_tasks: total_count > 0,
                task_count: total_count,
                virtual_count: i32::try_from(virtual_count).unwrap_or(99),
            }
        })
        .collect()
}

#[must_use]
pub fn project_color_hex(project: &ProjectRecord) -> String {
    if let Some(hex) = &project.color
        && hex.starts_with('#')
    {
        return hex.clone();
    }
    match project.color_class.as_str() {
        c if c.contains("red") => "#ef4444",
        c if c.contains("orange") => "#f97316",
        c if c.contains("amber") || c.contains("yellow") => "#f59e0b",
        c if c.contains("emerald") || c.contains("green") => "#10b981",
        c if c.contains("teal") || c.contains("cyan") => "#06b6d4",
        c if c.contains("indigo") => "#6366f1",
        c if c.contains("purple") || c.contains("violet") => "#8b5cf6",
        c if c.contains("pink") || c.contains("rose") => "#ec4899",
        _ => "#3b82f6",
    }
    .to_string()
}

fn format_date_badge(ms: i64, today: NaiveDate, strings: &WidgetStrings) -> String {
    let date = local_ms_to_naive_date(ms);
    if date == today {
        return strings.today.to_string();
    }
    if date == today + Days::new(1) {
        return strings.tomorrow.to_string();
    }
    date.format("%d/%m").to_string()
}

fn build_subtask_counts(tasks: &[TaskRecord]) -> HashMap<String, (usize, usize)> {
    let mut map: HashMap<String, (usize, usize)> = HashMap::new();
    for task in tasks {
        if task.is_cancelled() || task.is_trashed() {
            continue;
        }
        if let Some(pid) = &task.parent_id {
            let entry = map.entry(pid.clone()).or_insert((0, 0));
            entry.1 += 1;
            if task.completed {
                entry.0 += 1;
            }
        }
    }
    map
}

struct ProjectRowContext<'a> {
    projects_by_id: &'a HashMap<&'a str, &'a ProjectRecord>,
    subtask_counts: &'a HashMap<String, (usize, usize)>,
    today: NaiveDate,
    now_ms: i64,
    strings: &'a WidgetStrings,
}

fn resolve_row_clock_for_day(
    task: &TaskRecord,
    is_virtual: bool,
    timeline_date: Option<NaiveDate>,
) -> (String, Option<u32>, Option<i64>) {
    let effective_ms = task.due_date.or(task.scheduled_date);
    let has_clock = task.has_time.unwrap_or(false) || effective_ms.is_some_and(has_explicit_time);
    let day_clock_ms = match (
        is_virtual,
        timeline_date,
        task.scheduled_date,
        task.due_date,
    ) {
        (false, Some(view_day), Some(sched), Some(due)) => {
            let start_day = local_ms_to_naive_date(sched);
            let end_day = local_ms_to_naive_date(due);
            if end_day > start_day {
                if view_day == start_day {
                    Some(sched)
                } else if view_day == end_day {
                    Some(due)
                } else {
                    None
                }
            } else {
                effective_ms
            }
        }
        _ => effective_ms,
    };
    let (time_label, hour_of_day) = match day_clock_ms {
        Some(ms) if has_clock => {
            let (h, m) = local_hh_mm(ms);
            (format!("{h:02}:{m:02}"), Some(h))
        }
        _ => (String::new(), None),
    };
    (time_label, hour_of_day, effective_ms)
}

fn to_projected_row(
    task: &TaskRecord,
    is_virtual: bool,
    override_date: Option<NaiveDate>,
    timeline_date: Option<NaiveDate>,
    ctx: &ProjectRowContext<'_>,
) -> ProjectedTaskRow {
    let (time_label, hour_of_day, effective_ms) =
        resolve_row_clock_for_day(task, is_virtual, timeline_date);
    let date_label = match (override_date, effective_ms) {
        (Some(d), _) => {
            format_date_badge(naive_date_to_local_midnight_ms(d), ctx.today, ctx.strings)
        }
        (None, Some(ms)) => match (task.scheduled_date, task.due_date) {
            (Some(sched), Some(due))
                if local_ms_to_naive_date(due) > local_ms_to_naive_date(sched) =>
            {
                let start_s = format_date_badge(sched, ctx.today, ctx.strings);
                let end_s = format_date_badge(due, ctx.today, ctx.strings);
                format!("{start_s} → {end_s}")
            }
            _ => format_date_badge(ms, ctx.today, ctx.strings),
        },
        (None, None) => String::new(),
    };
    let (project_name, project_color) = task
        .project_id
        .as_deref()
        .and_then(|pid| ctx.projects_by_id.get(pid))
        .map_or_else(
            || (String::new(), String::new()),
            |proj| (proj.name.clone(), project_color_hex(proj)),
        );
    let subtask_summary = ctx
        .subtask_counts
        .get(&task.id)
        .filter(|(_, total)| *total > 0)
        .map_or_else(String::new, |(done, total)| format!("{done}/{total}"));

    let sort_time_ms = override_date.map_or_else(
        || effective_ms.unwrap_or(i64::MAX),
        naive_date_to_local_midnight_ms,
    );

    let clean_desc = task
        .description
        .as_deref()
        .map(parse_task_description_display)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    ProjectedTaskRow {
        id: if let Some(d) = override_date {
            format!("virtual:{}:{}", task.id, d.format("%Y-%m-%d"))
        } else {
            task.id.clone()
        },
        title: task.title.clone(),
        description: clean_desc,
        completed: task.completed,
        origin: if is_virtual {
            RowOrigin::Virtual
        } else {
            RowOrigin::Concrete {
                is_overdue: is_task_overdue(task, ctx.today, ctx.now_ms),
            }
        },
        source_task_id: task.id.clone(),
        priority: task.priority.unwrap_or(Priority::None),
        time_label,
        hour_of_day,
        date_label,
        project_id: task.project_id.clone(),
        project_name,
        project_color,
        tags: task.tags.clone().unwrap_or_default(),
        duration_minutes: task.duration,
        subtask_summary,
        has_repeat: task.repeat_config.is_some(),
        has_reminder: task.reminders.as_ref().is_some_and(|r| !r.is_empty()),
        has_alarm: task
            .reminders
            .as_ref()
            .is_some_and(|r| r.iter().any(|rem| rem.is_alarm.unwrap_or(false))),
        attachments: task.attachments.clone().unwrap_or_default(),
        sort_time_ms,
        sort_order: task.order.unwrap_or(f64::INFINITY),
        created_at: task.created_at,
    }
}

fn sort_projected_rows(rows: &mut [ProjectedTaskRow]) {
    rows.sort_by(|a, b| {
        a.sort_time_ms
            .cmp(&b.sort_time_ms)
            .then_with(|| b.priority.weight().cmp(&a.priority.weight()))
            .then_with(|| a.sort_order.total_cmp(&b.sort_order))
            .then_with(|| b.created_at.cmp(&a.created_at))
    });
}

fn task_matches_view_mode(
    task: &TaskRecord,
    mode: WidgetViewMode,
    selected_date: NaiveDate,
    selected_project_id: Option<&str>,
    today: NaiveDate,
    now_ms: i64,
) -> bool {
    match mode {
        WidgetViewMode::Timeline => task_appears_on_date(task, selected_date),
        WidgetViewMode::Inbox => task.due_date.is_none() && task.scheduled_date.is_none(),
        WidgetViewMode::Overdue => is_task_overdue(task, today, now_ms),
        WidgetViewMode::Project => {
            selected_project_id.is_some() && task.project_id.as_deref() == selected_project_id
        }
        WidgetViewMode::Habits => false,
    }
}

fn append_virtual_rows_for_date(
    root_tasks: &[&TaskRecord],
    selected_date: NaiveDate,
    ctx: &ProjectRowContext<'_>,
    active: &mut Vec<ProjectedTaskRow>,
) {
    let virtual_map =
        collect_virtual_recurring_matches(root_tasks, selected_date, selected_date, ctx.today);
    let Some(virtual_ids) = virtual_map.get(&selected_date) else {
        return;
    };
    for vid in virtual_ids {
        if let Some(source) = root_tasks.iter().find(|t| &t.id == vid) {
            active.push(to_projected_row(
                source,
                true,
                Some(selected_date),
                Some(selected_date),
                ctx,
            ));
        }
    }
}

#[must_use]
pub fn filter_tasks_for_view(
    snapshot: &TasksFileSnapshot,
    mode: WidgetViewMode,
    selected_date: NaiveDate,
    selected_project_id: Option<&str>,
    hide_completed: bool,
    today: NaiveDate,
    now_ms: i64,
    strings: &WidgetStrings,
) -> FilteredTasksView {
    let projects_by_id: HashMap<&str, &ProjectRecord> = snapshot
        .projects
        .iter()
        .map(|p| (p.id.as_str(), p))
        .collect();
    let subtask_counts = build_subtask_counts(&snapshot.tasks);
    let root_tasks: Vec<&TaskRecord> = snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id.is_none() && !t.is_cancelled() && !t.is_trashed())
        .collect();

    let timeline_today_count = i32::try_from(
        root_tasks
            .iter()
            .filter(|t| !t.completed && task_appears_on_date(t, today))
            .count(),
    )
    .unwrap_or(99);
    let inbox_count = i32::try_from(
        root_tasks
            .iter()
            .filter(|t| !t.completed && t.due_date.is_none() && t.scheduled_date.is_none())
            .count(),
    )
    .unwrap_or(99);
    let overdue_count = i32::try_from(
        root_tasks
            .iter()
            .filter(|t| is_task_overdue(t, today, now_ms))
            .count(),
    )
    .unwrap_or(99);

    let row_ctx = ProjectRowContext {
        projects_by_id: &projects_by_id,
        subtask_counts: &subtask_counts,
        today,
        now_ms,
        strings,
    };
    let timeline_date = (mode == WidgetViewMode::Timeline).then_some(selected_date);

    let mut active = Vec::new();
    let mut completed = Vec::new();

    for task in &root_tasks {
        if !task_matches_view_mode(
            task,
            mode,
            selected_date,
            selected_project_id,
            today,
            now_ms,
        ) || (task.completed && hide_completed)
        {
            continue;
        }
        let row = to_projected_row(task, false, None, timeline_date, &row_ctx);
        if task.completed {
            completed.push(row);
        } else {
            active.push(row);
        }
    }

    if mode == WidgetViewMode::Timeline {
        append_virtual_rows_for_date(&root_tasks, selected_date, &row_ctx, &mut active);
    }

    sort_projected_rows(&mut active);
    sort_projected_rows(&mut completed);

    FilteredTasksView {
        active,
        completed,
        timeline_today_count,
        inbox_count,
        overdue_count,
    }
}

/// Projects all non-cancelled root tasks across every date/inbox/project (used for global search, tag views, and upcoming lists).
#[must_use]
pub fn project_all_root_tasks(
    snapshot: &TasksFileSnapshot,
    hide_completed: bool,
    today: NaiveDate,
    now_ms: i64,
    strings: &WidgetStrings,
) -> FilteredTasksView {
    let projects_by_id: HashMap<&str, &ProjectRecord> = snapshot
        .projects
        .iter()
        .map(|p| (p.id.as_str(), p))
        .collect();
    let subtask_counts = build_subtask_counts(&snapshot.tasks);
    let root_tasks: Vec<&TaskRecord> = snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id.is_none() && !t.is_cancelled() && !t.is_trashed())
        .collect();

    let timeline_today_count = i32::try_from(
        root_tasks
            .iter()
            .filter(|t| !t.completed && task_appears_on_date(t, today))
            .count(),
    )
    .unwrap_or(99);
    let inbox_count = i32::try_from(
        root_tasks
            .iter()
            .filter(|t| !t.completed && t.due_date.is_none() && t.scheduled_date.is_none())
            .count(),
    )
    .unwrap_or(99);
    let overdue_count = i32::try_from(
        root_tasks
            .iter()
            .filter(|t| is_task_overdue(t, today, now_ms))
            .count(),
    )
    .unwrap_or(99);

    let row_ctx = ProjectRowContext {
        projects_by_id: &projects_by_id,
        subtask_counts: &subtask_counts,
        today,
        now_ms,
        strings,
    };

    let mut active = Vec::new();
    let mut completed = Vec::new();
    for task in &root_tasks {
        if task.completed && hide_completed {
            continue;
        }
        let row = to_projected_row(task, false, None, None, &row_ctx);
        if task.completed {
            completed.push(row);
        } else {
            active.push(row);
        }
    }
    sort_projected_rows(&mut active);
    sort_projected_rows(&mut completed);
    FilteredTasksView {
        active,
        completed,
        timeline_today_count,
        inbox_count,
        overdue_count,
    }
}

/// Applies Toolbar metadata filters (search, priority, projects, tags, overdue) and 7 sort modes.
#[must_use]
pub fn apply_task_view_filters_and_sort(
    rows: Vec<ProjectedTaskRow>,
    query: &str,
    prefs: &TaskViewPrefs,
) -> Vec<ProjectedTaskRow> {
    let q = query.trim().to_lowercase();
    let mut filtered: Vec<ProjectedTaskRow> = rows
        .into_iter()
        .filter(|row| {
            if !q.is_empty()
                && !row.title.to_lowercase().contains(&q)
                && !row
                    .description
                    .as_deref()
                    .is_some_and(|d| d.to_lowercase().contains(&q))
            {
                return false;
            }
            if prefs.filter_overdue && !row.is_overdue() {
                return false;
            }
            if !prefs.filter_priorities.is_empty()
                && !prefs.filter_priorities.contains(&row.priority)
            {
                return false;
            }
            if !prefs.filter_project_ids.is_empty()
                && !row
                    .project_id
                    .as_ref()
                    .is_some_and(|pid| prefs.filter_project_ids.contains(pid))
            {
                return false;
            }
            if !prefs.filter_tags.is_empty() {
                let has_match = prefs.filter_tags.iter().any(|ft| {
                    let clean_ft = ft.trim().trim_start_matches('#').to_lowercase();
                    row.tags
                        .iter()
                        .any(|rt| rt.trim().trim_start_matches('#').to_lowercase() == clean_ft)
                });
                if !has_match {
                    return false;
                }
            }
            true
        })
        .collect();

    match prefs.sort_by {
        TaskSortOption::Default => filtered.sort_by(|a, b| {
            a.sort_order
                .total_cmp(&b.sort_order)
                .then_with(|| a.sort_time_ms.cmp(&b.sort_time_ms))
                .then_with(|| b.priority.weight().cmp(&a.priority.weight()))
                .then_with(|| b.created_at.cmp(&a.created_at))
        }),
        TaskSortOption::TimeAsc => filtered.sort_by(|a, b| {
            a.sort_time_ms
                .cmp(&b.sort_time_ms)
                .then_with(|| a.sort_order.total_cmp(&b.sort_order))
        }),
        TaskSortOption::TimeDesc => filtered.sort_by(|a, b| {
            b.sort_time_ms
                .cmp(&a.sort_time_ms)
                .then_with(|| a.sort_order.total_cmp(&b.sort_order))
        }),
        TaskSortOption::NameAsc => {
            filtered.sort_by_key(|a| a.title.to_lowercase());
        }
        TaskSortOption::NameDesc => {
            filtered.sort_by_key(|a| std::cmp::Reverse(a.title.to_lowercase()));
        }
        TaskSortOption::PriorityDesc => filtered.sort_by(|a, b| {
            b.priority
                .weight()
                .cmp(&a.priority.weight())
                .then_with(|| a.sort_time_ms.cmp(&b.sort_time_ms))
        }),
        TaskSortOption::PriorityAsc => filtered.sort_by(|a, b| {
            a.priority
                .weight()
                .cmp(&b.priority.weight())
                .then_with(|| a.sort_time_ms.cmp(&b.sort_time_ms))
        }),
    }
    filtered
}

/// Resolves a persisted tag hex color case-insensitively from `snapshot.tags`.
#[must_use]
pub fn find_tag_color_hex<'a>(snapshot: &'a TasksFileSnapshot, tag_name: &str) -> Option<&'a str> {
    let clean = tag_name.trim().trim_start_matches('#').to_lowercase();
    snapshot
        .tags
        .iter()
        .find(|t| t.name.trim().trim_start_matches('#').to_lowercase() == clean)
        .map(|t| t.color.as_str())
        .filter(|c| c.starts_with('#'))
}
