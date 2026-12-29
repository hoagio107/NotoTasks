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
        (vi.auth_waiting_button, en.auth_waiting_button),
        (vi.auth_continue_button, en.auth_continue_button),
        (vi.auth_signed_in_ready_title, en.auth_signed_in_ready_title),
        (vi.auth_switch_account, en.auth_switch_account),
        (vi.auth_cancel, en.auth_cancel),
        (vi.auth_sign_out, en.auth_sign_out),
        (vi.auth_signed_in_as, en.auth_signed_in_as),
        (vi.auth_offline_ready, en.auth_offline_ready),
        (vi.auth_vault_dir_label, en.auth_vault_dir_label),
        (vi.auth_choose_vault, en.auth_choose_vault),
        (vi.auth_missing_client_id, en.auth_missing_client_id),
        (vi.auth_sync_phase2_note, en.auth_sync_phase2_note),
        (vi.ws_picker_heading, en.ws_picker_heading),
        (vi.ws_picker_subtitle, en.ws_picker_subtitle),
        (vi.ws_picker_for_prefix, en.ws_picker_for_prefix),
        (vi.ws_not_seeing_hint, en.ws_not_seeing_hint),
        (vi.ws_try_another_account, en.ws_try_another_account),
        (vi.ws_empty_title, en.ws_empty_title),
        (vi.ws_empty_subtitle, en.ws_empty_subtitle),
        (vi.ws_btn_create_new, en.ws_btn_create_new),
        (vi.ws_btn_link_existing, en.ws_btn_link_existing),
        (vi.ws_badge_active, en.ws_badge_active),
        (vi.ws_switch_button, en.ws_switch_button),
        (vi.ws_create_heading, en.ws_create_heading),
        (vi.ws_create_badge_label, en.ws_create_badge_label),
        (vi.ws_create_color_label, en.ws_create_color_label),
        (vi.ws_create_icon_label, en.ws_create_icon_label),
        (vi.ws_create_name_label, en.ws_create_name_label),
        (vi.ws_create_name_placeholder, en.ws_create_name_placeholder),
        (vi.ws_create_folder_label, en.ws_create_folder_label),
        (vi.ws_create_folder_auto, en.ws_create_folder_auto),
        (vi.ws_create_folder_choose, en.ws_create_folder_choose),
        (vi.ws_create_submit, en.ws_create_submit),
        (vi.quick_new_doc, en.quick_new_doc),
        (vi.quick_new_from_template, en.quick_new_from_template),
        (vi.quick_new_diary, en.quick_new_diary),
        (vi.sidebar_starred, en.sidebar_starred),
        (vi.sidebar_folders, en.sidebar_folders),
        (vi.sidebar_tags, en.sidebar_tags),
        (vi.notifications_title, en.notifications_title),
        (vi.notifications_empty, en.notifications_empty),
        (vi.notifications_mark_read, en.notifications_mark_read),
        (vi.notifications_clear, en.notifications_clear),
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
        assert_ne!(label_vi.trim(), "");
        assert_ne!(label_en.trim(), "");
    }
}

#[test]
fn notification_dnd_and_due_fallback_and_digest_work() {
    use crate::models::{NotificationSettings, ReminderRecord, TaskRecord, TasksFileSnapshot};
    use crate::recurrence::naive_date_to_local_midnight_ms;
    use crate::tasks_ops::{
        collect_due_timed_task_fallbacks, compute_daily_digest_counts, mark_due_reminders_triggered,
    };
    use std::collections::HashSet;

    let mut cfg = NotificationSettings {
        dnd_enabled: true,
        dnd_start: "22:00".to_string(),
        dnd_end: "07:00".to_string(),
        ..NotificationSettings::default()
    };
    assert!(cfg.is_within_dnd(23 * 60 + 30));
    assert!(cfg.is_within_dnd(6 * 60 + 45));
    assert!(!cfg.is_within_dnd(8 * 60));
    cfg.dnd_enabled = false;
    assert!(!cfg.is_within_dnd(23 * 60 + 30));

    let day = NaiveDate::from_ymd_opt(2026, 8, 10).unwrap_or_default();
    let yesterday = NaiveDate::from_ymd_opt(2026, 8, 9).unwrap_or_default();
    let due_timed_ms = naive_date_to_local_midnight_ms(day) + 9 * 3_600_000;
    let overdue_ms = naive_date_to_local_midnight_ms(yesterday) + 10 * 3_600_000;
    let mut snap = TasksFileSnapshot {
        tasks: vec![
            TaskRecord {
                id: "t-timed".to_string(),
                title: "Standup".to_string(),
                scheduled_date: Some(due_timed_ms),
                due_date: Some(due_timed_ms),
                has_time: Some(true),
                ..TaskRecord::default()
            },
            TaskRecord {
                id: "t-const".to_string(),
                title: "Drink Water".to_string(),
                scheduled_date: Some(overdue_ms),
                due_date: Some(overdue_ms),
                reminders: Some(vec![ReminderRecord {
                    id: "r-const".to_string(),
                    time: due_timed_ms - 60_000,
                    constant: Some(true),
                    snooze_minutes: Some(5),
                    ..ReminderRecord::default()
                }]),
                ..TaskRecord::default()
            },
        ],
        ..TasksFileSnapshot::default()
    };

    let (today_cnt, overdue_cnt) = compute_daily_digest_counts(&snap, day);
    assert_eq!(today_cnt, 1);
    assert_eq!(overdue_cnt, 1);

    let fired: HashSet<String> = HashSet::new();
    let fallbacks = collect_due_timed_task_fallbacks(&snap, due_timed_ms + 30_000, &fired);
    assert_eq!(fallbacks.len(), 1);
    assert_eq!(fallbacks[0].task_id, "t-timed");

    let rem_alerts = mark_due_reminders_triggered(&mut snap, due_timed_ms);
    assert_eq!(rem_alerts.len(), 1);
    let rem_after = snap.tasks[1].reminders.as_ref().and_then(|v| v.first());
    assert!(rem_after.and_then(|r| r.snoozed_until).is_some());

    // Signed offset_minutes: -30 on timed (14:00 -> 13:30) and +540 on date-only (00:00 -> 09:00).
    let midnight_ms = naive_date_to_local_midnight_ms(day);
    let mut signed_snap = TasksFileSnapshot {
        tasks: vec![
            TaskRecord {
                id: "t-signed-timed".to_string(),
                title: "Afternoon Sync".to_string(),
                scheduled_date: Some(midnight_ms + 14 * 3_600_000),
                has_time: Some(true),
                reminders: Some(vec![ReminderRecord {
                    id: "r-neg30".to_string(),
                    time: 0,
                    offset_minutes: Some(-30),
                    ..ReminderRecord::default()
                }]),
                ..TaskRecord::default()
            },
            TaskRecord {
                id: "t-signed-dateonly".to_string(),
                title: "Morning Review".to_string(),
                scheduled_date: Some(midnight_ms),
                has_time: Some(false),
                reminders: Some(vec![ReminderRecord {
                    id: "r-plus540".to_string(),
                    time: 0,
                    offset_minutes: Some(540),
                    ..ReminderRecord::default()
                }]),
                ..TaskRecord::default()
            },
        ],
        ..TasksFileSnapshot::default()
    };
    let at_9am = mark_due_reminders_triggered(&mut signed_snap, midnight_ms + 9 * 3_600_000);
    assert_eq!(at_9am.len(), 1);
    assert_eq!(at_9am[0].task_id, "t-signed-dateonly");
    assert_eq!(at_9am[0].time_label, "09:00");

    let at_1335 =
        mark_due_reminders_triggered(&mut signed_snap, midnight_ms + 13 * 3_600_000 + 35 * 60_000);
    assert_eq!(at_1335.len(), 1);
    assert_eq!(at_1335[0].task_id, "t-signed-timed");
    assert_eq!(at_1335[0].time_label, "13:30");
}

#[test]
fn milestone_b_auto_spawn_split_and_cancel_work() {
    use crate::models::{LocaleMode, Priority, RepeatConfig, RepeatUnit, TasksFileSnapshot};
    use crate::recurrence::{
        auto_spawn_missed_tasks, cancel_task_with_recurrence, format_repeat_summary,
        naive_date_to_local_midnight_ms, split_recurring_task,
    };
    use crate::tasks_ops::{
        NewTaskInput, TaskPatch, create_task_in_snapshot, update_task_in_snapshot,
    };

    let today = NaiveDate::from_ymd_opt(2026, 8, 10).unwrap_or_default();
    let old_day = NaiveDate::from_ymd_opt(2026, 8, 7).unwrap_or_default();
    let old_ms = naive_date_to_local_midnight_ms(old_day) + 9 * 3_600_000;
    let today_now_ms = naive_date_to_local_midnight_ms(today) + 10 * 3_600_000;

    let daily_cfg = RepeatConfig {
        repeat_unit: RepeatUnit::Day,
        repeat_interval: 1,
        start_date: Some(naive_date_to_local_midnight_ms(old_day)),
        selected_week_days: None,
        selected_month_days: None,
        skip_weekends: None,
        calendar_type: None,
        end_mode: None,
        end_date: None,
        end_occurrences: None,
        month_repeat_mode: None,
        month_on_the_rows: None,
        year_repeat_mode: None,
        year_each_rows: None,
        year_on_the_rows: None,
        missing_day_strategy: None,
        excluded_dates: None,
        extra: std::collections::BTreeMap::new(),
    };
    assert!(format_repeat_summary(&daily_cfg, LocaleMode::En).contains("Every day"));

    let mut snap = TasksFileSnapshot::default();
    let Ok(tid) = create_task_in_snapshot(
        &mut snap,
        NewTaskInput {
            title: "Standup".to_string(),
            scheduled_date: Some(old_ms),
            due_date: Some(old_ms),
            has_time: true,
            duration: Some(30),
            priority: Priority::High,
            repeat_config: Some(daily_cfg),
            ..NewTaskInput::default()
        },
        old_ms,
    ) else {
        return;
    };
    assert_eq!(snap.tasks[0].duration, Some(30));
    assert!(
        update_task_in_snapshot(
            &mut snap,
            &tid,
            TaskPatch {
                duration: Some(Some(45)),
                ..TaskPatch::default()
            },
            old_ms + 1000,
        )
        .is_ok()
    );
    assert_eq!(snap.tasks[0].duration, Some(45));

    assert!(auto_spawn_missed_tasks(&mut snap, today_now_ms));
    let spawned_today = snap
        .tasks
        .iter()
        .find(|t| t.id != tid && t.repeat_config.is_some())
        .map(|t| t.id.clone());
    assert!(spawned_today.is_some());

    if let Some(today_id) = spawned_today {
        let split_next = split_recurring_task(&mut snap, &today_id, today_now_ms + 1000);
        assert!(split_next.is_ok());
        let detached = snap.tasks.iter().find(|t| t.id == today_id);
        assert!(detached.is_some_and(|t| t.repeat_config.is_none() && t.series_id.is_none()));

        if let Ok(Some(future_id)) = split_next {
            let cancelled = cancel_task_with_recurrence(&mut snap, &future_id, today_now_ms + 2000);
            assert!(matches!(cancelled, Ok(true)));
            assert!(
                snap.tasks
                    .iter()
                    .any(|t| t.id == future_id && t.is_cancelled())
            );
        }
    }
}

#[test]
fn milestone_b_duration_partition_and_toolbar_filters_work() {
    use crate::filters::{ProjectedTaskRow, RowOrigin, apply_task_view_filters_and_sort};
    use crate::models::{
        Priority, RepeatConfig, RepeatUnit, TaskRecord, TaskSortOption, TaskViewPrefs,
        TasksFileSnapshot,
    };
    use crate::recurrence::naive_date_to_local_midnight_ms;
    use crate::tasks_analytics::partition_recurring_tasks;
    use crate::tasks_ops::parse_task_description_display;

    assert_eq!(
        parse_task_description_display(
            r#"[{"type":"paragraph","content":[{"text":"Hello "},{"text":"World"}]}]"#
        ),
        "Hello World"
    );

    let old_day = NaiveDate::from_ymd_opt(2026, 8, 7).unwrap_or_default();
    let old_ms = naive_date_to_local_midnight_ms(old_day) + 9 * 3_600_000;
    let ended_snap = TasksFileSnapshot {
        tasks: vec![TaskRecord {
            id: "r-ended".to_string(),
            title: "Expired Series".to_string(),
            scheduled_date: Some(old_ms),
            repeat_config: Some(RepeatConfig {
                repeat_unit: RepeatUnit::Day,
                repeat_interval: 1,
                start_date: None,
                selected_week_days: None,
                selected_month_days: None,
                skip_weekends: None,
                calendar_type: None,
                end_mode: Some("date".to_string()),
                end_date: Some(old_ms),
                end_occurrences: None,
                month_repeat_mode: None,
                month_on_the_rows: None,
                year_repeat_mode: None,
                year_each_rows: None,
                year_on_the_rows: None,
                missing_day_strategy: None,
                excluded_dates: None,
                extra: std::collections::BTreeMap::new(),
            }),
            ..TaskRecord::default()
        }],
        ..TasksFileSnapshot::default()
    };
    let overview = partition_recurring_tasks(&ended_snap);
    assert_eq!(overview.active.len(), 0);
    assert_eq!(overview.ended.len(), 1);

    // Filter + sort verification
    let rows = vec![
        ProjectedTaskRow {
            id: "1".to_string(),
            title: "Zebra".to_string(),
            description: None,
            completed: false,
            origin: RowOrigin::Concrete { is_overdue: false },
            source_task_id: "1".to_string(),
            priority: Priority::Low,
            time_label: String::new(),
            hour_of_day: None,
            date_label: String::new(),
            project_id: None,
            project_name: String::new(),
            project_color: String::new(),
            tags: vec!["ops".to_string()],
            duration_minutes: None,
            subtask_summary: String::new(),
            has_repeat: false,
            has_reminder: false,
            has_alarm: false,
            attachments: Vec::new(),
            sort_time_ms: 20,
            sort_order: 1.0,
            created_at: 1,
        },
        ProjectedTaskRow {
            id: "2".to_string(),
            title: "Alpha".to_string(),
            description: None,
            completed: false,
            origin: RowOrigin::Concrete { is_overdue: true },
            source_task_id: "2".to_string(),
            priority: Priority::Urgent,
            time_label: String::new(),
            hour_of_day: None,
            date_label: String::new(),
            project_id: None,
            project_name: String::new(),
            project_color: String::new(),
            tags: vec!["ops".to_string()],
            duration_minutes: None,
            subtask_summary: String::new(),
            has_repeat: false,
            has_reminder: false,
            has_alarm: false,
            attachments: Vec::new(),
            sort_time_ms: 10,
            sort_order: 2.0,
            created_at: 2,
        },
    ];
    let prefs = TaskViewPrefs {
        sort_by: TaskSortOption::NameAsc,
        filter_tags: vec!["#ops".to_string()],
        ..TaskViewPrefs::default()
    };
    let sorted = apply_task_view_filters_and_sort(rows, "", &prefs);
    assert_eq!(sorted.len(), 2);
    assert_eq!(sorted[0].title, "Alpha");
}

#[test]
fn milestone_b_hardening_recurring_and_virtual_lifecycle() {
    use crate::models::{RepeatConfig, RepeatUnit, TaskRecord, TasksFileSnapshot};
    use crate::recurrence::{
        cancel_task_with_recurrence, delete_task_with_cascade, naive_date_to_local_midnight_ms,
        toggle_task_completion,
    };

    let day1 = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap_or_default();
    let day1_9am = naive_date_to_local_midnight_ms(day1) + 9 * 3_600_000;
    let daily_cfg = RepeatConfig {
        repeat_unit: RepeatUnit::Day,
        repeat_interval: 1,
        start_date: None,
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
        extra: std::collections::BTreeMap::new(),
    };

    let mut snap = TasksFileSnapshot {
        tasks: vec![TaskRecord {
            id: "rec-1".to_string(),
            title: "Daily Standup".to_string(),
            scheduled_date: Some(day1_9am),
            due_date: Some(day1_9am),
            has_time: Some(true),
            repeat_config: Some(daily_cfg),
            series_id: Some("rec-1".to_string()),
            ..TaskRecord::default()
        }],
        ..TasksFileSnapshot::default()
    };
    let done = toggle_task_completion(&mut snap, "rec-1", day1_9am + 60_000).unwrap_or(false);
    assert!(done);
    assert_eq!(snap.tasks.len(), 2);
    let undone = toggle_task_completion(&mut snap, "rec-1", day1_9am + 120_000).unwrap_or(true);
    assert!(!undone);
    assert_eq!(snap.tasks.len(), 1);
    assert!(snap.tasks[0].next_occurrence_id.is_none());

    let vdone = toggle_task_completion(&mut snap, "virtual:rec-1:2026-12-13", day1_9am + 180_000)
        .unwrap_or(false);
    assert!(vdone);
    assert!(!snap.tasks.iter().any(|t| t.id == "rec-1" && t.completed));
    assert_eq!(snap.tasks.len(), 2);

    assert!(
        cancel_task_with_recurrence(&mut snap, "virtual:rec-1:2026-12-14", day1_9am + 200_000)
            .unwrap_or(false)
    );
    assert!(
        delete_task_with_cascade(
            &mut snap,
            "virtual:rec-1:2026-12-15",
            false,
            day1_9am + 210_000
        )
        .is_ok()
    );
    let src_excluded = snap
        .tasks
        .iter()
        .find(|t| t.id == "rec-1")
        .and_then(|t| t.repeat_config.as_ref())
        .and_then(|c| c.excluded_dates.as_ref())
        .map_or(0, Vec::len);
    assert_eq!(src_excluded, 3);

    assert!(delete_task_with_cascade(&mut snap, "rec-1", false, day1_9am + 240_000).is_ok());
    assert!(!snap.tasks.iter().any(|t| t.id == "rec-1"));
    assert!(
        snap.tasks
            .iter()
            .any(|t| !t.completed && t.repeat_config.is_some())
    );
}

#[test]
fn milestone_b_hardening_reminders_multiday_and_order() {
    use crate::filters::{apply_task_view_filters_and_sort, filter_tasks_for_view};
    use crate::i18n::strings_for;
    use crate::models::{
        LocaleMode, Priority, ReminderMode, ReminderRecord, TaskRecord, TaskViewPrefs,
        TasksFileSnapshot, WidgetViewMode,
    };
    use crate::recurrence::{local_ms_to_naive_date, naive_date_to_local_midnight_ms};
    use crate::tasks_ops::{
        TaskPatch, compute_daily_digest_counts, reschedule_task_to_date, update_task_in_snapshot,
    };

    let day1 = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap_or_default();
    let day2 = NaiveDate::from_ymd_opt(2026, 12, 12).unwrap_or_default();
    let day3 = NaiveDate::from_ymd_opt(2026, 12, 13).unwrap_or_default();
    let day1_9am = naive_date_to_local_midnight_ms(day1) + 9 * 3_600_000;
    let day2_9am = naive_date_to_local_midnight_ms(day2) + 9 * 3_600_000;
    let day3_9am = naive_date_to_local_midnight_ms(day3) + 9 * 3_600_000;

    let mut rem_snap = TasksFileSnapshot {
        tasks: vec![TaskRecord {
            id: "t-rem".to_string(),
            title: "Reminder Task".to_string(),
            scheduled_date: Some(day1_9am),
            due_date: Some(day1_9am),
            has_time: Some(true),
            reminders: Some(vec![ReminderRecord {
                id: "r1".to_string(),
                time: day1_9am - 15 * 60_000,
                reminder_mode: Some(ReminderMode::Relative),
                offset_minutes: Some(-15),
                status: Some("triggered".to_string()),
                ..ReminderRecord::default()
            }]),
            ..TaskRecord::default()
        }],
        ..TasksFileSnapshot::default()
    };
    assert!(reschedule_task_to_date(&mut rem_snap, "t-rem", Some(day3), day1_9am).is_ok());
    let first_rem = rem_snap.tasks[0].reminders.as_ref().and_then(|r| r.first());
    assert_eq!(first_rem.map(|r| r.time), Some(day3_9am - 15 * 60_000));
    assert_eq!(first_rem.and_then(|r| r.status.as_deref()), None);

    assert!(
        update_task_in_snapshot(
            &mut rem_snap,
            "t-rem",
            TaskPatch {
                scheduled_date: Some(Some(day2_9am)),
                due_date: Some(Some(day2_9am)),
                ..TaskPatch::default()
            },
            day1_9am,
        )
        .is_ok()
    );
    let second_rem = rem_snap.tasks[0].reminders.as_ref().and_then(|r| r.first());
    assert_eq!(second_rem.map(|r| r.time), Some(day2_9am - 15 * 60_000));

    let md_snap = TasksFileSnapshot {
        tasks: vec![
            TaskRecord {
                id: "md-1".to_string(),
                title: "Multi-Day Sprint".to_string(),
                scheduled_date: Some(day1_9am),
                due_date: Some(day3_9am),
                has_time: Some(true),
                priority: Some(Priority::High),
                order: Some(2.0),
                ..TaskRecord::default()
            },
            TaskRecord {
                id: "ord-1".to_string(),
                title: "Ordered First".to_string(),
                scheduled_date: Some(day2_9am + 3_600_000),
                due_date: Some(day2_9am + 3_600_000),
                has_time: Some(true),
                priority: Some(Priority::Low),
                order: Some(0.0),
                ..TaskRecord::default()
            },
        ],
        ..TasksFileSnapshot::default()
    };
    assert_eq!(compute_daily_digest_counts(&md_snap, day2), (2, 0));

    let view = filter_tasks_for_view(
        &md_snap,
        WidgetViewMode::Timeline,
        day2,
        None,
        false,
        day2,
        day2_9am,
        strings_for(LocaleMode::En),
    );
    let md_row = view.active.iter().find(|r| r.id == "md-1");
    assert_eq!(md_row.and_then(|r| r.hour_of_day), None);
    assert_eq!(
        md_snap.tasks[0].due_date.map(local_ms_to_naive_date),
        Some(day3)
    );

    let sorted = apply_task_view_filters_and_sort(view.active, "", &TaskViewPrefs::default());
    assert_eq!(sorted.first().map(|r| r.id.as_str()), Some("ord-1"));
}
