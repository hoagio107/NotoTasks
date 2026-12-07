use crate::i18n::strings_for;
use crate::models::{LocaleMode, Priority, ReminderMode, ReminderRecord, TasksFileSnapshot};
use crate::recurrence::{naive_date_to_local_midnight_ms, toggle_task_completion};
use crate::tasks_analytics::{
    BoardSortOrder, StatisticsRange, TagSortOrder, build_kanban_columns, build_month_grid,
    collect_tag_summaries, compute_task_statistics, partition_recurring_tasks,
};
use crate::tasks_ops::{
    NewTaskInput, TaskPatch, add_subtask_in_snapshot, create_project_in_snapshot,
    create_tag_in_snapshot, create_task_in_snapshot, delete_project_in_snapshot,
    delete_tag_in_snapshot, duplicate_task_in_snapshot, mark_due_reminders_triggered,
    rename_tag_in_snapshot, reschedule_task_to_date, toggle_archive_project_in_snapshot,
    update_task_in_snapshot,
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
    assert!(collect_tag_summaries(&snap, "", TagSortOrder::NameAsc).is_empty());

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
    assert!(collect_tag_summaries(&snap, "", TagSortOrder::NameAsc).is_empty());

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
    assert!(mark_due_reminders_triggered(&mut snap, remind_ms).is_empty());
    Ok(())
}
