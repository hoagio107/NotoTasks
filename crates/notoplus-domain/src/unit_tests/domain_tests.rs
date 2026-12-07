use crate::dedup::{build_deterministic_google_task_local_id, sanitize_and_deduplicate_tasks_at};
use crate::filters::{build_week_strip, filter_tasks_for_view};
use crate::i18n::{desktop_strings_for, strings_for};
use crate::lunar::{lunar_to_solar, solar_to_lunar};
use crate::models::{
    LocaleMode, Priority, ReminderMode, ReminderRecord, RepeatConfig, RepeatUnit,
    RepeatYearEachRow, TaskRecord, TasksFileSnapshot, TombstonesRecord, WidgetViewMode,
};
use crate::recurrence::{
    build_deterministic_occurrence_id, calculate_next_occurrence, delete_task_with_cascade,
    naive_date_to_local_midnight_ms, toggle_task_completion,
};
use chrono::NaiveDate;
use std::collections::{BTreeMap, HashMap};

fn d_ms(year: i32, month: u32, day: u32) -> i64 {
    let date = NaiveDate::from_ymd_opt(year, month, day).unwrap_or(NaiveDate::MIN);
    naive_date_to_local_midnight_ms(date)
}

fn d(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap_or(NaiveDate::MIN)
}

fn base_repeat(unit: RepeatUnit, interval: u32, start_ms: i64) -> RepeatConfig {
    RepeatConfig {
        repeat_unit: unit,
        repeat_interval: interval,
        start_date: Some(start_ms),
        selected_week_days: None,
        selected_month_days: None,
        skip_weekends: None,
        calendar_type: Some("solar".to_string()),
        end_mode: Some("never".to_string()),
        end_date: None,
        end_occurrences: None,
        month_repeat_mode: None,
        month_on_the_rows: None,
        year_repeat_mode: None,
        year_each_rows: None,
        year_on_the_rows: None,
        missing_day_strategy: None,
        excluded_dates: None,
        extra: BTreeMap::new(),
    }
}

#[test]
fn lunar_calendar_matches_reference_dates() {
    let tet_2026 = solar_to_lunar(d(2026, 2, 17));
    assert_eq!(
        (
            tet_2026.year,
            tet_2026.month,
            tet_2026.day,
            tet_2026.is_leap
        ),
        (2026, 1, 1, false)
    );

    let tet_2027 = solar_to_lunar(d(2027, 2, 6));
    assert_eq!(
        (
            tet_2027.year,
            tet_2027.month,
            tet_2027.day,
            tet_2027.is_leap
        ),
        (2027, 1, 1, false)
    );

    let leap_2025 = solar_to_lunar(d(2025, 7, 25));
    assert_eq!(
        (
            leap_2025.year,
            leap_2025.month,
            leap_2025.day,
            leap_2025.is_leap
        ),
        (2025, 6, 1, true)
    );

    let mid_2026 = solar_to_lunar(d(2026, 8, 8));
    assert_eq!(
        (
            mid_2026.year,
            mid_2026.month,
            mid_2026.day,
            mid_2026.is_leap
        ),
        (2026, 6, 26, false)
    );

    assert_eq!(lunar_to_solar(2026, 1, 1, false), Some(d(2026, 2, 17)));
    assert_eq!(lunar_to_solar(2027, 1, 1, false), Some(d(2027, 2, 6)));
    assert_eq!(lunar_to_solar(2025, 6, 1, true), Some(d(2025, 7, 25)));
}

#[test]
fn solar_and_lunar_recurrence_calculations() {
    let mut skip_wknd = base_repeat(RepeatUnit::Day, 1, d_ms(2026, 8, 1));
    skip_wknd.skip_weekends = Some(true);
    assert_eq!(
        calculate_next_occurrence(d_ms(2026, 8, 7), &skip_wknd, 1),
        Some(d_ms(2026, 8, 10))
    );

    let mut mwf = base_repeat(RepeatUnit::Week, 1, d_ms(2026, 8, 3));
    mwf.selected_week_days = Some(vec![1, 3, 5]);
    assert_eq!(
        calculate_next_occurrence(d_ms(2026, 8, 3), &mwf, 1),
        Some(d_ms(2026, 8, 5))
    );
    assert_eq!(
        calculate_next_occurrence(d_ms(2026, 8, 7), &mwf, 1),
        Some(d_ms(2026, 8, 10))
    );

    let mut lunar_tet = base_repeat(RepeatUnit::Year, 1, d_ms(2026, 2, 17));
    lunar_tet.calendar_type = Some("lunar".to_string());
    lunar_tet.year_each_rows = Some(vec![RepeatYearEachRow {
        id: "1".to_string(),
        month: 1,
        days: vec![1],
        extra: BTreeMap::new(),
    }]);
    assert_eq!(
        calculate_next_occurrence(d_ms(2026, 2, 17), &lunar_tet, 1),
        Some(d_ms(2027, 2, 6))
    );
}

#[test]
fn toggle_recurring_spawns_deterministic_next_occurrence_with_subtasks() {
    let due_ms = d_ms(2026, 8, 3) + 9 * 3_600_000;
    let mut cfg = base_repeat(RepeatUnit::Day, 1, due_ms);
    cfg.calendar_type = Some("solar".to_string());

    let root = TaskRecord {
        id: "series-med".to_string(),
        title: "Take vitamins".to_string(),
        due_date: Some(due_ms),
        scheduled_date: Some(due_ms),
        has_time: Some(true),
        series_id: Some("series-med".to_string()),
        occurrences_count: Some(1),
        repeat_config: Some(cfg),
        reminders: Some(vec![ReminderRecord {
            id: "r1".to_string(),
            r#type: "recurring".to_string(),
            time: due_ms - 15 * 60_000,
            reminder_mode: Some(ReminderMode::Relative),
            offset_minutes: Some(-15),
            ..ReminderRecord::default()
        }]),
        ..TaskRecord::default()
    };

    let sub = TaskRecord {
        id: "series-med__sub__glass".to_string(),
        title: "Drink water".to_string(),
        parent_id: Some("series-med".to_string()),
        completed: true,
        ..TaskRecord::default()
    };

    let mut snap = TasksFileSnapshot {
        schema_version: 2,
        tasks: vec![root, sub],
        ..TasksFileSnapshot::default()
    };

    let now_ms = d_ms(2026, 8, 3) + 10 * 3_600_000;
    let completed = toggle_task_completion(&mut snap, "series-med", now_ms);
    assert!(completed.is_ok());
    assert!(completed.unwrap_or(false));

    let expected_next_id = build_deterministic_occurrence_id("series-med", d(2026, 8, 4));
    assert_eq!(expected_next_id, "rec:series-med:2026-08-04");

    let spawned_root = snap.tasks.iter().find(|t| t.id == expected_next_id);
    assert!(spawned_root.is_some());
    let spawned = spawned_root.unwrap_or_else(|| unreachable!());
    assert!(!spawned.completed);
    assert_eq!(spawned.due_date, Some(d_ms(2026, 8, 4) + 9 * 3_600_000));
    let rem = spawned.reminders.as_ref().and_then(|r| r.first());
    assert_eq!(
        rem.map(|r| r.time),
        Some(d_ms(2026, 8, 4) + 9 * 3_600_000 - 15 * 60_000)
    );

    let cloned_sub = snap
        .tasks
        .iter()
        .find(|t| t.id == "rec:series-med:2026-08-04__sub__glass");
    assert!(cloned_sub.is_some());
    assert!(!cloned_sub.is_some_and(|s| s.completed));
}

#[test]
fn four_layer_dedup_prevents_duplicates_and_remaps_subtasks() {
    let day = d_ms(2026, 9, 10);
    let mut tomb_map = HashMap::new();
    tomb_map.insert("deleted-task".to_string(), 2_000);
    tomb_map.insert(
        build_deterministic_google_task_local_id("list-1", "deleted-remote"),
        2_000,
    );

    let mut snap = TasksFileSnapshot {
        schema_version: 2,
        tasks: vec![
            TaskRecord {
                id: "deleted-task".to_string(),
                title: "Should vanish by id".to_string(),
                updated_at: 1_500,
                ..TaskRecord::default()
            },
            TaskRecord {
                id: "uuid-resurrected".to_string(),
                title: "Should vanish by gt tombstone".to_string(),
                google_task_list_id: Some("list-1".to_string()),
                google_task_id: Some("deleted-remote".to_string()),
                updated_at: 1_500,
                ..TaskRecord::default()
            },
            TaskRecord {
                id: "uuid-legacy".to_string(),
                title: "Drink water".to_string(),
                series_id: Some("water-series".to_string()),
                due_date: Some(day),
                scheduled_date: Some(day),
                completed: false,
                updated_at: 1_000,
                ..TaskRecord::default()
            },
            TaskRecord {
                id: "rec:water-series:2026-09-10".to_string(),
                title: "Drink water".to_string(),
                series_id: Some("water-series".to_string()),
                due_date: Some(day),
                scheduled_date: Some(day),
                completed: false,
                google_task_list_id: Some("list-1".to_string()),
                google_task_id: Some("gt-water".to_string()),
                updated_at: 2_000,
                ..TaskRecord::default()
            },
            TaskRecord {
                id: "sub-1".to_string(),
                title: "Fill bottle".to_string(),
                parent_id: Some("uuid-legacy".to_string()),
                updated_at: 1_500,
                ..TaskRecord::default()
            },
        ],
        tombstones: Some(TombstonesRecord {
            tasks: tomb_map,
            ..TombstonesRecord::default()
        }),
        ..TasksFileSnapshot::default()
    };

    let changed = sanitize_and_deduplicate_tasks_at(&mut snap, 9_000);
    assert!(changed);
    assert_eq!(snap.tasks.len(), 2);
    let root = snap.tasks.iter().find(|t| t.parent_id.is_none());
    assert_eq!(
        root.map(|t| t.id.as_str()),
        Some("rec:water-series:2026-09-10")
    );
    let sub = snap.tasks.iter().find(|t| t.id == "sub-1");
    assert_eq!(
        sub.and_then(|t| t.parent_id.as_deref()),
        Some("rec:water-series:2026-09-10")
    );
    let tb = snap.tombstones.as_ref().map(|t| &t.tasks);
    assert_eq!(tb.and_then(|m| m.get("uuid-legacy")), Some(&9_000));
}

#[test]
fn google_same_list_completed_twin_beats_stale_open_and_cross_project() {
    let day = d_ms(2026, 9, 12);
    let mut snap = TasksFileSnapshot {
        schema_version: 2,
        tasks: vec![
            TaskRecord {
                id: "gt-done".to_string(),
                title: "Submit invoice".to_string(),
                completed: true,
                completed_at: Some(50_000),
                created_at: 10_000,
                updated_at: 50_000,
                due_date: Some(day),
                scheduled_date: Some(day),
                has_time: Some(true),
                project_id: Some("proj-work".to_string()),
                google_task_list_id: Some("list-work".to_string()),
                google_task_id: Some("remote-done".to_string()),
                ..TaskRecord::default()
            },
            TaskRecord {
                id: "gt-open-stale".to_string(),
                title: "Submit invoice".to_string(),
                completed: false,
                created_at: 40_000,
                updated_at: 55_000,
                due_date: Some(day),
                scheduled_date: Some(day),
                has_time: Some(false),
                project_id: None,
                google_task_list_id: Some("list-work".to_string()),
                google_task_id: Some("remote-open".to_string()),
                ..TaskRecord::default()
            },
        ],
        ..TasksFileSnapshot::default()
    };

    let changed = sanitize_and_deduplicate_tasks_at(&mut snap, 60_000);
    assert!(changed);
    assert_eq!(snap.tasks.len(), 1);
    assert_eq!(snap.tasks[0].id, "gt-done");
    assert!(snap.tasks[0].completed);

    let tb = snap.tombstones.as_ref().map(|t| &t.tasks);
    assert_eq!(tb.and_then(|m| m.get("gt-open-stale")), Some(&60_000));
    let expected_gt = build_deterministic_google_task_local_id("list-work", "remote-open");
    assert_eq!(tb.and_then(|m| m.get(&expected_gt)), Some(&60_000));
}

#[test]
fn delete_google_linked_task_records_both_uuid_and_deterministic_gt_tombstone() {
    let mut snap = TasksFileSnapshot {
        schema_version: 2,
        tasks: vec![TaskRecord {
            id: "uuid-local-1".to_string(),
            title: "Sync item".to_string(),
            google_task_id: Some("remote-xyz".to_string()),
            google_task_list_id: Some("list-alpha".to_string()),
            updated_at: 1_000,
            ..TaskRecord::default()
        }],
        ..TasksFileSnapshot::default()
    };

    let res = delete_task_with_cascade(&mut snap, "uuid-local-1", false, 5_000);
    assert!(res.is_ok());
    assert!(snap.tasks.is_empty());

    assert!(snap.tombstones.is_some());
    let Some(tb) = snap.tombstones.as_ref() else {
        return;
    };
    let tomb_tasks = &tb.tasks;
    assert_eq!(tomb_tasks.get("uuid-local-1"), Some(&5_000));
    let expected_gt = build_deterministic_google_task_local_id("list-alpha", "remote-xyz");
    assert_eq!(tomb_tasks.get(&expected_gt), Some(&5_000));
}

#[test]
fn filters_and_week_strip_project_tasks_cleanly() {
    let today = d(2026, 12, 6);
    let tomorrow = d(2026, 12, 7);
    let yesterday = d(2026, 12, 5);

    let snap = TasksFileSnapshot {
        schema_version: 2,
        tasks: vec![
            TaskRecord {
                id: "today-task".to_string(),
                title: "Today work".to_string(),
                due_date: Some(naive_date_to_local_midnight_ms(today)),
                scheduled_date: Some(naive_date_to_local_midnight_ms(today)),
                priority: Some(Priority::High),
                ..TaskRecord::default()
            },
            TaskRecord {
                id: "inbox-task".to_string(),
                title: "Someday".to_string(),
                ..TaskRecord::default()
            },
            TaskRecord {
                id: "overdue-task".to_string(),
                title: "Late report".to_string(),
                due_date: Some(naive_date_to_local_midnight_ms(yesterday)),
                scheduled_date: Some(naive_date_to_local_midnight_ms(yesterday)),
                ..TaskRecord::default()
            },
            TaskRecord {
                id: "tmrw-task".to_string(),
                title: "Future".to_string(),
                due_date: Some(naive_date_to_local_midnight_ms(tomorrow)),
                scheduled_date: Some(naive_date_to_local_midnight_ms(tomorrow)),
                ..TaskRecord::default()
            },
        ],
        ..TasksFileSnapshot::default()
    };

    let strings = strings_for(LocaleMode::En);
    let now_ms = naive_date_to_local_midnight_ms(today) + 12 * 3_600_000;
    let view = filter_tasks_for_view(
        &snap,
        WidgetViewMode::Timeline,
        today,
        None,
        false,
        today,
        now_ms,
        strings,
    );
    assert_eq!(view.timeline_today_count, 1);
    assert_eq!(view.inbox_count, 1);
    assert_eq!(view.overdue_count, 1);
    assert_eq!(view.active.len(), 1);

    let strip = build_week_strip(&snap, today, today, strings);
    assert_eq!(strip.len(), 7);
    assert!(strip.iter().any(|c| c.date == today && c.is_selected));
}

#[test]
fn desktop_i18n_strings_have_parity_across_vi_and_en() {
    let vi = desktop_strings_for(LocaleMode::Vi);
    let en = desktop_strings_for(LocaleMode::En);
    for (label_vi, label_en) in [
        (vi.app_name, en.app_name),
        (vi.nav_all_docs, en.nav_all_docs),
        (vi.nav_tasks, en.nav_tasks),
        (vi.nav_diary, en.nav_diary),
        (vi.nav_google_account, en.nav_google_account),
        (vi.action_sync_now, en.action_sync_now),
        (vi.action_sign_in_google, en.action_sign_in_google),
        (vi.stat_tasks_label, en.stat_tasks_label),
        (vi.stat_inbox_label, en.stat_inbox_label),
        (vi.stat_projects_label, en.stat_projects_label),
        (vi.empty_tasks_preview, en.empty_tasks_preview),
        (vi.stat_notes_label, en.stat_notes_label),
        (vi.stat_folders_label, en.stat_folders_label),
        (vi.stat_diary_label, en.stat_diary_label),
        (vi.stat_trash_label, en.stat_trash_label),
        (vi.auth_gate_heading, en.auth_gate_heading),
        (vi.auth_gate_subtitle, en.auth_gate_subtitle),
        (vi.auth_waiting_browser, en.auth_waiting_browser),
        (vi.auth_cancel, en.auth_cancel),
        (vi.auth_sign_out, en.auth_sign_out),
        (vi.auth_signed_in_as, en.auth_signed_in_as),
        (vi.auth_offline_ready, en.auth_offline_ready),
        (vi.auth_vault_dir_label, en.auth_vault_dir_label),
        (vi.auth_choose_vault, en.auth_choose_vault),
        (vi.auth_missing_client_id, en.auth_missing_client_id),
        (vi.auth_sync_phase2_note, en.auth_sync_phase2_note),
        (vi.vault_search_placeholder, en.vault_search_placeholder),
        (vi.vault_search_empty, en.vault_search_empty),
        (vi.action_syncing, en.action_syncing),
        (vi.sync_section_heading, en.sync_section_heading),
        (vi.sync_gtasks_toggle, en.sync_gtasks_toggle),
        (vi.sync_gtasks_toggle_on, en.sync_gtasks_toggle_on),
        (vi.sync_gtasks_toggle_off, en.sync_gtasks_toggle_off),
        (vi.sync_refresh_lists, en.sync_refresh_lists),
        (vi.sync_target_inbox, en.sync_target_inbox),
        (vi.sync_empty_lists, en.sync_empty_lists),
        (vi.sync_last_synced_label, en.sync_last_synced_label),
        (vi.sync_never_synced, en.sync_never_synced),
        (vi.sync_dirty_changes_label, en.sync_dirty_changes_label),
        (vi.sync_report_heading, en.sync_report_heading),
        (vi.sync_report_drive_pulled, en.sync_report_drive_pulled),
        (vi.sync_report_drive_pushed, en.sync_report_drive_pushed),
        (vi.sync_report_deduped, en.sync_report_deduped),
        (vi.sync_report_gtasks_pulled, en.sync_report_gtasks_pulled),
        (vi.sync_report_gtasks_pushed, en.sync_report_gtasks_pushed),
        (vi.sync_report_gtasks_deleted, en.sync_report_gtasks_deleted),
        (vi.sync_report_vault_notes, en.sync_report_vault_notes),
        (vi.sync_shortcut_hint, en.sync_shortcut_hint),
        (vi.sync_offline_error, en.sync_offline_error),
        (vi.sync_scope_required_error, en.sync_scope_required_error),
        (vi.sync_in_progress_error, en.sync_in_progress_error),
        (vi.sync_warnings_heading, en.sync_warnings_heading),
        (vi.sync_force_full_gtasks, en.sync_force_full_gtasks),
        (vi.cmd_palette_title, en.cmd_palette_title),
        (vi.cmd_palette_placeholder, en.cmd_palette_placeholder),
        (vi.cmd_palette_actions, en.cmd_palette_actions),
        (vi.task_nav_recurring, en.task_nav_recurring),
        (vi.task_nav_tags, en.task_nav_tags),
        (vi.task_nav_statistics, en.task_nav_statistics),
        (vi.task_quick_add_placeholder, en.task_quick_add_placeholder),
        (vi.board_active_projects, en.board_active_projects),
        (vi.stats_total_label, en.stats_total_label),
        (vi.detail_heading, en.detail_heading),
        (vi.detail_toast_test_btn, en.detail_toast_test_btn),
        (vi.tags_sort_name_asc, en.tags_sort_name_asc),
        (vi.tags_sort_name_desc, en.tags_sort_name_desc),
        (vi.tags_sort_count_desc, en.tags_sort_count_desc),
        (vi.tags_sort_count_asc, en.tags_sort_count_asc),
        (vi.detail_empty_title, en.detail_empty_title),
        (vi.detail_invalid_date, en.detail_invalid_date),
        (vi.detail_invalid_time, en.detail_invalid_time),
    ] {
        assert!(!label_vi.trim().is_empty());
        assert!(!label_en.trim().is_empty());
    }
}
