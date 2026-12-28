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

    // Google PKCE includes both drive.file (Google Drive storage) and tasks (optional API bridge)
    let g_start = auth.begin_google_tasks_pkce(
        "g-cid".to_string(),
        "nototasks://google-callback".to_string(),
    )?;
    assert!(g_start.authorize_url.contains("drive.file"));
    assert!(g_start.authorize_url.contains("auth%2Ftasks"));

    // Cloud storage provider defaults to PCloud and persists switches to GoogleDrive
    assert_eq!(
        auth.get_cloud_provider(),
        crate::dto_auth::MobileCloudProvider::PCloud
    );
    assert_eq!(
        auth.set_cloud_provider(crate::dto_auth::MobileCloudProvider::GoogleDrive)?,
        crate::dto_auth::MobileCloudProvider::GoogleDrive
    );
    let auth_reloaded = MobileAuthEngine::new(
        tmp.path().join("data").to_string_lossy().to_string(),
        tmp.path().join("vault").to_string_lossy().to_string(),
        Box::new(InMemoryKeystore::new()),
    )?;
    assert_eq!(
        auth_reloaded.get_cloud_provider(),
        crate::dto_auth::MobileCloudProvider::GoogleDrive
    );
    assert_eq!(
        auth_reloaded.set_cloud_provider(crate::dto_auth::MobileCloudProvider::PCloud)?,
        crate::dto_auth::MobileCloudProvider::PCloud
    );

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

struct MockGoogleDriveState {
    legacy_data_json: Option<String>,
    drive_data_json: Option<String>,
    uploaded_nototasks_count: usize,
    gtasks_hits: std::sync::atomic::AtomicUsize,
    next_gtask_id: usize,
}

fn read_http_request(stream: &mut std::net::TcpStream) -> Option<(String, String)> {
    let mut buf = Vec::new();
    let mut tmp = [0_u8; 4096];
    let header_end = loop {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos + 4;
        }
    };
    let head = String::from_utf8_lossy(&buf[..header_end]).to_string();
    let content_len = head
        .lines()
        .find_map(|line| {
            let (k, v) = line.split_once(':')?;
            k.eq_ignore_ascii_case("content-length")
                .then(|| v.trim().parse::<usize>().ok())
                .flatten()
        })
        .unwrap_or(0);
    while buf.len() < header_end + content_len {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
    }
    let body = String::from_utf8_lossy(&buf[header_end..(header_end + content_len).min(buf.len())])
        .to_string();
    Some((head, body))
}

fn extract_uploaded_json(body: &str) -> String {
    if !body.contains("--notoplus_boundary_") {
        return body.to_string();
    }
    body.split("\r\n\r\n")
        .find(|chunk| chunk.contains("\"tasks\""))
        .map_or_else(
            || body.to_string(),
            |chunk| {
                chunk
                    .split("\r\n--notoplus_boundary_")
                    .next()
                    .unwrap_or(chunk)
                    .to_string()
            },
        )
}

fn route_mock_google_request(
    state: &Arc<Mutex<MockGoogleDriveState>>,
    head: &str,
    body: &str,
) -> (&'static str, String) {
    let mut parts = head.lines().next().unwrap_or("").split_whitespace();
    let method = parts.next().unwrap_or("");
    let path_q = parts.next().unwrap_or("/");

    if method == "POST" && path_q == "/token" {
        return (
            "200 OK",
            r#"{"access_token":"mob-drive-tok","refresh_token":"mob-ref","expires_in":3600,"token_type":"Bearer"}"#
                .to_string(),
        );
    }
    if method == "GET" && path_q == "/userinfo" {
        return (
            "200 OK",
            r#"{"sub":"sub-mob-1","email":"mobile@drive.test","name":"Mobile User"}"#.to_string(),
        );
    }
    if path_q.starts_with("/drive/v3/files") && method == "GET" {
        let g = state.lock();
        if path_q.contains("alt=media") {
            let payload = if path_q.contains("drive-nototasks-id") {
                g.drive_data_json.clone()
            } else {
                g.legacy_data_json.clone()
            };
            drop(g);
            return ("200 OK", payload.unwrap_or_else(|| "{}".to_string()));
        }
        if path_q.contains("nototasks_data.json") && g.drive_data_json.is_some() {
            drop(g);
            return (
                "200 OK",
                r#"{"files":[{"id":"drive-nototasks-id","name":"nototasks_data.json"}]}"#
                    .to_string(),
            );
        }
        if path_q.contains("notoplus_data.json") && g.legacy_data_json.is_some() {
            drop(g);
            return (
                "200 OK",
                r#"{"files":[{"id":"drive-legacy-id","name":"notoplus_data.json"}]}"#.to_string(),
            );
        }
        drop(g);
        return ("200 OK", r#"{"files":[]}"#.to_string());
    }
    if path_q.starts_with("/upload/drive/v3/files") {
        let extracted = extract_uploaded_json(body);
        let mut g = state.lock();
        if body.contains("nototasks_data.json") || path_q.contains("drive-nototasks-id") {
            g.uploaded_nototasks_count += 1;
            g.drive_data_json = Some(extracted);
        }
        drop(g);
        return ("200 OK", r#"{"id":"drive-nototasks-id"}"#.to_string());
    }
    if path_q.starts_with("/tasks/v1/") {
        let g = state.lock();
        g.gtasks_hits
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        drop(g);
        if method == "GET" && path_q.starts_with("/tasks/v1/lists/gt-list-1/tasks") {
            return (
                "200 OK",
                r#"{"items":[{"id":"gt-remote-1","title":"From Google Tasks","status":"needsAction","updated":"2026-12-27T10:00:00.000Z"}]}"#
                    .to_string(),
            );
        }
        if method == "POST" || method == "PATCH" {
            let assigned_num = {
                let mut g = state.lock();
                g.next_gtask_id += 1;
                g.next_gtask_id
            };
            let assigned = format!("gt-pushed-{assigned_num}");
            let title = serde_json::from_str::<serde_json::Value>(body)
                .ok()
                .and_then(|v| v.get("title").and_then(|t| t.as_str()).map(str::to_string))
                .unwrap_or_else(|| "Pushed".to_string());
            return (
                "200 OK",
                serde_json::json!({
                    "id": assigned,
                    "title": title,
                    "status": "needsAction",
                    "updated": "2026-12-27T10:01:00.000Z"
                })
                .to_string(),
            );
        }
    }
    ("404 Not Found", "{}".to_string())
}

fn spawn_mock_google_http(
    state: Arc<Mutex<MockGoogleDriveState>>,
) -> std::io::Result<(
    std::net::SocketAddr,
    Arc<std::sync::atomic::AtomicBool>,
    std::thread::JoinHandle<()>,
)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let addr = listener.local_addr()?;
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_bg = Arc::clone(&stop);
    let handle = std::thread::spawn(move || {
        while !stop_bg.load(std::sync::atomic::Ordering::SeqCst) {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            if stop_bg.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
            if let Some((head, body)) = read_http_request(&mut stream) {
                let (status, resp_body) = route_mock_google_request(&state, &head, &body);
                let reply = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp_body}",
                    resp_body.len()
                );
                let _ = stream.write_all(reply.as_bytes());
            }
        }
    });
    Ok((addr, stop, handle))
}

#[test]
fn mobile_google_drive_sync_uses_nototasks_data_json_and_respects_independent_gtasks_toggle()
-> TestResult {
    use crate::dto_auth::MobileCloudProvider;
    use notoplus_domain::models::{TaskRecord, TasksFileSnapshot};
    use notoplus_sync::ManualSyncEndpoints;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let tmp = tempdir()?;
    let data_dir = tmp.path().join("data");
    let vault_dir = tmp.path().join("vault");
    let auth = Arc::new(MobileAuthEngine::new(
        data_dir.to_string_lossy().to_string(),
        vault_dir.to_string_lossy().to_string(),
        Box::new(InMemoryKeystore::new()),
    )?);

    let legacy_snap = TasksFileSnapshot {
        schema_version: 2,
        updated_at: 1_760_000_000_000,
        tasks: vec![TaskRecord {
            id: "drive-legacy-task".to_string(),
            title: "Legacy Drive Task".to_string(),
            created_at: 1_760_000_000_000,
            updated_at: 1_760_000_000_000,
            ..TaskRecord::default()
        }],
        ..TasksFileSnapshot::default()
    };
    let mock_state = Arc::new(Mutex::new(MockGoogleDriveState {
        legacy_data_json: Some(serde_json::to_string(&legacy_snap)?),
        drive_data_json: None,
        uploaded_nototasks_count: 0,
        gtasks_hits: AtomicUsize::new(0),
        next_gtask_id: 0,
    }));
    let (addr, stop, server_handle) = spawn_mock_google_http(Arc::clone(&mock_state))?;
    let endpoints = ManualSyncEndpoints::from_mock_origin(&format!("http://{addr}"));

    // 1. Choose Google Drive storage mode and sign in with Google PKCE.
    assert_eq!(
        auth.set_cloud_provider(MobileCloudProvider::GoogleDrive)?,
        MobileCloudProvider::GoogleDrive
    );
    let pkce = auth.begin_google_tasks_pkce(
        "mob-client-id".to_string(),
        "nototasks://google-callback".to_string(),
    )?;
    let cb = format!(
        "nototasks://google-callback?code=auth-code-1&state={}",
        pkce.state
    );
    let acct = auth.complete_google_tasks_pkce_with_endpoints(
        "mob-client-id",
        "nototasks://google-callback",
        &cb,
        &pkce.code_verifier,
        &pkce.state,
        &endpoints.oauth,
    )?;
    assert_eq!(acct.email, "mobile@drive.test");
    // Google Tasks toggle MUST stay OFF independently when signing into Google Drive mode.
    assert!(!auth.get_google_tasks_config().is_enabled);

    let tasks = TasksMobileEngine::new(vault_dir.to_string_lossy().to_string(), Arc::clone(&auth))?;
    // Hard BYOD invariant: sync must refuse until vault has transitioned away from Local.
    assert!(tasks.sync_tasks_now_inner(false, &endpoints).is_err());
    let tr = tasks.prepare_account_vault_transition()?;
    assert!(tr.switched_immediately);
    let _local_id = tasks.create_task(TaskCreateInputDto {
        title: "Local Mobile Task".to_string(),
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

    // 2. First sync: migrates legacy Drive `notoplus_data.json` -> `nototasks_data.json` with ZERO Google Tasks calls.
    let rep1 = tasks.sync_tasks_now_inner(false, &endpoints)?;
    assert_eq!(rep1.pulled_tasks, 1);
    assert_eq!(rep1.google_tasks_pulled, 0);
    assert_eq!(rep1.google_tasks_pushed, 0);
    {
        let (hits, uploads, uploaded) = {
            let g = mock_state.lock();
            (
                g.gtasks_hits.load(Ordering::SeqCst),
                g.uploaded_nototasks_count,
                g.drive_data_json.clone(),
            )
        };
        assert_eq!(hits, 0);
        assert_eq!(uploads, 1);
        let uploaded = uploaded.ok_or("Expected nototasks_data.json uploaded")?;
        assert!(uploaded.contains("Legacy Drive Task"));
        assert!(uploaded.contains("Local Mobile Task"));
    }

    // 3. Enable Google Tasks independently + enable list mapping -> second sync MUST pull Google Task.
    assert!(auth.set_google_tasks_enabled(true)?.is_enabled);
    auth.update_google_task_mapping("gt-list-1".to_string(), true, false, None)?;
    let rep2 = tasks.sync_tasks_now_inner(true, &endpoints)?;
    assert_eq!(rep2.google_tasks_pulled, 1);
    {
        let (hits, uploaded) = {
            let g = mock_state.lock();
            (
                g.gtasks_hits.load(Ordering::SeqCst),
                g.drive_data_json.clone(),
            )
        };
        assert!(hits > 0);
        let uploaded = uploaded.ok_or("Expected updated nototasks_data.json")?;
        assert!(uploaded.contains("From Google Tasks"));
    }

    stop.store(true, Ordering::SeqCst);
    let _ = std::net::TcpStream::connect(addr);
    let _ = server_handle.join();
    Ok(())
}

fn spawn_single_pcloud_userinfo_server(
    uid: u64,
    email: &'static str,
) -> std::io::Result<(std::net::SocketAddr, std::thread::JoinHandle<()>)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let addr = listener.local_addr()?;
    let handle = std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0_u8; 2048];
            let _ = stream.read(&mut buf);
            let body = format!(r#"{{"result":0,"userid":{uid},"email":"{email}"}}"#);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    Ok((addr, handle))
}

#[test]
fn mobile_vault_isolation_local_merge_choice_cross_account_and_wipe_work() -> TestResult {
    use crate::dto_auth::MobileCloudProvider;

    let tmp = tempdir()?;
    let data_dir = tmp.path().join("data");
    let legacy_vault = tmp.path().join("vault");
    // Seed legacy vault to verify one-time automatic migration into Local profile.
    let mut legacy_snap = notoplus_domain::models::TasksFileSnapshot::default();
    legacy_snap.tasks.push(notoplus_domain::models::TaskRecord {
        id: "legacy-local-1".to_string(),
        title: "Existing Android Local Task".to_string(),
        ..notoplus_domain::models::TaskRecord::default()
    });
    notoplus_storage::save_tasks_snapshot(
        &legacy_vault.join("task").join("tasks.json"),
        &legacy_snap,
    )?;

    let auth = Arc::new(MobileAuthEngine::new(
        data_dir.to_string_lossy().to_string(),
        legacy_vault.to_string_lossy().to_string(),
        Box::new(InMemoryKeystore::new()),
    )?);
    let tasks = TasksMobileEngine::new(
        legacy_vault.to_string_lossy().to_string(),
        Arc::clone(&auth),
    )?;
    assert!(
        tasks
            .get_task_detail("legacy-local-1".to_string(), "vi".to_string())
            .is_some(),
        "Legacy Android vault must migrate automatically into initial Local vault"
    );

    // 1. Sign into pCloud User A (uid 888) -> must pause for Merge-vs-Separate choice & block sync!
    let (addr_a, srv_a) = spawn_single_pcloud_userinfo_server(888, "alice@mobile.test")?;
    let st_a =
        auth.begin_pcloud_auth("cid".to_string(), "nototasks://pcloud-callback".to_string())?;
    let url_a = format!(
        "nototasks://pcloud-callback#access_token=tok_a&hostname=api.pcloud.com&locationid=1&state={}",
        st_a.state
    );
    let _ = auth.complete_pcloud_auth_with_api_base(
        "cid",
        &url_a,
        Some(&st_a.state),
        Some(&format!("http://{addr_a}")),
    )?;
    let _ = srv_a.join();

    let tr_a = tasks.prepare_account_vault_transition()?;
    assert!(tr_a.needs_local_merge_choice);
    assert!(!tr_a.switched_immediately);
    assert_eq!(tr_a.local_tasks_count, 1);
    assert!(
        tasks.sync_tasks_now(false).is_err(),
        "Sync must refuse to run until user chooses Merge vs Keep Separate"
    );

    // 2. Choose Keep Separate -> User A gets an empty isolated vault; Local keeps its task!
    assert!(tasks.apply_account_vault_transition(false)?);
    assert!(
        tasks
            .get_task_detail("legacy-local-1".to_string(), "vi".to_string())
            .is_none()
    );
    let alice_id = tasks.quick_create_from_natural_text("Alice Mobile Secret".to_string(), None)?;

    // 3. Sign into pCloud User B (uid 999) -> switches IMMEDIATELY with ZERO leakage of Alice!
    let (addr_b, srv_b) = spawn_single_pcloud_userinfo_server(999, "bob@mobile.test")?;
    let st_b =
        auth.begin_pcloud_auth("cid".to_string(), "nototasks://pcloud-callback".to_string())?;
    let url_b = format!(
        "nototasks://pcloud-callback#access_token=tok_b&hostname=api.pcloud.com&locationid=1&state={}",
        st_b.state
    );
    let _ = auth.complete_pcloud_auth_with_api_base(
        "cid",
        &url_b,
        Some(&st_b.state),
        Some(&format!("http://{addr_b}")),
    )?;
    let _ = srv_b.join();

    let tr_b = tasks.prepare_account_vault_transition()?;
    assert!(!tr_b.needs_local_merge_choice);
    assert!(tr_b.switched_immediately);
    assert!(tasks.get_task_detail(alice_id, "vi".to_string()).is_none());
    let bob_vault = std::path::PathBuf::from(auth.get_active_vault_dir());
    assert!(bob_vault.exists());

    // 4. Sign out User B with Shared-Device wipe -> wipes ONLY Bob's cache & returns to Local!
    tasks.disconnect_cloud_account(MobileCloudProvider::PCloud, true)?;
    assert!(!bob_vault.exists());
    assert!(
        tasks
            .get_task_detail("legacy-local-1".to_string(), "vi".to_string())
            .is_some(),
        "Local vault must remain intact after cloud sign-out + cache wipe"
    );
    Ok(())
}

struct SharedKeystore(Arc<Mutex<HashMap<String, String>>>);

impl AndroidSecretBridge for SharedKeystore {
    fn save_secret(&self, s: String, a: String, sec: String) -> Result<(), MobileError> {
        self.0.lock().insert(format!("{s}:{a}"), sec);
        Ok(())
    }

    fn load_secret(&self, s: String, a: String) -> Result<Option<String>, MobileError> {
        Ok(self.0.lock().get(&format!("{s}:{a}")).cloned())
    }

    fn delete_secret(&self, s: String, a: String) -> Result<(), MobileError> {
        self.0.lock().remove(&format!("{s}:{a}"));
        Ok(())
    }
}

fn connect_mock_pcloud_account(
    auth: &MobileAuthEngine,
    uid: u64,
    email: &'static str,
) -> TestResult {
    let (addr, srv) = spawn_single_pcloud_userinfo_server(uid, email)?;
    let st =
        auth.begin_pcloud_auth("cid".to_string(), "nototasks://pcloud-callback".to_string())?;
    let url = format!(
        "nototasks://pcloud-callback#access_token=tok_{uid}&hostname=api.pcloud.com&locationid=1&state={}",
        st.state
    );
    let _ = auth.complete_pcloud_auth_with_api_base(
        "cid",
        &url,
        Some(&st.state),
        Some(&format!("http://{addr}")),
    )?;
    let _ = srv.join();
    Ok(())
}

#[test]
fn mobile_cold_start_onboarding_and_merge_error_recovery_work() -> TestResult {
    use crate::dto_tasks::FocusSessionDto;

    let tmp = tempdir()?;
    let data_dir = tmp.path().join("data");
    let legacy_vault = tmp.path().join("vault");
    let shared_map = Arc::new(Mutex::new(HashMap::<String, String>::new()));

    let auth1 = Arc::new(MobileAuthEngine::new(
        data_dir.to_string_lossy().to_string(),
        legacy_vault.to_string_lossy().to_string(),
        Box::new(SharedKeystore(Arc::clone(&shared_map))),
    )?);
    let tasks1 = TasksMobileEngine::new(
        legacy_vault.to_string_lossy().to_string(),
        Arc::clone(&auth1),
    )?;

    let local_tid = tasks1.quick_create_from_natural_text("Local Cold Task".to_string(), None)?;
    tasks1.record_focus_session(FocusSessionDto {
        id: "focus-keep".to_string(),
        started_at_ms: 1_760_000_000_000,
        ended_at_ms: 1_760_001_500_000,
        duration_minutes: 25,
        task_id: Some(local_tid.clone()),
        label: "Local Cold Task".to_string(),
        is_stopwatch: false,
    })?;
    tasks1.record_focus_session(FocusSessionDto {
        id: "focus-drop".to_string(),
        started_at_ms: 1_760_002_000_000,
        ended_at_ms: 1_760_003_500_000,
        duration_minutes: 25,
        task_id: None,
        label: String::new(),
        is_stopwatch: false,
    })?;
    tasks1.delete_focus_session("focus-drop".to_string())?;
    assert_eq!(tasks1.list_focus_sessions().len(), 1);

    connect_mock_pcloud_account(&auth1, 7001, "alice@cold.test")?;
    let tr = tasks1.prepare_account_vault_transition()?;
    assert!(tr.needs_local_merge_choice);
    let local_vault_before_kill = auth1.get_active_vault_dir();
    drop(tasks1);
    drop(auth1);

    // Cold restart (simulating Android process death before user tapped Merge or Separate):
    let auth2 = Arc::new(MobileAuthEngine::new(
        data_dir.to_string_lossy().to_string(),
        legacy_vault.to_string_lossy().to_string(),
        Box::new(SharedKeystore(Arc::clone(&shared_map))),
    )?);
    let tasks2 = TasksMobileEngine::new(
        legacy_vault.to_string_lossy().to_string(),
        Arc::clone(&auth2),
    )?;
    assert_eq!(auth2.get_active_vault_dir(), local_vault_before_kill);
    let pending = tasks2
        .get_pending_account_transition()
        .ok_or("Expected restored pending transition after cold restart")?;
    assert_eq!(pending.account_label, "alice@cold.test");
    assert_eq!(pending.local_tasks_count, 1);
    assert_eq!(pending.local_focus_count, 1);
    assert!(tasks2.sync_tasks_now(false).is_err());

    // Corrupt target tasks.json -> apply_account_vault_transition(true) MUST fail AND preserve pending guard!
    let target_tasks_path = data_dir
        .join("vaults")
        .join("pcloud_7001")
        .join("task")
        .join("tasks.json");
    std::fs::create_dir_all(target_tasks_path.parent().ok_or("parent")?)?;
    std::fs::write(&target_tasks_path, "{corrupt json")?;
    assert!(tasks2.apply_account_vault_transition(true).is_err());
    assert!(tasks2.get_pending_account_transition().is_some());

    // Remove corrupt file -> retry Merge -> succeeds, copies task & focus session, clears marker!
    std::fs::remove_file(&target_tasks_path)?;
    assert!(tasks2.apply_account_vault_transition(true)?);
    assert!(tasks2.get_pending_account_transition().is_none());
    assert!(
        tasks2
            .get_task_detail(local_tid, "vi".to_string())
            .is_some()
    );
    assert_eq!(tasks2.list_focus_sessions().len(), 1);
    assert_eq!(tasks2.list_focus_sessions()[0].id, "focus-keep");
    Ok(())
}

#[test]
fn mobile_dual_cloud_disconnect_auto_aligns_provider_to_remaining_account() -> TestResult {
    use crate::dto_auth::MobileCloudProvider;
    use notoplus_sync::ManualSyncEndpoints;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let tmp = tempdir()?;
    let data_dir = tmp.path().join("data");
    let vault_dir = tmp.path().join("vault");
    let auth = Arc::new(MobileAuthEngine::new(
        data_dir.to_string_lossy().to_string(),
        vault_dir.to_string_lossy().to_string(),
        Box::new(InMemoryKeystore::new()),
    )?);
    let tasks = TasksMobileEngine::new(vault_dir.to_string_lossy().to_string(), Arc::clone(&auth))?;

    let (addr_a, srv_a) = spawn_single_pcloud_userinfo_server(7002, "dual@pcloud.test")?;
    let st_a =
        auth.begin_pcloud_auth("cid".to_string(), "nototasks://pcloud-callback".to_string())?;
    let url_a = format!(
        "nototasks://pcloud-callback#access_token=tok_a&hostname=api.pcloud.com&locationid=1&state={}",
        st_a.state
    );
    let _ = auth.complete_pcloud_auth_with_api_base(
        "cid",
        &url_a,
        Some(&st_a.state),
        Some(&format!("http://{addr_a}")),
    )?;
    let _ = srv_a.join();
    assert!(
        tasks
            .prepare_account_vault_transition()?
            .switched_immediately
    );

    let mock_state = Arc::new(Mutex::new(MockGoogleDriveState {
        legacy_data_json: None,
        drive_data_json: None,
        uploaded_nototasks_count: 0,
        gtasks_hits: AtomicUsize::new(0),
        next_gtask_id: 0,
    }));
    let (g_addr, g_stop, g_srv) = spawn_mock_google_http(Arc::clone(&mock_state))?;
    let g_endpoints = ManualSyncEndpoints::from_mock_origin(&format!("http://{g_addr}"));
    let pkce = auth.begin_google_tasks_pkce(
        "mob-cid".to_string(),
        "nototasks://google-callback".to_string(),
    )?;
    let cb = format!("nototasks://google-callback?code=c1&state={}", pkce.state);
    let _ = auth.complete_google_tasks_pkce_with_endpoints(
        "mob-cid",
        "nototasks://google-callback",
        &cb,
        &pkce.code_verifier,
        &pkce.state,
        &g_endpoints.oauth,
    )?;
    assert_eq!(auth.get_cloud_provider(), MobileCloudProvider::PCloud);
    tasks.disconnect_cloud_account(MobileCloudProvider::PCloud, false)?;
    assert_eq!(
        auth.get_cloud_provider(),
        MobileCloudProvider::GoogleDrive,
        "Disconnecting pCloud while Google remains connected must auto-align cloud_provider to GoogleDrive"
    );
    assert!(auth.get_active_vault_dir().contains("google_"));

    g_stop.store(true, Ordering::SeqCst);
    let _ = std::net::TcpStream::connect(g_addr);
    let _ = g_srv.join();
    Ok(())
}

#[test]
fn mobile_google_signin_in_default_pcloud_mode_writes_gtasks_enabled_into_google_vault()
-> TestResult {
    use crate::dto_auth::MobileCloudProvider;
    use notoplus_sync::ManualSyncEndpoints;
    use std::sync::atomic::Ordering;

    let tmp = tempdir()?;
    let data_dir = tmp.path().join("data");
    let vault_dir = tmp.path().join("vault");
    let auth = Arc::new(MobileAuthEngine::new(
        data_dir.to_string_lossy().to_string(),
        vault_dir.to_string_lossy().to_string(),
        Box::new(InMemoryKeystore::new()),
    )?);
    let tasks = TasksMobileEngine::new(vault_dir.to_string_lossy().to_string(), Arc::clone(&auth))?;
    assert_eq!(auth.get_cloud_provider(), MobileCloudProvider::PCloud);

    let mock_state = Arc::new(Mutex::new(MockGoogleDriveState {
        legacy_data_json: None,
        drive_data_json: None,
        uploaded_nototasks_count: 0,
        gtasks_hits: std::sync::atomic::AtomicUsize::new(0),
        next_gtask_id: 0,
    }));
    let (g_addr, g_stop, g_srv) = spawn_mock_google_http(Arc::clone(&mock_state))?;
    let g_endpoints = ManualSyncEndpoints::from_mock_origin(&format!("http://{g_addr}"));
    let pkce = auth.begin_google_tasks_pkce(
        "mob-cid".to_string(),
        "nototasks://google-callback".to_string(),
    )?;
    let cb = format!("nototasks://google-callback?code=c2&state={}", pkce.state);
    let _ = auth.complete_google_tasks_pkce_with_endpoints(
        "mob-cid",
        "nototasks://google-callback",
        &cb,
        &pkce.code_verifier,
        &pkce.state,
        &g_endpoints.oauth,
    )?;

    let tr = tasks.prepare_account_vault_transition()?;
    assert!(tr.switched_immediately);
    assert!(
        auth.get_google_tasks_config().is_enabled,
        "Google Tasks auto-enable must persist into Google's target vault instead of being orphaned in Local"
    );

    g_stop.store(true, Ordering::SeqCst);
    let _ = std::net::TcpStream::connect(g_addr);
    let _ = g_srv.join();
    Ok(())
}

#[test]
fn android_updater_bridge_rejects_invalid_repo_version_and_untrusted_urls() -> TestResult {
    use crate::updater_bridge::{
        MobileApkDownloadInputDto, check_android_github_update, download_and_verify_android_apk,
    };

    assert!(
        check_android_github_update(
            "invalid-slug".to_string(),
            "2.1.1".to_string(),
            "arm64-v8a".to_string()
        )
        .is_err()
    );
    assert!(
        check_android_github_update(
            "hoagio107/NotoTasks".to_string(),
            "not-a-semver".to_string(),
            "arm64-v8a".to_string()
        )
        .is_err()
    );

    let tmp = tempdir()?;
    let untrusted = download_and_verify_android_apk(MobileApkDownloadInputDto {
        tag_name: "v2.2.0".to_string(),
        version: "2.2.0".to_string(),
        html_url: "https://github.com/hoagio107/NotoTasks/releases/tag/v2.2.0".to_string(),
        asset_name: "NotoTasks-Android-v2.2.0-arm64-v8a.apk".to_string(),
        asset_download_url: "https://evil.example.com/payload.apk".to_string(),
        asset_size_bytes: 1024,
        checksums_url:
            "https://github.com/hoagio107/NotoTasks/releases/download/v2.2.0/SHA256SUMS.txt"
                .to_string(),
        current_version: "2.1.1".to_string(),
        dest_dir: tmp.path().to_string_lossy().to_string(),
    });
    assert!(untrusted.is_err());
    Ok(())
}
