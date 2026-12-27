use crate::habits_ops::{
    HabitUpsertInput, build_habit_heatmap, collect_due_habit_reminders, compute_habit_stats,
    create_habit_in_snapshot, delete_habit_in_snapshot, increment_habit_log_in_snapshot,
    list_habits_for_date, toggle_habit_checkin_in_snapshot, toggle_habit_skip_in_snapshot,
    update_habit_in_snapshot, update_habit_log_note_in_snapshot,
};
use crate::models::{
    HabitFrequency, HabitGoalType, HabitLogStatus, HabitReminderConfig, HabitTimeOfDay,
    TasksFileSnapshot, format_date_ymd,
};
use chrono::{Local, NaiveDate, TimeZone};
use std::collections::HashSet;

fn ymd(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap_or(NaiveDate::MIN)
}

#[test]
fn habit_crud_count_skip_and_daily_streak_preserve_across_skips() {
    let mut snap = TasksFileSnapshot::default();
    let d1 = ymd(2026, 12, 20);
    let d2 = ymd(2026, 12, 21);
    let d3 = ymd(2026, 12, 22);
    let d4 = ymd(2026, 12, 23);
    let now_ms = Local
        .with_ymd_and_hms(2026, 12, 20, 8, 0, 0)
        .single()
        .map_or(1_000, |dt| dt.timestamp_millis());

    let id = create_habit_in_snapshot(
        &mut snap,
        HabitUpsertInput {
            name: "Drink Water".to_string(),
            description: Some("Stay hydrated".to_string()),
            icon: "flame".to_string(),
            color: "#3B82F6".to_string(),
            goal_type: HabitGoalType::Count,
            target_value: 8,
            step_value: 1,
            unit: "cups".to_string(),
            frequency: HabitFrequency::Daily,
            time_of_day: HabitTimeOfDay::Morning,
            reminder: None,
        },
        now_ms,
    );
    assert!(id.is_ok());
    let Ok(hid) = id else { return };

    assert_eq!(
        increment_habit_log_in_snapshot(&mut snap, &hid, d1, 5, now_ms + 1).ok(),
        Some(5)
    );
    assert_eq!(
        increment_habit_log_in_snapshot(&mut snap, &hid, d1, 3, now_ms + 2).ok(),
        Some(8)
    );
    assert_eq!(
        toggle_habit_skip_in_snapshot(&mut snap, &hid, d2, Some("Travel"), now_ms + 3).ok(),
        Some(true)
    );
    assert_eq!(
        toggle_habit_checkin_in_snapshot(&mut snap, &hid, d3, now_ms + 4).ok(),
        Some(true)
    );

    // d4 is pending today; streak from d1 (done) -> d2 (skipped, preserves) -> d3 (done) = 2!
    let stats = compute_habit_stats(&snap.habits[0], &snap.habit_logs, d4);
    assert_eq!(stats.current_streak, 2);
    assert_eq!(stats.best_streak, 2);
    assert_eq!(stats.total_completions, 2);
    assert!(!stats.is_weekly_streak);
}

#[test]
fn habit_note_heatmap_and_cascade_delete_tombstones() {
    let mut snap = TasksFileSnapshot::default();
    let d2 = ymd(2026, 12, 21);
    let d3 = ymd(2026, 12, 22);
    let d4 = ymd(2026, 12, 23);
    let now_ms = 1_700_000_000_000;
    let created = create_habit_in_snapshot(
        &mut snap,
        HabitUpsertInput {
            name: "Read".to_string(),
            description: None,
            icon: "book".to_string(),
            color: "#3B82F6".to_string(),
            goal_type: HabitGoalType::Check,
            target_value: 1,
            step_value: 1,
            unit: String::new(),
            frequency: HabitFrequency::Daily,
            time_of_day: HabitTimeOfDay::Evening,
            reminder: None,
        },
        now_ms,
    );
    assert!(created.is_ok());
    let Ok(hid) = created else { return };

    assert!(toggle_habit_skip_in_snapshot(&mut snap, &hid, d2, None, now_ms + 1).is_ok());
    assert!(toggle_habit_checkin_in_snapshot(&mut snap, &hid, d3, now_ms + 2).is_ok());
    assert!(
        update_habit_log_note_in_snapshot(&mut snap, &hid, d3, "Felt great", now_ms + 3).is_ok()
    );
    let rows = list_habits_for_date(&snap, d3, false);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].is_done);
    assert_eq!(rows[0].note.as_deref(), Some("Felt great"));

    let heatmap = build_habit_heatmap(&snap.habits[0], &snap.habit_logs, d4, 4);
    assert_eq!(heatmap.len(), 28);
    let d2_cell = heatmap.iter().find(|c| c.date_ymd == format_date_ymd(d2));
    assert_eq!(
        d2_cell.and_then(|c| c.status),
        Some(HabitLogStatus::Skipped)
    );

    assert!(delete_habit_in_snapshot(&mut snap, &hid, now_ms + 4).is_ok());
    assert_eq!(snap.habits.len(), 0);
    assert_eq!(snap.habit_logs.len(), 0);
    assert!(
        snap.tombstones
            .as_ref()
            .is_some_and(|t| t.habits.contains_key(&hid))
    );
}

#[test]
fn weekly_and_specific_day_streaks_and_due_habit_alerts_work() {
    let mut snap = TasksFileSnapshot::default();
    let now_dt = Local
        .with_ymd_and_hms(2026, 12, 26, 9, 1, 0)
        .single()
        .unwrap_or_else(Local::now);
    let now_ms = now_dt.timestamp_millis();

    let created = create_habit_in_snapshot(
        &mut snap,
        HabitUpsertInput {
            name: "Run".to_string(),
            description: None,
            icon: "flame".to_string(),
            color: "#10B981".to_string(),
            goal_type: HabitGoalType::Check,
            target_value: 1,
            step_value: 1,
            unit: String::new(),
            frequency: HabitFrequency::TimesPerWeek { target_per_week: 2 },
            time_of_day: HabitTimeOfDay::Morning,
            reminder: Some(HabitReminderConfig {
                enabled: true,
                time_hhmm: "09:00".to_string(),
                is_alarm: true,
            }),
        },
        now_ms - 20 * 86_400_000,
    );
    assert!(created.is_ok());
    let Ok(hid) = created else { return };

    // Two consecutive weeks meeting target 2/week
    for d in [
        ymd(2026, 12, 15),
        ymd(2026, 12, 17),
        ymd(2026, 12, 22),
        ymd(2026, 12, 24),
    ] {
        assert_eq!(
            toggle_habit_checkin_in_snapshot(&mut snap, &hid, d, now_ms).ok(),
            Some(true)
        );
    }
    let stats = compute_habit_stats(&snap.habits[0], &snap.habit_logs, ymd(2026, 12, 26));
    assert!(stats.is_weekly_streak);
    assert_eq!(stats.current_streak, 2);
    assert_eq!(stats.this_week_count, 2);

    // Due habit alert fires at 09:01 for 09:00 reminder when not done today (2026-12-26)
    let mut fired = HashSet::new();
    let alerts = collect_due_habit_reminders(&snap, now_dt, &fired);
    assert_eq!(alerts.len(), 1);
    assert!(alerts[0].is_alarm);
    assert_eq!(alerts[0].time_label, "09:00");

    // Dedup prevents re-firing
    fired.insert(alerts[0].alert_key.clone());
    assert_eq!(collect_due_habit_reminders(&snap, now_dt, &fired).len(), 0);

    // Updating habit works and clamps invalid reminder
    assert!(
        update_habit_in_snapshot(
            &mut snap,
            &hid,
            HabitUpsertInput {
                name: "Morning Run".to_string(),
                description: None,
                icon: "flame".to_string(),
                color: "#10B981".to_string(),
                goal_type: HabitGoalType::Check,
                target_value: 1,
                step_value: 1,
                unit: String::new(),
                frequency: HabitFrequency::SpecificDays {
                    days: vec![1, 3, 5]
                },
                time_of_day: HabitTimeOfDay::Morning,
                reminder: Some(HabitReminderConfig {
                    enabled: true,
                    time_hhmm: "bad".to_string(),
                    is_alarm: false,
                }),
            },
            now_ms + 10,
        )
        .is_ok()
    );
    assert_eq!(
        snap.habits[0]
            .reminder
            .as_ref()
            .map(|r| r.time_hhmm.as_str()),
        Some("09:00")
    );
}
