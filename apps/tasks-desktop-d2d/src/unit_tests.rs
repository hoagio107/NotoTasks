use crate::actions::Action;
use crate::copy::{COPY_EN, COPY_VI};
use crate::layout::render_app;
use crate::mutators::apply_local_action;
use crate::state::{
    AppState, GlobalKanbanMode, NavSection, ProjectViewMode, SettingsCategory, TaskSubTab,
};
use notoplus_d2d::backend::render_draw_list_to_png;
use notoplus_d2d::draw::ApproxTextMeasurer;
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::ui::Ui;
use notoplus_domain::models::{CloudSyncProvider, LocaleMode, Priority};
use notoplus_domain::tasks_ops::{MatrixQuadrant, classify_matrix_quadrant};
use tempfile::tempdir;

#[test]
fn bilingual_copy_vi_and_en_have_non_empty_parity() {
    let pairs = [
        (COPY_VI.app_title, COPY_EN.app_title),
        (COPY_VI.nav_today, COPY_EN.nav_today),
        (COPY_VI.nav_habits, COPY_EN.nav_habits),
        (COPY_VI.nav_pomodoro, COPY_EN.nav_pomodoro),
        (COPY_VI.nav_calendar, COPY_EN.nav_calendar),
        (COPY_VI.nav_matrix, COPY_EN.nav_matrix),
        (COPY_VI.nav_gantt, COPY_EN.nav_gantt),
        (COPY_VI.nav_stats, COPY_EN.nav_stats),
        (COPY_VI.settings_cloud_mode, COPY_EN.settings_cloud_mode),
        (COPY_VI.settings_gtasks, COPY_EN.settings_gtasks),
        (COPY_VI.settings_glass, COPY_EN.settings_glass),
        (COPY_VI.settings_accent_wp, COPY_EN.settings_accent_wp),
    ];
    for (vi, en) in pairs {
        assert_ne!(vi.trim(), "");
        assert_ne!(en.trim(), "");
    }
}

#[test]
fn rich_quick_add_subtasks_nlp_undo_redo_and_trash_restore_work() {
    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    let initial_len = state.snapshot.tasks.len();

    state
        .quick_add
        .title
        .set_text("Họp kế hoạch 9h mai #planning !1");
    state
        .quick_add
        .subtasks
        .push(crate::modal_state::QuickAddSubtaskDraft {
            title: "Bước 1".to_string(),
            completed: false,
            children: Vec::new(),
        });
    let (dirty, _) = apply_local_action(&mut state, &Action::SubmitQuickAdd);
    assert!(dirty);
    assert_eq!(state.snapshot.tasks.len(), initial_len + 2);
    let created = state
        .snapshot
        .tasks
        .iter()
        .find(|t| t.title.contains("Họp kế hoạch"));
    assert!(created.is_some());
    let created_id = created.map_or_default(|t| t.id.clone());

    let (del_dirty, _) = apply_local_action(
        &mut state,
        &Action::ConfirmDeleteTask {
            task_id: created_id.clone(),
            delete_series: false,
        },
    );
    assert!(del_dirty);
    assert!(
        state
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == created_id)
            .is_some_and(notoplus_domain::models::TaskRecord::is_trashed)
    );

    let (restored, _) =
        apply_local_action(&mut state, &Action::RestoreTrashedTask(created_id.clone()));
    assert!(restored);
    assert!(
        state
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == created_id)
            .is_some_and(|t| !t.is_trashed())
    );

    let (undone, _) = apply_local_action(&mut state, &Action::Undo);
    assert!(undone);
    let (redone, _) = apply_local_action(&mut state, &Action::Redo);
    assert!(redone);
}

#[test]
fn habits_pomodoro_matrix_and_dual_cloud_routing_work() {
    let mut state = AppState::new_demo(true, LocaleMode::En);

    let (hab_dirty, _) = apply_local_action(
        &mut state,
        &Action::IncrementHabit {
            habit_id: "habit-water".to_string(),
            delta: 2,
        },
    );
    assert!(hab_dirty);

    let sessions_before = state.snapshot.focus_sessions.len();
    let (p_snap, p_prefs) = apply_local_action(&mut state, &Action::PomodoroLogNow);
    assert!(p_snap && p_prefs);
    assert_eq!(state.snapshot.focus_sessions.len(), sessions_before + 1);
    assert_eq!(state.prefs.focus_sessions.len(), sessions_before + 1);

    let tid = state.snapshot.tasks[0].id.clone();
    let (mat_dirty, _) = apply_local_action(
        &mut state,
        &Action::MoveTaskToQuadrant {
            task_id: tid.clone(),
            quadrant: MatrixQuadrant::NotUrgentNotImportant,
        },
    );
    assert!(mat_dirty);
    if let Some(t) = state.snapshot.tasks.iter().find(|t| t.id == tid) {
        assert_eq!(
            classify_matrix_quadrant(t, chrono::Local::now().date_naive()),
            MatrixQuadrant::NotUrgentNotImportant
        );
    }

    state.prefs.cloud_sync_provider = CloudSyncProvider::GoogleDrive;
    state.active_google = None;
    state.pcloud_meta = None;
    assert!(!state.sync_provider_connected());
    state.prefs.cloud_sync_provider = CloudSyncProvider::PCloud;
    assert!(!state.sync_provider_connected());
    let _ = Priority::High;
}

#[test]
fn all_fern_sections_render_cleanly_at_narrow_and_wide_viewports_to_direct2d_png()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let measurer = ApproxTextMeasurer;
    let cases = [
        (
            "today",
            NavSection::Tasks,
            GlobalKanbanMode::ByProject,
            false,
            false,
        ),
        (
            "projects",
            NavSection::Projects,
            GlobalKanbanMode::ByProject,
            false,
            false,
        ),
        (
            "recurring",
            NavSection::Recurring,
            GlobalKanbanMode::ByProject,
            false,
            false,
        ),
        (
            "calendar",
            NavSection::Calendar,
            GlobalKanbanMode::ByProject,
            false,
            false,
        ),
        (
            "habits",
            NavSection::Habits,
            GlobalKanbanMode::ByProject,
            false,
            false,
        ),
        (
            "focus",
            NavSection::Focus,
            GlobalKanbanMode::ByProject,
            false,
            false,
        ),
        (
            "kanban",
            NavSection::Kanban,
            GlobalKanbanMode::ByProject,
            false,
            false,
        ),
        (
            "matrix",
            NavSection::Kanban,
            GlobalKanbanMode::Eisenhower,
            false,
            false,
        ),
        (
            "gantt",
            NavSection::Calendar,
            GlobalKanbanMode::ByProject,
            false,
            false,
        ),
        (
            "stats",
            NavSection::Statistics,
            GlobalKanbanMode::ByProject,
            false,
            false,
        ),
        (
            "quickadd",
            NavSection::Tasks,
            GlobalKanbanMode::ByProject,
            true,
            false,
        ),
        (
            "settings",
            NavSection::Tasks,
            GlobalKanbanMode::ByProject,
            false,
            true,
        ),
    ];

    for (name, section, kb_mode, open_qa, open_settings) in cases {
        for (is_dark, suffix, vp) in [
            (true, "dark_wide", Rect::new(0.0, 0.0, 1360.0, 840.0)),
            (false, "light_narrow", Rect::new(0.0, 0.0, 820.0, 620.0)),
        ] {
            let mut state = AppState::new_demo(is_dark, LocaleMode::Vi);
            state.active_section = section;
            state.task_tab = TaskSubTab::Today;
            state.global_kanban_mode = kb_mode;
            state.quick_add.modal_open = open_qa;
            if open_settings {
                state.settings_open = true;
                state.settings_category = SettingsCategory::Sync;
            }
            verify_rendered_view(&mut state, name, suffix, vp, measurer, dir.path())?;
        }
    }
    Ok(())
}

fn verify_rendered_view(
    state: &mut AppState,
    name: &str,
    suffix: &str,
    vp: Rect,
    measurer: ApproxTextMeasurer,
    out_dir: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let palette = state.palette();
    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(palette, vp, &mut ui_state, &measurer);
    render_app(&mut ui, state);
    let frame = ui.finish();
    assert!(
        !frame.draw.commands().is_empty(),
        "Empty draw list for {name}"
    );
    assert!(!frame.spots.is_empty(), "Missing hit spots for {name}");
    if name == "today" || name == "focus" || name == "settings" {
        let out = out_dir.join(format!("{name}_{suffix}.png"));
        render_draw_list_to_png(&frame.draw, palette, vp.w, vp.h, 1.0, &out)?;
        let bytes = std::fs::read(&out)?;
        assert_eq!(&bytes[0..8], b"\x89PNG\r\n\x1a\n");
    }
    Ok(())
}

#[test]
fn kanban_cards_clickable_and_settings_and_quickadd_interiors_block_scrim() {
    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 1360.0, 840.0);

    // 1. Project Kanban cards remain clickable above column drop target
    let mut kb_state = AppState::new_demo(true, LocaleMode::Vi);
    kb_state.active_section = NavSection::Projects;
    kb_state.selected_project_id = Some("proj-work".to_string());
    kb_state.project_view_mode = ProjectViewMode::Kanban;
    let mut ui_state = std::mem::take(&mut kb_state.ui_state);
    let mut ui = Ui::<Action>::new(kb_state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &kb_state);
    let kb_frame = ui.finish();
    let card_spot = kb_frame
        .spots
        .iter()
        .find(|s| matches!(s.action, Some(Action::SelectTask(_))))
        .cloned();
    assert!(card_spot.is_some(), "Expected clickable Kanban card spot");
    if let Some(cs) = card_spot {
        let hit = kb_frame.hit_test(Point::new(cs.rect.cx(), cs.rect.cy()));
        assert!(matches!(
            hit.and_then(|h| h.action.as_ref()),
            Some(Action::SelectTask(_))
        ));
    }

    // 2. Settings modal whitespace blocks scrim; outside closes overlays
    let mut set_state = AppState::new_demo(true, LocaleMode::Vi);
    set_state.settings_open = true;
    set_state.settings_category = SettingsCategory::Appearance;
    let mut ui_state2 = std::mem::take(&mut set_state.ui_state);
    let mut ui2 = Ui::<Action>::new(set_state.palette(), vp, &mut ui_state2, &measurer);
    render_app(&mut ui2, &set_state);
    let set_frame = ui2.finish();
    assert!(matches!(
        set_frame
            .hit_test(Point::new(20.0, 100.0))
            .and_then(|h| h.action.as_ref()),
        Some(Action::CancelSettingsModal)
    ));
    assert!(!matches!(
        set_frame
            .hit_test(Point::new(vp.cx() + 120.0, vp.cy() + 210.0))
            .and_then(|h| h.action.as_ref()),
        Some(Action::CancelSettingsModal)
    ));
}

#[test]
fn vault_switcher_and_external_prefs_reconcile_preserve_isolation_and_hlc_fields()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::workers::{reconcile_external_prefs, switch_local_vault_folder};
    use notoplus_domain::models::{DesktopPrefs, FocusSessionRecord, GlassMode, MotionMode};
    use notoplus_storage::{
        merge_desktop_prefs_three_way_hlc, stamp_changed_desktop_prefs_fields_hlc,
    };

    let tmp = tempdir()?;
    let data_dir = tmp.path().join("appdata");
    let custom_vault = tmp.path().join("custom_vault");
    std::fs::create_dir_all(&data_dir)?;

    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    state.is_demo = false;
    state.data_dir = data_dir;
    switch_local_vault_folder(&mut state, custom_vault.clone())?;
    assert_eq!(state.vault_dir, custom_vault);
    assert!(custom_vault.join("task").is_dir());

    let corrupt_vault = tmp.path().join("corrupt_vault");
    std::fs::create_dir_all(corrupt_vault.join("task"))?;
    std::fs::write(
        corrupt_vault.join("task").join("tasks.json"),
        "{broken json",
    )?;
    assert!(switch_local_vault_folder(&mut state, corrupt_vault).is_err());
    assert_eq!(state.vault_dir, custom_vault);

    state.settings_open = true;
    state.prefs.locale = LocaleMode::Vi;
    let mut external = DesktopPrefs {
        locale: LocaleMode::En,
        glass_mode: GlassMode::Solid,
        glass_tint: 0.85,
        motion_mode: MotionMode::Reduced,
        ..DesktopPrefs::default()
    };
    external.focus_sessions.push(FocusSessionRecord {
        id: "fs-smooth-ext".to_string(),
        task_id: None,
        label: "From Smooth".to_string(),
        started_at_ms: 1_000,
        ended_at_ms: 2_500,
        duration_minutes: 25,
        is_stopwatch: false,
    });
    reconcile_external_prefs(&mut state, external.clone());
    assert_eq!(state.prefs.locale, LocaleMode::Vi);
    assert!(
        state
            .snapshot
            .focus_sessions
            .iter()
            .any(|s| s.id == "fs-smooth-ext")
    );

    state.settings_open = false;
    reconcile_external_prefs(&mut state, external);
    assert_eq!(state.prefs.locale, LocaleMode::En);
    assert_eq!(state.prefs.glass_mode, GlassMode::Solid);

    let base = DesktopPrefs::default();
    let mut local = base.clone();
    local.glass_mode = GlassMode::Wallpaper;
    local.glass_tint = 0.82;
    local.motion_mode = MotionMode::Calm;
    stamp_changed_desktop_prefs_fields_hlc(&base, &mut local, 10_000, "node-a");

    let mut disk = base.clone();
    disk.locale = LocaleMode::En;
    stamp_changed_desktop_prefs_fields_hlc(&base, &mut disk, 10_005, "node-b");

    merge_desktop_prefs_three_way_hlc(&mut disk, &base, &local, 10_010, "node-a");
    assert_eq!(disk.locale, LocaleMode::En);
    assert_eq!(disk.glass_mode, GlassMode::Wallpaper);
    assert!((disk.glass_tint - 0.82).abs() < 1e-4);
    assert_eq!(disk.motion_mode, MotionMode::Calm);
    Ok(())
}

#[test]
fn kanban_section_move_and_detail_project_assignment_work_end_to_end() {
    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    state.section_name_buf.set_text("In Progress");
    let (created_sec, _) = apply_local_action(
        &mut state,
        &Action::CreateSectionSubmit("proj-work".to_string()),
    );
    assert!(created_sec);
    let sec_id = state.snapshot.sections.last().map(|s| s.id.clone());
    assert!(sec_id.is_some());

    let task_id = state.snapshot.tasks[0].id.clone();
    let (moved, _) = apply_local_action(
        &mut state,
        &Action::MoveTaskToSection {
            task_id: task_id.clone(),
            section_id: sec_id.clone(),
        },
    );
    assert!(moved);
    assert_eq!(
        state
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .and_then(|t| t.section_id.clone()),
        sec_id
    );

    crate::mutators::select_task(&mut state, &task_id);
    let (proj_changed, _) = apply_local_action(
        &mut state,
        &Action::PickerProjectSelect(
            crate::modal_state::PickerOwner::Detail,
            Some("proj-personal".to_string()),
        ),
    );
    assert!(proj_changed);
    assert_eq!(
        state
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .and_then(|t| t.project_id.as_deref()),
        Some("proj-personal")
    );
}

#[test]
fn serialized_tasks_writer_coalesces_stale_writes_and_corrupt_snapshot_fails_closed()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::runtime_io::SerializedTasksWriter;
    use crate::workers::{flush_snapshot_blocking, persist_snapshot_bg};

    // Arrange
    let dir = tempdir()?;
    let task_dir = dir.path().join("task");
    std::fs::create_dir_all(&task_dir)?;
    let tasks_path = task_dir.join("tasks.json");

    let writer = SerializedTasksWriter::default();
    let s1 = writer.next_sequence();
    let s2 = writer.next_sequence();
    let snap1 = notoplus_domain::models::TasksFileSnapshot {
        updated_at: 111,
        ..Default::default()
    };
    let snap2 = notoplus_domain::models::TasksFileSnapshot {
        updated_at: 222,
        ..Default::default()
    };

    // Act: stale seq 1 must be coalesced (skipped), latest seq 2 persists
    let wrote_stale = writer.write_if_latest(s1, &tasks_path, &snap1, None)?;
    let wrote_latest = writer.write_if_latest(s2, &tasks_path, &snap2, None)?;

    // Assert
    assert!(!wrote_stale);
    assert!(wrote_latest);
    let loaded = notoplus_storage::load_tasks_snapshot(&tasks_path)?;
    assert_eq!(loaded.updated_at, 222);

    // Fail-closed read-only protection when corrupt_tasks_load_error is set
    let corrupt_bytes = b"{not valid json!!";
    std::fs::write(&tasks_path, corrupt_bytes)?;
    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    state.is_demo = false;
    state.vault_dir = dir.path().to_path_buf();
    state.corrupt_tasks_load_error = Some("corrupt parse error".to_string());
    persist_snapshot_bg(&state, None);
    flush_snapshot_blocking(&state, None);
    assert_eq!(std::fs::read(&tasks_path)?, corrupt_bytes);
    Ok(())
}

#[test]
fn reminder_evaluator_alarm_bypasses_dnd_regular_push_suppressed_and_digest_dedups() {
    use crate::runtime_io::evaluate_due_reminders_and_digest_at;
    use chrono::{Local, TimeZone};
    use notoplus_domain::models::{NotificationKind, ReminderRecord};
    use notoplus_domain::tasks_ops::{NewTaskInput, create_task_in_snapshot};

    // Arrange: 23:30 inside DND (22:00..07:00), desktop_push disabled
    let mut state = AppState::new_demo(true, LocaleMode::En);
    state.is_demo = false;
    state.snapshot.tasks.clear();
    state.snapshot.habits.clear();
    state.notifications.clear();
    state.prefs.notifications.desktop_push = false;
    state.prefs.notifications.dnd_enabled = true;
    state.prefs.notifications.dnd_start = "22:00".to_string();
    state.prefs.notifications.dnd_end = "07:00".to_string();
    state.prefs.notifications.task_reminders = true;
    state.prefs.notifications.daily_digest = true;

    let dnd_dt = Local
        .with_ymd_and_hms(2026, 6, 15, 23, 30, 0)
        .single()
        .unwrap_or_else(Local::now);
    let due_ms = dnd_dt.timestamp_millis() - 30_000;

    let _ = create_task_in_snapshot(
        &mut state.snapshot,
        NewTaskInput {
            title: "Wake up alarm".to_string(),
            reminders: Some(vec![ReminderRecord {
                id: "r-alarm".to_string(),
                r#type: "once".to_string(),
                time: due_ms,
                is_alarm: Some(true),
                ..ReminderRecord::default()
            }]),
            ..Default::default()
        },
        due_ms,
    );
    let _ = create_task_in_snapshot(
        &mut state.snapshot,
        NewTaskInput {
            title: "Quiet reminder".to_string(),
            reminders: Some(vec![ReminderRecord {
                id: "r-normal".to_string(),
                r#type: "once".to_string(),
                time: due_ms,
                is_alarm: Some(false),
                ..ReminderRecord::default()
            }]),
            ..Default::default()
        },
        due_ms,
    );

    // Act
    let (snap_dirty, prefs_dirty, toasts) =
        evaluate_due_reminders_and_digest_at(&mut state, dnd_dt);

    // Assert: alarm bypassed DND & !desktop_push; regular reminder + daily digest suppressed from OS toasts
    assert!(snap_dirty && prefs_dirty);
    assert_eq!(toasts.len(), 1);
    assert!(toasts[0].is_alarm);
    assert_eq!(toasts[0].payload.title, "Wake up alarm");
    let reminder_cnt = state
        .notifications
        .iter()
        .filter(|n| n.kind == NotificationKind::TaskReminder)
        .count();
    let dnd_digest_cnt = state
        .notifications
        .iter()
        .filter(|n| n.kind == NotificationKind::DailyDigest)
        .count();
    assert_eq!(reminder_cnt, 2);
    assert_eq!(dnd_digest_cnt, 1);

    // Arrange: 08:15 morning digest outside DND with desktop_push enabled
    state.prefs.notifications.desktop_push = true;
    state.notifications.clear();
    let morning_dt = Local
        .with_ymd_and_hms(2026, 6, 16, 8, 15, 0)
        .single()
        .unwrap_or_else(Local::now);

    // Act: evaluate twice on same morning -> must dedup cleanly
    let (_, pd1, _) = evaluate_due_reminders_and_digest_at(&mut state, morning_dt);
    let (_, pd2, toasts2) = evaluate_due_reminders_and_digest_at(&mut state, morning_dt);

    // Assert
    assert!(pd1);
    assert!(!pd2);
    assert!(toasts2.is_empty());
    let digest_cnt = state
        .notifications
        .iter()
        .filter(|n| n.kind == NotificationKind::DailyDigest)
        .count();
    assert_eq!(digest_cnt, 1);
}

#[test]
fn quick_add_explicit_precedence_and_nested_subtasks_work() {
    use chrono::NaiveDate;
    use notoplus_domain::recurrence::local_ms_to_naive_date;

    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    let explicit_day = NaiveDate::from_ymd_opt(2026, 8, 20).unwrap_or(state.selected_date);
    state
        .quick_add
        .title
        .set_text("Báo cáo quý vào dự án BrandNewProj #ops khẩn cấp");
    state.quick_add.date_val = Some(explicit_day);
    state.quick_add.time_hm = Some((10, 30));
    state.quick_add.priority = Priority::High;
    state.quick_add.reminder_offsets = vec![-15];
    state.quick_add.is_alarm = true;
    state.quick_add.reminder_constant = true;
    state.quick_add.subtasks = vec![crate::modal_state::QuickAddSubtaskDraft {
        title: "Sub L1".to_string(),
        completed: false,
        children: vec![("Sub L2".to_string(), true)],
    }];
    state.quick_add.subtask_input.set_text("Pending sub flush");

    let (dirty, _) = apply_local_action(&mut state, &Action::SubmitQuickAdd);
    assert!(dirty);
    let task = state
        .snapshot
        .tasks
        .iter()
        .find(|t| t.title.contains("Báo cáo quý"))
        .cloned();
    assert!(task.is_some());
    if let Some(created) = task {
        assert_eq!(created.priority, Some(Priority::High));
        assert_eq!(
            created.scheduled_date.map(local_ms_to_naive_date),
            Some(explicit_day)
        );
        assert!(
            created
                .tags
                .as_deref()
                .is_some_and(|ts| ts.iter().any(|x| x == "ops"))
        );
        assert!(state.snapshot.projects.iter().any(|p| {
            Some(p.id.as_str()) == created.project_id.as_deref() && p.name == "BrandNewProj"
        }));
        let rems = created.reminders.as_deref().unwrap_or(&[]);
        assert_eq!(rems.len(), 1);
        assert!(rems[0].time > 0);
        assert_eq!(rems[0].is_alarm, Some(true));
        assert_eq!(rems[0].constant, Some(true));
        let l1: Vec<_> = state
            .snapshot
            .tasks
            .iter()
            .filter(|s| s.parent_id.as_deref() == Some(created.id.as_str()))
            .collect();
        assert_eq!(l1.len(), 2);
        let l2_ok = l1.iter().find(|s| s.title == "Sub L1").is_some_and(|p1| {
            state.snapshot.tasks.iter().any(|c| {
                c.parent_id.as_deref() == Some(p1.id.as_str()) && c.title == "Sub L2" && c.completed
            })
        });
        assert!(l2_ok);
    }
}

#[test]
fn reminder_timestamp_builder_and_duration_badge_formatting_are_exact() {
    use crate::picker_mutators::build_reminders_from_offsets;
    use crate::views::pickers::format_duration_badge;
    use chrono::NaiveDate;
    use notoplus_domain::recurrence::naive_date_to_local_midnight_ms;

    let day = NaiveDate::from_ymd_opt(2026, 8, 20).unwrap_or(NaiveDate::MIN);
    let base_ms = naive_date_to_local_midnight_ms(day) + 10 * 3_600_000 + 30 * 60_000;
    let built = build_reminders_from_offsets(&[-15], Some(base_ms), true, true, true);
    assert_eq!(built.len(), 1);
    assert_eq!(built[0].time, base_ms - 15 * 60_000);
    assert_eq!(built[0].snooze_minutes, Some(5));
    assert_eq!(format_duration_badge(15), "15m");
    assert_eq!(format_duration_badge(60), "1h");
    assert_eq!(format_duration_badge(90), "1h 30m");
    assert_eq!(format_duration_badge(1440), "1d");
    assert_eq!(format_duration_badge(10080), "1w");
}

#[test]
fn detail_nested_subtask_rename_and_cascade_delete_work() {
    let mut state = AppState::new_demo(true, LocaleMode::En);
    let tid = state.snapshot.tasks[0].id.clone();
    crate::mutators::select_task(&mut state, &tid);

    if let Some(d) = state.detail_draft.as_mut() {
        d.subtask_input.set_text("Original L1");
    }
    assert!(apply_local_action(&mut state, &Action::AddSubtaskToSelected).0);
    let l1_id = state
        .snapshot
        .tasks
        .iter()
        .find(|t| t.parent_id.as_deref() == Some(tid.as_str()) && t.title == "Original L1")
        .map_or_default(|t| t.id.clone());
    assert_ne!(l1_id, "");

    let _ = apply_local_action(&mut state, &Action::StartRenameSubtask(l1_id.clone()));
    if let Some(d) = state.detail_draft.as_mut()
        && let Some((_, buf)) = d.renaming_subtask.as_mut()
    {
        buf.set_text("Renamed L1");
    }
    assert!(apply_local_action(&mut state, &Action::CommitRenameSubtask).0);
    assert!(
        state
            .snapshot
            .tasks
            .iter()
            .any(|t| t.id == l1_id && t.title == "Renamed L1")
    );

    let _ = apply_local_action(&mut state, &Action::StartAddNestedSubtask(l1_id.clone()));
    if let Some(d) = state.detail_draft.as_mut()
        && let Some((_, buf)) = d.adding_child_for.as_mut()
    {
        buf.set_text("Child L2");
    }
    assert!(apply_local_action(&mut state, &Action::CommitAddNestedSubtask).0);
    let l2_id = state
        .snapshot
        .tasks
        .iter()
        .find(|t| t.parent_id.as_deref() == Some(l1_id.as_str()) && t.title == "Child L2")
        .map_or_default(|t| t.id.clone());
    assert_ne!(l2_id, "");

    assert!(apply_local_action(&mut state, &Action::DeleteSubtask(l1_id.clone())).0);
    assert!(
        state
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == l1_id)
            .is_some_and(notoplus_domain::models::TaskRecord::is_trashed)
    );
    assert!(
        state
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == l2_id)
            .is_some_and(notoplus_domain::models::TaskRecord::is_trashed)
    );
}

#[test]
fn custom_repeat_builder_and_context_menu_virtual_id_tags_work() {
    use crate::modal_state::ContextSubmenuKind;
    use notoplus_domain::models::RepeatUnit;

    let mut state = AppState::new_demo(true, LocaleMode::En);
    let tid = state.snapshot.tasks[0].id.clone();
    crate::mutators::select_task(&mut state, &tid);

    let _ = apply_local_action(&mut state, &Action::OpenRepeatCustomBuilder);
    let _ = apply_local_action(&mut state, &Action::RepeatCustomSetUnit(RepeatUnit::Month));
    let _ = apply_local_action(
        &mut state,
        &Action::RepeatCustomSetCalType("lunar".to_string()),
    );
    let _ = apply_local_action(
        &mut state,
        &Action::RepeatCustomSetEndMode("after".to_string()),
    );
    state
        .detail_picker
        .repeat_custom
        .end_occurrences_buf
        .set_text("5");
    assert!(apply_local_action(&mut state, &Action::RepeatCustomSave).0);
    let rep = state
        .snapshot
        .tasks
        .iter()
        .find(|t| t.id == tid)
        .and_then(|t| t.repeat_config.as_ref());
    assert!(rep.is_some());
    if let Some(cfg) = rep {
        assert_eq!(cfg.repeat_unit, RepeatUnit::Month);
        assert_eq!(cfg.calendar_type.as_deref(), Some("lunar"));
        assert_eq!(cfg.end_mode.as_deref(), Some("after"));
        assert_eq!(cfg.end_occurrences, Some(5));
    }

    let virtual_id = format!("virtual:{tid}:2026-06-20");
    state.context_menu = Some(crate::state::ContextMenuState {
        task_id: virtual_id,
        anchor: Point::new(100.0, 100.0),
    });
    let _ = apply_local_action(
        &mut state,
        &Action::OpenContextSubmenu(ContextSubmenuKind::Tags),
    );
    let _ = apply_local_action(
        &mut state,
        &Action::ContextToggleDraftTag("urgent-v".to_string()),
    );
    assert!(apply_local_action(&mut state, &Action::ContextSaveDraftTags).0);
    assert!(
        state
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == tid)
            .and_then(|t| t.tags.as_deref())
            .is_some_and(|ts| ts.iter().any(|x| x == "urgent-v"))
    );
}

#[test]
fn focus_logs_actual_elapsed_minutes_and_presets_archive() {
    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    state.pomodoro.is_stopwatch = false;
    state.pomodoro.total_secs = 25 * 60;
    state.pomodoro.remaining_secs = 20 * 60;
    let before = state.prefs.focus_sessions.len();
    let (sd, pd) = apply_local_action(&mut state, &Action::PomodoroLogNow);
    assert!(sd && pd);
    assert_eq!(state.prefs.focus_sessions.len(), before + 1);
    assert_eq!(state.prefs.focus_sessions[0].duration_minutes, 5);

    let presets_before = state.prefs.focus_presets.len();
    state.focus_preset_input.set_text("Deep Architecture");
    assert!(apply_local_action(&mut state, &Action::FocusCreatePresetSubmit).1);
    assert_eq!(state.prefs.focus_presets.len(), presets_before + 1);
    let pid = state
        .prefs
        .focus_presets
        .last()
        .map_or_default(|p| p.id.clone());
    assert!(apply_local_action(&mut state, &Action::FocusToggleArchivePreset(pid.clone())).1);
    assert!(
        state
            .prefs
            .focus_presets
            .iter()
            .find(|p| p.id == pid)
            .is_some_and(|p| p.archived)
    );
}

#[test]
fn schedule_drop_preserves_time_and_project_habit_editors_hydrate_cleanly() {
    use chrono::NaiveDate;
    use notoplus_domain::recurrence::{
        local_hh_mm, local_ms_to_naive_date, naive_date_to_local_midnight_ms,
    };

    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    let tid = state.snapshot.tasks[0].id.clone();
    let orig_day = NaiveDate::from_ymd_opt(2026, 7, 1).unwrap_or(state.selected_date);
    let next_day = NaiveDate::from_ymd_opt(2026, 7, 5).unwrap_or(state.selected_date);
    if let Some(t) = state.snapshot.tasks.iter_mut().find(|t| t.id == tid) {
        t.scheduled_date =
            Some(naive_date_to_local_midnight_ms(orig_day) + 14 * 3_600_000 + 45 * 60_000);
        t.has_time = Some(true);
    }
    assert!(
        apply_local_action(
            &mut state,
            &Action::MoveTaskToSchedule {
                task_id: tid.clone(),
                date: Some(next_day),
            }
        )
        .0
    );
    if let Some(t) = state.snapshot.tasks.iter().find(|t| t.id == tid) {
        let ms = t.scheduled_date.unwrap_or(0);
        assert_eq!(local_ms_to_naive_date(ms), next_day);
        assert_eq!(local_hh_mm(ms), (14, 45));
    }

    let _ = apply_local_action(&mut state, &Action::OpenNewProjectModal);
    if let Some(ed) = state.project_editor.as_mut() {
        ed.name_buf.set_text("Q3 Launch");
        ed.start_date = Some(orig_day);
        ed.end_date = Some(next_day);
    }
    assert!(apply_local_action(&mut state, &Action::ProjectEditorSubmit).0);
    assert!(
        state
            .snapshot
            .projects
            .iter()
            .any(|p| p.name == "Q3 Launch" && p.start_date.is_some() && p.end_date.is_some())
    );

    let _ = apply_local_action(&mut state, &Action::OpenNewHabitModal);
    if let Some(ed) = state.habit_editor.as_mut() {
        ed.name_buf.set_text("Read 20 pages");
    }
    assert!(apply_local_action(&mut state, &Action::HabitEditorSubmit).0);
    state.habit_note_buf.set_text("Finished chapter 3");
    assert!(apply_local_action(&mut state, &Action::SaveHabitNote).0);
    let saved_day = state.habit_date;
    let _ = apply_local_action(&mut state, &Action::HabitShiftWeek(1));
    assert_eq!(state.habit_note_buf.text(), "");
    let _ = apply_local_action(&mut state, &Action::HabitSelectDate(saved_day));
    assert_eq!(state.habit_note_buf.text(), "Finished chapter 3");
}

#[derive(Default)]
struct TestCredStore(parking_lot::Mutex<std::collections::HashMap<(String, String), String>>);

impl notoplus_platform::CredentialStore for TestCredStore {
    fn save_secret(
        &self,
        service: &str,
        account: &str,
        secret: &str,
    ) -> notoplus_platform::PlatformResult<()> {
        self.0.lock().insert(
            (service.to_string(), account.to_string()),
            secret.to_string(),
        );
        Ok(())
    }
    fn load_secret(
        &self,
        service: &str,
        account: &str,
    ) -> notoplus_platform::PlatformResult<Option<String>> {
        Ok(self
            .0
            .lock()
            .get(&(service.to_string(), account.to_string()))
            .cloned())
    }
    fn delete_secret(&self, service: &str, account: &str) -> notoplus_platform::PlatformResult<()> {
        self.0
            .lock()
            .remove(&(service.to_string(), account.to_string()));
        Ok(())
    }
}

#[test]
fn d2d_app_directwrite_hit_test_tab_enter_and_settings_cancel_replay_work()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::D2dTasksApp;
    use crate::state::{InputTarget, SettingsCategory};
    use notoplus_auth::AuthSessionManager;
    use notoplus_d2d::backend::{AppDelegate, DWriteCache};
    use notoplus_d2d::draw::ApproxTextMeasurer;
    use notoplus_d2d::ui::{Key, Modifiers};
    use notoplus_domain::models::ThemeMode;
    use parking_lot::Mutex;
    use std::sync::Arc;

    let tmp = tempfile::tempdir()?;
    let data_dir = tmp.path().join("data");
    let vault_dir = tmp.path().join("vault");
    std::fs::create_dir_all(vault_dir.join("task"))?;
    let prefs_path = data_dir.join("tasks_desktop_prefs.json");
    let mut state = AppState::new_production_base(
        data_dir.clone(),
        vault_dir,
        prefs_path,
        "test-node".to_string(),
        notoplus_domain::models::TasksFileSnapshot::default(),
        notoplus_domain::models::DesktopPrefs::default(),
        true,
    );
    state.is_demo = true;
    let auth_manager = Arc::new(AuthSessionManager::with_paths(
        data_dir,
        Some(tmp.path().join("widget")),
        Arc::new(TestCredStore::default()),
    ));
    let mut app = D2dTasksApp {
        state,
        auth_manager,
        queue: Arc::new(Mutex::new(Vec::new())),
        handle_slot: Arc::new(Mutex::new(None)),
        watcher: None,
        tray: None,
        dwrite_measurer: DWriteCache::create_standalone().ok(),
        reminder_tick_counter: 0,
    };

    // 1. Real DirectWrite measurer + Tab field switching + Vietnamese caret hit-test
    assert!(app.dwrite_measurer.is_some());
    app.state.quick_add.modal_open = true;
    app.state.active_input = Some(InputTarget::QuickAddTitle);
    app.state.quick_add.title.set_text("Họp kế hoạch Direct2D");
    let dw = DWriteCache::create_standalone()?;
    let _ = app.render(Rect::new(0.0, 0.0, 1280.0, 760.0), &dw);
    let title_id = notoplus_d2d::ui::widget_id(("input", InputTarget::QuickAddTitle));
    if let Some(geom) = app.state.ui_state.text_input_boxes.get(&title_id).copied() {
        let click_pt = Point::new(geom.inner.x + 42.0, geom.inner.cy());
        app.place_caret_at_point(title_id, click_pt, false);
        let cur = app.state.quick_add.title.cursor();
        assert!(cur > 0 && cur < app.state.quick_add.title.text().len());
        assert!(app.state.quick_add.title.text().is_char_boundary(cur));
    }
    assert!(app.try_tab_between_fields(false));
    assert_eq!(app.state.active_input, Some(InputTarget::QuickAddDesc));
    assert!(app.try_tab_between_fields(true));
    assert_eq!(app.state.active_input, Some(InputTarget::QuickAddTitle));

    // 2. Settings Cancel rolls back unsaved theme & replays deferred external HLC prefs
    app.state.prefs.theme_mode = ThemeMode::Dark;
    app.state.known_disk_prefs.theme_mode = ThemeMode::Dark;
    app.state.settings_draft_snapshot = Some(app.state.prefs.clone());
    app.state.settings_open = true;
    app.state.settings_category = SettingsCategory::Appearance;
    app.state.prefs.theme_mode = ThemeMode::Light;
    // External Smooth/GPUI process updates locale to En while Settings modal is open
    let mut external = app.state.known_disk_prefs.clone();
    external.locale = LocaleMode::En;
    crate::workers::reconcile_external_prefs(&mut app.state, external);
    assert_eq!(app.state.prefs.locale, LocaleMode::Vi);
    app.cancel_settings_modal();
    assert!(!app.state.settings_open);
    assert_eq!(app.state.prefs.theme_mode, ThemeMode::Dark);
    assert_eq!(app.state.prefs.locale, LocaleMode::En);

    // 3. Enter submits HabitNote cleanly & CancelOAuth clears connecting flag
    let _ = apply_local_action(&mut app.state, &Action::OpenNewHabitModal);
    if let Some(ed) = app.state.habit_editor.as_mut() {
        ed.name_buf.set_text("Uống nước");
    }
    let _ = apply_local_action(&mut app.state, &Action::HabitEditorSubmit);
    app.state.active_input = Some(InputTarget::HabitNote);
    app.state.habit_note_buf.set_text("Đủ 2 lít");
    let dummy_handle = notoplus_d2d::backend::WindowHandle::detached();
    assert!(app.try_submit_active_input(&dummy_handle));
    assert!(
        app.state
            .snapshot
            .habit_logs
            .iter()
            .any(|l| l.note.as_deref() == Some("Đủ 2 lít"))
    );

    let flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
    app.state.connecting_auth = true;
    app.state.oauth_cancel_flag = Some(Arc::clone(&flag));
    crate::workers::cancel_active_oauth(&mut app.state);
    assert!(!app.state.connecting_auth);
    assert!(flag.load(std::sync::atomic::Ordering::SeqCst));
    let _ = (Key::Tab, Modifiers::default(), ApproxTextMeasurer);
    Ok(())
}

#[test]
fn titlebar_uses_reversed_windows_order_glowing_traffic_lights_without_inner_icons() {
    use crate::views::titlebar::TITLEBAR_HEIGHT;
    use notoplus_d2d::draw::DrawCmd;

    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 1280.0, 760.0);

    // 1. Rest frame: verify top-right Windows order (Minimize < Maximize < Close), zero duplicates,
    // draggable caption outside spots, and zero inner icon glyphs.
    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &state);
    let rest_frame = ui.finish();
    state.ui_state = ui_state;

    let min_spots: Vec<_> = rest_frame
        .spots
        .iter()
        .filter(|s| s.action == Some(Action::WindowMinimize))
        .collect();
    let max_spots: Vec<_> = rest_frame
        .spots
        .iter()
        .filter(|s| s.action == Some(Action::WindowToggleMaximize))
        .collect();
    let close_spots: Vec<_> = rest_frame
        .spots
        .iter()
        .filter(|s| s.action == Some(Action::WindowClose))
        .collect();
    assert_eq!(min_spots.len(), 1);
    assert_eq!(max_spots.len(), 1);
    assert_eq!(close_spots.len(), 1);

    let (min_s, max_s, close_s) = (min_spots[0], max_spots[0], close_spots[0]);
    for spot in [min_s, max_s, close_s] {
        assert!(spot.rect.y >= 4.0 && spot.rect.bottom() <= TITLEBAR_HEIGHT);
        assert!(spot.rect.x > vp.w - 100.0);
        assert!(!rest_frame.is_caption(Point::new(spot.rect.cx(), spot.rect.cy())));
    }
    assert!(min_s.rect.x < max_s.rect.x);
    assert!(max_s.rect.x < close_s.rect.x);
    assert!(rest_frame.is_caption(Point::new(vp.w * 0.25, TITLEBAR_HEIGHT * 0.5)));
    assert!(rest_frame.is_caption(Point::new(vp.w * 0.78, TITLEBAR_HEIGHT * 0.5)));

    let controls_zone = Rect::new(vp.w - 92.0, 0.0, 92.0, TITLEBAR_HEIGHT);
    let rest_icons = rest_frame
        .draw
        .commands()
        .iter()
        .filter(|c| matches!(c, DrawCmd::Icon { rect, .. } if controls_zone.contains(Point::new(rect.cx(), rect.cy()))))
        .count();
    assert_eq!(rest_icons, 0, "Traffic lights must not draw icons at rest");

    // 2. Hover frame on Close dot: must illuminate with glowing outer halo and still render ZERO inner icons.
    let close_id = close_s.id;
    let close_center = Point::new(close_s.rect.cx(), close_s.rect.cy());
    state.ui_state.hovered_id = Some(close_id);
    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &state);
    let hover_frame = ui.finish();
    state.ui_state = ui_state;

    let hover_icons = hover_frame
        .draw
        .commands()
        .iter()
        .filter(|c| matches!(c, DrawCmd::Icon { rect, .. } if controls_zone.contains(Point::new(rect.cx(), rect.cy()))))
        .count();
    assert_eq!(
        hover_icons, 0,
        "Hovered traffic light must glow without inner icon glyphs"
    );

    let close_circles: Vec<f32> = hover_frame
        .draw
        .commands()
        .iter()
        .filter_map(|c| match c {
            DrawCmd::Circle { center, radius, .. }
                if (center.x - close_center.x).abs() <= 2.5
                    && (center.y - close_center.y).abs() <= 2.5 =>
            {
                Some(*radius)
            }
            _ => None,
        })
        .collect();
    assert!(
        close_circles.len() >= 4,
        "Expected outer halo + inner bloom + lit core + specular highlight, got {close_circles:?}"
    );
    assert!(
        close_circles.iter().any(|&r| r > 9.0),
        "Expected luminous outer halo radius > 9.0, got {close_circles:?}"
    );
}

#[test]
fn quick_add_subtask_inputs_render_borderless_matching_description_input()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::state::InputTarget;
    use notoplus_d2d::draw::DrawCmd;
    use notoplus_d2d::ui::widget_id;

    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    state.quick_add.modal_open = true;
    state.quick_add.show_subtasks_area = true;
    state
        .quick_add
        .subtasks
        .push(crate::modal_state::QuickAddSubtaskDraft {
            title: "Việc con 1".to_string(),
            completed: false,
            children: Vec::new(),
        });
    state.quick_add.adding_child_for = Some(0);
    let sub_id = widget_id(("input", InputTarget::QuickAddSubtask));
    let nested_id = widget_id(("input", InputTarget::QuickAddNestedSub));
    let desc_id = widget_id(("input", InputTarget::QuickAddDesc));
    state.ui_state.focused_id = Some(sub_id);

    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 1280.0, 760.0);
    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &state);
    let frame = ui.finish();
    state.ui_state = ui_state;

    let sub_spot = frame
        .spots
        .iter()
        .find(|s| s.id == sub_id)
        .ok_or("QuickAddSubtask spot must exist")?;
    let nested_spot = frame
        .spots
        .iter()
        .find(|s| s.id == nested_id)
        .ok_or("QuickAddNestedSub spot must exist")?;
    assert!(
        frame.spots.iter().any(|s| s.id == desc_id),
        "QuickAddDesc spot must exist"
    );

    // Neither top-level nor nested subtask input may render a boxed StrokeRect outline.
    for (label, r) in [("subtask", sub_spot.rect), ("nested", nested_spot.rect)] {
        let has_box_stroke = frame.draw.commands().iter().any(|c| {
            matches!(
                c,
                DrawCmd::StrokeRect { rect, .. }
                    if (rect.x - r.x).abs() < 1.0
                        && (rect.y - r.y).abs() < 1.0
                        && (rect.w - r.w).abs() < 1.0
                        && (rect.h - r.h).abs() < 1.0
            )
        });
        assert!(
            !has_box_stroke,
            "Quick Add {label} input must be borderless like description, not boxed"
        );
    }

    // Focused borderless subtask input renders the subtle bottom focus underline matching description.
    let has_focus_underline = frame.draw.commands().iter().any(|c| {
        matches!(
            c,
            DrawCmd::Line { a, b, .. }
                if (a.x - sub_spot.rect.x).abs() < 1.0
                    && (b.x - sub_spot.rect.right()).abs() < 1.0
                    && (a.y - (sub_spot.rect.bottom() - 1.0)).abs() < 1.5
        )
    });
    assert!(
        has_focus_underline,
        "Focused borderless subtask input should render bottom accent underline matching description"
    );
    Ok(())
}

#[test]
fn titlebar_stays_interactive_above_modals_detail_subtasks_are_borderless_and_live_fallback_works()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::state::InputTarget;
    use crate::views::titlebar::TITLEBAR_HEIGHT;
    use notoplus_d2d::draw::DrawCmd;
    use notoplus_d2d::ui::widget_id;
    use notoplus_domain::models::GlassMode;

    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 1280.0, 760.0);

    // 1. Live Acrylic graceful fallback: OS transparency OFF or unfocused window switches backdrop cleanly.
    state.prefs.glass_mode = GlassMode::Live;
    state.system_transparency = true;
    state.window_active = true;
    assert_eq!(state.effective_glass_mode(), GlassMode::Live);
    assert!(!state.uses_wallpaper_backdrop());

    state.window_active = false;
    assert_eq!(state.effective_glass_mode(), GlassMode::Live);
    assert!(state.uses_wallpaper_backdrop());

    state.window_active = true;
    state.system_transparency = false;
    assert_eq!(state.effective_glass_mode(), GlassMode::Wallpaper);
    assert!(state.uses_wallpaper_backdrop());

    // 2. While Settings modal (Layer 2) is open, titlebar stays draggable and all 3 lamps + Snap Layouts stay live.
    state.system_transparency = true;
    state.settings_open = true;
    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &state);
    let modal_frame = ui.finish();
    state.ui_state = ui_state;

    let close_spot = modal_frame
        .spots
        .iter()
        .find(|s| s.action == Some(Action::WindowClose))
        .ok_or("WindowClose spot must exist")?;
    let max_spot = modal_frame
        .spots
        .iter()
        .find(|s| s.action == Some(Action::WindowToggleMaximize))
        .ok_or("WindowToggleMaximize spot must exist")?;
    assert_eq!(
        modal_frame
            .hit_test(Point::new(close_spot.rect.cx(), close_spot.rect.cy()))
            .and_then(|s| s.action.clone()),
        Some(Action::WindowClose),
        "Close traffic light must beat Layer 2 Settings scrim"
    );
    assert!(
        modal_frame.is_maximize_button(Point::new(max_spot.rect.cx(), max_spot.rect.cy())),
        "Maximize traffic light must register HTMAXBUTTON bounds for Windows 11 Snap Layouts"
    );
    assert!(
        modal_frame.is_caption(Point::new(vp.w * 0.25, TITLEBAR_HEIGHT * 0.5)),
        "Titlebar drag region must remain draggable even while Settings modal is open"
    );
    assert_eq!(
        modal_frame
            .hit_test(Point::new(10.0, TITLEBAR_HEIGHT + 20.0))
            .and_then(|s| s.action.clone()),
        Some(Action::CancelSettingsModal),
        "Clicking dimmed workspace outside Settings modal still dismisses it"
    );

    // 3. Task Detail Panel subtask inputs (Add, Rename, Nested) render borderless matching DetailDesc.
    state.settings_open = false;
    let first_id = state
        .snapshot
        .tasks
        .first()
        .map(|t| t.id.clone())
        .ok_or("demo snapshot must have a task")?;
    let _ = apply_local_action(&mut state, &Action::SelectTask(first_id.clone()));
    let _ = apply_local_action(&mut state, &Action::AddSubtaskToSelected);
    if let Some(d) = state.detail_draft.as_mut() {
        d.subtask_input.set_text("Subtask A");
    }
    let _ = apply_local_action(&mut state, &Action::AddSubtaskToSelected);
    let sub_task_id = state
        .snapshot
        .tasks
        .iter()
        .find(|t| t.parent_id.as_deref() == Some(first_id.as_str()))
        .map(|t| t.id.clone())
        .ok_or("subtask must be created")?;
    let _ = apply_local_action(&mut state, &Action::StartAddNestedSubtask(sub_task_id));

    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &state);
    let detail_frame = ui.finish();
    state.ui_state = ui_state;

    for target in [InputTarget::SubtaskAdd, InputTarget::DetailNestedSub] {
        let tid = widget_id(("input", target));
        let spot = detail_frame
            .spots
            .iter()
            .find(|s| s.id == tid)
            .ok_or("detail subtask input spot must exist")?;
        let boxed = detail_frame.draw.commands().iter().any(|c| {
            matches!(
                c,
                DrawCmd::StrokeRect { rect, .. }
                    if (rect.x - spot.rect.x).abs() < 1.0
                        && (rect.y - spot.rect.y).abs() < 1.0
                        && (rect.w - spot.rect.w).abs() < 1.0
                        && (rect.h - spot.rect.h).abs() < 1.0
            )
        });
        assert!(!boxed, "Detail subtask input {target:?} must be borderless");
    }
    Ok(())
}

#[test]
fn titlebar_logo_centered_search_bottom_circular_avatar_and_glass_mode_popovers_work()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::views::rail::FERN_RAIL_WIDTH;
    use crate::views::titlebar::TITLEBAR_HEIGHT;
    use notoplus_d2d::draw::DrawCmd;
    use notoplus_d2d::ui::widget_id;
    use notoplus_domain::models::GlassMode;

    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 1280.0, 760.0);

    // 1. Wallpaper mode with Tags popover open: verify APK logo ellipses, centered search bar,
    // bottom circular avatar, no full-width titlebar bottom border, and WallpaperBackdrop on popover.
    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    state.prefs.glass_mode = GlassMode::Wallpaper;
    let first_id = state
        .snapshot
        .tasks
        .first()
        .map(|t| t.id.clone())
        .ok_or("demo snapshot must have a task")?;
    let _ = apply_local_action(&mut state, &Action::SelectTask(first_id));
    state.detail_popover = Some(crate::state::DetailPopoverKind::Tags);

    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &state);
    let frame = ui.finish();
    state.ui_state = ui_state;

    // Exact APK logo renders 2 tilted vector ellipses inside top-left titlebar badge.
    let logo_ellipses = frame
        .draw
        .commands()
        .iter()
        .filter(|c| {
            matches!(
                c,
                DrawCmd::Ellipse { center, .. }
                    if center.x < 42.0 && center.y < TITLEBAR_HEIGHT
            )
        })
        .count();
    assert_eq!(
        logo_ellipses, 2,
        "APK logo must render 2 tilted wing ellipses"
    );

    // Centered search bar lives inside titlebar; old rail search icon is removed.
    let search_spots: Vec<_> = frame
        .spots
        .iter()
        .filter(|s| s.action == Some(Action::ToggleSearchModal))
        .collect();
    assert_eq!(search_spots.len(), 1);
    let search_r = search_spots[0].rect;
    assert!(search_r.y >= 4.0 && search_r.bottom() <= TITLEBAR_HEIGHT);
    assert!(
        (search_r.cx() - vp.cx()).abs() < 8.0,
        "Search bar must be centered in titlebar"
    );
    assert!(search_r.w >= 160.0);
    assert!(
        frame.spots.iter().all(|s| s.id != widget_id("rail-search")),
        "Old rail search icon must be removed"
    );

    // Account avatar sits at bottom of rail directly above Open Widget -> Sync -> Notifications -> Settings.
    let avatar_spot = frame
        .spots
        .iter()
        .find(|s| s.id == widget_id("fern-rail-avatar"))
        .ok_or("avatar spot must exist")?;
    let sync_spot = frame
        .spots
        .iter()
        .find(|s| s.id == widget_id("rail-sync"))
        .ok_or("sync spot must exist")?;
    assert!(
        avatar_spot.rect.y > vp.h * 0.5 && avatar_spot.rect.bottom() <= sync_spot.rect.y + 4.0,
        "Avatar must sit in bottom rail above Sync"
    );
    let avatar_circle = frame.draw.commands().iter().any(|c| {
        matches!(
            c,
            DrawCmd::Circle { center, radius, .. }
                if (center.x - avatar_spot.rect.cx()).abs() < 1.0
                    && (center.y - avatar_spot.rect.cy()).abs() < 1.0
                    && (*radius - 16.0).abs() < 1.0
        )
    });
    assert!(avatar_circle, "Avatar frame must be a circle");

    // Titlebar must NOT draw a horizontal bottom border line over the left rail (x=0..FERN_RAIL_WIDTH).
    let has_full_tb_border = frame.draw.commands().iter().any(|c| {
        matches!(
            c,
            DrawCmd::Line { a, b, .. }
                if a.x < FERN_RAIL_WIDTH - 2.0
                    && b.x > vp.w * 0.5
                    && (a.y - TITLEBAR_HEIGHT).abs() < 1.0
                    && (b.y - TITLEBAR_HEIGHT).abs() < 1.0
        )
    });
    assert!(
        !has_full_tb_border,
        "Titlebar bottom border must not extend across the left rail"
    );

    // Popover in Wallpaper mode emits WallpaperBackdrop and uses translucent frosted tint (< 0.90 alpha).
    assert!(
        frame
            .draw
            .commands()
            .iter()
            .any(|c| matches!(c, DrawCmd::WallpaperBackdrop { .. })),
        "Popovers in Wallpaper mode must paint frosted WallpaperBackdrop"
    );
    assert!(state.palette().popover.a < 0.90);

    // 2. Solid mode: popover must be 100% opaque with zero WallpaperBackdrop commands.
    state.prefs.glass_mode = GlassMode::Solid;
    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &state);
    let solid_frame = ui.finish();
    state.ui_state = ui_state;
    assert!(
        !solid_frame
            .draw
            .commands()
            .iter()
            .any(|c| matches!(c, DrawCmd::WallpaperBackdrop { .. })),
        "Solid mode popovers must not emit WallpaperBackdrop"
    );
    assert!((state.palette().popover.a - 1.0).abs() < 1e-4);
    Ok(())
}

#[test]
fn account_popover_offers_google_pcloud_and_local_with_settings_fallback()
-> Result<(), Box<dyn std::error::Error>> {
    use notoplus_d2d::ui::widget_id;
    use notoplus_domain::models::CloudSyncProvider;

    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    state.account_popover_open = true;
    let vp = Rect::new(0.0, 0.0, 1280.0, 820.0);
    let measurer = ApproxTextMeasurer;

    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &state);
    let frame = ui.finish();
    state.ui_state = ui_state;

    // Open Widget sits directly below circular Avatar and above Sync in the left sidebar rail.
    let avatar_spot = frame
        .spots
        .iter()
        .find(|s| s.id == widget_id("fern-rail-avatar"))
        .ok_or("avatar spot must exist")?;
    let widget_spot = frame
        .spots
        .iter()
        .find(|s| s.id == widget_id("rail-open-widget"))
        .ok_or("open-widget spot must exist")?;
    let sync_spot = frame
        .spots
        .iter()
        .find(|s| s.id == widget_id("rail-sync"))
        .ok_or("sync spot must exist")?;
    assert_eq!(avatar_spot.action, Some(Action::ToggleAccountPopover));
    assert!(
        avatar_spot.rect.bottom() <= widget_spot.rect.y + 8.0
            && widget_spot.rect.bottom() <= sync_spot.rect.y + 4.0,
        "Open Widget must sit directly below Avatar and above Sync"
    );

    // Local mode (default demo): Google & pCloud sign-in buttons, Local folder picker, and Settings -> Sync link all present.
    let gg_btn = frame
        .spots
        .iter()
        .find(|s| s.id == widget_id(("acct-signin", "gg")))
        .ok_or("Google sign-in button must appear in Account popover")?;
    assert_eq!(gg_btn.action, Some(Action::SignInWithGoogle));
    let pc_btn = frame
        .spots
        .iter()
        .find(|s| s.id == widget_id(("acct-signin", "pc")))
        .ok_or("pCloud sign-in button must appear in Account popover")?;
    assert_eq!(pc_btn.action, Some(Action::SignInWithPCloud));
    let sync_settings_btn = frame
        .spots
        .iter()
        .find(|s| s.id == widget_id("acct-open-sync-settings"))
        .ok_or("Advanced sync settings shortcut must remain accessible from Local mode")?;
    assert_eq!(
        sync_settings_btn.action,
        Some(Action::OpenSettings(SettingsCategory::Sync))
    );

    // Interior empty padding inside popover blocks clicks from falling through to CloseOverlays scrim.
    let inside = frame.hit_test(Point::new(gg_btn.rect.cx(), gg_btn.rect.y - 12.0));
    assert_ne!(
        inside.and_then(|s| s.action.clone()),
        Some(Action::CloseOverlays),
        "Account popover interior must block dismiss scrim"
    );

    // When Google is signed in, Switch-to-Local action appears and Google shows Sync Now + Sign out.
    state.prefs.cloud_sync_provider = CloudSyncProvider::GoogleDrive;
    state.active_google = Some(notoplus_auth::PublicGoogleAccount {
        google_sub: "sub-123".to_string(),
        email: "user@example.com".to_string(),
        name: "Test User".to_string(),
        picture_url: None,
        avatar_cache_path: None,
        vault_dir: state.vault_dir.to_string_lossy().to_string(),
        last_synced_at: None,
        active_workspace_id: None,
    });
    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &state);
    let signed_frame = ui.finish();
    state.ui_state = ui_state;

    assert!(
        signed_frame
            .spots
            .iter()
            .any(|s| s.action == Some(Action::UseLocalAccount)),
        "Signed-in cloud account must allow switching cleanly back to Local mode"
    );
    assert!(
        signed_frame
            .spots
            .iter()
            .any(|s| s.action == Some(Action::DisconnectGoogle)),
        "Signed-in Google card must expose Sign out action"
    );
    Ok(())
}

fn make_local_profile_test_state(
    data_dir: &std::path::Path,
) -> Result<(AppState, std::path::PathBuf), Box<dyn std::error::Error>> {
    use notoplus_domain::models::{TaskRecord, TasksFileSnapshot};
    use notoplus_storage::{VaultProfileKey, save_tasks_snapshot, vault_dir_for_profile};

    let local_vault = vault_dir_for_profile(data_dir, &VaultProfileKey::Local);
    let mut local_snap = TasksFileSnapshot::default();
    local_snap.tasks.push(TaskRecord {
        id: "loc-1".to_string(),
        title: "Local private note".to_string(),
        ..TaskRecord::default()
    });
    local_snap.tasks.push(TaskRecord {
        id: "loc-2".to_string(),
        title: "Local errand".to_string(),
        ..TaskRecord::default()
    });
    save_tasks_snapshot(&local_vault.join("task").join("tasks.json"), &local_snap)?;

    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    state.is_demo = false;
    state.data_dir = data_dir.to_path_buf();
    state.vault_dir.clone_from(&local_vault);
    state.active_profile_key = VaultProfileKey::Local;
    state.snapshot = local_snap;
    Ok((state, local_vault))
}

#[test]
fn desktop_onboarding_modal_merges_or_separates_local_without_touching_local()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::workers::{complete_cloud_onboarding, prepare_cloud_account_transition};
    use notoplus_d2d::ui::widget_id;
    use notoplus_domain::models::CloudSyncProvider;
    use notoplus_storage::{VaultProfileKey, vault_dir_for_profile};

    let tmp = tempdir()?;
    let (mut state, local_vault) = make_local_profile_test_state(tmp.path())?;

    let key_a = VaultProfileKey::Google("google-user-a".to_string());
    assert!(!prepare_cloud_account_transition(
        &mut state,
        key_a.clone(),
        "alice@example.com".to_string(),
        CloudSyncProvider::GoogleDrive,
    )?);
    assert_eq!(
        state.cloud_onboarding.as_ref().map(|p| p.local_tasks),
        Some(2)
    );

    let vp = Rect::new(0.0, 0.0, 1280.0, 820.0);
    let measurer = ApproxTextMeasurer;
    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &state);
    let frame = ui.finish();
    state.ui_state = ui_state;
    assert_eq!(
        frame
            .spots
            .iter()
            .find(|s| s.id == widget_id("onboard-merge-local"))
            .and_then(|s| s.action.clone()),
        Some(Action::ConfirmCloudOnboarding { merge_local: true })
    );
    assert_eq!(
        frame
            .spots
            .iter()
            .find(|s| s.id == widget_id("onboard-keep-separate"))
            .and_then(|s| s.action.clone()),
        Some(Action::ConfirmCloudOnboarding { merge_local: false })
    );

    assert!(complete_cloud_onboarding(&mut state, true)?);
    assert_eq!(state.active_profile_key, key_a);
    assert_eq!(state.snapshot.tasks.len(), 2);
    let vault_a = vault_dir_for_profile(tmp.path(), &key_a);
    assert_eq!(
        std::fs::read_to_string(tmp.path().join("active_vault_dir.txt"))?.trim(),
        vault_a.to_string_lossy()
    );

    // Keep Separate starts a brand-new Cloud User C empty while Local keeps both tasks.
    let (mut state_c, local_vault_c) = make_local_profile_test_state(&tmp.path().join("sep"))?;
    let key_c = VaultProfileKey::Google("google-user-c".to_string());
    assert!(!prepare_cloud_account_transition(
        &mut state_c,
        key_c.clone(),
        "carol@example.com".to_string(),
        CloudSyncProvider::GoogleDrive,
    )?);
    assert!(complete_cloud_onboarding(&mut state_c, false)?);
    assert_eq!(state_c.active_profile_key, key_c);
    assert!(state_c.snapshot.tasks.is_empty());
    assert_eq!(
        notoplus_storage::load_tasks_snapshot(&local_vault_c.join("task").join("tasks.json"))?
            .tasks
            .len(),
        2
    );
    assert_eq!(
        notoplus_storage::load_tasks_snapshot(&local_vault.join("task").join("tasks.json"))?
            .tasks
            .len(),
        2
    );
    Ok(())
}

#[test]
fn desktop_cross_account_switch_isolates_user_a_from_user_b_and_wipes_shared_pc_cache()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::workers::{
        complete_cloud_onboarding, prepare_cloud_account_transition, switch_vault_after_sign_out,
    };
    use notoplus_domain::models::{CloudSyncProvider, TaskRecord};
    use notoplus_storage::{VaultProfileKey, save_tasks_snapshot, vault_dir_for_profile};

    let tmp = tempdir()?;
    let (mut state, local_vault) = make_local_profile_test_state(tmp.path())?;
    let key_a = VaultProfileKey::Google("google-user-a".to_string());
    assert!(!prepare_cloud_account_transition(
        &mut state,
        key_a.clone(),
        "alice@example.com".to_string(),
        CloudSyncProvider::GoogleDrive,
    )?);
    assert!(complete_cloud_onboarding(&mut state, false)?);
    let vault_a = vault_dir_for_profile(tmp.path(), &key_a);
    state.snapshot.tasks.push(TaskRecord {
        id: "alice-secret".to_string(),
        title: "Alice Confidential".to_string(),
        ..TaskRecord::default()
    });
    save_tasks_snapshot(&vault_a.join("task").join("tasks.json"), &state.snapshot)?;

    // Switching directly Cloud User A -> Cloud User B never prompts to merge A into B.
    let key_b = VaultProfileKey::PCloud(9002);
    assert!(prepare_cloud_account_transition(
        &mut state,
        key_b.clone(),
        "bob@example.com".to_string(),
        CloudSyncProvider::PCloud,
    )?);
    assert_eq!(state.active_profile_key, key_b);
    assert!(state.snapshot.tasks.is_empty());

    // Sign out with Shared-PC wipe deletes ONLY User A's local cache & falls back to Local.
    state.active_google = None;
    state.pcloud_meta = None;
    switch_vault_after_sign_out(&mut state, Some(&key_a))?;
    assert_eq!(state.active_profile_key, VaultProfileKey::Local);
    assert_eq!(state.snapshot.tasks.len(), 2);
    assert!(!vault_a.exists());
    assert!(local_vault.join("task").join("tasks.json").is_file());
    Ok(())
}

#[test]
fn desktop_isolation_guards_block_cross_account_focus_leak_cloud_folder_override_and_provider_split_brain()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::workers::{
        activate_vault_dir_for_state, complete_cloud_onboarding, prepare_cloud_account_transition,
        reconcile_external_prefs, switch_local_vault_folder, switch_vault_after_sign_out,
    };
    use notoplus_domain::models::{
        CloudSyncProvider, DesktopPrefs, FocusSessionRecord, NotificationKind, StoredNotification,
    };
    use notoplus_storage::{
        VaultProfileKey, load_pending_onboarding_marker, vault_dir_for_profile,
    };

    let tmp = tempdir()?;
    let (mut state, _) = make_local_profile_test_state(tmp.path())?;
    let key_a = VaultProfileKey::Google("sub-alice".to_string());
    let key_b = VaultProfileKey::PCloud(9002);

    // 1. Onboarding persists crash-safe pending_cloud_onboarding.json marker on disk.
    assert!(!prepare_cloud_account_transition(
        &mut state,
        key_a.clone(),
        "alice@example.com".to_string(),
        CloudSyncProvider::GoogleDrive,
    )?);
    assert!(load_pending_onboarding_marker(tmp.path()).is_some());

    // 2. If target vault has corrupt tasks.json, complete_cloud_onboarding fails AND keeps guard active!
    let vault_a = vault_dir_for_profile(tmp.path(), &key_a);
    std::fs::create_dir_all(vault_a.join("task"))?;
    std::fs::write(vault_a.join("task/tasks.json"), b"{corrupt")?;
    assert!(complete_cloud_onboarding(&mut state, false).is_err());
    assert!(
        state.cloud_onboarding.is_some(),
        "Failed onboarding must retain cloud_onboarding guard so auto-sync cannot leak Local"
    );
    std::fs::remove_file(vault_a.join("task/tasks.json"))?;
    assert!(complete_cloud_onboarding(&mut state, false)?);
    assert!(load_pending_onboarding_marker(tmp.path()).is_none());

    // 3. Switching vault clears notifications & focus mirror and bumps vault_generation; external prefs do NOT leak User A's focus into User B.
    let gen_a = state.vault_generation;
    state.snapshot.focus_sessions.push(FocusSessionRecord {
        id: "alice-focus".to_string(),
        task_id: Some("t1".to_string()),
        label: "Alice private focus".to_string(),
        started_at_ms: 1000,
        ended_at_ms: 2000,
        duration_minutes: 25,
        is_stopwatch: false,
    });
    state.notifications.push(StoredNotification {
        id: "n-alice".to_string(),
        task_id: None,
        title: "Alice reminder".to_string(),
        detail: "Private".to_string(),
        created_at_ms: 1000,
        unread: true,
        kind: NotificationKind::TaskReminder,
    });
    state.known_disk_prefs.focus_sessions = state.snapshot.focus_sessions.clone();
    let disk_with_alice = DesktopPrefs {
        focus_sessions: state.snapshot.focus_sessions.clone(),
        cloud_sync_provider: CloudSyncProvider::GoogleDrive,
        ..DesktopPrefs::default()
    };

    let vault_b = vault_dir_for_profile(tmp.path(), &key_b);
    activate_vault_dir_for_state(&mut state, vault_b, key_b)?;
    assert_eq!(state.vault_generation, gen_a + 1);
    assert_eq!(state.notifications.len(), 0);
    assert_eq!(state.snapshot.focus_sessions.len(), 0);

    // Choosing custom local folder is rejected while signed into Cloud profile.
    assert!(switch_local_vault_folder(&mut state, tmp.path().join("other")).is_err());

    // External prefs reload from disk containing Alice's old focus_sessions must NOT inject Alice into Bob!
    state.prefs.cloud_sync_provider = CloudSyncProvider::PCloud;
    state.known_disk_prefs.focus_sessions = disk_with_alice.focus_sessions.clone();
    reconcile_external_prefs(&mut state, disk_with_alice);
    assert_eq!(state.snapshot.focus_sessions.len(), 0);
    assert_eq!(state.prefs.cloud_sync_provider, CloudSyncProvider::PCloud);

    // 4. Signing out Google while pCloud remains connected auto-aligns cloud_sync_provider -> PCloud.
    state.prefs.cloud_sync_provider = CloudSyncProvider::GoogleDrive;
    state.active_google = None;
    state.pcloud_meta = Some(notoplus_auth::PCloudAccountMeta {
        client_id: "cid".to_string(),
        uid: 9002,
        email: "bob@example.com".to_string(),
        location_id: 1,
        api_hostname: "api.pcloud.com".to_string(),
        connected_at_ms: 1000,
    });
    switch_vault_after_sign_out(&mut state, None)?;
    assert_eq!(state.prefs.cloud_sync_provider, CloudSyncProvider::PCloud);
    assert_eq!(state.active_profile_key, VaultProfileKey::PCloud(9002));
    Ok(())
}

#[test]
fn detail_desc_underline_gap_matches_title_and_subtask_inputs()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::state::InputTarget;
    use notoplus_d2d::draw::DrawCmd;
    use notoplus_d2d::ui::widget_id;
    use notoplus_d2d::widgets::multiline_line_height;

    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 1280.0, 760.0);
    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    let first_id = state
        .snapshot
        .tasks
        .first()
        .map(|t| t.id.clone())
        .ok_or("demo snapshot must have a task")?;
    let _ = apply_local_action(&mut state, &Action::SelectTask(first_id));

    for (desc_text, expected_lines) in [
        ("", 1_u16),
        ("Một dòng ghi chú", 1),
        ("Dòng 1\nDòng 2\nDòng 3", 3),
    ] {
        if let Some(d) = state.detail_draft.as_mut() {
            d.description.set_text(desc_text);
        }
        let desc_id = widget_id(("input", InputTarget::DetailDesc));
        state.active_input = Some(InputTarget::DetailDesc);
        state.ui_state.focused_id = Some(desc_id);

        let mut ui_state = std::mem::take(&mut state.ui_state);
        let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
        render_app(&mut ui, &state);
        let frame = ui.finish();
        state.ui_state = ui_state;

        let spot = frame
            .spots
            .iter()
            .find(|s| s.id == desc_id)
            .ok_or("DetailDesc spot must exist")?;
        let geom = state
            .ui_state
            .text_input_boxes
            .get(&desc_id)
            .copied()
            .ok_or("DetailDesc geometry must be recorded")?;
        let underline = frame
            .draw
            .commands()
            .iter()
            .find_map(|c| match c {
                DrawCmd::Line { a, b, .. }
                    if (a.x - spot.rect.x).abs() < 1.0
                        && (b.x - spot.rect.right()).abs() < 1.0
                        && (a.y - (spot.rect.bottom() - 1.0)).abs() < 1.0 =>
                {
                    Some(a.y)
                }
                _ => None,
            })
            .ok_or("Focused DetailDesc must draw bottom focus underline")?;

        let line_h = multiline_line_height(geom.font_size);
        let last_line_bottom = geom.inner.y + f32::from(expected_lines) * line_h;
        let gap = underline - last_line_bottom;
        assert!(
            (3.0..=8.0).contains(&gap),
            "DetailDesc underline gap for `{desc_text}` was {gap:.2}px (expected 3..=8px matching title/subtask)"
        );
    }
    Ok(())
}

#[test]
fn desktop_time_picker_popover_renders_radial_clock_and_supports_keyboard_entry() {
    use crate::modal_state::PickerOwner;
    use crate::state::QuickAddSubPopover;
    use notoplus_d2d::draw::DrawCmd;

    let mut state = AppState::new_demo(false, LocaleMode::Vi);
    state.quick_add.modal_open = true;
    state.quick_add.time_hm = Some((13, 0)); // 01:00 PM
    state.quick_add.active_sub_popover = Some(QuickAddSubPopover::Time);

    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 1280.0, 800.0);
    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &state);
    let frame = ui.finish();
    state.ui_state = ui_state;

    // Radial dial must emit 12 clickable hour slots + clock circle + hand line
    let hour_slots = frame
        .spots
        .iter()
        .filter(|s| {
            matches!(
                s.action,
                Some(Action::PickerTimePickHour12(PickerOwner::QuickAdd, 1..=12))
            )
        })
        .count();
    assert_eq!(hour_slots, 12, "expected 12 clickable hour slots on dial");
    let has_dial_circles = frame
        .draw
        .commands()
        .iter()
        .filter(|c| matches!(c, DrawCmd::Circle { .. }))
        .count()
        >= 3;
    assert!(has_dial_circles, "expected dial face + pivot + knob");

    // Picking hour 4 in PM produces 16:00 and auto-advances to minutes
    let _ = apply_local_action(
        &mut state,
        &Action::PickerTimePickHour12(PickerOwner::QuickAdd, 4),
    );
    assert_eq!(state.quick_add.time_hm, Some((16, 0)));
    assert!(state.quick_add.time_picking_minutes);

    // Toggle keyboard mode, type exact 07:23 (PM -> 19:23), confirm
    let _ = apply_local_action(
        &mut state,
        &Action::PickerTimeToggleKeyboard(PickerOwner::QuickAdd),
    );
    assert!(state.quick_add.time_keyboard_mode);
    state.quick_add.time_hh_buf.set_text("07");
    state.quick_add.time_mm_buf.set_text("23");
    let _ = apply_local_action(
        &mut state,
        &Action::PickerTimeConfirm(PickerOwner::QuickAdd),
    );
    assert_eq!(state.quick_add.time_hm, Some((19, 23)));
    assert!(!state.quick_add.time_keyboard_mode);
    assert_eq!(state.quick_add.active_sub_popover, None);
}

#[test]
fn desktop_schedule_popover_uses_icon_presets_always_lunar_multiday_toggle_and_no_bottom_time_btn()
{
    use crate::modal_state::PickerOwner;
    use crate::state::{DetailPopoverKind, QuickAddSubPopover};

    let mut state = AppState::new_demo(false, LocaleMode::Vi);
    state.quick_add.modal_open = true;
    state.quick_add.active_sub_popover = Some(QuickAddSubPopover::Schedule);

    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 1280.0, 800.0);
    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &state);
    let frame = ui.finish();
    state.ui_state = ui_state;

    // 4 quick preset icon spots (Today=0, Tomorrow=1, +7d=7, +30d=30) + Clear=-1
    let preset_spots = frame
        .spots
        .iter()
        .filter(|s| {
            matches!(
                s.action,
                Some(Action::PickerCalPreset(
                    PickerOwner::QuickAdd,
                    0 | 1 | 7 | 30
                ))
            )
        })
        .count();
    assert_eq!(preset_spots, 4, "expected 4 quick icon presets");
    assert!(
        frame
            .spots
            .iter()
            .any(|s| s.action == Some(Action::PickerCalToggleMultiDay(PickerOwner::QuickAdd))),
        "expected Multi-day toggle"
    );
    assert!(
        !frame
            .spots
            .iter()
            .any(|s| s.id == notoplus_d2d::ui::widget_id(("pcal-time", PickerOwner::QuickAdd))),
        "bottom Time button must be removed from Date Picker popover"
    );

    // Detail drawer exposes dedicated Time button directly opening radial clock
    state.quick_add.modal_open = false;
    let tid = state.snapshot.tasks[0].id.clone();
    let _ = apply_local_action(&mut state, &Action::SelectTask(tid));
    let _ = apply_local_action(
        &mut state,
        &Action::ToggleDetailPopover(DetailPopoverKind::Time),
    );
    assert_eq!(state.detail_popover, Some(DetailPopoverKind::Time));
    let _ = apply_local_action(
        &mut state,
        &Action::PickerTimePickHour12(PickerOwner::Detail, 2),
    );
    let (dirty, _) =
        apply_local_action(&mut state, &Action::PickerTimeConfirm(PickerOwner::Detail));
    assert!(dirty, "confirming Detail Time popover must save task");
    assert_eq!(state.detail_popover, None);
}

#[test]
fn quick_add_subtask_spacing_is_tight_and_empty_inputs_auto_cancel_on_click_away()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::dismiss_empty_subtask_inputs;
    use crate::modal_state::QuickAddSubtaskDraft;
    use crate::state::InputTarget;
    use notoplus_d2d::ui::widget_id;

    let mut state = AppState::new_demo(false, LocaleMode::Vi);
    state.quick_add.modal_open = true;
    state.quick_add.show_subtasks_area = true;
    state.quick_add.subtasks = vec![
        QuickAddSubtaskDraft {
            title: "f".to_string(),
            completed: false,
            children: Vec::new(),
        },
        QuickAddSubtaskDraft {
            title: "ff".to_string(),
            completed: false,
            children: Vec::new(),
        },
    ];

    // 1. Tight spacing between second subtask row ("ff") and "Thêm việc con..." input
    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 1280.0, 800.0);
    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &state);
    let frame = ui.finish();
    state.ui_state = ui_state;

    let last_chk = frame
        .spots
        .iter()
        .find(|s| s.id == widget_id(("qa-sub-chk", 1_usize)))
        .ok_or("second subtask checkbox must render")?;
    let sub_input = frame
        .spots
        .iter()
        .find(|s| s.id == widget_id(("input", InputTarget::QuickAddSubtask)))
        .ok_or("subtask input must render")?;
    let gap = sub_input.rect.y - last_chk.rect.bottom();
    assert!(
        (0.0..=8.0).contains(&gap),
        "gap between last subtask and input was {gap:.2}px (expected 0..=8px)"
    );

    // 2. Clicking outside while subtask input is EMPTY cancels the input row, keeping existing subtasks
    dismiss_empty_subtask_inputs(
        &mut state,
        Some(&Action::FocusInput(InputTarget::QuickAddTitle)),
    );
    assert!(
        !state.quick_add.show_subtasks_area,
        "empty subtask input must cancel when clicking away"
    );
    assert_eq!(state.quick_add.subtasks.len(), 2);

    // Created subtasks still render even when input row is hidden
    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &state);
    let frame2 = ui.finish();
    state.ui_state = ui_state;
    assert!(
        frame2
            .spots
            .iter()
            .any(|s| s.id == widget_id(("qa-sub-chk", 1_usize))),
        "existing subtasks must remain visible after empty input cancels"
    );
    assert!(
        !frame2
            .spots
            .iter()
            .any(|s| s.id == widget_id(("input", InputTarget::QuickAddSubtask))),
        "cancelled empty subtask input must not render"
    );

    // 3. Clicking outside while subtask input HAS TEXT keeps the input row open
    state.quick_add.show_subtasks_area = true;
    state.quick_add.subtask_input.set_text("Đang gõ dở");
    dismiss_empty_subtask_inputs(
        &mut state,
        Some(&Action::FocusInput(InputTarget::QuickAddTitle)),
    );
    assert!(
        state.quick_add.show_subtasks_area,
        "non-empty subtask input must stay open when clicking away"
    );

    // 4. Nested child subtask input: empty cancels on click-away, non-empty stays open
    state.quick_add.adding_child_for = Some(0);
    state.quick_add.nested_sub_input.clear();
    dismiss_empty_subtask_inputs(&mut state, None);
    assert_eq!(state.quick_add.adding_child_for, None);

    state.quick_add.adding_child_for = Some(0);
    state.quick_add.nested_sub_input.set_text("Việc cháu");
    dismiss_empty_subtask_inputs(&mut state, None);
    assert_eq!(state.quick_add.adding_child_for, Some(0));
    Ok(())
}

#[test]
fn general_settings_renders_all_windows_startup_toggles_without_overlap()
-> Result<(), Box<dyn std::error::Error>> {
    use notoplus_d2d::ui::widget_id;

    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    state.settings_open = true;
    state.settings_category = SettingsCategory::General;
    state.startup_enabled = true;
    state.startup_minimized = true;
    state.widget_startup_enabled = false;
    state.reminder_daemon_startup_enabled = true;

    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 1200.0, 820.0);
    let mut ui_state = std::mem::take(&mut state.ui_state);
    let mut ui = Ui::<Action>::new(state.palette(), vp, &mut ui_state, &measurer);
    render_app(&mut ui, &state);
    let frame = ui.finish();
    state.ui_state = ui_state;

    let expected = [
        ("startup", Action::ToggleStartup),
        ("startup_minimized", Action::ToggleStartupMinimized),
        ("startup_widget", Action::ToggleWidgetStartup),
        ("startup_daemon", Action::ToggleReminderDaemonStartup),
    ];
    let mut prev_bottom = 0.0_f32;
    for (id, expected_action) in expected {
        let spot = frame
            .spots
            .iter()
            .find(|s| s.id == widget_id(("set_sw", id)))
            .ok_or_else(|| format!("missing startup switch `{id}`"))?;
        assert_eq!(
            spot.action.as_ref(),
            Some(&expected_action),
            "switch `{id}` must dispatch its dedicated startup action"
        );
        assert!(
            spot.rect.y > prev_bottom,
            "switch `{id}` (y={:.1}) overlapped previous switch (bottom={:.1})",
            spot.rect.y,
            prev_bottom
        );
        prev_bottom = spot.rect.bottom();
    }
    Ok(())
}

#[test]
fn active_alarm_accelerates_cloud_sync_and_pruning_collects_resolved_toast_ids() {
    use crate::state::ActiveAlarmAlert;
    use crate::workers::{ACTIVE_ALARM_SYNC_POLL_MS, effective_auto_sync_interval_ms};
    use notoplus_domain::models::{DesktopPrefs, ReminderRecord, TaskRecord, TasksFileSnapshot};

    // 1. Active ringing alarm overrides 5-min idle & 2-min tray intervals with 12s watch interval.
    let mut prefs = DesktopPrefs {
        auto_sync_interval_minutes: 5,
        ..DesktopPrefs::default()
    };
    assert_eq!(
        effective_auto_sync_interval_ms(&prefs, false, true),
        Some(300_000)
    );
    assert_eq!(
        effective_auto_sync_interval_ms(&prefs, false, false),
        Some(300_000)
    );
    assert_eq!(
        effective_auto_sync_interval_ms(&prefs, true, false),
        Some(ACTIVE_ALARM_SYNC_POLL_MS)
    );
    prefs.auto_sync_interval_minutes = 0; // manual-only normally, still watches active alarms
    assert_eq!(effective_auto_sync_interval_ms(&prefs, false, true), None);
    assert_eq!(
        effective_auto_sync_interval_ms(&prefs, true, false),
        Some(ACTIVE_ALARM_SYNC_POLL_MS)
    );

    // 2. Completing a task on Android (reflected in next_snap) produces exact (task_id, rem_id)
    // pairs for both snapshot diffing and active_alarms pruning so Windows Toast is silenced.
    let mut prev_snap = TasksFileSnapshot::default();
    prev_snap.tasks.push(TaskRecord {
        id: "t-meds".to_string(),
        title: "Uống thuốc".to_string(),
        completed: false,
        reminders: Some(vec![ReminderRecord {
            id: "rem-20".to_string(),
            time: 1_798_721_700_000,
            is_alarm: Some(true),
            constant: Some(true),
            ..ReminderRecord::default()
        }]),
        ..TaskRecord::default()
    });
    let mut next_snap = prev_snap.clone();
    next_snap.tasks[0].completed = true;
    if let Some(rems) = next_snap.tasks[0].reminders.as_mut() {
        rems[0].status = Some("dismissed".to_string());
    }

    let diff_resolved = AppState::collect_newly_resolved_alarm_reminders(&prev_snap, &next_snap);
    assert_eq!(
        diff_resolved,
        vec![("t-meds".to_string(), "rem-20".to_string())]
    );

    let mut state = AppState::new_demo(true, LocaleMode::Vi);
    state.snapshot = next_snap;
    state.active_alarms.push(ActiveAlarmAlert {
        task_id: "t-meds".to_string(),
        reminder_id: "rem-20".to_string(),
        title: "Uống thuốc".to_string(),
        time_label: "19:55".to_string(),
        snooze_minutes: 5,
        constant: true,
    });
    let pruned = state.prune_resolved_active_alarms();
    assert_eq!(pruned, vec![("t-meds".to_string(), "rem-20".to_string())]);
    assert_eq!(state.active_alarms.len(), 0);
}
