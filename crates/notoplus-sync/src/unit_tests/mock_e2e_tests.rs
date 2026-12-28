use crate::SyncError;
use crate::drive_client::{DRIVE_DATA_FILE_NAME, DRIVE_VAULT_MANIFEST_NAME};
use crate::google_tasks_client::{GoogleTaskListResource, GoogleTaskResource};
use crate::google_tasks_sync::{
    GoogleTaskListMapping, GoogleTaskTargetType, GoogleTasksSyncConfig,
    save_google_tasks_sync_config,
};
use crate::manual_sync::{ManualSyncEndpoints, ManualSyncParams, run_manual_sync_async};
use crate::state::{DirtyTracker, SyncSingleFlight};
use chrono::Utc;
use notoplus_auth::{
    AuthSessionManager, GoogleOAuthClientConfig, GoogleUserInfo, StoredOAuthTokens,
};
use notoplus_domain::models::{LocaleMode, TaskRecord, TasksFileSnapshot, ThemeMode};
use notoplus_platform::{CredentialStore, PlatformResult};
use notoplus_storage::{load_tasks_snapshot, resolve_workspace_from_root, save_tasks_snapshot};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;
use tempfile::tempdir;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpListener;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Default)]
struct MemoryCredStore {
    entries: Mutex<HashMap<String, String>>,
}

impl CredentialStore for MemoryCredStore {
    fn save_secret(&self, service: &str, account: &str, secret: &str) -> PlatformResult<()> {
        self.entries
            .lock()
            .insert(format!("{service}:{account}"), secret.to_string());
        Ok(())
    }

    fn load_secret(&self, service: &str, account: &str) -> PlatformResult<Option<String>> {
        Ok(self
            .entries
            .lock()
            .get(&format!("{service}:{account}"))
            .cloned())
    }

    fn delete_secret(&self, service: &str, account: &str) -> PlatformResult<()> {
        self.entries.lock().remove(&format!("{service}:{account}"));
        Ok(())
    }
}

struct MockGoogleServerState {
    valid_token: String,
    refresh_count: usize,
    next_pushed_id: usize,
    drive_data_json: Option<String>,
    drive_data_version: u64,
    drive_manifest_json: Option<String>,
    concurrent_write_target: std::path::PathBuf,
    concurrent_edit_injected: bool,
    drive_find_calls: usize,
    concurrent_remote_drive_inject: Option<(usize, String)>,
}

fn spawn_mock_google_server(
    concurrent_write_target: std::path::PathBuf,
) -> std::io::Result<(String, Arc<Mutex<MockGoogleServerState>>)> {
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    std_listener.set_nonblocking(true)?;
    let addr = std_listener.local_addr()?;
    let listener = TcpListener::from_std(std_listener)?;
    let state = Arc::new(Mutex::new(MockGoogleServerState {
        valid_token: "fresh-token-2".to_string(),
        refresh_count: 0,
        next_pushed_id: 0,
        drive_data_json: None,
        drive_data_version: 1,
        drive_manifest_json: None,
        concurrent_write_target,
        concurrent_edit_injected: false,
        drive_find_calls: 0,
        concurrent_remote_drive_inject: None,
    }));
    let cloned = Arc::clone(&state);

    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                break;
            };
            let st = Arc::clone(&cloned);
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut tmp = [0_u8; 4096];
                let header_end = loop {
                    let Ok(n) = socket.read(&mut tmp).await else {
                        return;
                    };
                    if n == 0 {
                        return;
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
                        if k.eq_ignore_ascii_case("content-length") {
                            v.trim().parse::<usize>().ok()
                        } else {
                            None
                        }
                    })
                    .unwrap_or(0);
                while buf.len() < header_end + content_len {
                    let Ok(n) = socket.read(&mut tmp).await else {
                        return;
                    };
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&tmp[..n]);
                }
                let body = String::from_utf8_lossy(
                    &buf[header_end..(header_end + content_len).min(buf.len())],
                )
                .to_string();
                let (status, resp_body) = handle_mock_request(&st, &head, &body);
                let reply = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp_body}",
                    resp_body.len()
                );
                let _ = socket.write_all(reply.as_bytes()).await;
            });
        }
    });

    Ok((format!("http://{addr}"), state))
}

fn handle_mock_request(
    state: &Arc<Mutex<MockGoogleServerState>>,
    head: &str,
    body: &str,
) -> (&'static str, String) {
    let first_line = head.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path_and_q = parts.next().unwrap_or("/");

    if method == "POST" && path_and_q == "/token" {
        let token = {
            let mut g = state.lock();
            g.refresh_count += 1;
            g.valid_token.clone()
        };
        let payload = serde_json::json!({
            "access_token": token,
            "expires_in": 3600,
            "token_type": "Bearer"
        });
        return ("200 OK", payload.to_string());
    }

    let auth_ok = head.lines().any(|l| {
        l.to_ascii_lowercase().starts_with("authorization:")
            && l.contains(&format!("Bearer {}", state.lock().valid_token))
    });
    if !auth_ok {
        return (
            "401 Unauthorized",
            r#"{"error":"invalid_token"}"#.to_string(),
        );
    }

    if path_and_q.starts_with("/drive/v3/files") && method == "GET" {
        return handle_drive_get(state, path_and_q);
    }
    if path_and_q.starts_with("/upload/drive/v3/files") {
        let mut g = state.lock();
        if body.contains("\"schemaVersion\"") || body.contains(DRIVE_DATA_FILE_NAME) {
            let extracted = extract_json_part(body, "\"tasks\"");
            g.drive_data_json = Some(extracted.unwrap_or_else(|| body.to_string()));
        } else {
            g.drive_manifest_json = Some(body.to_string());
        }
        drop(g);
        return ("200 OK", r#"{"id":"file-1"}"#.to_string());
    }
    if path_and_q.starts_with("/tasks/v1/lists/gt-list-1/tasks") {
        if method == "GET" {
            let item = GoogleTaskResource {
                id: "gt-remote-1".to_string(),
                title: "Remote Google Task".to_string(),
                status: "needsAction".to_string(),
                updated: Some("2026-11-24T10:00:00.000Z".to_string()),
                ..GoogleTaskResource::default()
            };
            return ("200 OK", serde_json::json!({ "items": [item] }).to_string());
        }
        if method == "POST" || method == "PATCH" {
            let assigned_num = {
                let mut g = state.lock();
                g.next_pushed_id += 1;
                g.next_pushed_id
            };
            let assigned_id = format!("gt-pushed-{assigned_num}");
            let title = serde_json::from_str::<serde_json::Value>(body)
                .ok()
                .and_then(|v| v.get("title").and_then(|t| t.as_str()).map(str::to_string))
                .unwrap_or_else(|| "Pushed".to_string());
            let item = GoogleTaskResource {
                id: assigned_id,
                title,
                status: "needsAction".to_string(),
                updated: Some("2026-11-24T10:01:00.000Z".to_string()),
                ..GoogleTaskResource::default()
            };
            return ("200 OK", serde_json::to_string(&item).unwrap_or_default());
        }
    }
    if path_and_q.starts_with("/tasks/v1/users/@me/lists") && method == "GET" {
        let list = GoogleTaskListResource {
            id: "gt-list-1".to_string(),
            title: "My Tasks".to_string(),
            updated: None,
            etag: None,
        };
        return ("200 OK", serde_json::json!({ "items": [list] }).to_string());
    }
    ("404 Not Found", "{}".to_string())
}

fn handle_drive_get(
    state: &Arc<Mutex<MockGoogleServerState>>,
    path_and_q: &str,
) -> (&'static str, String) {
    let (inject_target, cached_data, has_data, has_manifest) = {
        let mut g = state.lock();
        let target = if path_and_q.contains("alt=media") && !g.concurrent_edit_injected {
            g.concurrent_edit_injected = true;
            Some(g.concurrent_write_target.clone())
        } else {
            None
        };
        (
            target,
            g.drive_data_json.clone(),
            g.drive_data_json.is_some(),
            g.drive_manifest_json.is_some(),
        )
    };
    if let Some(target_path) = inject_target
        && let Ok(mut disk) = load_tasks_snapshot(&target_path)
    {
        disk.tasks.push(TaskRecord {
            id: "widget-concurrent-task".to_string(),
            title: "Created by Widget mid-sync".to_string(),
            updated_at: Utc::now().timestamp_millis(),
            created_at: Utc::now().timestamp_millis(),
            ..TaskRecord::default()
        });
        let _ = save_tasks_snapshot(&target_path, &disk);
    }
    if path_and_q.contains("alt=media") {
        return ("200 OK", cached_data.unwrap_or_else(|| "{}".to_string()));
    }
    if path_and_q.contains(DRIVE_DATA_FILE_NAME) && has_data {
        let ver = {
            let mut g = state.lock();
            g.drive_find_calls += 1;
            if let Some((trigger_n, next_json)) = g.concurrent_remote_drive_inject.clone()
                && g.drive_find_calls == trigger_n
            {
                g.concurrent_remote_drive_inject = None;
                g.drive_data_json = Some(next_json);
                g.drive_data_version += 1;
            }
            g.drive_data_version
        };
        return (
            "200 OK",
            serde_json::json!({
                "files": [{
                    "id": "drive-data-id",
                    "name": DRIVE_DATA_FILE_NAME,
                    "version": ver.to_string()
                }]
            })
            .to_string(),
        );
    }
    if path_and_q.contains(DRIVE_VAULT_MANIFEST_NAME) && has_manifest {
        return (
            "200 OK",
            serde_json::json!({
                "files": [{ "id": "drive-manifest-id", "name": DRIVE_VAULT_MANIFEST_NAME }]
            })
            .to_string(),
        );
    }
    ("200 OK", r#"{"files":[]}"#.to_string())
}

fn extract_json_part(multipart_or_json: &str, marker: &str) -> Option<String> {
    if !multipart_or_json.contains("--notoplus_boundary_") {
        return Some(multipart_or_json.to_string());
    }
    multipart_or_json
        .split("\r\n\r\n")
        .find(|chunk| chunk.contains(marker))
        .map(|chunk| {
            chunk
                .split("\r\n--notoplus_boundary_")
                .next()
                .unwrap_or(chunk)
                .to_string()
        })
}

struct MockSyncFixture {
    vault_dir: std::path::PathBuf,
    widget_dir: std::path::PathBuf,
    tasks_path: std::path::PathBuf,
    auth: Arc<AuthSessionManager>,
}

fn seed_vault_and_auth(
    root: &std::path::Path,
) -> Result<MockSyncFixture, Box<dyn std::error::Error>> {
    let app_dir = root.join("app");
    let widget_dir = root.join("widget");
    let vault_dir = root.join("vault");
    notoplus_storage::ensure_vault_structure(&vault_dir)?;

    let tasks_path = vault_dir.join("task").join("tasks.json");
    save_tasks_snapshot(
        &tasks_path,
        &TasksFileSnapshot {
            schema_version: 2,
            updated_at: 100_000,
            tasks: vec![TaskRecord {
                id: "local-1".to_string(),
                title: "Local Desktop Task".to_string(),
                updated_at: 100_000,
                created_at: 99_000,
                ..TaskRecord::default()
            }],
            ..TasksFileSnapshot::default()
        },
    )?;

    save_google_tasks_sync_config(
        &vault_dir,
        &GoogleTasksSyncConfig {
            is_enabled: true,
            last_synced_at: None,
            mappings: vec![GoogleTaskListMapping {
                google_task_list_id: "gt-list-1".to_string(),
                google_task_list_title: "My Tasks".to_string(),
                is_enabled: true,
                target_type: GoogleTaskTargetType::Inbox,
                project_id: None,
                last_synced_at: None,
            }],
            links: HashMap::new(),
        },
    )?;

    let cred = Arc::new(MemoryCredStore::default());
    let auth = Arc::new(AuthSessionManager::with_paths(
        app_dir,
        Some(widget_dir.clone()),
        cred,
    ));
    auth.complete_login(
        &GoogleUserInfo {
            sub: "sub-123".to_string(),
            email: "user@example.com".to_string(),
            name: "Tester".to_string(),
            picture_url: None,
        },
        &StoredOAuthTokens {
            access_token: "stale-unexpired-token".to_string(),
            refresh_token: Some("refresh-xyz".to_string()),
            expires_at_ms: Utc::now().timestamp_millis() + 3_600_000,
        },
        Some(&vault_dir),
        ThemeMode::Dark,
        LocaleMode::Vi,
    )?;

    Ok(MockSyncFixture {
        vault_dir,
        widget_dir,
        tasks_path,
        auth,
    })
}

#[tokio::test]
async fn manual_sync_refreshes_401_merges_remote_preserves_widget_edit_and_clears_dirty()
-> TestResult {
    let tmp = tempdir()?;
    let MockSyncFixture {
        vault_dir,
        widget_dir,
        tasks_path,
        auth,
    } = seed_vault_and_auth(tmp.path())?;

    let (origin, server_state) = spawn_mock_google_server(tasks_path.clone())?;
    {
        let mut g = server_state.lock();
        g.drive_data_json = Some(serde_json::to_string(&TasksFileSnapshot {
            schema_version: 2,
            updated_at: 200_000,
            tasks: vec![TaskRecord {
                id: "remote-drive-1".to_string(),
                title: "From Mobile Drive".to_string(),
                updated_at: 200_000,
                created_at: 199_000,
                ..TaskRecord::default()
            }],
            ..TasksFileSnapshot::default()
        })?);
    }

    let dirty = DirtyTracker::new();
    let _rev = dirty.mark_dirty();
    let flight = SyncSingleFlight::new();
    let guard = flight.try_acquire()?;
    let busy_err = flight.try_acquire();
    assert!(matches!(busy_err, Err(SyncError::SyncInProgress)));
    drop(guard);

    let endpoints = ManualSyncEndpoints::from_mock_origin(&origin);
    let cfg = GoogleOAuthClientConfig {
        client_id: "test-client-id.apps.googleusercontent.com".to_string(),
        client_secret: None,
    };
    let report = run_manual_sync_async(ManualSyncParams {
        vault_dir: &vault_dir,
        auth_manager: Arc::clone(&auth),
        client_cfg: &cfg,
        endpoints: &endpoints,
        dirty_tracker: &dirty,
        single_flight: &flight,
        widget_root_override: Some(&widget_dir),
        theme: ThemeMode::Dark,
        locale: LocaleMode::Vi,
        now_ms: Some(1_764_000_050_000),
        force_full_google_tasks_sync: false,
    })
    .await?;

    assert_eq!(server_state.lock().refresh_count, 1);
    assert_eq!(dirty.pending_changes(), 0);
    assert_eq!(report.pulled_tasks, 1);
    assert!(report.pushed_tasks >= 2);
    assert!(report.google_tasks_pulled >= 1);

    let saved_after = load_tasks_snapshot(&tasks_path)?;
    assert!(saved_after.tasks.iter().any(|t| t.id == "local-1"));
    assert!(saved_after.tasks.iter().any(|t| t.id == "remote-drive-1"));
    assert!(
        saved_after
            .tasks
            .iter()
            .any(|t| t.id == "widget-concurrent-task")
    );
    assert!(
        saved_after
            .tasks
            .iter()
            .any(|t| t.title == "Remote Google Task")
    );

    let account = auth.active_account()?.ok_or("missing active account")?;
    assert_eq!(account.last_synced_at, Some(1_764_000_050_000));
    let widget_ws = resolve_workspace_from_root(&widget_dir);
    assert_eq!(widget_ws.tasks_path, tasks_path);
    Ok(())
}

struct StaticTokenSource(&'static str);

#[async_trait::async_trait]
impl crate::AccessTokenSource for StaticTokenSource {
    async fn access_token(&self, _force_refresh: bool) -> crate::SyncResult<String> {
        Ok(self.0.to_string())
    }
}

fn spawn_fixed_status_server(status: &'static str, body: &'static str) -> std::io::Result<String> {
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    std_listener.set_nonblocking(true)?;
    let addr = std_listener.local_addr()?;
    let listener = TcpListener::from_std(std_listener)?;
    tokio::spawn(async move {
        for _ in 0..3 {
            let Ok((mut socket, _)) = listener.accept().await else {
                break;
            };
            tokio::spawn(async move {
                let mut buf = [0_u8; 2048];
                let _ = socket.read(&mut buf).await;
                let reply = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(reply.as_bytes()).await;
            });
        }
    });
    Ok(format!("http://{addr}"))
}

#[tokio::test]
async fn delete_task_maps_403_scope_and_401_unauthorized_cleanly() -> TestResult {
    use crate::{GoogleTasksApi as _, GoogleTasksEndpoints, GoogleTasksHttpClient};

    let scope_origin = spawn_fixed_status_server(
        "403 Forbidden",
        r#"{"error":{"status":"PERMISSION_DENIED","message":"Insufficient Permission scope"}}"#,
    )?;
    let client_403 = GoogleTasksHttpClient::new(
        GoogleTasksEndpoints::from_mock_origin(&scope_origin),
        Arc::new(StaticTokenSource("tok")),
    )?;
    let err_403 = client_403.delete_task("list/1", "task?2").await;
    assert!(matches!(err_403, Err(SyncError::GoogleTasksScopeRequired)));

    let unauth_origin =
        spawn_fixed_status_server("401 Unauthorized", r#"{"error":"invalid_token"}"#)?;
    let client_401 = GoogleTasksHttpClient::new(
        GoogleTasksEndpoints::from_mock_origin(&unauth_origin),
        Arc::new(StaticTokenSource("tok")),
    )?;
    let err_401 = client_401.delete_task("list-1", "task-2").await;
    assert!(matches!(err_401, Err(SyncError::Unauthorized)));
    Ok(())
}

fn spawn_sequence_status_server(
    responses: Vec<(&'static str, &'static str)>,
) -> std::io::Result<String> {
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    std_listener.set_nonblocking(true)?;
    let addr = std_listener.local_addr()?;
    let listener = TcpListener::from_std(std_listener)?;
    let queue = Arc::new(Mutex::new(std::collections::VecDeque::from(responses)));
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let next = queue.lock().pop_front();
            let Some((status, body)) = next else {
                break;
            };
            tokio::spawn(async move {
                let mut buf = [0_u8; 2048];
                let _ = socket.read(&mut buf).await;
                let reply = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(reply.as_bytes()).await;
            });
        }
    });
    Ok(format!("http://{addr}"))
}

#[tokio::test]
async fn transient_429_and_503_retry_backoff_recovers_or_surfaces_limit() -> TestResult {
    use crate::{
        DriveClient, DriveEndpoints, GoogleTasksApi as _, GoogleTasksEndpoints,
        GoogleTasksHttpClient,
    };

    let recovery_origin = spawn_sequence_status_server(vec![
        (
            "429 Too Many Requests",
            r#"{"error":{"message":"rate limit"}}"#,
        ),
        (
            "503 Service Unavailable",
            r#"{"error":{"message":"backend busy"}}"#,
        ),
        ("200 OK", r#"{"files":[]}"#),
    ])?;
    let drive = DriveClient::new(
        DriveEndpoints::from_mock_origin(&recovery_origin),
        Arc::new(StaticTokenSource("tok")),
    )?
    .with_retry_delays([5, 10]);
    assert!(drive.find_file(DRIVE_DATA_FILE_NAME).await?.is_none());

    let exhausted_origin = spawn_sequence_status_server(vec![
        (
            "429 Too Many Requests",
            r#"{"error":{"message":"still limited"}}"#,
        ),
        (
            "429 Too Many Requests",
            r#"{"error":{"message":"still limited"}}"#,
        ),
        (
            "429 Too Many Requests",
            r#"{"error":{"message":"still limited"}}"#,
        ),
    ])?;
    let gtasks = GoogleTasksHttpClient::new(
        GoogleTasksEndpoints::from_mock_origin(&exhausted_origin),
        Arc::new(StaticTokenSource("tok")),
    )?
    .with_retry_delays([5, 10]);
    let res = gtasks.list_task_lists().await;
    assert!(matches!(
        res,
        Err(SyncError::HttpStatus { status: 429, .. })
    ));
    Ok(())
}

#[test]
fn http_retry_respects_and_caps_retry_after_header() {
    let mut headers = reqwest::header::HeaderMap::new();
    assert_eq!(crate::http_retry::parse_retry_after_ms(&headers, 400), 400);

    if let Ok(val) = reqwest::header::HeaderValue::from_str("2") {
        headers.insert(reqwest::header::RETRY_AFTER, val);
    }
    assert_eq!(
        crate::http_retry::parse_retry_after_ms(&headers, 400),
        2_000
    );

    if let Ok(val) = reqwest::header::HeaderValue::from_str("120") {
        headers.insert(reqwest::header::RETRY_AFTER, val);
    }
    assert_eq!(
        crate::http_retry::parse_retry_after_ms(&headers, 400),
        crate::http_retry::MAX_RETRY_AFTER_MS
    );
}

#[tokio::test]
async fn drive_sync_creates_rotating_backup_and_recovers_from_mid_sync_revision_conflict()
-> TestResult {
    let tmp = tempdir()?;
    let data_dir = tmp.path().join("NotoTasks");
    let vault_dir = data_dir.join("vaults/google_test");
    let widget_root = tmp.path().join("WidgetData");
    let tasks_path = vault_dir.join("task/tasks.json");

    let (origin, server_state) = spawn_mock_google_server(tmp.path().join("unused_concurrent"))?;
    let creds = Arc::new(MemoryCredStore::default());
    let auth = Arc::new(AuthSessionManager::with_paths(
        data_dir,
        Some(widget_root.clone()),
        Arc::clone(&creds) as Arc<dyn CredentialStore>,
    ));
    auth.complete_login(
        &GoogleUserInfo {
            sub: "sub-cas".to_string(),
            email: "cas@example.com".to_string(),
            name: "CAS Tester".to_string(),
            picture_url: None,
        },
        &StoredOAuthTokens {
            access_token: "fresh-token-2".to_string(),
            refresh_token: Some("ref-1".to_string()),
            expires_at_ms: Utc::now().timestamp_millis() + 3_600_000,
        },
        Some(&vault_dir),
        ThemeMode::Dark,
        LocaleMode::Vi,
    )?;

    // Seed initial remote Drive v1 (t-init) and local offline task (t-local).
    let remote_v1 = TasksFileSnapshot {
        schema_version: 2,
        updated_at: 1000,
        tasks: vec![TaskRecord {
            id: "t-init".to_string(),
            title: "Initial Drive task".to_string(),
            created_at: 1000,
            updated_at: 1000,
            ..TaskRecord::default()
        }],
        ..TasksFileSnapshot::default()
    };
    let remote_v2_device_b = TasksFileSnapshot {
        schema_version: 2,
        updated_at: 2500,
        tasks: vec![
            remote_v1.tasks[0].clone(),
            TaskRecord {
                id: "t-device-b".to_string(),
                title: "Pushed concurrently by Device B".to_string(),
                created_at: 2500,
                updated_at: 2500,
                ..TaskRecord::default()
            },
        ],
        ..TasksFileSnapshot::default()
    };
    {
        let mut g = server_state.lock();
        g.drive_data_json = Some(serde_json::to_string(&remote_v1)?);
        g.concurrent_remote_drive_inject = Some((2, serde_json::to_string(&remote_v2_device_b)?));
    }

    save_tasks_snapshot(
        &tasks_path,
        &TasksFileSnapshot {
            schema_version: 2,
            updated_at: 2000,
            tasks: vec![TaskRecord {
                id: "t-local".to_string(),
                title: "Local offline task".to_string(),
                created_at: 2000,
                updated_at: 2000,
                ..TaskRecord::default()
            }],
            ..TasksFileSnapshot::default()
        },
    )?;

    let dirty = DirtyTracker::new();
    let flight = SyncSingleFlight::new();
    let endpoints = ManualSyncEndpoints::from_mock_origin(&origin);
    let cfg = GoogleOAuthClientConfig {
        client_id: "cid-cas".to_string(),
        client_secret: None,
    };
    let _rep = run_manual_sync_async(ManualSyncParams {
        vault_dir: &vault_dir,
        auth_manager: Arc::clone(&auth),
        client_cfg: &cfg,
        endpoints: &endpoints,
        dirty_tracker: &dirty,
        single_flight: &flight,
        widget_root_override: Some(&widget_root),
        theme: ThemeMode::Dark,
        locale: LocaleMode::Vi,
        now_ms: Some(3000),
        force_full_google_tasks_sync: false,
    })
    .await?;

    let final_local = load_tasks_snapshot(&tasks_path)?;
    assert_eq!(final_local.tasks.len(), 3);
    assert!(final_local.tasks.iter().any(|t| t.id == "t-init"));
    assert!(final_local.tasks.iter().any(|t| t.id == "t-local"));
    assert!(final_local.tasks.iter().any(|t| t.id == "t-device-b"));

    // Assert the UPLOADED remote Drive snapshot also carries all 3 tasks (no theater!).
    let remote_raw = server_state
        .lock()
        .drive_data_json
        .clone()
        .ok_or("Expected uploaded Drive JSON")?;
    let remote_snap: TasksFileSnapshot = serde_json::from_str(&remote_raw)?;
    assert_eq!(remote_snap.tasks.len(), 3);
    assert!(remote_snap.tasks.iter().any(|t| t.id == "t-device-b"));

    let backup_count = std::fs::read_dir(vault_dir.join(".localnote/backups"))?
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_str()
                .is_some_and(|n| n.starts_with("tasks_"))
        })
        .count();
    assert!(backup_count >= 1, "Pre-sync Drive backup must exist");
    Ok(())
}
