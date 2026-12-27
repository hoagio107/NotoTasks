use crate::filters::{
    WeekDayCell, collect_virtual_recurring_matches, is_task_overdue, monday_of_week,
    task_appears_on_date,
};
use crate::i18n::WidgetStrings;
use crate::lunar::format_lunar_badge;
use crate::models::{Priority, TaskRecord, TasksFileSnapshot};
use crate::recurrence::{
    get_occurrences_between, is_recurring_series_ended, local_ms_to_naive_date,
};
use chrono::{Datelike, Days, Local, NaiveDate, Weekday};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Default)]
pub struct RecurringOverview {
    pub active: Vec<TaskRecord>,
    pub ended: Vec<TaskRecord>,
}

/// Full parent-to-child occurrence snapshot for a recurring series.
#[derive(Debug, Clone)]
pub struct RecurringSeriesSnapshot {
    pub series_id: String,
    /// Concrete spawned occurrences sharing this series, sorted newest date first.
    pub concrete_occurrences: Vec<TaskRecord>,
    /// Upcoming virtual dates after the current head occurrence.
    pub upcoming_dates: Vec<NaiveDate>,
    pub completed_count: usize,
    pub total_spawned_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TagSortOrder {
    #[default]
    NameAsc,
    NameDesc,
    CountDesc,
    CountAsc,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagSummaryRow {
    pub id: Option<String>,
    pub name: String,
    pub color: String,
    pub task_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BoardSortOrder {
    #[default]
    PriorityDesc,
    PriorityAsc,
    TimeAsc,
    NameAsc,
}

#[derive(Debug, Clone)]
pub struct KanbanColumnGroup {
    pub priority: Priority,
    pub tasks: Vec<TaskRecord>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatisticsRange {
    #[default]
    Days7,
    Days30,
    ThisMonth,
    ThisYear,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatisticsBucket {
    pub label: String,
    pub completed: usize,
    pub created: usize,
    pub overdue: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectStatRow {
    pub project_name: String,
    pub total: usize,
    pub completed: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriorityStatRow {
    pub priority: Priority,
    pub count: usize,
}

#[derive(Debug, Clone, Default)]
pub struct TaskStatisticsSummary {
    pub total_tasks: usize,
    pub completed_tasks: usize,
    pub active_tasks: usize,
    pub overdue_tasks: usize,
    pub completion_rate_pct: u32,
    pub buckets: Vec<StatisticsBucket>,
    pub by_priority: Vec<PriorityStatRow>,
    pub by_project: Vec<ProjectStatRow>,
}

/// Splits non-cancelled root recurring tasks into active vs ended series.
#[must_use]
pub fn partition_recurring_tasks(snapshot: &TasksFileSnapshot) -> RecurringOverview {
    let today = Local::now().date_naive();
    let mut overview = RecurringOverview::default();
    for task in &snapshot.tasks {
        if task.parent_id.is_some()
            || task.is_cancelled()
            || task.is_trashed()
            || task.is_virtual_occurrence()
            || task.repeat_config.is_none()
            || task.next_occurrence_id.is_some()
        {
            continue;
        }
        if task.completed || is_recurring_series_ended(task, today) {
            overview.ended.push(task.clone());
        } else {
            overview.active.push(task.clone());
        }
    }
    overview.active.sort_by(|a, b| {
        a.scheduled_date
            .unwrap_or(i64::MAX)
            .cmp(&b.scheduled_date.unwrap_or(i64::MAX))
            .then_with(|| a.title.cmp(&b.title))
    });
    overview
        .ended
        .sort_by_key(|a| std::cmp::Reverse(a.updated_at));
    overview
}

/// Collects all concrete spawned occurrences belonging to `head_task`'s recurring series
/// along with up to `max_upcoming` future virtual dates for the series tree UI.
#[must_use]
pub fn collect_recurring_series_snapshot(
    snapshot: &TasksFileSnapshot,
    head_task: &TaskRecord,
    today: NaiveDate,
    max_upcoming: usize,
) -> RecurringSeriesSnapshot {
    let series_id = head_task
        .series_id
        .as_deref()
        .unwrap_or(head_task.id.as_str())
        .to_string();

    let mut concrete_occurrences: Vec<TaskRecord> = snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.is_trashed()
                && !t.is_virtual_occurrence()
                && (t.id == head_task.id
                    || t.id == series_id
                    || t.series_id.as_deref() == Some(series_id.as_str()))
        })
        .cloned()
        .collect();

    concrete_occurrences.sort_by(|a, b| {
        let a_ts = a.due_date.or(a.scheduled_date).unwrap_or(a.created_at);
        let b_ts = b.due_date.or(b.scheduled_date).unwrap_or(b.created_at);
        b_ts.cmp(&a_ts)
            .then_with(|| b.created_at.cmp(&a.created_at))
    });

    let completed_count = concrete_occurrences
        .iter()
        .filter(|t| t.completed && !t.is_cancelled())
        .count();
    let total_spawned_count = concrete_occurrences.len();

    let concrete_dates: HashSet<NaiveDate> = concrete_occurrences
        .iter()
        .filter_map(|t| t.due_date.or(t.scheduled_date).map(local_ms_to_naive_date))
        .collect();

    let mut upcoming_dates = Vec::new();
    if max_upcoming > 0
        && !head_task.completed
        && !head_task.is_cancelled()
        && head_task.next_occurrence_id.is_none()
        && let (Some(cfg), Some(anchor_ms)) = (
            head_task.repeat_config.as_ref(),
            head_task.due_date.or(head_task.scheduled_date),
        )
    {
        let anchor_date = local_ms_to_naive_date(anchor_ms);
        let search_start = today.max(anchor_date);
        let search_end = search_start + Days::new(400);
        for d in get_occurrences_between(cfg, anchor_ms, search_start, search_end) {
            if d <= anchor_date || concrete_dates.contains(&d) {
                continue;
            }
            upcoming_dates.push(d);
            if upcoming_dates.len() >= max_upcoming {
                break;
            }
        }
    }

    RecurringSeriesSnapshot {
        series_id,
        concrete_occurrences,
        upcoming_dates,
        completed_count,
        total_spawned_count,
    }
}

/// Aggregates global tags and inline task tags with live counts, filtering, and sorting.
#[must_use]
pub fn collect_tag_summaries(
    snapshot: &TasksFileSnapshot,
    query: &str,
    sort: TagSortOrder,
) -> Vec<TagSummaryRow> {
    let mut map: HashMap<String, TagSummaryRow> = HashMap::new();
    for tag in &snapshot.tags {
        let lower = tag.name.trim().to_lowercase();
        if lower.is_empty() {
            continue;
        }
        map.insert(
            lower,
            TagSummaryRow {
                id: Some(tag.id.clone()),
                name: tag.name.trim().to_string(),
                color: tag.color.clone(),
                task_count: 0,
            },
        );
    }
    for task in &snapshot.tasks {
        if task.is_cancelled() || task.is_trashed() {
            continue;
        }
        if let Some(tags) = &task.tags {
            for raw in tags {
                let clean = raw.trim().trim_start_matches('#');
                if clean.is_empty() {
                    continue;
                }
                let lower = clean.to_lowercase();
                let entry = map.entry(lower).or_insert_with(|| TagSummaryRow {
                    id: None,
                    name: clean.to_string(),
                    color: "#737373".to_string(),
                    task_count: 0,
                });
                entry.task_count += 1;
            }
        }
    }

    let q = query.trim().to_lowercase();
    let mut rows: Vec<TagSummaryRow> = map
        .into_values()
        .filter(|r| q.is_empty() || r.name.to_lowercase().contains(&q))
        .collect();
    rows.sort_by(|a, b| match sort {
        TagSortOrder::NameAsc => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        TagSortOrder::NameDesc => b.name.to_lowercase().cmp(&a.name.to_lowercase()),
        TagSortOrder::CountDesc => b
            .task_count
            .cmp(&a.task_count)
            .then_with(|| a.name.cmp(&b.name)),
        TagSortOrder::CountAsc => a
            .task_count
            .cmp(&b.task_count)
            .then_with(|| a.name.cmp(&b.name)),
    });
    rows
}

/// Groups non-cancelled tasks belonging to `project_id` into 5 Kanban priority columns.
#[must_use]
pub fn build_kanban_columns(
    snapshot: &TasksFileSnapshot,
    project_id: &str,
    query: &str,
    show_completed: bool,
    sort: BoardSortOrder,
) -> Vec<KanbanColumnGroup> {
    let q = query.trim().to_lowercase();
    let mut filtered: Vec<TaskRecord> = snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.is_cancelled()
                && !t.is_trashed()
                && t.project_id.as_deref() == Some(project_id)
                && (show_completed || !t.completed)
                && (q.is_empty() || t.title.to_lowercase().contains(&q))
        })
        .cloned()
        .collect();

    filtered.sort_by(|a, b| match sort {
        BoardSortOrder::PriorityDesc => b
            .priority
            .unwrap_or(Priority::None)
            .weight()
            .cmp(&a.priority.unwrap_or(Priority::None).weight())
            .then_with(|| b.created_at.cmp(&a.created_at)),
        BoardSortOrder::PriorityAsc => a
            .priority
            .unwrap_or(Priority::None)
            .weight()
            .cmp(&b.priority.unwrap_or(Priority::None).weight())
            .then_with(|| b.created_at.cmp(&a.created_at)),
        BoardSortOrder::TimeAsc => a
            .scheduled_date
            .unwrap_or(i64::MAX)
            .cmp(&b.scheduled_date.unwrap_or(i64::MAX)),
        BoardSortOrder::NameAsc => a.title.to_lowercase().cmp(&b.title.to_lowercase()),
    });

    let priorities = [
        Priority::Urgent,
        Priority::High,
        Priority::Medium,
        Priority::Low,
        Priority::None,
    ];
    priorities
        .into_iter()
        .map(|priority| KanbanColumnGroup {
            priority,
            tasks: filtered
                .iter()
                .filter(|t| t.priority.unwrap_or(Priority::None) == priority)
                .cloned()
                .collect(),
        })
        .collect()
}

/// Builds a full calendar grid (5–6 weeks, Monday-first) containing Solar + Vietnamese Lunar badges.
#[must_use]
pub fn build_month_grid(
    snapshot: &TasksFileSnapshot,
    anchor: NaiveDate,
    selected_date: NaiveDate,
    today: NaiveDate,
    strings: &WidgetStrings,
) -> Vec<WeekDayCell> {
    let first_of_month = anchor.with_day(1).unwrap_or(anchor);
    let grid_start = monday_of_week(first_of_month);
    let next_month_first = if anchor.month() == 12 {
        NaiveDate::from_ymd_opt(anchor.year() + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(anchor.year(), anchor.month() + 1, 1)
    }
    .unwrap_or(anchor);
    let last_of_month = next_month_first.pred_opt().unwrap_or(anchor);
    let days_needed = usize::try_from((last_of_month - grid_start).num_days() + 1).unwrap_or(35);
    let total_cells = days_needed.div_ceil(7) * 7;
    let grid_end =
        grid_start + Days::new(u64::try_from(total_cells.saturating_sub(1)).unwrap_or(34));

    let root_tasks: Vec<&TaskRecord> = snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id.is_none() && !t.is_cancelled() && !t.is_trashed())
        .collect();
    let virtual_map = collect_virtual_recurring_matches(&root_tasks, grid_start, grid_end, today);

    (0..total_cells)
        .map(|idx| {
            let date = grid_start + Days::new(u64::try_from(idx).unwrap_or(0));
            let concrete_count = root_tasks
                .iter()
                .filter(|t| !t.completed && task_appears_on_date(t, date))
                .count();
            let virtual_count = virtual_map.get(&date).map_or(0, Vec::len);
            let total_count = i32::try_from(concrete_count + virtual_count).unwrap_or(99);
            let wd = match date.weekday() {
                Weekday::Mon => strings.weekday_mon,
                Weekday::Tue => strings.weekday_tue,
                Weekday::Wed => strings.weekday_wed,
                Weekday::Thu => strings.weekday_thu,
                Weekday::Fri => strings.weekday_fri,
                Weekday::Sat => strings.weekday_sat,
                Weekday::Sun => strings.weekday_sun,
            };
            WeekDayCell {
                date,
                weekday_label: wd,
                solar_day: i32::try_from(date.day()).unwrap_or(1),
                lunar_label: format_lunar_badge(date),
                is_today: date == today,
                is_selected: date == selected_date,
                is_current_month: date.month() == anchor.month() && date.year() == anchor.year(),
                has_tasks: total_count > 0,
                task_count: total_count,
                virtual_count: i32::try_from(virtual_count).unwrap_or(99),
            }
        })
        .collect()
}

fn bucket_key_for_date(date: NaiveDate, range: StatisticsRange) -> String {
    if range == StatisticsRange::ThisYear {
        format!("{:04}-{:02}", date.year(), date.month())
    } else {
        date.format("%m/%d").to_string()
    }
}

fn build_initial_buckets(
    range: StatisticsRange,
    today: NaiveDate,
) -> Vec<(String, StatisticsBucket)> {
    match range {
        StatisticsRange::ThisYear => {
            let mut out = Vec::with_capacity(12);
            for back in (0_i32..12).rev() {
                let total_months =
                    today.year() * 12 + (i32::try_from(today.month()).unwrap_or(1) - 1) - back;
                let y = total_months.div_euclid(12);
                let m = u32::try_from(total_months.rem_euclid(12) + 1).unwrap_or(1);
                let label = format!("{y:04}-{m:02}");
                out.push((
                    label.clone(),
                    StatisticsBucket {
                        label,
                        ..StatisticsBucket::default()
                    },
                ));
            }
            out
        }
        StatisticsRange::Days7 | StatisticsRange::Days30 => {
            let count: u64 = if range == StatisticsRange::Days7 {
                7
            } else {
                30
            };
            let mut out = Vec::with_capacity(usize::try_from(count).unwrap_or(7));
            for back in (0..count).rev() {
                let d = today - Days::new(back);
                let label = bucket_key_for_date(d, range);
                out.push((
                    label.clone(),
                    StatisticsBucket {
                        label,
                        ..StatisticsBucket::default()
                    },
                ));
            }
            out
        }
        StatisticsRange::ThisMonth => {
            let count = u64::from(today.day().max(1));
            let month_start = today.with_day(1).unwrap_or(today);
            let mut out = Vec::with_capacity(usize::try_from(count).unwrap_or(31));
            for offset in 0..count {
                let d = month_start + Days::new(offset);
                let label = bucket_key_for_date(d, range);
                out.push((
                    label.clone(),
                    StatisticsBucket {
                        label,
                        ..StatisticsBucket::default()
                    },
                ));
            }
            out
        }
    }
}

/// Computes KPI metrics, time buckets, priority distribution, and project completion bars.
#[must_use]
pub fn compute_task_statistics(
    snapshot: &TasksFileSnapshot,
    range: StatisticsRange,
    today: NaiveDate,
    now_ms: i64,
) -> TaskStatisticsSummary {
    let root_tasks: Vec<&TaskRecord> = snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.is_cancelled()
                && !t.is_trashed()
                && !t.is_virtual_occurrence()
        })
        .collect();

    let total_tasks = root_tasks.len();
    let completed_tasks = root_tasks.iter().filter(|t| t.completed).count();
    let overdue_tasks = root_tasks
        .iter()
        .filter(|t| is_task_overdue(t, today, now_ms))
        .count();
    let active_tasks = total_tasks.saturating_sub(completed_tasks);
    let completion_rate_pct = (completed_tasks * 100)
        .checked_div(total_tasks)
        .map_or(0, |pct| u32::try_from(pct).unwrap_or(100));

    let mut bucket_pairs = build_initial_buckets(range, today);
    let index_by_key: HashMap<String, usize> = bucket_pairs
        .iter()
        .enumerate()
        .map(|(i, (k, _))| (k.clone(), i))
        .collect();

    for t in &root_tasks {
        let created_key = bucket_key_for_date(local_ms_to_naive_date(t.created_at), range);
        if let Some(&idx) = index_by_key.get(&created_key) {
            bucket_pairs[idx].1.created += 1;
        }
        if t.completed {
            let done_ms = t.completed_at.unwrap_or(t.updated_at);
            let done_key = bucket_key_for_date(local_ms_to_naive_date(done_ms), range);
            if let Some(&idx) = index_by_key.get(&done_key) {
                bucket_pairs[idx].1.completed += 1;
            }
        } else if is_task_overdue(t, today, now_ms)
            && let Some(due_ms) = t.due_date.or(t.scheduled_date)
        {
            let due_key = bucket_key_for_date(local_ms_to_naive_date(due_ms), range);
            if let Some(&idx) = index_by_key.get(&due_key) {
                bucket_pairs[idx].1.overdue += 1;
            }
        }
    }

    let by_priority = [
        Priority::Urgent,
        Priority::High,
        Priority::Medium,
        Priority::Low,
        Priority::None,
    ]
    .into_iter()
    .map(|priority| PriorityStatRow {
        priority,
        count: root_tasks
            .iter()
            .filter(|t| t.priority.unwrap_or(Priority::None) == priority)
            .count(),
    })
    .collect();

    let mut by_project = Vec::with_capacity(snapshot.projects.len());
    for proj in &snapshot.projects {
        let matching: Vec<&&TaskRecord> = root_tasks
            .iter()
            .filter(|t| t.project_id.as_deref() == Some(proj.id.as_str()))
            .collect();
        if !matching.is_empty() {
            let done = matching.iter().filter(|t| t.completed).count();
            by_project.push(ProjectStatRow {
                project_name: proj.name.clone(),
                total: matching.len(),
                completed: done,
            });
        }
    }

    TaskStatisticsSummary {
        total_tasks,
        completed_tasks,
        active_tasks,
        overdue_tasks,
        completion_rate_pct,
        buckets: bucket_pairs.into_iter().map(|(_, b)| b).collect(),
        by_priority,
        by_project,
    }
}
