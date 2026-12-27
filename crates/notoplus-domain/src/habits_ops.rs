use crate::error::{DomainError, DomainResult};
use crate::models::{
    HabitFrequency, HabitGoalType, HabitLogRecord, HabitLogStatus, HabitRecord,
    HabitReminderConfig, HabitTimeOfDay, TasksFileSnapshot, TombstonesRecord, format_date_ymd,
    habit_log_id, parse_date_ymd, parse_habit_hhmm,
};
use crate::recurrence::local_ms_to_naive_date;
use chrono::{DateTime, Datelike, Days, Local, NaiveDate, NaiveTime, TimeZone, Weekday};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct HabitUpsertInput {
    pub name: String,
    pub description: Option<String>,
    pub icon: String,
    pub color: String,
    pub goal_type: HabitGoalType,
    pub target_value: u32,
    pub step_value: u32,
    pub unit: String,
    pub frequency: HabitFrequency,
    pub time_of_day: HabitTimeOfDay,
    pub reminder: Option<HabitReminderConfig>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HabitStats {
    pub current_streak: u32,
    pub best_streak: u32,
    pub is_weekly_streak: bool,
    pub total_completions: u32,
    pub completion_rate_30d: u32,
    pub this_week_count: u32,
    pub this_week_target: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HabitHeatmapCell {
    pub date_ymd: String,
    pub value: u32,
    pub target: u32,
    pub status: Option<HabitLogStatus>,
    /// Intensity level `0..=4` (`0` = empty, `1..=3` = partial, `4` = completed or skipped marker).
    pub level: u8,
    pub scheduled: bool,
}

#[derive(Debug, Clone)]
pub struct HabitDayRow {
    pub habit: HabitRecord,
    pub date_ymd: String,
    pub value: u32,
    pub target: u32,
    pub is_done: bool,
    pub is_skipped: bool,
    pub scheduled_today: bool,
    pub note: Option<String>,
    pub stats: HabitStats,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueHabitAlert {
    pub habit_id: String,
    pub alert_key: String,
    pub title: String,
    pub time_label: String,
    pub is_alarm: bool,
}

fn weekday_to_sun0(wd: Weekday) -> u8 {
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

fn week_monday(date: NaiveDate) -> NaiveDate {
    let offset = u64::from(date.weekday().num_days_from_monday());
    date.checked_sub_days(Days::new(offset)).unwrap_or(date)
}

fn normalize_frequency(freq: HabitFrequency) -> HabitFrequency {
    match freq {
        HabitFrequency::Daily => HabitFrequency::Daily,
        HabitFrequency::SpecificDays { mut days } => {
            days.retain(|&d| d <= 6);
            days.sort_unstable();
            days.dedup();
            if days.is_empty() {
                HabitFrequency::Daily
            } else {
                HabitFrequency::SpecificDays { days }
            }
        }
        HabitFrequency::TimesPerWeek { target_per_week } => HabitFrequency::TimesPerWeek {
            target_per_week: target_per_week.clamp(1, 7),
        },
    }
}

fn normalize_reminder(rem: Option<HabitReminderConfig>) -> Option<HabitReminderConfig> {
    let mut cfg = rem?;
    if parse_habit_hhmm(&cfg.time_hhmm).is_none() {
        cfg.time_hhmm = "09:00".to_string();
    }
    Some(cfg)
}

#[must_use]
pub fn is_habit_scheduled_on_date(habit: &HabitRecord, date: NaiveDate) -> bool {
    if let Some(start) = habit.start_date_ymd.as_deref().and_then(parse_date_ymd)
        && date < start
    {
        return false;
    }
    match &habit.frequency {
        HabitFrequency::Daily | HabitFrequency::TimesPerWeek { .. } => true,
        HabitFrequency::SpecificDays { days } => {
            days.is_empty() || days.contains(&weekday_to_sun0(date.weekday()))
        }
    }
}

#[must_use]
pub fn is_log_completed(habit: &HabitRecord, log: &HabitLogRecord) -> bool {
    log.status == HabitLogStatus::Done
        && (habit.goal_type == HabitGoalType::Check || log.value >= habit.effective_target())
}

/// Creates a new habit in `snapshot` and returns its generated UUID.
///
/// # Errors
/// Returns `DomainError::Validation` if the habit name is blank.
pub fn create_habit_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    input: HabitUpsertInput,
    now_ms: i64,
) -> DomainResult<String> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(DomainError::Validation(
            "Habit name cannot be empty".to_string(),
        ));
    }
    let id = uuid::Uuid::new_v4().to_string();
    let order = f64::from(u32::try_from(snapshot.habits.len()).unwrap_or(u32::MAX));
    let start_ymd = format_date_ymd(local_ms_to_naive_date(now_ms));
    let icon = if input.icon.trim().is_empty() {
        "flame".to_string()
    } else {
        input.icon.trim().to_string()
    };
    let color = if input.color.trim().is_empty() {
        "#4772FA".to_string()
    } else {
        input.color.trim().to_string()
    };
    snapshot.habits.push(HabitRecord {
        id: id.clone(),
        name,
        description: input
            .description
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        icon,
        color,
        goal_type: input.goal_type,
        target_value: input.target_value.max(1),
        step_value: input.step_value.max(1),
        unit: input.unit.trim().to_string(),
        frequency: normalize_frequency(input.frequency),
        time_of_day: input.time_of_day,
        reminder: normalize_reminder(input.reminder),
        start_date_ymd: Some(start_ymd),
        archived: false,
        order: Some(order),
        created_at: now_ms,
        updated_at: now_ms,
        ..HabitRecord::default()
    });
    snapshot.updated_at = now_ms;
    Ok(id)
}

/// Updates an existing habit in `snapshot`.
///
/// # Errors
/// Returns `DomainError::Validation` if the name is blank or the habit ID is not found.
pub fn update_habit_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    habit_id: &str,
    input: HabitUpsertInput,
    now_ms: i64,
) -> DomainResult<()> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(DomainError::Validation(
            "Habit name cannot be empty".to_string(),
        ));
    }
    let habit = snapshot
        .habits
        .iter_mut()
        .find(|h| h.id == habit_id)
        .ok_or_else(|| DomainError::Validation(format!("Habit not found: {habit_id}")))?;
    habit.name = name;
    habit.description = input
        .description
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    if !input.icon.trim().is_empty() {
        habit.icon = input.icon.trim().to_string();
    }
    if !input.color.trim().is_empty() {
        habit.color = input.color.trim().to_string();
    }
    habit.goal_type = input.goal_type;
    habit.target_value = input.target_value.max(1);
    habit.step_value = input.step_value.max(1);
    habit.unit = input.unit.trim().to_string();
    habit.frequency = normalize_frequency(input.frequency);
    habit.time_of_day = input.time_of_day;
    habit.reminder = normalize_reminder(input.reminder);
    habit.updated_at = now_ms;
    snapshot.updated_at = now_ms;
    Ok(())
}

/// Toggles archive status on a habit.
///
/// # Errors
/// Returns `DomainError::Validation` if the habit does not exist.
pub fn toggle_archive_habit_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    habit_id: &str,
    now_ms: i64,
) -> DomainResult<bool> {
    let habit = snapshot
        .habits
        .iter_mut()
        .find(|h| h.id == habit_id)
        .ok_or_else(|| DomainError::Validation(format!("Habit not found: {habit_id}")))?;
    habit.archived = !habit.archived;
    let next = habit.archived;
    habit.updated_at = now_ms;
    snapshot.updated_at = now_ms;
    Ok(next)
}

/// Deletes a habit and all its logs, recording sync tombstones for both.
///
/// # Errors
/// Returns `DomainError::Validation` if the habit does not exist.
pub fn delete_habit_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    habit_id: &str,
    now_ms: i64,
) -> DomainResult<()> {
    let before = snapshot.habits.len();
    snapshot.habits.retain(|h| h.id != habit_id);
    if snapshot.habits.len() == before {
        return Err(DomainError::Validation(format!(
            "Habit not found: {habit_id}"
        )));
    }
    let removed_logs: Vec<String> = snapshot
        .habit_logs
        .iter()
        .filter(|l| l.habit_id == habit_id)
        .map(|l| l.id.clone())
        .collect();
    snapshot.habit_logs.retain(|l| l.habit_id != habit_id);
    let tomb = snapshot
        .tombstones
        .get_or_insert_with(TombstonesRecord::default);
    tomb.habits.insert(habit_id.to_string(), now_ms);
    for log_id in removed_logs {
        tomb.habit_logs.insert(log_id, now_ms);
    }
    snapshot.updated_at = now_ms;
    Ok(())
}

fn remove_habit_log(snapshot: &mut TasksFileSnapshot, log_id: &str, now_ms: i64) {
    let before = snapshot.habit_logs.len();
    snapshot.habit_logs.retain(|l| l.id != log_id);
    if snapshot.habit_logs.len() != before {
        let tomb = snapshot
            .tombstones
            .get_or_insert_with(TombstonesRecord::default);
        tomb.habit_logs.insert(log_id.to_string(), now_ms);
        snapshot.updated_at = now_ms;
    }
}

/// Toggles check-in completion for `habit_id` on `date`.
/// For `Check` habits, flips between `Done` and cleared.
/// For `Count` habits, fills to `target_value` if incomplete, or clears back to 0 if already complete.
///
/// # Errors
/// Returns `DomainError::Validation` if `habit_id` does not exist.
pub fn toggle_habit_checkin_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    habit_id: &str,
    date: NaiveDate,
    now_ms: i64,
) -> DomainResult<bool> {
    let habit = snapshot
        .habits
        .iter()
        .find(|h| h.id == habit_id)
        .cloned()
        .ok_or_else(|| DomainError::Validation(format!("Habit not found: {habit_id}")))?;
    let date_ymd = format_date_ymd(date);
    let log_id = habit_log_id(habit_id, &date_ymd);
    let already_done = snapshot
        .habit_logs
        .iter()
        .find(|l| l.id == log_id)
        .is_some_and(|l| is_log_completed(&habit, l));

    if already_done {
        remove_habit_log(snapshot, &log_id, now_ms);
        return Ok(false);
    }

    let target = habit.effective_target();
    if let Some(tomb) = snapshot.tombstones.as_mut() {
        tomb.habit_logs.remove(&log_id);
    }
    if let Some(existing) = snapshot.habit_logs.iter_mut().find(|l| l.id == log_id) {
        existing.value = target;
        existing.status = HabitLogStatus::Done;
        existing.updated_at = now_ms;
    } else {
        snapshot.habit_logs.push(HabitLogRecord {
            id: log_id,
            habit_id: habit_id.to_string(),
            date_ymd,
            value: target,
            status: HabitLogStatus::Done,
            note: None,
            created_at: now_ms,
            updated_at: now_ms,
            ..HabitLogRecord::default()
        });
    }
    snapshot.updated_at = now_ms;
    Ok(true)
}

/// Adjusts the numeric progress value of a habit on `date` by `delta` (clamped at 0).
/// Removes the log entry if the resulting value becomes 0 and there is no note.
///
/// # Errors
/// Returns `DomainError::Validation` if `habit_id` does not exist.
pub fn increment_habit_log_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    habit_id: &str,
    date: NaiveDate,
    delta: i32,
    now_ms: i64,
) -> DomainResult<u32> {
    if !snapshot.habits.iter().any(|h| h.id == habit_id) {
        return Err(DomainError::Validation(format!(
            "Habit not found: {habit_id}"
        )));
    }
    let date_ymd = format_date_ymd(date);
    let log_id = habit_log_id(habit_id, &date_ymd);
    let current = snapshot
        .habit_logs
        .iter()
        .find(|l| l.id == log_id && l.status == HabitLogStatus::Done)
        .map_or(0, |l| l.value);
    let next_val = if delta >= 0 {
        current.saturating_add(delta.unsigned_abs())
    } else {
        current.saturating_sub(delta.unsigned_abs())
    };

    if next_val == 0 {
        let keep_note = snapshot
            .habit_logs
            .iter()
            .find(|l| l.id == log_id)
            .and_then(|l| l.note.as_deref())
            .is_some_and(|n| !n.trim().is_empty());
        if !keep_note {
            remove_habit_log(snapshot, &log_id, now_ms);
            return Ok(0);
        }
    }

    if let Some(tomb) = snapshot.tombstones.as_mut() {
        tomb.habit_logs.remove(&log_id);
    }
    if let Some(existing) = snapshot.habit_logs.iter_mut().find(|l| l.id == log_id) {
        existing.value = next_val;
        existing.status = HabitLogStatus::Done;
        existing.updated_at = now_ms;
    } else {
        snapshot.habit_logs.push(HabitLogRecord {
            id: log_id,
            habit_id: habit_id.to_string(),
            date_ymd,
            value: next_val,
            status: HabitLogStatus::Done,
            note: None,
            created_at: now_ms,
            updated_at: now_ms,
            ..HabitLogRecord::default()
        });
    }
    snapshot.updated_at = now_ms;
    Ok(next_val)
}

/// Toggles `Skipped` status on `date` (preserves streak without counting as a completion).
///
/// # Errors
/// Returns `DomainError::Validation` if `habit_id` does not exist.
pub fn toggle_habit_skip_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    habit_id: &str,
    date: NaiveDate,
    note: Option<&str>,
    now_ms: i64,
) -> DomainResult<bool> {
    if !snapshot.habits.iter().any(|h| h.id == habit_id) {
        return Err(DomainError::Validation(format!(
            "Habit not found: {habit_id}"
        )));
    }
    let date_ymd = format_date_ymd(date);
    let log_id = habit_log_id(habit_id, &date_ymd);
    let already_skipped = snapshot
        .habit_logs
        .iter()
        .find(|l| l.id == log_id)
        .is_some_and(|l| l.status == HabitLogStatus::Skipped);
    if already_skipped {
        remove_habit_log(snapshot, &log_id, now_ms);
        return Ok(false);
    }
    let clean_note = note
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if let Some(tomb) = snapshot.tombstones.as_mut() {
        tomb.habit_logs.remove(&log_id);
    }
    if let Some(existing) = snapshot.habit_logs.iter_mut().find(|l| l.id == log_id) {
        existing.value = 0;
        existing.status = HabitLogStatus::Skipped;
        if clean_note.is_some() {
            existing.note = clean_note;
        }
        existing.updated_at = now_ms;
    } else {
        snapshot.habit_logs.push(HabitLogRecord {
            id: log_id,
            habit_id: habit_id.to_string(),
            date_ymd,
            value: 0,
            status: HabitLogStatus::Skipped,
            note: clean_note,
            created_at: now_ms,
            updated_at: now_ms,
            ..HabitLogRecord::default()
        });
    }
    snapshot.updated_at = now_ms;
    Ok(true)
}

/// Updates the daily note for `habit_id` on `date`.
///
/// # Errors
/// Returns `DomainError::Validation` if `habit_id` does not exist.
pub fn update_habit_log_note_in_snapshot(
    snapshot: &mut TasksFileSnapshot,
    habit_id: &str,
    date: NaiveDate,
    note: &str,
    now_ms: i64,
) -> DomainResult<()> {
    if !snapshot.habits.iter().any(|h| h.id == habit_id) {
        return Err(DomainError::Validation(format!(
            "Habit not found: {habit_id}"
        )));
    }
    let date_ymd = format_date_ymd(date);
    let log_id = habit_log_id(habit_id, &date_ymd);
    let clean = note.trim();
    if let Some(existing) = snapshot.habit_logs.iter_mut().find(|l| l.id == log_id) {
        existing.note = (!clean.is_empty()).then(|| clean.to_string());
        existing.updated_at = now_ms;
        snapshot.updated_at = now_ms;
    } else if !clean.is_empty() {
        if let Some(tomb) = snapshot.tombstones.as_mut() {
            tomb.habit_logs.remove(&log_id);
        }
        snapshot.habit_logs.push(HabitLogRecord {
            id: log_id,
            habit_id: habit_id.to_string(),
            date_ymd,
            value: 0,
            status: HabitLogStatus::Done,
            note: Some(clean.to_string()),
            created_at: now_ms,
            updated_at: now_ms,
            ..HabitLogRecord::default()
        });
        snapshot.updated_at = now_ms;
    }
    Ok(())
}

fn build_log_map_for_habit<'a>(
    habit_id: &str,
    logs: &'a [HabitLogRecord],
) -> HashMap<NaiveDate, &'a HabitLogRecord> {
    let mut map = HashMap::new();
    for log in logs {
        if log.habit_id == habit_id
            && let Some(d) = parse_date_ymd(&log.date_ymd)
        {
            map.insert(d, log);
        }
    }
    map
}

fn compute_daily_streaks(
    habit: &HabitRecord,
    by_date: &HashMap<NaiveDate, &HabitLogRecord>,
    today: NaiveDate,
) -> (u32, u32) {
    let start_bound = habit
        .start_date_ymd
        .as_deref()
        .and_then(parse_date_ymd)
        .into_iter()
        .chain(by_date.keys().copied())
        .min()
        .unwrap_or(today);

    // Current streak walking backwards from today (allow today to be pending without breaking streak).
    let today_has_entry = by_date
        .get(&today)
        .is_some_and(|l| is_log_completed(habit, l) || l.status == HabitLogStatus::Skipped);
    let mut cursor = if !today_has_entry && is_habit_scheduled_on_date(habit, today) {
        today.checked_sub_days(Days::new(1)).unwrap_or(today)
    } else {
        today
    };
    let mut current_streak = 0_u32;
    let mut steps = 0_u32;
    while cursor >= start_bound && steps < 1095 {
        steps += 1;
        if let Some(log) = by_date.get(&cursor) {
            if is_log_completed(habit, log) {
                current_streak += 1;
            } else if log.status != HabitLogStatus::Skipped
                && is_habit_scheduled_on_date(habit, cursor)
            {
                break;
            }
        } else if is_habit_scheduled_on_date(habit, cursor) {
            break;
        }
        let Some(prev) = cursor.checked_sub_days(Days::new(1)) else {
            break;
        };
        cursor = prev;
    }

    // Best streak walking forward chronologically.
    let mut best_streak = 0_u32;
    let mut run = 0_u32;
    let mut d = start_bound;
    let mut guard = 0_u32;
    while d <= today && guard < 3650 {
        guard += 1;
        if let Some(log) = by_date.get(&d) {
            if is_log_completed(habit, log) {
                run += 1;
                best_streak = best_streak.max(run);
            } else if log.status != HabitLogStatus::Skipped && is_habit_scheduled_on_date(habit, d)
            {
                run = 0;
            }
        } else if is_habit_scheduled_on_date(habit, d) && d < today {
            run = 0;
        }
        let Some(next) = d.checked_add_days(Days::new(1)) else {
            break;
        };
        d = next;
    }
    (current_streak, best_streak.max(current_streak))
}

fn compute_weekly_streaks(
    habit: &HabitRecord,
    by_date: &HashMap<NaiveDate, &HabitLogRecord>,
    today: NaiveDate,
    target_per_week: u8,
) -> (u32, u32) {
    let target = u32::from(target_per_week.clamp(1, 7));
    let mut week_done: HashMap<NaiveDate, u32> = HashMap::new();
    let mut week_skip: HashMap<NaiveDate, u32> = HashMap::new();
    for (&d, &log) in by_date {
        let mon = week_monday(d);
        if is_log_completed(habit, log) {
            *week_done.entry(mon).or_insert(0) += 1;
        } else if log.status == HabitLogStatus::Skipped {
            *week_skip.entry(mon).or_insert(0) += 1;
        }
    }
    let this_mon = week_monday(today);
    let start_mon = habit
        .start_date_ymd
        .as_deref()
        .and_then(parse_date_ymd)
        .into_iter()
        .chain(by_date.keys().copied())
        .min()
        .map_or(this_mon, week_monday);

    let this_done = week_done.get(&this_mon).copied().unwrap_or(0);
    let this_skip = week_skip.get(&this_mon).copied().unwrap_or(0);
    let mut cursor = if this_done >= target || this_done + this_skip >= target {
        this_mon
    } else {
        this_mon.checked_sub_days(Days::new(7)).unwrap_or(this_mon)
    };
    let mut current = 0_u32;
    let mut steps = 0_u32;
    while cursor >= start_mon && steps < 260 {
        steps += 1;
        let done = week_done.get(&cursor).copied().unwrap_or(0);
        let skip = week_skip.get(&cursor).copied().unwrap_or(0);
        if done >= target {
            current += 1;
        } else if done + skip < target {
            break;
        }
        let Some(prev) = cursor.checked_sub_days(Days::new(7)) else {
            break;
        };
        cursor = prev;
    }

    let mut best = 0_u32;
    let mut run = 0_u32;
    let mut w = start_mon;
    let mut guard = 0_u32;
    while w <= this_mon && guard < 520 {
        guard += 1;
        let done = week_done.get(&w).copied().unwrap_or(0);
        let skip = week_skip.get(&w).copied().unwrap_or(0);
        if done >= target {
            run += 1;
            best = best.max(run);
        } else if w < this_mon && done + skip < target {
            run = 0;
        }
        let Some(next) = w.checked_add_days(Days::new(7)) else {
            break;
        };
        w = next;
    }
    (current, best.max(current))
}

/// Computes current/best streak, total completions, 30-day completion rate, and weekly progress.
#[must_use]
pub fn compute_habit_stats(
    habit: &HabitRecord,
    logs: &[HabitLogRecord],
    today: NaiveDate,
) -> HabitStats {
    let by_date = build_log_map_for_habit(&habit.id, logs);
    let total_completions = u32::try_from(
        by_date
            .values()
            .filter(|l| is_log_completed(habit, l))
            .count(),
    )
    .unwrap_or(u32::MAX);

    let (is_weekly_streak, current_streak, best_streak, this_week_target) = match &habit.frequency {
        HabitFrequency::TimesPerWeek { target_per_week } => {
            let (cur, best) = compute_weekly_streaks(habit, &by_date, today, *target_per_week);
            (true, cur, best, u32::from((*target_per_week).clamp(1, 7)))
        }
        HabitFrequency::Daily => {
            let (cur, best) = compute_daily_streaks(habit, &by_date, today);
            (false, cur, best, 7)
        }
        HabitFrequency::SpecificDays { days } => {
            let (cur, best) = compute_daily_streaks(habit, &by_date, today);
            let wk = u32::try_from(days.len()).unwrap_or(7).clamp(1, 7);
            (false, cur, best, wk)
        }
    };

    let mon = week_monday(today);
    let mut this_week_count = 0_u32;
    for off in 0..7_u64 {
        if let Some(d) = mon.checked_add_days(Days::new(off))
            && by_date.get(&d).is_some_and(|l| is_log_completed(habit, l))
        {
            this_week_count += 1;
        }
    }

    let window_start = today.checked_sub_days(Days::new(29)).unwrap_or(today).max(
        habit
            .start_date_ymd
            .as_deref()
            .and_then(parse_date_ymd)
            .unwrap_or(today),
    );
    let mut denom = 0_u32;
    let mut hits = 0_u32;
    let mut d = window_start;
    while d <= today {
        let log = by_date.get(&d).copied();
        let skipped = log.is_some_and(|l| l.status == HabitLogStatus::Skipped);
        let done = log.is_some_and(|l| is_log_completed(habit, l));
        if done {
            hits += 1;
            denom += 1;
        } else if !skipped && is_habit_scheduled_on_date(habit, d) {
            denom += 1;
        }
        let Some(next) = d.checked_add_days(Days::new(1)) else {
            break;
        };
        d = next;
    }
    let completion_rate_30d = hits
        .saturating_mul(100)
        .checked_div(denom)
        .map_or(0, |v| v.min(100));

    HabitStats {
        current_streak,
        best_streak,
        is_weekly_streak,
        total_completions,
        completion_rate_30d,
        this_week_count,
        this_week_target,
    }
}

/// Builds a GitHub-style heatmap grid ending on the Sunday of `end_date`'s week spanning `weeks`.
#[must_use]
pub fn build_habit_heatmap(
    habit: &HabitRecord,
    logs: &[HabitLogRecord],
    end_date: NaiveDate,
    weeks: u32,
) -> Vec<HabitHeatmapCell> {
    let clamped_weeks = weeks.clamp(4, 53);
    let end_mon = week_monday(end_date);
    let end_sun = end_mon.checked_add_days(Days::new(6)).unwrap_or(end_date);
    let total_days = u64::from(clamped_weeks) * 7;
    let start = end_sun
        .checked_sub_days(Days::new(total_days.saturating_sub(1)))
        .unwrap_or(end_mon);
    let by_date = build_log_map_for_habit(&habit.id, logs);
    let target = habit.effective_target();
    let mut cells = Vec::with_capacity(usize::try_from(total_days).unwrap_or(182));

    let mut d = start;
    for _ in 0..total_days {
        let log = by_date.get(&d).copied();
        let value = log.map_or(0, |l| l.value);
        let status = log.map(|l| l.status);
        let level = match status {
            Some(HabitLogStatus::Skipped) => 1,
            Some(HabitLogStatus::Done)
                if value >= target || habit.goal_type == HabitGoalType::Check =>
            {
                4
            }
            Some(HabitLogStatus::Done) if value > 0 => {
                let pct = value.saturating_mul(100) / target.max(1);
                if pct >= 66 {
                    3
                } else if pct >= 33 {
                    2
                } else {
                    1
                }
            }
            _ => 0,
        };
        cells.push(HabitHeatmapCell {
            date_ymd: format_date_ymd(d),
            value,
            target,
            status,
            level,
            scheduled: is_habit_scheduled_on_date(habit, d),
        });
        let Some(next) = d.checked_add_days(Days::new(1)) else {
            break;
        };
        d = next;
    }
    cells
}

/// Projects all habits (optionally including archived) for `date` along with live stats.
#[must_use]
pub fn list_habits_for_date(
    snapshot: &TasksFileSnapshot,
    date: NaiveDate,
    include_archived: bool,
) -> Vec<HabitDayRow> {
    let date_ymd = format_date_ymd(date);
    let mut habits: Vec<&HabitRecord> = snapshot
        .habits
        .iter()
        .filter(|h| include_archived || !h.archived)
        .collect();
    habits.sort_by(|a, b| {
        a.archived
            .cmp(&b.archived)
            .then_with(|| {
                a.order
                    .unwrap_or(f64::INFINITY)
                    .total_cmp(&b.order.unwrap_or(f64::INFINITY))
            })
            .then_with(|| a.created_at.cmp(&b.created_at))
            .then_with(|| a.name.cmp(&b.name))
    });

    let mut rows = Vec::with_capacity(habits.len());
    for habit in habits {
        let log_id = habit_log_id(&habit.id, &date_ymd);
        let log = snapshot.habit_logs.iter().find(|l| l.id == log_id);
        let value = log.map_or(0, |l| l.value);
        let is_done = log.is_some_and(|l| is_log_completed(habit, l));
        let is_skipped = log.is_some_and(|l| l.status == HabitLogStatus::Skipped);
        let note = log.and_then(|l| l.note.clone());
        let stats = compute_habit_stats(habit, &snapshot.habit_logs, date);
        rows.push(HabitDayRow {
            habit: habit.clone(),
            date_ymd: date_ymd.clone(),
            value,
            target: habit.effective_target(),
            is_done,
            is_skipped,
            scheduled_today: is_habit_scheduled_on_date(habit, date),
            note,
            stats,
        });
    }
    rows
}

/// Scans active habits whose configured reminder/alarm fell due within the recent 2-minute window.
#[must_use]
pub fn collect_due_habit_reminders<S: std::hash::BuildHasher>(
    snapshot: &TasksFileSnapshot,
    now_local: DateTime<Local>,
    already_fired_keys: &HashSet<String, S>,
) -> Vec<DueHabitAlert> {
    const HABIT_REMINDER_WINDOW_MS: i64 = 120_000;
    let today = now_local.date_naive();
    let today_ymd = format_date_ymd(today);
    let now_ms = now_local.timestamp_millis();
    let min_ms = now_ms.saturating_sub(HABIT_REMINDER_WINDOW_MS);
    let mut alerts = Vec::new();

    for habit in &snapshot.habits {
        if habit.archived || !is_habit_scheduled_on_date(habit, today) {
            continue;
        }
        let Some(rem) = habit.reminder.as_ref().filter(|r| r.enabled) else {
            continue;
        };
        let Some((hh, mm)) = parse_habit_hhmm(&rem.time_hhmm) else {
            continue;
        };
        let log_id = habit_log_id(&habit.id, &today_ymd);
        let already_handled = snapshot
            .habit_logs
            .iter()
            .find(|l| l.id == log_id)
            .is_some_and(|l| is_log_completed(habit, l) || l.status == HabitLogStatus::Skipped);
        if already_handled {
            continue;
        }
        let Some(clock_time) = NaiveTime::from_hms_opt(hh, mm, 0) else {
            continue;
        };
        let local_dt = today.and_time(clock_time);
        let Some(target_dt) = Local.from_local_datetime(&local_dt).earliest() else {
            continue;
        };
        let target_ms = target_dt.timestamp_millis();
        if target_ms < min_ms || target_ms > now_ms {
            continue;
        }
        let time_label = format!("{hh:02}:{mm:02}");
        let alert_key = format!("hab:{}:{today_ymd}:{time_label}", habit.id);
        if already_fired_keys.contains(&alert_key) {
            continue;
        }
        alerts.push(DueHabitAlert {
            habit_id: habit.id.clone(),
            alert_key,
            title: habit.name.clone(),
            time_label,
            is_alarm: rem.is_alarm,
        });
    }
    alerts
}
