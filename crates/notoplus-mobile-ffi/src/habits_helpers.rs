use crate::dto_habits::{
    HabitDetailDto, HabitHeatmapCellDto, HabitRowDto, HabitUpsertInputDto,
    MobileHabitFrequencyKind, decompose_frequency,
};
use crate::dto_tasks::ScheduledAlarmDto;
use chrono::{Days, Local, NaiveDate, NaiveTime, TimeZone as _};
use notoplus_domain::habits_ops::{
    HabitDayRow, HabitUpsertInput, build_habit_heatmap, compute_habit_stats,
    is_habit_scheduled_on_date, is_log_completed, toggle_habit_checkin_in_snapshot,
};
use notoplus_domain::models::{
    HabitFrequency, HabitLogStatus, HabitReminderConfig, TasksFileSnapshot, format_date_ymd,
    habit_log_id, parse_date_ymd, parse_habit_hhmm,
};
use notoplus_domain::recurrence::local_ms_to_naive_date;

const DEFAULT_HABIT_SNOOZE_MINS: i32 = 10;

#[must_use]
pub(crate) fn habit_upsert_from_dto(dto: HabitUpsertInputDto) -> HabitUpsertInput {
    let frequency = match dto.frequency_kind {
        MobileHabitFrequencyKind::Daily => HabitFrequency::Daily,
        MobileHabitFrequencyKind::SpecificDays => HabitFrequency::SpecificDays {
            days: dto
                .specific_days
                .into_iter()
                .filter_map(|d| u8::try_from(d).ok())
                .collect(),
        },
        MobileHabitFrequencyKind::TimesPerWeek => HabitFrequency::TimesPerWeek {
            target_per_week: u8::try_from(dto.weekly_target.clamp(1, 7)).unwrap_or(3),
        },
    };
    let reminder = dto.reminder_enabled.then(|| {
        let hhmm = dto.reminder_hhmm.trim();
        HabitReminderConfig {
            enabled: true,
            time_hhmm: if hhmm.is_empty() {
                "09:00".to_string()
            } else {
                hhmm.to_string()
            },
            is_alarm: dto.reminder_is_alarm,
        }
    });
    HabitUpsertInput {
        name: dto.name,
        description: dto.description,
        icon: dto.icon,
        color: dto.color,
        goal_type: dto.goal_type.into(),
        target_value: u32::try_from(dto.target_value.max(1)).unwrap_or(1),
        step_value: u32::try_from(dto.step_value.max(1)).unwrap_or(1),
        unit: dto.unit,
        frequency,
        time_of_day: dto.time_of_day.into(),
        reminder,
    }
}

#[must_use]
pub(crate) fn habit_row_to_dto(r: HabitDayRow) -> HabitRowDto {
    let (frequency_kind, specific_days, weekly_target) = decompose_frequency(&r.habit.frequency);
    let (reminder_enabled, reminder_hhmm, reminder_is_alarm) =
        r.habit.reminder.as_ref().map_or_else(
            || (false, "09:00".to_string(), false),
            |rem| (rem.enabled, rem.time_hhmm.clone(), rem.is_alarm),
        );
    let to_i32 = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
    HabitRowDto {
        id: r.habit.id,
        name: r.habit.name,
        description: r.habit.description,
        icon: r.habit.icon,
        color: r.habit.color,
        goal_type: r.habit.goal_type.into(),
        target_value: to_i32(r.habit.target_value),
        step_value: to_i32(r.habit.step_value),
        unit: r.habit.unit,
        frequency_kind,
        specific_days,
        weekly_target,
        time_of_day: r.habit.time_of_day.into(),
        reminder_enabled,
        reminder_hhmm,
        reminder_is_alarm,
        archived: r.habit.archived,
        date_ymd: r.date_ymd,
        value: to_i32(r.value),
        target: to_i32(r.target),
        is_done: r.is_done,
        is_skipped: r.is_skipped,
        scheduled_today: r.scheduled_today,
        note: r.note,
        current_streak: to_i32(r.stats.current_streak),
        best_streak: to_i32(r.stats.best_streak),
        is_weekly_streak: r.stats.is_weekly_streak,
        total_completions: to_i32(r.stats.total_completions),
        completion_rate_30d: to_i32(r.stats.completion_rate_30d),
        this_week_count: to_i32(r.stats.this_week_count),
        this_week_target: to_i32(r.stats.this_week_target),
    }
}

#[must_use]
pub(crate) fn build_habit_detail_dto(
    snap: &TasksFileSnapshot,
    habit_id: &str,
    selected_date: NaiveDate,
    today: NaiveDate,
    weeks: u32,
) -> Option<HabitDetailDto> {
    let habit = snap.habits.iter().find(|h| h.id == habit_id)?;
    let ymd = format_date_ymd(selected_date);
    let lid = habit_log_id(habit_id, &ymd);
    let log = snap.habit_logs.iter().find(|l| l.id == lid);
    let is_skipped = log.is_some_and(|l| l.status == HabitLogStatus::Skipped);
    let is_done = log.is_some_and(|l| is_log_completed(habit, l));
    let value = log.map_or(0, |l| l.value);
    let note = log.and_then(|l| l.note.clone());
    let stats = compute_habit_stats(habit, &snap.habit_logs, today);
    let day_row = HabitDayRow {
        habit: habit.clone(),
        date_ymd: ymd,
        value,
        target: habit.target_value.max(1),
        is_done,
        is_skipped,
        scheduled_today: is_habit_scheduled_on_date(habit, selected_date),
        note,
        stats,
    };

    let heatmap = build_habit_heatmap(habit, &snap.habit_logs, today, weeks)
        .into_iter()
        .map(|c| HabitHeatmapCellDto {
            date_ymd: c.date_ymd,
            value: i32::try_from(c.value).unwrap_or(i32::MAX),
            target: i32::try_from(c.target).unwrap_or(1),
            is_done: c.status == Some(HabitLogStatus::Done) && c.value >= c.target.max(1),
            is_skipped: c.status == Some(HabitLogStatus::Skipped),
            level: i32::from(c.level),
            scheduled: c.scheduled,
        })
        .collect();

    let mut completed_dates_ymd = Vec::new();
    let mut skipped_dates_ymd = Vec::new();
    for l in &snap.habit_logs {
        if l.habit_id != habit_id {
            continue;
        }
        if l.status == HabitLogStatus::Skipped {
            skipped_dates_ymd.push(l.date_ymd.clone());
        } else if is_log_completed(habit, l) {
            completed_dates_ymd.push(l.date_ymd.clone());
        }
    }
    completed_dates_ymd.sort();
    skipped_dates_ymd.sort();

    Some(HabitDetailDto {
        row: habit_row_to_dto(day_row),
        heatmap,
        completed_dates_ymd,
        skipped_dates_ymd,
    })
}

/// Appends upcoming Android alarms/reminders for active habits within `horizon_hours`.
pub(crate) fn append_upcoming_habit_android_alarms(
    snapshot: &TasksFileSnapshot,
    now_ms: i64,
    horizon_hours: u32,
    out: &mut Vec<ScheduledAlarmDto>,
) {
    let horizon_end = now_ms.saturating_add(i64::from(horizon_hours.max(1)) * 3_600_000);
    let start_day = local_ms_to_naive_date(now_ms);
    let max_days = u64::from((horizon_hours / 24).clamp(1, 14) + 1);

    for habit in &snapshot.habits {
        if habit.archived {
            continue;
        }
        let Some(ref rem) = habit.reminder else {
            continue;
        };
        if !rem.enabled {
            continue;
        }
        let Some((hour, minute)) = parse_habit_hhmm(&rem.time_hhmm) else {
            continue;
        };
        let Some(nt) = NaiveTime::from_hms_opt(hour, minute, 0) else {
            continue;
        };
        for offset in 0..=max_days {
            let day = start_day + Days::new(offset);
            if !is_habit_scheduled_on_date(habit, day) {
                continue;
            }
            let ymd = format_date_ymd(day);
            let lid = habit_log_id(&habit.id, &ymd);
            let already_handled = snapshot
                .habit_logs
                .iter()
                .find(|l| l.id == lid)
                .is_some_and(|l| l.status == HabitLogStatus::Skipped || is_log_completed(habit, l));
            if already_handled {
                continue;
            }
            let Some(trigger_dt) = Local.from_local_datetime(&day.and_time(nt)).earliest() else {
                continue;
            };
            let trigger_ms = trigger_dt.timestamp_millis();
            if trigger_ms < now_ms.saturating_sub(60_000) || trigger_ms > horizon_end {
                continue;
            }
            out.push(ScheduledAlarmDto {
                alarm_id: format!("hab:{}:{ymd}", habit.id),
                task_id: format!("hab:{}", habit.id),
                reminder_id: ymd,
                title: habit.name.clone(),
                trigger_at_ms: trigger_ms,
                is_alarm: rem.is_alarm,
                snooze_minutes: DEFAULT_HABIT_SNOOZE_MINS,
                ringtone_uri: None,
            });
        }
    }
}

/// Handles lock-screen alarm actions for habit alarms (`alarm_id = "hab:<habitId>:<YYYY-MM-DD>"`).
/// Returns `Some(changed)` when `alarm_id` targets a habit, or `None` for normal task alarms.
pub(crate) fn apply_habit_alarm_action(
    snapshot: &mut TasksFileSnapshot,
    alarm_id: &str,
    action: &str,
    now_ms: i64,
) -> Option<bool> {
    let rest = alarm_id.strip_prefix("hab:")?;
    let (habit_id, date_ymd) = rest.rsplit_once(':')?;
    if !action.eq_ignore_ascii_case("COMPLETE") {
        return Some(false);
    }
    let date = parse_date_ymd(date_ymd)?;
    let lid = habit_log_id(habit_id, date_ymd);
    let already_done = snapshot
        .habits
        .iter()
        .find(|h| h.id == habit_id)
        .is_some_and(|h| {
            snapshot
                .habit_logs
                .iter()
                .find(|l| l.id == lid)
                .is_some_and(|l| is_log_completed(h, l))
        });
    if already_done {
        return Some(false);
    }
    Some(toggle_habit_checkin_in_snapshot(snapshot, habit_id, date, now_ms).is_ok())
}
