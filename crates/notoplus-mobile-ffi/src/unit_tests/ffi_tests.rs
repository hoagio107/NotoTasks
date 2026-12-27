use crate::auth_engine::MobileAuthEngine;
use crate::dto_tasks::{
    MobileMatrixQuadrant, MobilePriority, MobileStatsRange, MobileTaskSort, MobileTaskViewMode,
    ReminderDto, TaskCreateInputDto, TaskFilterQueryDto, TaskUpdatePatchDto,
};
use crate::error::MobileError;
use crate::keystore_bridge::AndroidSecretBridge;
use crate::tasks_engine::TasksMobileEngine;
use crate::{format_lunar_badge_for_ms, format_repeat_summary_from_json};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::io::{Read as _, Write as _};
use std::net::TcpListener;
use std::sync::Arc;
use tempfile::tempdir;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct InMemoryKeystore {
    map: Mutex<HashMap<String, String>>,
}

impl InMemoryKeystore {
    fn new() -> Self {
        Self {
            map: Mutex::new(HashMap::new()),
        }
    }
}

impl AndroidSecretBridge for InMemoryKeystore {
    fn save_secret(
        &self,
        service: String,
        account: String,
        secret: String,
    ) -> Result<(), MobileError> {
        self.map
            .lock()
            .insert(format!("{service}:{account}"), secret);
        Ok(())
    }

    fn load_secret(&self, service: String, account: String) -> Result<Option<String>, MobileError> {
        Ok(self
            .map
            .lock()
            .get(&format!("{service}:{account}"))
            .cloned())
    }

    fn delete_secret(&self, service: String, account: String) -> Result<(), MobileError> {
        self.map.lock().remove(&format!("{service}:{account}"));
        Ok(())
    }
}

#[test]
fn tasks_mobile_engine_crud_nlp_alarms_widget_and_stats_work() -> TestResult {
    let tmp = tempdir()?;
    let data_dir = tmp.path().join("data");
    let vault_dir = tmp.path().join("vault");
    let auth = Arc::new(MobileAuthEngine::new(
        data_dir.to_string_lossy().to_string(),
        vault_dir.to_string_lossy().to_string(),
        Box::new(InMemoryKeystore::new()),
    )?);
    let pcloud_start = auth.begin_pcloud_auth(
        "test-client-id".to_string(),
        "nototasks://pcloud-callback".to_string(),
    )?;
    assert!(pcloud_start.authorize_url.contains("response_type=token"));
    assert_ne!(pcloud_start.state, "");

    let tasks = TasksMobileEngine::new(vault_dir.to_string_lossy().to_string(), Arc::clone(&auth))?;
    let proj_id = tasks.create_project("Work".to_string(), "#4772FA".to_string(), None)?;
    let _tag_id = tasks.create_tag("urgent".to_string(), "#EF4444".to_string())?;

    let future_ms = chrono::Utc::now().timestamp_millis() + 1_800_000;
    let task_id = tasks.create_task(TaskCreateInputDto {
        title: "Ship Android UniFFI".to_string(),
        description: Some("Verify alarms & widget".to_string()),
        scheduled_date_ms: Some(future_ms),
        due_date_ms: Some(future_ms),
        has_time: true,
        duration_minutes: Some(45),
        priority: MobilePriority::High,
        project_id: Some(proj_id),
        section_id: None,
        tags: vec!["urgent".to_string()],
        repeat_config_json: None,
        reminders: vec![ReminderDto {
            id: "r1".to_string(),
            time_ms: future_ms - 300_000,
            is_relative: true,
            offset_minutes: Some(-5),
            is_constant: true,
            is_alarm: true,
            snooze_minutes: Some(10),
            ringtone_path: None,
            status: None,
        }],
    })?;

    let sub_id = tasks.add_subtask(task_id.clone(), "Run cargo ndk".to_string())?;
    tasks.rename_subtask(sub_id, "Run cargo ndk arm64".to_string())?;

    let detail = tasks
        .get_task_detail(task_id.clone(), "vi".to_string())
        .ok_or("Expected task detail")?;
    assert_eq!(detail.subtasks.len(), 1);
    assert_eq!(detail.duration_minutes, Some(45));

    let alarms = tasks.compute_upcoming_alarms(24);
    assert_eq!(alarms.len(), 1);
    assert!(alarms[0].is_alarm);
    assert!(tasks.handle_alarm_action(alarms[0].alarm_id.clone(), "SNOOZE".to_string(), 15)?);

    let nlp = tasks.parse_natural_task(
        "Họp nhóm ngày mai 9h sáng #work và bật báo thức".to_string(),
        "vi".to_string(),
    );
    assert!(nlp.is_alarm);
    assert!(nlp.has_time);
    assert!(nlp.tags.iter().any(|t| t == "work"));

    let quick_id =
        tasks.quick_create_from_natural_text("Mua cà phê #personal".to_string(), None)?;
    assert_ne!(quick_id, "");

    let view = tasks.query_tasks(TaskFilterQueryDto {
        view_mode: MobileTaskViewMode::Timeline,
        selected_date_ms: future_ms,
        project_id: None,
        tag_name: None,
        search_query: String::new(),
        sort_by: MobileTaskSort::Default,
        filter_priorities: Vec::new(),
        filter_project_ids: Vec::new(),
        filter_tags: Vec::new(),
        filter_overdue: false,
        show_completed: true,
        locale: "vi".to_string(),
    });
    assert!(!view.active.is_empty());

    let widget =
        tasks.build_widget_dashboard(MobileTaskViewMode::Timeline, future_ms, "vi".to_string());
    assert_ne!(widget.lunar_today, "");
    assert_ne!(widget.lunar_selected, "");
    assert!(!widget.items.is_empty());

    tasks.update_task(
        task_id.clone(),
        TaskUpdatePatchDto {
            title: Some("Ship Android UniFFI v2".to_string()),
            description: None,
            scheduled_date_ms: None,
            clear_scheduled_date: false,
            due_date_ms: None,
            clear_due_date: false,
            has_time: None,
            duration_minutes: None,
            clear_duration: false,
            priority: None,
            project_id: None,
            clear_project: false,
            section_id: None,
            clear_section: false,
            tags: None,
            repeat_config_json: None,
            clear_repeat_config: false,
            reminders: None,
        },
    )?;
    assert!(tasks.toggle_task(task_id)?);

    let stats = tasks.get_statistics(MobileStatsRange::Days7);
    assert!(stats.completed_tasks >= 1);
    Ok(())
}

#[test]
fn lunar_badge_and_repeat_summary_helpers_work() {
    let future_ms = chrono::Utc::now().timestamp_millis() + 1_800_000;
    assert_ne!(format_lunar_badge_for_ms(future_ms), "");
    let rep_sum = format_repeat_summary_from_json(
        r#"{"repeatUnit":"Day","repeatInterval":1}"#.to_string(),
        "vi".to_string(),
    );
    assert_ne!(rep_sum, "");
}

#[test]
fn pcloud_and_google_oauth_state_csrf_verification_is_enforced() -> TestResult {
    let tmp = tempdir()?;
    let data_dir = tmp.path().join("data");
    let vault_dir = tmp.path().join("vault");
    let auth = MobileAuthEngine::new(
        data_dir.to_string_lossy().to_string(),
        vault_dir.to_string_lossy().to_string(),
        Box::new(InMemoryKeystore::new()),
    )?;

    // Spawn mock pCloud /userinfo HTTP server
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let addr = listener.local_addr()?;
    let server = std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0_u8; 2048];
            let _ = stream.read(&mut buf);
            let body = r#"{"result":0,"userid":777,"email":"mobile@notoplus.app"}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    let start = auth.begin_pcloud_auth(
        "pcloud-cid-1".to_string(),
        "nototasks://pcloud-callback".to_string(),
    )?;
    // Wrong state must be rejected BEFORE any HTTP call
    let bad_url =
        "nototasks://pcloud-callback#access_token=tok123&hostname=api.pcloud.com&state=wrong";
    assert!(
        auth.complete_pcloud_auth_with_api_base(
            "pcloud-cid-1",
            bad_url,
            Some(&start.state),
            Some(&format!("http://{addr}")),
        )
        .is_err()
    );
    // Empty Some("") state must be rejected
    assert!(
        auth.complete_pcloud_auth(
            "pcloud-cid-1".to_string(),
            bad_url.to_string(),
            Some(String::new()),
        )
        .is_err()
    );
    // Valid matching state succeeds against mock server
    let good_url = format!(
        "nototasks://pcloud-callback#access_token=tok123&hostname=api.pcloud.com&locationid=1&state={}",
        start.state
    );
    let acct = auth.complete_pcloud_auth_with_api_base(
        "pcloud-cid-1",
        &good_url,
        Some(&start.state),
        Some(&format!("http://{addr}")),
    )?;
    let _ = server.join();
    assert_eq!(acct.email, "mobile@notoplus.app");
    assert_eq!(acct.uid, 777);
    assert!(auth.get_pcloud_account().is_some());
    auth.disconnect_pcloud()?;
    assert!(auth.get_pcloud_account().is_none());

    // Google Tasks PKCE rejects empty expected_state
    let g_err = auth.complete_google_tasks_pkce(
        "g-cid".to_string(),
        "nototasks://google-callback".to_string(),
        "nototasks://google-callback?code=abc&state=s1".to_string(),
        "verifier".to_string(),
        String::new(),
    );
    assert!(g_err.is_err());
    Ok(())
}

#[test]
fn tasks_views_all_day_alarms_project_color_and_idempotent_complete_work() -> TestResult {
    let tmp = tempdir()?;
    let auth = Arc::new(MobileAuthEngine::new(
        tmp.path().join("data").to_string_lossy().to_string(),
        tmp.path().join("vault").to_string_lossy().to_string(),
        Box::new(InMemoryKeystore::new()),
    )?);
    let tasks =
        TasksMobileEngine::new(tmp.path().join("vault").to_string_lossy().to_string(), auth)?;

    // P0-8: project color must persist even when icon is None
    let pid = tasks.create_project("Design".to_string(), "#EC4899".to_string(), None)?;
    let projects = tasks.list_projects(false);
    let proj = projects
        .iter()
        .find(|p| p.id == pid)
        .ok_or("Expected project")?;
    assert_eq!(proj.color_hex.to_uppercase(), "#EC4899");

    // Tomorrow local midnight all-day task with +540 (09:00) relative reminder
    let tomorrow = chrono::Local::now().date_naive() + chrono::Duration::days(1);
    let tomorrow_midnight = notoplus_domain::recurrence::naive_date_to_local_midnight_ms(tomorrow);
    let tid = tasks.create_task(TaskCreateInputDto {
        title: "All day review".to_string(),
        description: None,
        scheduled_date_ms: Some(tomorrow_midnight),
        due_date_ms: Some(tomorrow_midnight),
        has_time: false,
        duration_minutes: Some(30),
        priority: MobilePriority::Medium,
        project_id: Some(pid.clone()),
        section_id: None,
        tags: vec!["focus".to_string()],
        repeat_config_json: None,
        reminders: vec![ReminderDto {
            id: "r-allday".to_string(),
            time_ms: tomorrow_midnight,
            is_relative: true,
            offset_minutes: Some(540),
            is_constant: false,
            is_alarm: true,
            snooze_minutes: Some(10),
            ringtone_path: None,
            status: None,
        }],
    })?;

    // P0-4: Upcoming, Tag, Project, Timeline+project_id, and All modes all find the task
    for (mode, project_filter, tag_filter) in [
        (MobileTaskViewMode::Upcoming, None, None),
        (MobileTaskViewMode::Tag, None, Some("focus".to_string())),
        (MobileTaskViewMode::Project, Some(pid.clone()), None),
        (MobileTaskViewMode::Timeline, Some(pid.clone()), None),
        (MobileTaskViewMode::All, None, None),
    ] {
        let q = tasks.query_tasks(TaskFilterQueryDto {
            view_mode: mode,
            selected_date_ms: tomorrow_midnight,
            project_id: project_filter,
            tag_name: tag_filter,
            search_query: String::new(),
            sort_by: MobileTaskSort::Default,
            filter_priorities: Vec::new(),
            filter_project_ids: Vec::new(),
            filter_tags: Vec::new(),
            filter_overdue: false,
            show_completed: false,
            locale: "en".to_string(),
        });
        assert!(
            q.active.iter().any(|r| r.id == tid),
            "Expected task in mode {mode:?}"
        );
    }

    // P0-9: All-day relative reminder must schedule at 09:00 local, NOT midnight
    let alarms = tasks.compute_upcoming_alarms(48);
    assert_eq!(alarms.len(), 1);
    let expected_9am = tomorrow_midnight + 540 * 60_000;
    assert_eq!(alarms[0].trigger_at_ms, expected_9am);

    // MARK_TRIGGERED & DISMISS stop alarm from re-appearing
    assert!(tasks.handle_alarm_action(alarms[0].alarm_id.clone(), "DISMISS".to_string(), 10)?);
    assert!(tasks.compute_upcoming_alarms(48).is_empty());

    // COMPLETE is idempotent (calling twice never un-completes)
    assert!(tasks.handle_alarm_action(alarms[0].alarm_id.clone(), "COMPLETE".to_string(), 10)?);
    assert!(!tasks.handle_alarm_action(alarms[0].alarm_id.clone(), "COMPLETE".to_string(), 10)?);
    let detail = tasks
        .get_task_detail(tid, "en".to_string())
        .ok_or("Expected task")?;
    assert!(detail.completed);
    Ok(())
}

#[test]
fn tasks_mobile_sections_matrix_and_recurring_series_work() -> TestResult {
    let tmp = tempdir()?;
    let auth = Arc::new(MobileAuthEngine::new(
        tmp.path().join("data").to_string_lossy().to_string(),
        tmp.path().join("vault").to_string_lossy().to_string(),
        Box::new(InMemoryKeystore::new()),
    )?);
    let tasks =
        TasksMobileEngine::new(tmp.path().join("vault").to_string_lossy().to_string(), auth)?;

    let pid = tasks.create_project("Product".to_string(), "#3B82F6".to_string(), None)?;
    let sec_a = tasks.create_project_section(pid.clone(), "Backlog".to_string())?;
    let sec_b = tasks.create_project_section(pid.clone(), "Doing".to_string())?;
    tasks.rename_project_section(sec_a.clone(), "Ready".to_string())?;

    let today = chrono::Local::now().date_naive();
    let today_ms = notoplus_domain::recurrence::naive_date_to_local_midnight_ms(today);
    let tid = tasks.create_task(TaskCreateInputDto {
        title: "Daily Standup".to_string(),
        description: None,
        scheduled_date_ms: Some(today_ms),
        due_date_ms: Some(today_ms),
        has_time: false,
        duration_minutes: Some(15),
        priority: MobilePriority::High,
        project_id: Some(pid.clone()),
        section_id: Some(sec_a),
        tags: Vec::new(),
        repeat_config_json: Some(r#"{"repeatUnit":"Day","repeatInterval":1}"#.to_string()),
        reminders: Vec::new(),
    })?;
    tasks.move_task_to_section(tid.clone(), Some(sec_b.clone()))?;
    let secs = tasks.list_project_sections(pid);
    assert_eq!(secs.len(), 2);
    assert_eq!(secs[0].name, "Ready");
    assert_eq!(secs[1].task_count, 1);

    let mat_before = tasks.get_eisenhower_matrix("vi".to_string());
    assert!(mat_before.urgent_important.iter().any(|r| r.id == tid));
    tasks.move_task_to_matrix_quadrant(tid.clone(), MobileMatrixQuadrant::NotUrgentImportant)?;
    let mat_after = tasks.get_eisenhower_matrix("vi".to_string());
    assert!(mat_after.not_urgent_important.iter().any(|r| r.id == tid));

    assert!(tasks.toggle_task(tid)?);
    let rec = tasks.get_recurring_overview("vi".to_string());
    assert_eq!(rec.active.len(), 1);
    let series = &rec.active[0];
    assert_eq!(series.completed_count, 1);
    assert_eq!(series.total_spawned_count, 2);
    assert!(series.children.iter().any(|c| c.is_virtual));
    assert!(series.children.iter().any(|c| c.is_current_head));

    tasks.delete_project_section(sec_b)?;
    Ok(())
}

#[test]
fn tasks_mobile_soft_delete_trash_and_restore_work() -> TestResult {
    let tmp = tempdir()?;
    let auth = Arc::new(MobileAuthEngine::new(
        tmp.path().join("data").to_string_lossy().to_string(),
        tmp.path().join("vault").to_string_lossy().to_string(),
        Box::new(InMemoryKeystore::new()),
    )?);
    let tasks =
        TasksMobileEngine::new(tmp.path().join("vault").to_string_lossy().to_string(), auth)?;

    let trash_target = tasks.create_task(TaskCreateInputDto {
        title: "Temporary task".to_string(),
        description: None,
        scheduled_date_ms: None,
        due_date_ms: None,
        has_time: false,
        duration_minutes: None,
        priority: MobilePriority::None,
        project_id: None,
        section_id: None,
        tags: Vec::new(),
        repeat_config_json: None,
        reminders: Vec::new(),
    })?;
    assert_eq!(tasks.soft_delete_task(trash_target.clone(), false)?, 1);
    assert_eq!(tasks.list_trashed_tasks("vi".to_string()).len(), 1);
    assert_eq!(tasks.restore_trashed_task(trash_target.clone())?, 1);
    assert!(tasks.list_trashed_tasks("vi".to_string()).is_empty());
    assert_eq!(tasks.soft_delete_task(trash_target, false)?, 1);
    assert_eq!(tasks.empty_trash()?, 1);
    assert!(tasks.list_trashed_tasks("vi".to_string()).is_empty());
    Ok(())
}
