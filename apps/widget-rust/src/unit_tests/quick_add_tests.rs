use crate::app_state::AppState;
use crate::quick_add::{QaDurationUnit, QaSubPopover, QuickAddDraft};
use chrono::NaiveDate;
use notoplus_domain::models::{
    LocaleMode, Priority, RepeatUnit, TasksFileSnapshot, WidgetConfig, WidgetViewMode,
};
use notoplus_storage::ResolvedWorkspace;
use std::path::PathBuf;

fn test_app_state() -> AppState {
    let ws = ResolvedWorkspace {
        base_local_data_dir: PathBuf::from("."),
        manifest_path: PathBuf::from("active_workspace.json"),
        tasks_path: PathBuf::from("tasks.json"),
        config_path: PathBuf::from("widget_config.json"),
        manifest_theme: None,
        manifest_locale: Some(LocaleMode::Vi),
    };
    AppState::new(ws, TasksFileSnapshot::default(), WidgetConfig::default())
}

#[test]
fn quick_add_draft_submits_schedule_duration_and_repeat() {
    let mut state = test_app_state();
    let d1 = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap_or(NaiveDate::MIN);
    let d2 = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap_or(NaiveDate::MIN);

    let mut draft = QuickAddDraft::default();
    draft.open_for_context(WidgetViewMode::Timeline, d1, None);
    draft.title = "Chuẩn bị báo cáo cuối năm".to_string();
    draft.description = "Tổng hợp số liệu Q4".to_string();
    draft.toggle_multi_day();
    draft.select_calendar_day(d2);
    draft.set_time_am_pm(true);
    draft.pick_time_grid_value(2); // 14:00 (2 PM) -> auto switches to minute selection
    assert!(draft.time_selecting_minutes);
    draft.pick_time_grid_value(30); // 14:30
    assert!(!draft.time_selecting_minutes);
    draft.duration_unit = QaDurationUnit::Hour;
    draft.duration_custom_input = "2".to_string();
    draft.apply_custom_duration();
    draft.priority = Priority::High;
    draft.apply_repeat_preset(3);
    draft.repeat_interval = 2;

    assert_eq!(draft.format_time_label(), "14:30");
    assert_eq!(draft.format_duration_label(LocaleMode::Vi), "2h");
    assert!(draft.submit_into_state(&mut state, 1_797_700_000_000));
    assert!(!draft.modal_open);
    assert_eq!(draft.title, "");
    assert_eq!(draft.active_sub, QaSubPopover::None);

    let task = &state.snapshot.tasks[0];
    assert_eq!(task.title, "Chuẩn bị báo cáo cuối năm");
    assert_eq!(task.description.as_deref(), Some("Tổng hợp số liệu Q4"));
    assert_eq!(task.has_time, Some(true));
    assert_eq!(task.duration, Some(120));
    assert_eq!(task.priority, Some(Priority::High));
    assert!(task.due_date > task.scheduled_date);
    assert_eq!(
        task.repeat_config
            .as_ref()
            .map(|r| (r.repeat_unit, r.repeat_interval)),
        Some((RepeatUnit::Week, 2))
    );
}

#[test]
fn quick_add_draft_creates_inline_tag_and_project_and_subtasks() {
    let mut state = test_app_state();
    let now_ms = 1_797_700_000_000_i64;
    let mut draft = QuickAddDraft {
        title: "Kiểm tra triển khai".to_string(),
        nlp_enabled: false,
        ..QuickAddDraft::default()
    };

    // Inline create tag
    draft.tag_search = "release".to_string();
    assert_eq!(draft.can_create_tag_name(&state.snapshot), "release");
    assert!(draft.create_tag_in_state(&mut state, now_ms));
    assert_eq!(draft.can_create_tag_name(&state.snapshot), "");
    assert_eq!(state.snapshot.tags.len(), 1);

    // Inline create project with custom color
    draft.project_search = "Website Q1".to_string();
    draft.new_project_color = "#10B981".to_string();
    assert_eq!(draft.can_create_project_name(&state.snapshot), "Website Q1");
    assert!(draft.create_project_in_state(&mut state, now_ms));
    assert_eq!(state.snapshot.projects.len(), 1);
    assert_eq!(state.snapshot.projects[0].color.as_deref(), Some("#10B981"));
    assert!(draft.project_id.is_some());

    // Reminders + subtasks
    draft.toggle_reminder_offset(-15);
    draft.toggle_reminder_offset(-60);
    draft.reminder_constant = true;
    draft.new_subtask_title = "Xuất biểu đồ".to_string();
    draft.add_subtask_draft();
    let first_sub_id = draft.subtasks[0].id.clone();
    draft.toggle_subtask_draft(&first_sub_id);

    assert!(draft.submit_into_state(&mut state, now_ms));
    let root = &state.snapshot.tasks[0];
    assert_eq!(root.tags.as_deref(), Some(&["release".to_string()][..]));
    assert_eq!(
        root.project_id.as_deref(),
        Some(state.snapshot.projects[0].id.as_str())
    );
    assert_eq!(root.reminders.as_ref().map(Vec::len), Some(2));
    assert_eq!(state.snapshot.tasks.len(), 2);
    assert!(state.snapshot.tasks[1].completed);
}

#[test]
fn quick_add_draft_nlp_and_token_hints_work() {
    let mut state = test_app_state();
    let mut draft = QuickAddDraft {
        title: "Họp khách hàng khẩn cấp #sales".to_string(),
        nlp_enabled: true,
        ..QuickAddDraft::default()
    };
    assert!(
        !draft
            .build_nlp_chips(&state.snapshot, LocaleMode::Vi)
            .is_empty()
    );
    assert!(draft.submit_into_state(&mut state, 1_797_700_000_000));
    assert_eq!(state.snapshot.tasks[0].priority, Some(Priority::Urgent));
    assert_eq!(
        state.snapshot.tasks[0].tags.as_deref(),
        Some(&["sales".to_string()][..])
    );

    // Token autocomplete for #sales now that tag exists
    draft.title = "Gọi lại #sa".to_string();
    let hints = draft.build_token_hints(&state.snapshot);
    assert_eq!(hints.len(), 1);
    assert_eq!(hints[0].display, "#sales");
    draft.apply_token_hint(hints[0].kind, &hints[0].value, &hints[0].id);
    assert_eq!(draft.title, "Gọi lại #sales ");
}
