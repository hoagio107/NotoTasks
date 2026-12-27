use crate::i18n::strings_for;
use crate::models::{
    DesktopPrefs, LocaleMode, Priority, ReminderMode, ReminderRecord, TaskRecord,
    TasksFileSnapshot, ThemePreset,
};
use crate::recurrence::{naive_date_to_local_midnight_ms, toggle_task_completion};
use crate::tasks_analytics::{
    BoardSortOrder, StatisticsRange, TagSortOrder, build_kanban_columns, build_month_grid,
    collect_tag_summaries, compute_task_statistics, partition_recurring_tasks,
};
use crate::tasks_ops::{
    MatrixQuadrant, NewTaskInput, TaskPatch, add_subtask_in_snapshot,
    apply_matrix_drop_in_snapshot, classify_matrix_quadrant, compute_daily_digest_counts,
    create_project_in_snapshot, create_section_in_snapshot, create_tag_in_snapshot,
    create_task_in_snapshot, delete_project_in_snapshot, delete_section_in_snapshot,
    delete_tag_in_snapshot, duplicate_task_in_snapshot, empty_trash_in_snapshot,
    mark_due_reminders_triggered, move_task_to_section_in_snapshot, rename_section_in_snapshot,
    rename_tag_in_snapshot, reschedule_task_to_date, restore_task_from_trash_in_snapshot,
    sections_for_project, soft_delete_task_in_snapshot, toggle_archive_project_in_snapshot,
    trashed_root_tasks, update_task_in_snapshot,
};
use chrono::NaiveDate;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn task_project_tag_crud_and_analytics_roundtrip_cleanly() -> TestResult {
    let today = NaiveDate::from_ymd_opt(2026, 12, 6).ok_or("bad date")?;
    let today_ms = naive_date_to_local_midnight_ms(today);
    let now_ms = today_ms + 10 * 3_600_000;
    let mut snap = TasksFileSnapshot {
        schema_version: 2,
        ..TasksFileSnapshot::default()
    };

    let proj_id = create_project_in_snapshot(&mut snap, "Core Sprint", "bg-blue-500", now_ms)?;
    let _tag_id = create_tag_in_snapshot(&mut snap, "#backend", "#171717", now_ms)?;

    let t1_id = create_task_in_snapshot(
        &mut snap,
        NewTaskInput {
            title: "Build timeline".to_string(),
            scheduled_date: Some(today_ms + 14 * 3_600_000),
            has_time: true,
            priority: Priority::High,
            project_id: Some(proj_id.clone()),
            tags: vec!["Backend".to_string()],
            ..NewTaskInput::default()
        },
        now_ms,
    )?;

    let _sub_id = add_subtask_in_snapshot(&mut snap, &t1_id, "Write unit test", now_ms + 100)?;
    update_task_in_snapshot(
        &mut snap,
        &t1_id,
        TaskPatch {
            title: Some("Build timeline v2".to_string()),
            priority: Some(Priority::Urgent),
            ..TaskPatch::default()
        },
        now_ms + 200,
    )?;

    let tmrw = NaiveDate::from_ymd_opt(2026, 12, 7).ok_or("bad tmrw")?;
    reschedule_task_to_date(&mut snap, &t1_id, Some(tmrw), now_ms + 300)?;
    let copy_id = duplicate_task_in_snapshot(&mut snap, &t1_id, now_ms + 400)?;
    let _ = toggle_task_completion(&mut snap, &copy_id, now_ms + 500)?;

    let cols = build_kanban_columns(&snap, &proj_id, "", true, BoardSortOrder::PriorityDesc);
    assert_eq!(cols.len(), 5);
    assert_eq!(cols[0].priority, Priority::Urgent);
    assert_eq!(cols[0].tasks.len(), 2);

    rename_tag_in_snapshot(&mut snap, "backend", "rust", now_ms + 600)?;
    let tags = collect_tag_summaries(&snap, "", TagSortOrder::CountDesc);
    assert_eq!(tags.len(), 1);
    assert_eq!(tags[0].name, "rust");
    assert_eq!(tags[0].task_count, 2);

    let stats = compute_task_statistics(&snap, StatisticsRange::Days7, today, now_ms + 600);
    assert_eq!(stats.total_tasks, 2);
    assert_eq!(stats.completed_tasks, 1);
    assert_eq!(stats.completion_rate_pct, 50);

    let month_cells = build_month_grid(&snap, today, today, today, strings_for(LocaleMode::Vi));
    assert!(month_cells.len() >= 28 && month_cells.len().is_multiple_of(7));

    let recurring = partition_recurring_tasks(&snap);
    assert!(recurring.active.is_empty());

    let archived = toggle_archive_project_in_snapshot(&mut snap, &proj_id, now_ms + 700)?;
    assert!(archived);
    delete_tag_in_snapshot(&mut snap, "rust", now_ms + 800);
    assert_eq!(
        collect_tag_summaries(&snap, "", TagSortOrder::NameAsc).len(),
        0
    );

    delete_project_in_snapshot(&mut snap, &proj_id, now_ms + 900)?;
    assert!(snap.projects.is_empty());
    assert!(snap.tasks.iter().all(|t| t.project_id.is_none()));
    Ok(())
}

#[test]
fn duplicate_clones_subtasks_project_cascades_and_unicode_tags_dedup() -> TestResult {
    let today = NaiveDate::from_ymd_opt(2026, 12, 6).ok_or("bad date")?;
    let today_ms = naive_date_to_local_midnight_ms(today);
    let now_ms = today_ms + 9 * 3_600_000;
    let mut snap = TasksFileSnapshot {
        schema_version: 2,
        ..TasksFileSnapshot::default()
    };

    let p1 = create_project_in_snapshot(&mut snap, "Proj A", "bg-blue-500", now_ms)?;
    let p2 = create_project_in_snapshot(&mut snap, "Proj B", "bg-green-500", now_ms)?;
    let t_id = create_task_in_snapshot(
        &mut snap,
        NewTaskInput {
            title: "Parent".to_string(),
            project_id: Some(p1),
            tags: vec!["Đọc sách".to_string()],
            ..NewTaskInput::default()
        },
        now_ms,
    )?;
    let s1 = add_subtask_in_snapshot(&mut snap, &t_id, "Child 1", now_ms + 10)?;
    let s2 = add_subtask_in_snapshot(&mut snap, &s1, "Grandchild 1", now_ms + 20)?;

    // Moving parent project must cascade to level-1 and level-2 subtasks.
    update_task_in_snapshot(
        &mut snap,
        &t_id,
        TaskPatch {
            project_id: Some(Some(p2.clone())),
            ..TaskPatch::default()
        },
        now_ms + 30,
    )?;
    assert_eq!(
        snap.tasks
            .iter()
            .find(|t| t.id == s1)
            .and_then(|t| t.project_id.as_deref()),
        Some(p2.as_str())
    );
    assert_eq!(
        snap.tasks
            .iter()
            .find(|t| t.id == s2)
            .and_then(|t| t.project_id.as_deref()),
        Some(p2.as_str())
    );

    // Duplicating parent must clone both level-1 and level-2 subtasks cleanly.
    let copy_id = duplicate_task_in_snapshot(&mut snap, &t_id, now_ms + 40)?;
    let copy_l1: Vec<&str> = snap
        .tasks
        .iter()
        .filter(|t| t.parent_id.as_deref() == Some(copy_id.as_str()))
        .map(|t| t.id.as_str())
        .collect();
    assert_eq!(copy_l1.len(), 1);
    let copy_l2_count = snap
        .tasks
        .iter()
        .filter(|t| t.parent_id.as_deref() == Some(copy_l1[0]))
        .count();
    assert_eq!(copy_l2_count, 1);

    // Unicode Vietnamese case-insensitive tag create / rename / delete.
    let id_a = create_tag_in_snapshot(&mut snap, "Đọc sách", "#737373", now_ms + 50)?;
    let id_b = create_tag_in_snapshot(&mut snap, "đọc sách", "#737373", now_ms + 60)?;
    assert_eq!(id_a, id_b);
    rename_tag_in_snapshot(&mut snap, "đọc sách", "Học Rust", now_ms + 70)?;
    let summaries = collect_tag_summaries(&snap, "", TagSortOrder::NameAsc);
    assert_eq!(summaries.len(), 1);
    assert_eq!(summaries[0].name, "Học Rust");
    delete_tag_in_snapshot(&mut snap, "học rust", now_ms + 80);
    assert_eq!(
        collect_tag_summaries(&snap, "", TagSortOrder::NameAsc).len(),
        0
    );

    // ThisMonth range on Dec 6 must have exactly 6 daily buckets (12/01..12/06).
    let stats_month = compute_task_statistics(&snap, StatisticsRange::ThisMonth, today, now_ms);
    assert_eq!(stats_month.buckets.len(), 6);
    assert_eq!(stats_month.buckets[0].label, "12/01");
    assert_eq!(stats_month.buckets[5].label, "12/06");
    Ok(())
}

#[test]
fn update_project_cascades_to_descendants_and_this_month_stats_stay_in_month() -> TestResult {
    let today = NaiveDate::from_ymd_opt(2026, 12, 6).ok_or("bad date")?;
    let today_ms = naive_date_to_local_midnight_ms(today);
    let prev_month_date = NaiveDate::from_ymd_opt(2026, 11, 28).ok_or("bad nov date")?;
    let prev_month_ms = naive_date_to_local_midnight_ms(prev_month_date) + 9 * 3_600_000;
    let now_ms = today_ms + 11 * 3_600_000;

    let mut snap = TasksFileSnapshot {
        schema_version: 2,
        ..TasksFileSnapshot::default()
    };
    let proj_a = create_project_in_snapshot(&mut snap, "Alpha", "bg-blue-500", now_ms)?;
    let proj_b = create_project_in_snapshot(&mut snap, "Beta", "bg-emerald-500", now_ms)?;
    let root_id = create_task_in_snapshot(
        &mut snap,
        NewTaskInput {
            title: "Parent task".to_string(),
            scheduled_date: Some(today_ms),
            project_id: Some(proj_a),
            repeat_config: Some(crate::models::RepeatConfig {
                repeat_unit: crate::models::RepeatUnit::Day,
                repeat_interval: 1,
                start_date: Some(today_ms),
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
            }),
            ..NewTaskInput::default()
        },
        prev_month_ms,
    )?;
    let sub1_id = add_subtask_in_snapshot(&mut snap, &root_id, "Level 1 sub", prev_month_ms + 10)?;
    let sub2_id = add_subtask_in_snapshot(&mut snap, &sub1_id, "Level 2 sub", prev_month_ms + 20)?;

    update_task_in_snapshot(
        &mut snap,
        &root_id,
        TaskPatch {
            project_id: Some(Some(proj_b.clone())),
            repeat_config: Some(None),
            ..TaskPatch::default()
        },
        prev_month_ms + 30,
    )?;

    let s1 = snap.tasks.iter().find(|t| t.id == sub1_id).ok_or("s1")?;
    let s2 = snap.tasks.iter().find(|t| t.id == sub2_id).ok_or("s2")?;
    let root = snap.tasks.iter().find(|t| t.id == root_id).ok_or("root")?;
    assert_eq!(s1.project_id.as_deref(), Some(proj_b.as_str()));
    assert_eq!(s2.project_id.as_deref(), Some(proj_b.as_str()));
    assert!(root.series_id.is_none());

    let month_stats = compute_task_statistics(&snap, StatisticsRange::ThisMonth, today, now_ms);
    assert_eq!(month_stats.buckets.len(), 6);
    assert_eq!(
        month_stats.buckets.first().map(|b| b.label.as_str()),
        Some("12/01")
    );
    assert_eq!(
        month_stats.buckets.last().map(|b| b.label.as_str()),
        Some("12/06")
    );
    assert_eq!(
        month_stats.buckets.iter().map(|b| b.created).sum::<usize>(),
        0
    );

    let remind_ms = naive_date_to_local_midnight_ms(today) + 9 * 3_600_000;
    let rem_task_id = create_task_in_snapshot(
        &mut snap,
        NewTaskInput {
            title: "Submit status report".to_string(),
            scheduled_date: Some(remind_ms),
            due_date: Some(remind_ms),
            has_time: true,
            reminders: Some(vec![ReminderRecord {
                id: "rem-1".to_string(),
                reminder_mode: Some(ReminderMode::Relative),
                offset_minutes: Some(15),
                ..ReminderRecord::default()
            }]),
            ..NewTaskInput::default()
        },
        now_ms,
    )?;
    let due_alerts = mark_due_reminders_triggered(&mut snap, remind_ms - 10 * 60_000);
    assert_eq!(due_alerts.len(), 1);
    assert_eq!(due_alerts[0].task_id, rem_task_id);
    // Second scan is idempotent and does not re-trigger the already triggered reminder.
    assert_eq!(mark_due_reminders_triggered(&mut snap, remind_ms).len(), 0);
    Ok(())
}

#[test]
fn soft_trash_hides_from_views_reminders_stats_and_restores_cleanly() -> TestResult {
    let today = NaiveDate::from_ymd_opt(2026, 5, 10).ok_or("bad date")?;
    let today_ms = naive_date_to_local_midnight_ms(today);
    let now_ms = today_ms + 9 * 3_600_000;

    let mut snap = TasksFileSnapshot::default();
    let tid = create_task_in_snapshot(
        &mut snap,
        NewTaskInput {
            title: "Trashed root".to_string(),
            scheduled_date: Some(today_ms + 8 * 3_600_000),
            due_date: Some(today_ms + 8 * 3_600_000),
            has_time: true,
            reminders: Some(vec![ReminderRecord {
                id: "rem-trash".to_string(),
                time: today_ms + 8 * 3_600_000,
                ..ReminderRecord::default()
            }]),
            ..NewTaskInput::default()
        },
        now_ms,
    )?;
    let sub_id = add_subtask_in_snapshot(&mut snap, &tid, "Child sub", now_ms + 1)?;

    let trashed_count = soft_delete_task_in_snapshot(&mut snap, &tid, false, now_ms + 10)?;
    assert_eq!(trashed_count, 2);
    assert_eq!(trashed_root_tasks(&snap).len(), 1);
    assert_eq!(trashed_root_tasks(&snap)[0].id, tid);
    assert!(
        snap.tasks
            .iter()
            .find(|t| t.id == sub_id)
            .is_some_and(TaskRecord::is_trashed)
    );

    // Excluded from reminders, stats, and digest while in Trash.
    assert_eq!(
        mark_due_reminders_triggered(&mut snap, now_ms + 20).len(),
        0
    );
    assert_eq!(compute_daily_digest_counts(&snap, today), (0, 0));
    let stats = compute_task_statistics(&snap, StatisticsRange::Days7, today, now_ms + 20);
    assert_eq!(stats.total_tasks, 0);

    // Restore brings back root + subtask cleanly.
    let restored = restore_task_from_trash_in_snapshot(&mut snap, &tid, now_ms + 30)?;
    assert_eq!(restored, 2);
    assert_eq!(trashed_root_tasks(&snap).len(), 0);
    assert_eq!(compute_daily_digest_counts(&snap, today), (1, 0));

    // Trash again then empty trash writes tombstones and removes rows permanently.
    let _ = soft_delete_task_in_snapshot(&mut snap, &tid, false, now_ms + 40)?;
    let purged = empty_trash_in_snapshot(&mut snap, now_ms + 50);
    assert_eq!(purged, 2);
    assert_eq!(snap.tasks.len(), 0);
    assert!(
        snap.tombstones
            .as_ref()
            .is_some_and(|tb| tb.tasks.contains_key(&tid) && tb.tasks.contains_key(&sub_id))
    );
    Ok(())
}

#[test]
fn custom_sections_crud_and_eisenhower_matrix_drop_work_losslessly() -> TestResult {
    let today = NaiveDate::from_ymd_opt(2026, 5, 10).ok_or("bad date")?;
    let today_ms = naive_date_to_local_midnight_ms(today);
    let now_ms = today_ms + 3_600_000;

    let mut snap = TasksFileSnapshot::default();
    let pid = create_project_in_snapshot(&mut snap, "Roadmap", "#4C7DF0", now_ms)?;
    let sec_a = create_section_in_snapshot(&mut snap, &pid, "Backlog", now_ms + 1)?;
    let sec_b = create_section_in_snapshot(&mut snap, &pid, "In Progress", now_ms + 2)?;
    assert_eq!(sections_for_project(&snap, &pid).len(), 2);

    rename_section_in_snapshot(&mut snap, &sec_a, "Ready", now_ms + 3)?;
    assert_eq!(sections_for_project(&snap, &pid)[0].name, "Ready");

    let tid = create_task_in_snapshot(
        &mut snap,
        NewTaskInput {
            title: "Ship Fern UI".to_string(),
            project_id: Some(pid.clone()),
            section_id: Some(sec_a.clone()),
            priority: Priority::None,
            ..NewTaskInput::default()
        },
        now_ms + 4,
    )?;
    move_task_to_section_in_snapshot(&mut snap, &tid, Some(&sec_b), now_ms + 5)?;
    assert_eq!(
        snap.tasks
            .iter()
            .find(|t| t.id == tid)
            .and_then(|t| t.section_id.as_deref()),
        Some(sec_b.as_str())
    );

    // Matrix classification & drop transitions
    let task_ref = snap.tasks.iter().find(|t| t.id == tid).ok_or("missing")?;
    assert_eq!(
        classify_matrix_quadrant(task_ref, today),
        MatrixQuadrant::NotUrgentNotImportant
    );
    apply_matrix_drop_in_snapshot(
        &mut snap,
        &tid,
        MatrixQuadrant::UrgentImportant,
        today,
        now_ms + 6,
    )?;
    let task_q1 = snap
        .tasks
        .iter()
        .find(|t| t.id == tid)
        .ok_or("missing q1")?;
    assert_eq!(
        classify_matrix_quadrant(task_q1, today),
        MatrixQuadrant::UrgentImportant
    );
    apply_matrix_drop_in_snapshot(
        &mut snap,
        &tid,
        MatrixQuadrant::NotUrgentImportant,
        today,
        now_ms + 7,
    )?;
    let task_q2 = snap
        .tasks
        .iter()
        .find(|t| t.id == tid)
        .ok_or("missing q2")?;
    assert_eq!(
        classify_matrix_quadrant(task_q2, today),
        MatrixQuadrant::NotUrgentImportant
    );

    // Deleting section detaches task cleanly and writes section tombstone.
    delete_section_in_snapshot(&mut snap, &sec_b, now_ms + 8)?;
    assert_eq!(
        snap.tasks
            .iter()
            .find(|t| t.id == tid)
            .and_then(|t| t.section_id.as_deref()),
        None
    );
    assert!(
        snap.tombstones
            .as_ref()
            .is_some_and(|tb| tb.sections.contains_key(&sec_b))
    );

    // Lossless JSON v2 roundtrip preserves sections & deletedAt optionality.
    let encoded = serde_json::to_string(&snap)?;
    let decoded: TasksFileSnapshot = serde_json::from_str(&encoded)?;
    assert_eq!(decoded.sections.len(), 1);
    assert_eq!(decoded.sections[0].name, "Ready");
    Ok(())
}

#[test]
fn desktop_prefs_17_presets_and_fired_due_keys_pruning() {
    assert_eq!(ThemePreset::LIGHT.len(), 11);
    assert_eq!(ThemePreset::DARK.len(), 6);
    assert_eq!(ThemePreset::ALL.len(), 17);

    let mut prefs = DesktopPrefs {
        theme_preset: Some(ThemePreset::LightMatcha),
        follow_system_theme: true,
        ..DesktopPrefs::default()
    };
    assert_eq!(prefs.resolved_theme_preset(false), ThemePreset::LightMatcha);
    assert_eq!(prefs.resolved_theme_preset(true), ThemePreset::DarkJade);

    let now_ms = 1_765_000_000_000_i64;
    prefs
        .fired_due_keys
        .insert("old-key".to_string(), now_ms - 10 * 86_400_000);
    prefs
        .fired_due_keys
        .insert("fresh-key".to_string(), now_ms - 60_000);
    prefs.prune_fired_due_keys(now_ms);
    assert!(!prefs.fired_due_keys.contains_key("old-key"));
    assert!(prefs.fired_due_keys.contains_key("fresh-key"));
}

#[test]
fn recurring_series_snapshot_lists_spawned_children_and_upcoming_dates() -> TestResult {
    use crate::models::{RepeatConfig, RepeatUnit};
    use crate::tasks_analytics::collect_recurring_series_snapshot;
    use std::collections::BTreeMap;

    let day1 = NaiveDate::from_ymd_opt(2026, 12, 10).ok_or("bad date")?;
    let day1_ms = naive_date_to_local_midnight_ms(day1);
    let now_ms = day1_ms + 3_600_000;
    let mut snap = TasksFileSnapshot::default();
    let id1 = create_task_in_snapshot(
        &mut snap,
        NewTaskInput {
            title: "Daily Standup".to_string(),
            scheduled_date: Some(day1_ms),
            due_date: Some(day1_ms),
            repeat_config: Some(RepeatConfig {
                repeat_unit: RepeatUnit::Day,
                repeat_interval: 1,
                start_date: Some(day1_ms),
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
                extra: BTreeMap::new(),
            }),
            ..NewTaskInput::default()
        },
        now_ms,
    )?;

    assert!(toggle_task_completion(&mut snap, &id1, now_ms + 1)?);
    let id2 = snap
        .tasks
        .iter()
        .find(|t| t.id == id1)
        .and_then(|t| t.next_occurrence_id.clone())
        .ok_or("expected 2nd occurrence")?;
    assert!(toggle_task_completion(&mut snap, &id2, now_ms + 2)?);
    let id3 = snap
        .tasks
        .iter()
        .find(|t| t.id == id2)
        .and_then(|t| t.next_occurrence_id.clone())
        .ok_or("expected 3rd occurrence")?;

    let head = snap
        .tasks
        .iter()
        .find(|t| t.id == id3)
        .ok_or("missing head")?
        .clone();
    let series = collect_recurring_series_snapshot(&snap, &head, day1, 3);
    assert_eq!(series.total_spawned_count, 3);
    assert_eq!(series.completed_count, 2);
    assert_eq!(series.concrete_occurrences.len(), 3);
    assert_eq!(series.concrete_occurrences[0].id, id3);
    assert_eq!(series.upcoming_dates.len(), 3);
    assert_eq!(
        series.upcoming_dates[0],
        NaiveDate::from_ymd_opt(2026, 12, 13).ok_or("bad date")?
    );

    // Completing a future virtual occurrence materializes it into the same series.
    let virtual_id = format!("virtual:{id3}:2026-12-13");
    assert!(toggle_task_completion(&mut snap, &virtual_id, now_ms + 3)?);
    let updated_head = snap
        .tasks
        .iter()
        .find(|t| t.id == id3)
        .ok_or("missing head after virtual toggle")?
        .clone();
    let after = collect_recurring_series_snapshot(&snap, &updated_head, day1, 3);
    assert_eq!(after.total_spawned_count, 4);
    assert_eq!(after.completed_count, 3);
    assert_eq!(
        after.upcoming_dates[0],
        NaiveDate::from_ymd_opt(2026, 12, 14).ok_or("bad date")?
    );
    Ok(())
}

#[test]
fn project_start_end_dates_and_task_spans_roundtrip_losslessly() -> TestResult {
    use crate::tasks_ops::{project_date_span, set_project_dates_in_snapshot, task_date_span};

    let d1 = NaiveDate::from_ymd_opt(2026, 12, 10).ok_or("d1")?;
    let d2 = NaiveDate::from_ymd_opt(2026, 12, 18).ok_or("d2")?;
    let d3 = NaiveDate::from_ymd_opt(2026, 12, 24).ok_or("d3")?;
    let m1 = naive_date_to_local_midnight_ms(d1);
    let m2 = naive_date_to_local_midnight_ms(d2);
    let m3 = naive_date_to_local_midnight_ms(d3);

    let mut snap = TasksFileSnapshot::default();
    let pid = create_project_in_snapshot(&mut snap, "Launch v2", "#3B82F6", m1)?;
    let tid = create_task_in_snapshot(
        &mut snap,
        NewTaskInput {
            title: "Multi-day QA".to_string(),
            project_id: Some(pid.clone()),
            scheduled_date: Some(m1),
            due_date: Some(m2),
            ..NewTaskInput::default()
        },
        m1,
    )?;

    let t = snap.tasks.iter().find(|t| t.id == tid).ok_or("task")?;
    assert_eq!(task_date_span(t), Some((d1, d2)));

    // Before explicit project dates, project_date_span infers from its child tasks (is_explicit = false).
    let proj_ref = snap.projects.iter().find(|p| p.id == pid).ok_or("proj")?;
    assert_eq!(project_date_span(proj_ref, &[t]), Some((d1, d2, false)));

    // Setting explicit project dates clamps end >= start and roundtrips cleanly via JSON.
    set_project_dates_in_snapshot(&mut snap, &pid, Some(m3), Some(m1), m3)?;
    let clamped = snap.projects.iter().find(|p| p.id == pid).ok_or("proj")?;
    assert_eq!(clamped.start_date, Some(m3));
    assert_eq!(clamped.end_date, Some(m3));

    set_project_dates_in_snapshot(&mut snap, &pid, Some(m1), Some(m3), m3 + 1)?;
    let json = serde_json::to_string(&snap)?;
    let restored: TasksFileSnapshot = serde_json::from_str(&json)?;
    let p_restored = restored
        .projects
        .iter()
        .find(|p| p.id == pid)
        .ok_or("restored")?;
    let t_restored = restored
        .tasks
        .iter()
        .find(|t| t.id == tid)
        .ok_or("restored task")?;
    assert_eq!(p_restored.start_date, Some(m1));
    assert_eq!(p_restored.end_date, Some(m3));
    assert_eq!(
        project_date_span(p_restored, &[t_restored]),
        Some((d1, d3, true))
    );
    Ok(())
}
