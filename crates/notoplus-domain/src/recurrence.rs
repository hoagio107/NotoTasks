use crate::dedup::build_deterministic_google_task_local_id;
use crate::error::{DomainError, DomainResult};
use crate::lunar::{LunarDate, solar_to_lunar};
use crate::models::{
    LocaleMode, ReminderMode, ReminderRecord, RepeatConfig, RepeatUnit, TaskRecord,
    TasksFileSnapshot, TombstonesRecord,
};
use chrono::{Datelike, Days, Local, LocalResult, NaiveDate, TimeZone, Timelike, Weekday};
use std::collections::{HashMap, HashSet, VecDeque};

const DETERMINISTIC_OCC_PREFIX: &str = "rec:";
const MS_PER_MINUTE: i64 = 60_000;
const MORNING_DEFAULT_OFFSET_MINUTES: i64 = 9 * 60;

#[must_use]
pub fn local_ms_to_naive_date(ms: i64) -> NaiveDate {
    chrono::DateTime::from_timestamp_millis(ms).map_or_else(
        || Local::now().date_naive(),
        |utc| utc.with_timezone(&Local).date_naive(),
    )
}

#[must_use]
pub fn naive_date_to_local_midnight_ms(date: NaiveDate) -> i64 {
    let Some(naive_dt) = date.and_hms_opt(0, 0, 0) else {
        return 0;
    };
    match Local.from_local_datetime(&naive_dt) {
        LocalResult::Single(dt) | LocalResult::Ambiguous(dt, _) => dt.timestamp_millis(),
        LocalResult::None => naive_dt.and_utc().timestamp_millis(),
    }
}

#[must_use]
pub fn preserve_time_of_day(source_ms: i64, target_date: NaiveDate) -> i64 {
    let Some(utc) = chrono::DateTime::from_timestamp_millis(source_ms) else {
        return naive_date_to_local_midnight_ms(target_date);
    };
    let local = utc.with_timezone(&Local);
    let Some(naive_dt) = target_date.and_hms_milli_opt(
        local.hour(),
        local.minute(),
        local.second(),
        local.timestamp_subsec_millis(),
    ) else {
        return naive_date_to_local_midnight_ms(target_date);
    };
    match Local.from_local_datetime(&naive_dt) {
        LocalResult::Single(dt) | LocalResult::Ambiguous(dt, _) => dt.timestamp_millis(),
        LocalResult::None => naive_dt.and_utc().timestamp_millis(),
    }
}

#[must_use]
pub fn local_hh_mm(ms: i64) -> (u32, u32) {
    chrono::DateTime::from_timestamp_millis(ms).map_or((0, 0), |utc| {
        let local = utc.with_timezone(&Local);
        (local.hour(), local.minute())
    })
}

#[must_use]
pub fn has_explicit_time(ms: i64) -> bool {
    let (h, m) = local_hh_mm(ms);
    h != 0 || m != 0
}

#[must_use]
pub fn to_local_date_key(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

#[must_use]
pub fn strip_deterministic_series_base(series_or_id: &str) -> &str {
    let without_prefix = series_or_id
        .strip_prefix(DETERMINISTIC_OCC_PREFIX)
        .unwrap_or(series_or_id);
    if let Some((head, tail)) = without_prefix.rsplit_once(':')
        && is_yyyy_mm_dd(tail)
        && !head.is_empty()
    {
        return head;
    }
    without_prefix
}

fn is_yyyy_mm_dd(value: &str) -> bool {
    value.len() == 10 && NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok()
}

#[must_use]
pub fn build_deterministic_occurrence_id(series_id: &str, target_date: NaiveDate) -> String {
    let base = strip_deterministic_series_base(series_id);
    format!(
        "{DETERMINISTIC_OCC_PREFIX}{base}:{}",
        to_local_date_key(target_date)
    )
}

fn build_deterministic_subtask_id(new_root_id: &str, source_child_id: &str) -> String {
    let suffix = source_child_id
        .rsplit_once("__sub__")
        .map_or(source_child_id, |(_, tail)| tail);
    format!("{new_root_id}__sub__{suffix}")
}

const fn js_weekday(wd: Weekday) -> i32 {
    match wd {
        Weekday::Sun => 0,
        Weekday::Mon => 1,
        Weekday::Tue => 2,
        Weekday::Wed => 3,
        Weekday::Thu => 4,
        Weekday::Fri => 5,
        Weekday::Sat => 6,
    }
}

fn is_weekend(date: NaiveDate) -> bool {
    matches!(date.weekday(), Weekday::Sat | Weekday::Sun)
}

fn weekday_ordinal_since_epoch(date: NaiveDate) -> i64 {
    let days = date.num_days_from_ce();
    let base = NaiveDate::from_ymd_opt(1970, 1, 5).unwrap_or(date);
    let diff = i64::from(days - base.num_days_from_ce());
    let full_weeks = diff.div_euclid(7);
    let rem = diff.rem_euclid(7);
    full_weeks * 5 + rem.min(4)
}

fn days_in_solar_month(year: i32, month: u32) -> i32 {
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let Some(first_current) = NaiveDate::from_ymd_opt(year, month, 1) else {
        return 30;
    };
    let Some(first_next) = NaiveDate::from_ymd_opt(next_year, next_month, 1) else {
        return 30;
    };
    i32::try_from(first_next.signed_duration_since(first_current).num_days()).unwrap_or(30)
}

fn matches_solar_nth_weekday(date: NaiveDate, target_pos: i32, target_js_day: i32) -> bool {
    if js_weekday(date.weekday()) != target_js_day {
        return false;
    }
    let day_num = i32::try_from(date.day()).unwrap_or(1);
    let total_days = days_in_solar_month(date.year(), date.month());
    if target_pos == -1 {
        return day_num + 7 > total_days;
    }
    let nth = (day_num - 1) / 7 + 1;
    nth == target_pos
}

fn matches_lunar_nth_weekday(
    lunar_day: i32,
    days_in_month: i32,
    wd: Weekday,
    target_pos: i32,
    target_js_day: i32,
) -> bool {
    if js_weekday(wd) != target_js_day {
        return false;
    }
    if target_pos == -1 {
        return lunar_day + 7 > days_in_month;
    }
    let nth = (lunar_day - 1) / 7 + 1;
    nth == target_pos
}

fn matches_day_or_week(date: NaiveDate, config: &RepeatConfig, anchor_date: NaiveDate) -> bool {
    let interval = i64::from(config.repeat_interval.max(1));
    match config.repeat_unit {
        RepeatUnit::Day => {
            if config.skip_weekends.unwrap_or(false) {
                if is_weekend(date) {
                    return false;
                }
                let start_ord = weekday_ordinal_since_epoch(anchor_date);
                let test_ord = weekday_ordinal_since_epoch(date);
                return test_ord >= start_ord && (test_ord - start_ord) % interval == 0;
            }
            let diff = date.signed_duration_since(anchor_date).num_days();
            diff >= 0 && diff % interval == 0
        }
        RepeatUnit::Week => matches_week(date, config, anchor_date, interval),
        RepeatUnit::Month | RepeatUnit::Year => false,
    }
}

fn matches_week(
    date: NaiveDate,
    config: &RepeatConfig,
    anchor_date: NaiveDate,
    interval: i64,
) -> bool {
    if config.skip_weekends.unwrap_or(false) && is_weekend(date) {
        return false;
    }
    let anchor_sun =
        anchor_date - Days::new(u64::try_from(js_weekday(anchor_date.weekday())).unwrap_or(0));
    let test_sun = date - Days::new(u64::try_from(js_weekday(date.weekday())).unwrap_or(0));
    let diff_weeks = test_sun.signed_duration_since(anchor_sun).num_days() / 7;
    if diff_weeks < 0 || diff_weeks % interval != 0 {
        return false;
    }
    if config.skip_weekends.unwrap_or(false) {
        return !is_weekend(date);
    }
    let day = js_weekday(date.weekday());
    if let Some(days) = &config.selected_week_days
        && !days.is_empty()
    {
        return days.contains(&day);
    }
    day == js_weekday(anchor_date.weekday())
}

fn matches_solar_month(date: NaiveDate, config: &RepeatConfig, anchor_date: NaiveDate) -> bool {
    let interval = i32::try_from(config.repeat_interval.max(1)).unwrap_or(1);
    let anchor_m = i32::try_from(anchor_date.month()).unwrap_or(1);
    let date_m = i32::try_from(date.month()).unwrap_or(1);
    let diff_months = (date.year() - anchor_date.year()) * 12 + (date_m - anchor_m);
    if diff_months < 0 || diff_months % interval != 0 {
        return false;
    }

    if config.month_repeat_mode.as_deref() == Some("on_the")
        && let Some(rows) = &config.month_on_the_rows
        && !rows.is_empty()
    {
        return rows
            .iter()
            .any(|row| matches_solar_nth_weekday(date, row.position, row.day));
    }

    let day_num = i32::try_from(date.day()).unwrap_or(1);
    let max_days = days_in_solar_month(date.year(), date.month());
    let clamp_to_end = config.missing_day_strategy.as_deref() == Some("notify");
    let default_days = [i32::try_from(anchor_date.day()).unwrap_or(1)];
    let target_days = config
        .selected_month_days
        .as_deref()
        .filter(|d| !d.is_empty())
        .unwrap_or(&default_days);

    target_days
        .iter()
        .any(|&d| d == day_num || (clamp_to_end && d > max_days && day_num == max_days))
}

fn matches_solar_year(date: NaiveDate, config: &RepeatConfig, anchor_date: NaiveDate) -> bool {
    let interval = i32::try_from(config.repeat_interval.max(1)).unwrap_or(1);
    let diff_years = date.year() - anchor_date.year();
    if diff_years < 0 || diff_years % interval != 0 {
        return false;
    }

    let date_month = i32::try_from(date.month()).unwrap_or(1);
    if config.year_repeat_mode.as_deref() == Some("on_the")
        && let Some(rows) = &config.year_on_the_rows
        && !rows.is_empty()
    {
        return rows.iter().any(|row| {
            row.month.unwrap_or(date_month) == date_month
                && matches_solar_nth_weekday(date, row.position, row.day)
        });
    }

    let day_num = i32::try_from(date.day()).unwrap_or(1);
    let max_days = days_in_solar_month(date.year(), date.month());
    let clamp_to_end = config.missing_day_strategy.as_deref() == Some("notify");

    if let Some(rows) = &config.year_each_rows
        && !rows.is_empty()
    {
        return rows.iter().any(|row| {
            row.month == date_month
                && row
                    .days
                    .iter()
                    .any(|&d| d == day_num || (clamp_to_end && d > max_days && day_num == max_days))
        });
    }

    let anchor_month = i32::try_from(anchor_date.month()).unwrap_or(1);
    let anchor_day = i32::try_from(anchor_date.day()).unwrap_or(1);
    date_month == anchor_month
        && (day_num == anchor_day || (clamp_to_end && anchor_day > max_days && day_num == max_days))
}

fn matches_lunar_month(
    date: NaiveDate,
    lunar: LunarDate,
    start_lunar: LunarDate,
    config: &RepeatConfig,
) -> bool {
    if lunar.is_leap
        && !start_lunar.is_leap
        && config.missing_day_strategy.as_deref() != Some("both")
    {
        return false;
    }
    let interval = i32::try_from(config.repeat_interval.max(1)).unwrap_or(1);
    let approx_months = (lunar.year - start_lunar.year) * 12 + (lunar.month - start_lunar.month);
    if approx_months < 0 || approx_months % interval != 0 {
        return false;
    }

    if config.month_repeat_mode.as_deref() == Some("on_the")
        && let Some(rows) = &config.month_on_the_rows
        && !rows.is_empty()
    {
        return rows.iter().any(|row| {
            matches_lunar_nth_weekday(
                lunar.day,
                lunar.days_in_month,
                date.weekday(),
                row.position,
                row.day,
            )
        });
    }

    let clamp_to_end = config.missing_day_strategy.as_deref() == Some("notify");
    let default_days = [start_lunar.day];
    let target_days = config
        .selected_month_days
        .as_deref()
        .filter(|d| !d.is_empty())
        .unwrap_or(&default_days);
    target_days.iter().any(|&d| {
        d == lunar.day
            || (clamp_to_end && d > lunar.days_in_month && lunar.day == lunar.days_in_month)
    })
}

const fn matches_annual_lunar_month(
    lunar: LunarDate,
    target_month: i32,
    was_start_leap: bool,
    strategy: Option<&str>,
) -> bool {
    if lunar.month != target_month {
        return false;
    }
    if was_start_leap {
        return lunar.is_leap;
    }
    if lunar.is_leap {
        return matches!(strategy, Some(s) if s.eq_ignore_ascii_case("both"));
    }
    true
}

fn matches_lunar_year(
    date: NaiveDate,
    lunar: LunarDate,
    start_lunar: LunarDate,
    config: &RepeatConfig,
) -> bool {
    let interval = i32::try_from(config.repeat_interval.max(1)).unwrap_or(1);
    let diff_years = lunar.year - start_lunar.year;
    if diff_years < 0 || diff_years % interval != 0 {
        return false;
    }

    let has_on_the = config.year_repeat_mode.as_deref() == Some("on_the")
        && config
            .year_on_the_rows
            .as_ref()
            .is_some_and(|r| !r.is_empty());
    let has_each = config
        .year_each_rows
        .as_ref()
        .is_some_and(|r| !r.is_empty());
    let was_start_leap = !(has_on_the || has_each) && start_lunar.is_leap;
    let strategy = config.missing_day_strategy.as_deref();

    if has_on_the && let Some(rows) = &config.year_on_the_rows {
        return rows.iter().any(|row| {
            matches_annual_lunar_month(lunar, row.month.unwrap_or(lunar.month), false, strategy)
                && matches_lunar_nth_weekday(
                    lunar.day,
                    lunar.days_in_month,
                    date.weekday(),
                    row.position,
                    row.day,
                )
        });
    }

    let clamp_to_end = strategy == Some("notify");
    if has_each && let Some(rows) = &config.year_each_rows {
        return rows.iter().any(|row| {
            matches_annual_lunar_month(lunar, row.month, was_start_leap, strategy)
                && row.days.iter().any(|&d| {
                    d == lunar.day
                        || (clamp_to_end
                            && d > lunar.days_in_month
                            && lunar.day == lunar.days_in_month)
                })
        });
    }

    matches_annual_lunar_month(lunar, start_lunar.month, was_start_leap, strategy)
        && (lunar.day == start_lunar.day
            || (clamp_to_end
                && start_lunar.day > lunar.days_in_month
                && lunar.day == lunar.days_in_month))
}

#[must_use]
pub fn matches_occurrence_on_date(
    date: NaiveDate,
    config: &RepeatConfig,
    anchor_date: NaiveDate,
) -> bool {
    let start_date = config
        .start_date
        .map_or(anchor_date, local_ms_to_naive_date)
        .min(anchor_date);
    if date < start_date {
        return false;
    }
    if config.end_mode.as_deref() == Some("date")
        && let Some(end_ms) = config.end_date
        && date > local_ms_to_naive_date(end_ms)
    {
        return false;
    }
    if let Some(excluded) = &config.excluded_dates
        && excluded
            .iter()
            .any(|&ts| local_ms_to_naive_date(ts) == date)
    {
        return false;
    }

    if matches!(config.repeat_unit, RepeatUnit::Day | RepeatUnit::Week) {
        return matches_day_or_week(date, config, start_date);
    }

    if config.calendar_type.as_deref() == Some("lunar") {
        if config.skip_weekends.unwrap_or(false) && is_weekend(date) {
            return false;
        }
        let lunar = solar_to_lunar(date);
        let start_lunar = solar_to_lunar(start_date);
        return match config.repeat_unit {
            RepeatUnit::Month => matches_lunar_month(date, lunar, start_lunar, config),
            RepeatUnit::Year => matches_lunar_year(date, lunar, start_lunar, config),
            RepeatUnit::Day | RepeatUnit::Week => false,
        };
    }

    match config.repeat_unit {
        RepeatUnit::Month => matches_solar_month(date, config, start_date),
        RepeatUnit::Year => matches_solar_year(date, config, start_date),
        RepeatUnit::Day | RepeatUnit::Week => false,
    }
}

#[must_use]
pub fn calculate_next_occurrence(
    from_ms: i64,
    config: &RepeatConfig,
    occurrences_so_far: u32,
) -> Option<i64> {
    if config.end_mode.as_deref() == Some("occurrences")
        && let Some(limit) = config.end_occurrences
        && occurrences_so_far >= limit
    {
        return None;
    }

    let anchor_date = local_ms_to_naive_date(from_ms);
    let start_date = config
        .start_date
        .map_or(anchor_date, local_ms_to_naive_date);
    let effective_anchor = start_date.min(anchor_date);

    let max_horizon_days = match config.repeat_unit {
        RepeatUnit::Year => i64::from(config.repeat_interval.max(1)).min(10) * 400 + 60,
        RepeatUnit::Month => i64::from(config.repeat_interval.max(1)).min(24) * 35 + 60,
        _ => 1200,
    };

    for offset in 1..=max_horizon_days {
        let candidate = anchor_date + Days::new(u64::try_from(offset).unwrap_or(1));
        if matches_occurrence_on_date(candidate, config, effective_anchor) {
            return Some(naive_date_to_local_midnight_ms(candidate));
        }
    }
    None
}

#[must_use]
pub fn get_occurrences_between(
    config: &RepeatConfig,
    anchor_ms: i64,
    start_date: NaiveDate,
    end_date: NaiveDate,
) -> Vec<NaiveDate> {
    if end_date < start_date {
        return Vec::new();
    }
    let anchor_date = local_ms_to_naive_date(anchor_ms);
    let mut results = Vec::new();
    let span = end_date
        .signed_duration_since(start_date)
        .num_days()
        .clamp(0, 90);
    for step in 0..=span {
        let day = start_date + Days::new(u64::try_from(step).unwrap_or(0));
        if matches_occurrence_on_date(day, config, anchor_date) {
            results.push(day);
        }
    }
    results
}

#[must_use]
pub fn normalize_signed_reminder_offset(rem: &ReminderRecord, due_ms: Option<i64>) -> i64 {
    if let Some(offset) = rem.offset_minutes {
        return if offset > 0 && due_ms.is_some_and(has_explicit_time) {
            -offset
        } else {
            offset
        };
    }
    match due_ms {
        Some(due) if has_explicit_time(due) => (rem.time - due) / MS_PER_MINUTE,
        Some(due) => {
            let midnight = naive_date_to_local_midnight_ms(local_ms_to_naive_date(due));
            (rem.time - midnight) / MS_PER_MINUTE
        }
        None => MORNING_DEFAULT_OFFSET_MINUTES,
    }
}

#[must_use]
pub fn compute_reminder_timestamp(due_ms: i64, signed_offset_minutes: i64, has_time: bool) -> i64 {
    let base = if has_time {
        due_ms
    } else {
        naive_date_to_local_midnight_ms(local_ms_to_naive_date(due_ms))
    };
    base + signed_offset_minutes * MS_PER_MINUTE
}

fn clone_reminders_for_next_date(
    reminders: Option<&Vec<ReminderRecord>>,
    previous_due: Option<i64>,
    next_due: i64,
    time_shift_ms: i64,
    has_time: bool,
) -> Option<Vec<ReminderRecord>> {
    let list = reminders?;
    let cloned = list
        .iter()
        .map(|rem| {
            let signed_offset = normalize_signed_reminder_offset(rem, previous_due);
            let next_time = if rem.reminder_mode == Some(ReminderMode::Relative) {
                compute_reminder_timestamp(next_due, signed_offset, has_time)
            } else {
                rem.time + time_shift_ms
            };
            let mut next_rem = rem.clone();
            next_rem.id = uuid::Uuid::new_v4().to_string();
            if rem.reminder_mode == Some(ReminderMode::Relative) {
                next_rem.offset_minutes = Some(signed_offset);
            }
            next_rem.time = next_time;
            next_rem.snoozed_until = None;
            next_rem.status = None;
            next_rem
        })
        .collect();
    Some(cloned)
}

fn clone_subtasks_tree(
    template_root_id: &str,
    new_root_id: &str,
    all_tasks: &[TaskRecord],
    now_ms: i64,
) -> Vec<TaskRecord> {
    let mut cloned = Vec::new();
    let mut queue = VecDeque::from([(template_root_id.to_string(), new_root_id.to_string())]);
    let mut visited = HashSet::from([template_root_id.to_string()]);

    while let Some((source_parent, target_parent)) = queue.pop_front() {
        for child in all_tasks {
            if child.parent_id.as_deref() != Some(source_parent.as_str())
                || child.is_cancelled()
                || child.is_trashed()
                || visited.contains(&child.id)
            {
                continue;
            }
            visited.insert(child.id.clone());
            let new_child_id = build_deterministic_subtask_id(new_root_id, &child.id);
            let mut next_child = child.clone();
            next_child.id.clone_from(&new_child_id);
            next_child.parent_id = Some(target_parent.clone());
            next_child.completed = false;
            next_child.completed_at = None;
            next_child.created_at = now_ms;
            next_child.updated_at = now_ms;
            next_child.google_task_id = None;
            next_child.google_task_list_id = None;
            next_child.google_remote_updated_at = None;
            next_child.google_etag = None;
            cloned.push(next_child);
            queue.push_back((child.id.clone(), new_child_id));
        }
    }
    cloned
}

fn spawn_next_occurrence_for_completed(
    snapshot: &mut TasksFileSnapshot,
    source_idx: usize,
    now_ms: i64,
) -> Option<String> {
    let source = snapshot.tasks.get(source_idx)?.clone();
    let repeat_cfg = source.repeat_config.as_ref()?;
    if source.next_occurrence_id.is_some() {
        return None;
    }

    let today_midnight = naive_date_to_local_midnight_ms(Local::now().date_naive());
    let base_ms = source
        .due_date
        .or(source.scheduled_date)
        .unwrap_or(today_midnight);
    let current_count = source.occurrences_count.unwrap_or(1);
    let next_midnight_ms = calculate_next_occurrence(base_ms, repeat_cfg, current_count)?;
    let next_date = local_ms_to_naive_date(next_midnight_ms);

    let series_id = source
        .series_id
        .as_deref()
        .unwrap_or(source.id.as_str())
        .to_string();
    let new_root_id = build_deterministic_occurrence_id(&series_id, next_date);

    let already_present = snapshot.tasks.iter().any(|t| t.id == new_root_id);
    let is_tombstoned = snapshot
        .tombstones
        .as_ref()
        .is_some_and(|tb| tb.tasks.contains_key(&new_root_id));
    if already_present || is_tombstoned {
        return Some(new_root_id);
    }

    let new_due = source.due_date.map(|d| preserve_time_of_day(d, next_date));
    let new_sched = shift_scheduled_date(source.scheduled_date, source.due_date, next_date);

    let target_due_or_sched = new_due.or(new_sched).unwrap_or(next_midnight_ms);
    let shift_ms = target_due_or_sched - base_ms;
    let has_time = source.has_time.unwrap_or(false) || has_explicit_time(target_due_or_sched);
    let next_reminders = clone_reminders_for_next_date(
        source.reminders.as_ref(),
        source.due_date.or(source.scheduled_date),
        target_due_or_sched,
        shift_ms,
        has_time,
    );

    let mut next_task = source.clone();
    next_task.id.clone_from(&new_root_id);
    next_task.completed = false;
    next_task.completed_at = None;
    next_task.cancelled = Some(false);
    next_task.created_at = now_ms;
    next_task.updated_at = now_ms;
    next_task.due_date = new_due;
    next_task.scheduled_date = new_sched;
    next_task.reminders = next_reminders;
    next_task.series_id = Some(series_id);
    next_task.occurrences_count = Some(current_count + 1);
    next_task.next_occurrence_id = None;
    next_task.google_task_id = None;
    next_task.google_task_list_id = None;
    next_task.google_remote_updated_at = None;
    next_task.google_etag = None;

    let cloned_children = clone_subtasks_tree(&source.id, &new_root_id, &snapshot.tasks, now_ms);
    snapshot.tasks.push(next_task);
    snapshot.tasks.extend(cloned_children);
    Some(new_root_id)
}

fn shift_scheduled_date(
    scheduled_date: Option<i64>,
    due_date: Option<i64>,
    next_date: NaiveDate,
) -> Option<i64> {
    match (scheduled_date, due_date) {
        (Some(s), Some(d)) => {
            let offset_days = (local_ms_to_naive_date(s)
                .signed_duration_since(local_ms_to_naive_date(d)))
            .num_days();
            let shifted_date =
                next_date + Days::new(u64::try_from(offset_days.max(0)).unwrap_or(0));
            Some(preserve_time_of_day(s, shifted_date))
        }
        (Some(s), None) => Some(preserve_time_of_day(s, next_date)),
        (None, _) => None,
    }
}

/// Parses a synthetic virtual recurring occurrence ID of the form `virtual:<source_id>:<YYYY-MM-DD>`.
#[must_use]
pub fn parse_virtual_task_id(task_id: &str) -> Option<(&str, NaiveDate)> {
    let rest = task_id.strip_prefix("virtual:")?;
    let (source_id, date_str) = rest.rsplit_once(':')?;
    if source_id.is_empty() {
        return None;
    }
    let date = NaiveDate::parse_from_str(date_str, "%Y-%m-%d").ok()?;
    Some((source_id, date))
}

fn exclude_date_on_recurring_source(
    snapshot: &mut TasksFileSnapshot,
    source_id: &str,
    target_date: NaiveDate,
    now_ms: i64,
) -> DomainResult<TaskRecord> {
    let idx = snapshot
        .tasks
        .iter()
        .position(|t| t.id == source_id)
        .ok_or_else(|| DomainError::TaskNotFound(source_id.to_string()))?;
    let day_ms = naive_date_to_local_midnight_ms(target_date);
    if let Some(cfg) = snapshot.tasks[idx].repeat_config.as_mut() {
        let excluded = cfg.excluded_dates.get_or_insert_with(Vec::new);
        if !excluded
            .iter()
            .any(|&ts| local_ms_to_naive_date(ts) == target_date)
        {
            excluded.push(day_ms);
        }
    }
    snapshot.tasks[idx].updated_at = now_ms;
    Ok(snapshot.tasks[idx].clone())
}

fn materialize_virtual_occurrence(
    snapshot: &mut TasksFileSnapshot,
    source_id: &str,
    target_date: NaiveDate,
    completed: bool,
    cancelled: bool,
    now_ms: i64,
) -> DomainResult<String> {
    let source = exclude_date_on_recurring_source(snapshot, source_id, target_date, now_ms)?;
    let series_id = source
        .series_id
        .as_deref()
        .unwrap_or(source.id.as_str())
        .to_string();
    let new_root_id = build_deterministic_occurrence_id(&series_id, target_date);
    if let Some(existing) = snapshot.tasks.iter_mut().find(|t| t.id == new_root_id) {
        existing.completed = completed;
        existing.completed_at = completed.then_some(now_ms);
        existing.cancelled = Some(cancelled);
        existing.updated_at = now_ms;
        snapshot.updated_at = now_ms;
        return Ok(new_root_id);
    }

    let target_midnight = naive_date_to_local_midnight_ms(target_date);
    let base_ms = source
        .due_date
        .or(source.scheduled_date)
        .unwrap_or(target_midnight);
    let new_due = source
        .due_date
        .map(|d| preserve_time_of_day(d, target_date))
        .or(Some(target_midnight));
    let new_sched =
        shift_scheduled_date(source.scheduled_date, source.due_date, target_date).or(new_due);
    let target_due_or_sched = new_due.or(new_sched).unwrap_or(target_midnight);
    let shift_ms = target_due_or_sched - base_ms;
    let has_time = source.has_time.unwrap_or(false) || has_explicit_time(target_due_or_sched);
    let next_reminders = clone_reminders_for_next_date(
        source.reminders.as_ref(),
        source.due_date.or(source.scheduled_date),
        target_due_or_sched,
        shift_ms,
        has_time,
    );

    let mut instance = source.clone();
    instance.id.clone_from(&new_root_id);
    instance.completed = completed;
    instance.completed_at = completed.then_some(now_ms);
    instance.cancelled = Some(cancelled);
    instance.created_at = now_ms;
    instance.updated_at = now_ms;
    instance.due_date = new_due;
    instance.scheduled_date = new_sched;
    instance.reminders = next_reminders;
    instance.repeat_config = None;
    instance.series_id = Some(series_id);
    instance.next_occurrence_id = None;
    instance.google_task_id = None;
    instance.google_task_list_id = None;
    instance.google_remote_updated_at = None;
    instance.google_etag = None;

    let cloned_children = clone_subtasks_tree(&source.id, &new_root_id, &snapshot.tasks, now_ms);
    snapshot.tasks.push(instance);
    snapshot.tasks.extend(cloned_children);
    snapshot.updated_at = now_ms;
    Ok(new_root_id)
}

/// Toggles completion state of a task and deterministically spawns the next recurring occurrence.
///
/// # Errors
/// Returns `DomainError::TaskNotFound` if `task_id` is absent from `snapshot.tasks`.
pub fn toggle_task_completion(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    now_ms: i64,
) -> DomainResult<bool> {
    if let Some((source_id, target_date)) = parse_virtual_task_id(task_id) {
        let source_owned = source_id.to_string();
        let _ = materialize_virtual_occurrence(
            snapshot,
            &source_owned,
            target_date,
            true,
            false,
            now_ms,
        )?;
        return Ok(true);
    }
    let idx = snapshot
        .tasks
        .iter()
        .position(|t| t.id == task_id)
        .ok_or_else(|| DomainError::TaskNotFound(task_id.to_string()))?;

    let was_completed = snapshot.tasks[idx].completed;
    let next_completed = !was_completed;
    snapshot.tasks[idx].completed = next_completed;
    snapshot.tasks[idx].completed_at = next_completed.then_some(now_ms);
    if next_completed {
        snapshot.tasks[idx].cancelled = Some(false);
        if let Some(rems) = snapshot.tasks[idx].reminders.as_mut() {
            for rem in rems.iter_mut() {
                rem.snoozed_until = None;
                rem.status = Some("dismissed".to_string());
            }
        }
    }
    snapshot.tasks[idx].updated_at = now_ms;

    if snapshot.tasks[idx].repeat_config.is_some() {
        if next_completed {
            let spawned_id = spawn_next_occurrence_for_completed(snapshot, idx, now_ms);
            if let Some(next_id) = spawned_id {
                snapshot.tasks[idx].next_occurrence_id = Some(next_id);
            }
        } else {
            try_rollback_untouched_next(snapshot, idx);
        }
    }

    snapshot.updated_at = now_ms;
    Ok(next_completed)
}

fn collect_delete_ids(
    tasks: &[TaskRecord],
    target: &TaskRecord,
    task_id: &str,
    delete_series: bool,
) -> HashSet<String> {
    let target_series = target.series_id.as_deref().unwrap_or(target.id.as_str());
    let mut ids_to_delete: HashSet<String> =
        if delete_series && (target.series_id.is_some() || target.repeat_config.is_some()) {
            tasks
                .iter()
                .filter(|t| {
                    t.id == task_id
                        || t.series_id.as_deref() == Some(target_series)
                        || strip_deterministic_series_base(&t.id)
                            == strip_deterministic_series_base(target_series)
                })
                .map(|t| t.id.clone())
                .collect()
        } else {
            HashSet::from([task_id.to_string()])
        };

    loop {
        let before = ids_to_delete.len();
        let child_ids: Vec<String> = tasks
            .iter()
            .filter(|t| {
                t.parent_id
                    .as_deref()
                    .is_some_and(|pid| ids_to_delete.contains(pid))
                    && !ids_to_delete.contains(&t.id)
            })
            .map(|t| t.id.clone())
            .collect();
        ids_to_delete.extend(child_ids);
        if ids_to_delete.len() == before {
            break;
        }
    }
    ids_to_delete
}

/// Deletes a task (or its entire recurring series) and all nested subtasks while recording tombstones.
///
/// Also writes deterministic `gt:<listId>:<remoteId>` tombstones for Google-linked tasks so
/// peer devices do not re-import a deleted remote copy.
///
/// # Errors
/// Returns `DomainError::TaskNotFound` if `task_id` is absent from `snapshot.tasks`.
pub fn delete_task_with_cascade(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    delete_series: bool,
    now_ms: i64,
) -> DomainResult<()> {
    if let Some((source_id, target_date)) = parse_virtual_task_id(task_id) {
        let source_owned = source_id.to_string();
        if delete_series {
            return delete_task_with_cascade(snapshot, &source_owned, true, now_ms);
        }
        let _ = exclude_date_on_recurring_source(snapshot, &source_owned, target_date, now_ms)?;
        snapshot.updated_at = now_ms;
        return Ok(());
    }

    let target = snapshot
        .tasks
        .iter()
        .find(|t| t.id == task_id)
        .cloned()
        .ok_or_else(|| DomainError::TaskNotFound(task_id.to_string()))?;

    if !delete_series && target.repeat_config.is_some() && !target.completed {
        let _ = split_recurring_task(snapshot, task_id, now_ms)?;
    }

    let target_after_split = snapshot
        .tasks
        .iter()
        .find(|t| t.id == task_id)
        .cloned()
        .unwrap_or(target);

    let ids_to_delete =
        collect_delete_ids(&snapshot.tasks, &target_after_split, task_id, delete_series);
    let mut google_tombstone_keys = Vec::new();
    for task in &snapshot.tasks {
        if ids_to_delete.contains(&task.id)
            && let (Some(gt_id), Some(gt_list)) = (
                task.google_task_id.as_deref().filter(|s| !s.is_empty()),
                task.google_task_list_id
                    .as_deref()
                    .filter(|s| !s.is_empty()),
            )
        {
            google_tombstone_keys.push(build_deterministic_google_task_local_id(gt_list, gt_id));
        }
    }

    let tombstones = snapshot
        .tombstones
        .get_or_insert_with(TombstonesRecord::default);
    for id in &ids_to_delete {
        tombstones.tasks.insert(id.clone(), now_ms);
    }
    for gt_key in google_tombstone_keys {
        tombstones.tasks.insert(gt_key, now_ms);
    }

    snapshot.tasks.retain(|t| !ids_to_delete.contains(&t.id));
    snapshot.updated_at = now_ms;
    Ok(())
}

/// Checks whether a recurring task has exhausted its configured end date or occurrence limit.
#[must_use]
pub fn is_recurring_series_ended(task: &TaskRecord, today: NaiveDate) -> bool {
    let Some(cfg) = task.repeat_config.as_ref() else {
        return false;
    };
    if cfg.end_mode.as_deref() == Some("occurrences")
        && let Some(limit) = cfg.end_occurrences
        && task.occurrences_count.unwrap_or(1) >= limit
    {
        return true;
    }
    if cfg.end_mode.as_deref() == Some("date")
        && let Some(end_ms) = cfg.end_date
    {
        let end_day = local_ms_to_naive_date(end_ms);
        if today > end_day {
            return true;
        }
        let anchor_ms = task.due_date.or(task.scheduled_date).unwrap_or(end_ms);
        if calculate_next_occurrence(anchor_ms, cfg, task.occurrences_count.unwrap_or(1)).is_none()
            && task.completed
        {
            return true;
        }
    }
    false
}

/// Formats a human-readable recurring cadence summary for Repeat Popover and Recurring view.
#[must_use]
pub fn format_repeat_summary(cfg: &RepeatConfig, locale: LocaleMode) -> String {
    let interval = cfg.repeat_interval.max(1);
    let unit = match (cfg.repeat_unit, locale) {
        (RepeatUnit::Day, LocaleMode::Vi) => "ngày",
        (RepeatUnit::Week, LocaleMode::Vi) => "tuần",
        (RepeatUnit::Month, LocaleMode::Vi) => "tháng",
        (RepeatUnit::Year, LocaleMode::Vi) => "năm",
        (RepeatUnit::Day, LocaleMode::En) => "day(s)",
        (RepeatUnit::Week, LocaleMode::En) => "week(s)",
        (RepeatUnit::Month, LocaleMode::En) => "month(s)",
        (RepeatUnit::Year, LocaleMode::En) => "year(s)",
    };
    let mut parts = vec![match locale {
        LocaleMode::Vi if interval == 1 => format!("Mỗi {unit}"),
        LocaleMode::Vi => format!("Mỗi {interval} {unit}"),
        LocaleMode::En if interval == 1 => format!("Every {unit}"),
        LocaleMode::En => format!("Every {interval} {unit}"),
    }];
    if cfg.calendar_type.as_deref() == Some("lunar") {
        parts.push(match locale {
            LocaleMode::Vi => "Âm lịch".to_string(),
            LocaleMode::En => "Lunar".to_string(),
        });
    }
    if cfg.skip_weekends.unwrap_or(false) {
        parts.push(match locale {
            LocaleMode::Vi => "Bỏ cuối tuần".to_string(),
            LocaleMode::En => "Skip weekends".to_string(),
        });
    }
    match cfg.end_mode.as_deref() {
        Some("occurrences") if cfg.end_occurrences.is_some() => {
            let n = cfg.end_occurrences.unwrap_or(1);
            parts.push(match locale {
                LocaleMode::Vi => format!("{n} lần"),
                LocaleMode::En => format!("{n} times"),
            });
        }
        Some("date") if cfg.end_date.is_some() => {
            let d = local_ms_to_naive_date(cfg.end_date.unwrap_or(0));
            parts.push(d.format("%Y-%m-%d").to_string());
        }
        _ => {}
    }
    parts.join(" • ")
}

fn try_rollback_untouched_next(snapshot: &mut TasksFileSnapshot, prev_idx: usize) {
    let Some(next_id) = snapshot.tasks[prev_idx].next_occurrence_id.clone() else {
        return;
    };
    let untouched = snapshot
        .tasks
        .iter()
        .find(|t| t.id == next_id)
        .is_some_and(|n| !n.completed && !n.is_cancelled());
    if !untouched {
        return;
    }
    let remove_ids =
        collect_delete_ids(&snapshot.tasks, &snapshot.tasks[prev_idx], &next_id, false);
    snapshot.tasks.retain(|t| !remove_ids.contains(&t.id));
    snapshot.tasks[prev_idx].next_occurrence_id = None;
}

/// Toggles "Won't Do" (`cancelled`) status on a task while advancing/rolling back recurring series.
///
/// # Errors
/// Returns `DomainError::TaskNotFound` if `task_id` is absent from `snapshot.tasks`.
pub fn cancel_task_with_recurrence(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    now_ms: i64,
) -> DomainResult<bool> {
    if let Some((source_id, target_date)) = parse_virtual_task_id(task_id) {
        let source_owned = source_id.to_string();
        let _ = materialize_virtual_occurrence(
            snapshot,
            &source_owned,
            target_date,
            false,
            true,
            now_ms,
        )?;
        return Ok(true);
    }
    let idx = snapshot
        .tasks
        .iter()
        .position(|t| t.id == task_id)
        .ok_or_else(|| DomainError::TaskNotFound(task_id.to_string()))?;
    let next_cancelled = !snapshot.tasks[idx].is_cancelled();
    snapshot.tasks[idx].cancelled = Some(next_cancelled);
    if next_cancelled {
        snapshot.tasks[idx].completed = false;
        snapshot.tasks[idx].completed_at = None;
    }
    snapshot.tasks[idx].updated_at = now_ms;

    if snapshot.tasks[idx].repeat_config.is_some() {
        if next_cancelled {
            if let Some(next_id) = spawn_next_occurrence_for_completed(snapshot, idx, now_ms) {
                snapshot.tasks[idx].next_occurrence_id = Some(next_id);
            }
        } else {
            try_rollback_untouched_next(snapshot, idx);
        }
    }
    snapshot.updated_at = now_ms;
    Ok(next_cancelled)
}

/// Splits a single recurring occurrence out as standalone and advances the series forward.
///
/// Future untouched chain items after `task_id` are removed (tombstoned), `task_id`'s local date
/// is added to `excluded_dates` of the series, `task_id` becomes standalone, and the next
/// future occurrence is spawned when within `RepeatConfig` limits.
///
/// # Errors
/// Returns `DomainError::TaskNotFound` if `task_id` is missing.
pub fn split_recurring_task(
    snapshot: &mut TasksFileSnapshot,
    task_id: &str,
    now_ms: i64,
) -> DomainResult<Option<String>> {
    let idx = snapshot
        .tasks
        .iter()
        .position(|t| t.id == task_id)
        .ok_or_else(|| DomainError::TaskNotFound(task_id.to_string()))?;
    let source = snapshot.tasks[idx].clone();
    let Some(mut cfg) = source.repeat_config.clone() else {
        return Ok(None);
    };

    let anchor_ms = source.due_date.or(source.scheduled_date).unwrap_or(now_ms);
    let anchor_day_ms = naive_date_to_local_midnight_ms(local_ms_to_naive_date(anchor_ms));
    let excluded = cfg.excluded_dates.get_or_insert_with(Vec::new);
    if !excluded
        .iter()
        .any(|&ts| local_ms_to_naive_date(ts) == local_ms_to_naive_date(anchor_day_ms))
    {
        excluded.push(anchor_day_ms);
    }

    let mut future_ids = HashSet::new();
    let mut cursor = source.next_occurrence_id;
    while let Some(cid) = cursor.take() {
        if future_ids.contains(&cid) {
            break;
        }
        if let Some(t) = snapshot.tasks.iter().find(|t| t.id == cid).cloned() {
            let group = collect_delete_ids(&snapshot.tasks, &t, &cid, false);
            future_ids.extend(group);
            cursor = t.next_occurrence_id;
        }
    }
    if !future_ids.is_empty() {
        snapshot.tasks.retain(|t| !future_ids.contains(&t.id));
    }

    let Some(src_idx) = snapshot.tasks.iter().position(|t| t.id == task_id) else {
        return Ok(None);
    };
    snapshot.tasks[src_idx].repeat_config = Some(cfg);
    snapshot.tasks[src_idx].next_occurrence_id = None;
    let spawned_id = spawn_next_occurrence_for_completed(snapshot, src_idx, now_ms);

    if !future_ids.is_empty() {
        let tombstones = snapshot
            .tombstones
            .get_or_insert_with(TombstonesRecord::default);
        for fid in &future_ids {
            if spawned_id.as_deref() != Some(fid.as_str()) {
                tombstones.tasks.insert(fid.clone(), now_ms);
            }
        }
    }

    if let Some(s_idx) = snapshot.tasks.iter().position(|t| t.id == task_id) {
        snapshot.tasks[s_idx].repeat_config = None;
        snapshot.tasks[s_idx].series_id = None;
        snapshot.tasks[s_idx].occurrences_count = None;
        snapshot.tasks[s_idx].next_occurrence_id = None;
        snapshot.tasks[s_idx].updated_at = now_ms;
    }
    for t in &mut snapshot.tasks {
        if t.next_occurrence_id.as_deref() == Some(task_id) {
            t.next_occurrence_id.clone_from(&spawned_id);
            t.updated_at = now_ms;
        }
    }
    snapshot.updated_at = now_ms;
    Ok(spawned_id)
}

fn scan_catchup_horizon(
    anchor_ms: i64,
    cfg: &RepeatConfig,
    initial_count: u32,
    today: NaiveDate,
) -> (Option<i64>, Option<i64>, u32) {
    const MAX_MISSED_STEPS: u32 = 3660;
    let mut cursor_ms = anchor_ms;
    let mut count = initial_count;
    let mut last_missed: Option<i64> = None;

    for _ in 0..MAX_MISSED_STEPS {
        if cfg.end_mode.as_deref() == Some("occurrences")
            && let Some(limit) = cfg.end_occurrences
            && count + 1 >= limit
        {
            return (last_missed, None, count.saturating_sub(initial_count));
        }
        let Some(candidate_mid) = calculate_next_occurrence(cursor_ms, cfg, count) else {
            return (last_missed, None, count.saturating_sub(initial_count));
        };
        count += 1;
        if local_ms_to_naive_date(candidate_mid) >= today {
            return (
                last_missed,
                Some(candidate_mid),
                count.saturating_sub(initial_count),
            );
        }
        last_missed = Some(candidate_mid);
        cursor_ms = candidate_mid;
    }
    (last_missed, None, count.saturating_sub(initial_count))
}

fn shift_task_dates_to_midnight(task: &mut TaskRecord, target_mid_ms: i64, now_ms: i64) {
    let target_date = local_ms_to_naive_date(target_mid_ms);
    let old_anchor = task.due_date.or(task.scheduled_date).unwrap_or(now_ms);
    let next_due = preserve_time_of_day(old_anchor, target_date);
    let next_sched = shift_scheduled_date(task.scheduled_date, task.due_date, target_date);
    let shift_ms = next_due - old_anchor;
    let has_time = task.has_time.unwrap_or(false) || has_explicit_time(next_due);
    task.reminders = clone_reminders_for_next_date(
        task.reminders.as_ref(),
        Some(old_anchor),
        next_due,
        shift_ms,
        has_time,
    );
    task.due_date = if task.due_date.is_some() || task.scheduled_date.is_none() {
        Some(next_due)
    } else {
        None
    };
    task.scheduled_date = next_sched;
    task.updated_at = now_ms;
}

fn materialize_catchup_target(
    snapshot: &mut TasksFileSnapshot,
    source: &TaskRecord,
    series_id: &str,
    target_mid_ms: i64,
    next_count: u32,
    now_ms: i64,
) -> Option<String> {
    let target_date = local_ms_to_naive_date(target_mid_ms);
    let existing_id = snapshot
        .tasks
        .iter()
        .find(|t| {
            t.id != source.id
                && t.parent_id.is_none()
                && !t.is_cancelled()
                && t.series_id.as_deref() == Some(series_id)
                && t.due_date
                    .or(t.scheduled_date)
                    .is_some_and(|ms| local_ms_to_naive_date(ms) == target_date)
        })
        .map(|t| t.id.clone());

    if let Some(eid) = existing_id {
        if let Some(ex) = snapshot.tasks.iter_mut().find(|t| t.id == eid)
            && ex.repeat_config.is_none()
            && !ex.completed
        {
            ex.repeat_config.clone_from(&source.repeat_config);
            ex.series_id = Some(series_id.to_string());
            ex.updated_at = now_ms;
        }
        return Some(eid);
    }

    let new_id = build_deterministic_occurrence_id(series_id, target_date);
    if snapshot
        .tombstones
        .as_ref()
        .is_some_and(|tb| tb.tasks.contains_key(&new_id))
    {
        return None;
    }
    let mut next_task = source.clone();
    next_task.id.clone_from(&new_id);
    next_task.series_id = Some(series_id.to_string());
    next_task.completed = false;
    next_task.completed_at = None;
    next_task.cancelled = Some(false);
    next_task.created_at = now_ms;
    next_task.occurrences_count = Some(next_count);
    next_task.next_occurrence_id = None;
    next_task.google_task_id = None;
    next_task.google_task_list_id = None;
    next_task.google_remote_updated_at = None;
    next_task.google_etag = None;
    shift_task_dates_to_midnight(&mut next_task, target_mid_ms, now_ms);
    let cloned_subtasks = clone_subtasks_tree(&source.id, &new_id, &snapshot.tasks, now_ms);
    snapshot.tasks.push(next_task);
    snapshot.tasks.extend(cloned_subtasks);
    Some(new_id)
}

/// Catches up overdue open recurring tasks so today's occurrence appears without flooding history.
///
/// Keeps at most one overdue occurrence per series at the most recent missed date and spawns/links
/// the next active occurrence on or after `now_ms`'s local date while honoring tombstones.
pub fn auto_spawn_missed_tasks(snapshot: &mut TasksFileSnapshot, now_ms: i64) -> bool {
    let today = local_ms_to_naive_date(now_ms);
    let mut changed = false;

    let series_links: HashMap<String, String> = snapshot
        .tasks
        .iter()
        .map(|t| {
            (
                t.id.clone(),
                t.series_id.clone().unwrap_or_else(|| t.id.clone()),
            )
        })
        .collect();
    let active_ids: HashSet<String> = snapshot
        .tasks
        .iter()
        .filter(|t| !t.is_cancelled() && !t.is_trashed())
        .map(|t| t.id.clone())
        .collect();
    let overdue_series: HashSet<String> = snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.completed
                && !t.is_cancelled()
                && !t.is_trashed()
                && t.due_date
                    .or(t.scheduled_date)
                    .is_some_and(|ms| local_ms_to_naive_date(ms) < today)
        })
        .filter_map(|t| t.series_id.clone())
        .collect();

    let candidates: Vec<TaskRecord> = snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.completed
                && !t.is_cancelled()
                && !t.is_trashed()
                && t.repeat_config.is_some()
                && t.next_occurrence_id
                    .as_ref()
                    .is_none_or(|nid| !active_ids.contains(nid))
                && t.due_date
                    .or(t.scheduled_date)
                    .is_some_and(|ms| local_ms_to_naive_date(ms) < today)
        })
        .cloned()
        .collect();

    for source in candidates {
        let Some(cfg) = source.repeat_config.clone() else {
            continue;
        };
        let series_id = series_links
            .get(&source.id)
            .cloned()
            .unwrap_or_else(|| source.id.clone());
        let anchor_ms = source.due_date.or(source.scheduled_date).unwrap_or(now_ms);
        let base_count = source.occurrences_count.unwrap_or(0);
        let (last_missed, next_active, steps) =
            scan_catchup_horizon(anchor_ms, &cfg, base_count, today);
        let next_count = base_count + steps.max(1);
        let other_overdue = overdue_series.contains(&series_id)
            && snapshot.tasks.iter().any(|t| {
                t.id != source.id
                    && t.series_id.as_deref() == Some(series_id.as_str())
                    && !t.completed
                    && !t.is_cancelled()
                    && t.parent_id.is_none()
                    && t.due_date
                        .or(t.scheduled_date)
                        .is_some_and(|ms| local_ms_to_naive_date(ms) < today)
            });

        if let Some(target_mid) = next_active {
            if other_overdue {
                if let Some(task) = snapshot.tasks.iter_mut().find(|t| t.id == source.id) {
                    shift_task_dates_to_midnight(task, target_mid, now_ms);
                    task.series_id = Some(series_id);
                    task.occurrences_count = Some(next_count.saturating_sub(1));
                    changed = true;
                }
                continue;
            }
            if let Some(spawned_id) = materialize_catchup_target(
                snapshot, &source, &series_id, target_mid, next_count, now_ms,
            ) && let Some(task) = snapshot.tasks.iter_mut().find(|t| t.id == source.id)
            {
                if let Some(missed_mid) = last_missed {
                    shift_task_dates_to_midnight(task, missed_mid, now_ms);
                }
                task.series_id = Some(series_id);
                task.repeat_config = None;
                task.next_occurrence_id = Some(spawned_id);
                task.updated_at = now_ms;
                changed = true;
            }
        } else if let Some(missed_mid) = last_missed
            && !other_overdue
            && let Some(spawned_id) = materialize_catchup_target(
                snapshot, &source, &series_id, missed_mid, next_count, now_ms,
            )
            && let Some(task) = snapshot.tasks.iter_mut().find(|t| t.id == source.id)
        {
            task.series_id = Some(series_id);
            task.repeat_config = None;
            task.next_occurrence_id = Some(spawned_id);
            task.updated_at = now_ms;
            changed = true;
        }
    }

    if changed {
        snapshot.updated_at = now_ms;
    }
    changed
}
