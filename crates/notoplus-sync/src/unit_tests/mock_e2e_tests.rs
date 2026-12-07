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
    drive_manifest_json: Option<String>,
    concurrent_write_target: std::path::PathBuf,
    concurrent_edit_injected: bool,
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
        drive_manifest_json: None,
        concurrent_write_target,
        concurrent_edit_injected: false,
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
        if body.contains("\"schemaVersion\"") || body.contains("notoplus_data.json") {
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
        return (
            "200 OK",
            serde_json::json!({
                "files": [{ "id": "drive-data-id", "name": DRIVE_DATA_FILE_NAME }]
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
    std::fs::write(vault_dir.join("Workspace/hello.md"), "# Hello Note\nBody")?;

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
    assert_eq!(report.vault_files_synced, 1);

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
    assert!(drive.find_file("notoplus_data.json").await?.is_none());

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

#[derive(Default)]
struct VaultDriveMock {
    files_by_id: HashMap<String, (String, String)>,
    next_id: usize,
}

fn spawn_vault_drive_mock() -> std::io::Result<(String, Arc<Mutex<VaultDriveMock>>)> {
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    std_listener.set_nonblocking(true)?;
    let addr = std_listener.local_addr()?;
    let listener = TcpListener::from_std(std_listener)?;
    let state = Arc::new(Mutex::new(VaultDriveMock::default()));
    let cloned = Arc::clone(&state);

    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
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
                    .find_map(|l| {
                        let (k, v) = l.split_once(':')?;
                        k.eq_ignore_ascii_case("content-length")
                            .then(|| v.trim().parse::<usize>().ok())
                            .flatten()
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
                let (status, resp_body) = handle_vault_drive_req(&st, &head, &body);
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

fn handle_vault_drive_req(
    state: &Arc<Mutex<VaultDriveMock>>,
    head: &str,
    body: &str,
) -> (&'static str, String) {
    let first = head.lines().next().unwrap_or("");
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path_and_q = parts.next().unwrap_or("/");
    let mut g = state.lock();

    if method == "GET" && path_and_q.contains("alt=media") {
        let id_part = path_and_q
            .trim_start_matches("/drive/v3/files/")
            .split('?')
            .next()
            .unwrap_or("");
        if let Some((_, content)) = g.files_by_id.get(id_part) {
            return ("200 OK", content.clone());
        }
        return ("404 Not Found", "{}".to_string());
    }
    if method == "GET" && path_and_q.starts_with("/drive/v3/files") {
        let matched: Vec<_> = g
            .files_by_id
            .iter()
            .filter(|(_, (name, _))| {
                path_and_q.contains(name.as_str()) || url_contains_decoded_name(path_and_q, name)
            })
            .map(|(id, (name, _))| serde_json::json!({ "id": id, "name": name }))
            .collect();
        return (
            "200 OK",
            serde_json::json!({ "files": matched }).to_string(),
        );
    }
    if method == "POST" && path_and_q.starts_with("/upload/drive/v3/files") {
        let meta = extract_json_part(body, "\"name\"").unwrap_or_default();
        let name = serde_json::from_str::<serde_json::Value>(&meta)
            .ok()
            .and_then(|v| v.get("name").and_then(|n| n.as_str()).map(str::to_string))
            .unwrap_or_else(|| "unnamed".to_string());
        let payload = body
            .split("\r\n\r\n")
            .nth(2)
            .and_then(|chunk| chunk.split("\r\n--notoplus_boundary_").next())
            .unwrap_or(body)
            .to_string();
        g.next_id += 1;
        let id = format!("vd-{}", g.next_id);
        g.files_by_id.insert(id.clone(), (name, payload));
        return ("200 OK", serde_json::json!({ "id": id }).to_string());
    }
    if method == "PATCH" && path_and_q.starts_with("/upload/drive/v3/files/") {
        let id_part = path_and_q
            .trim_start_matches("/upload/drive/v3/files/")
            .split('?')
            .next()
            .unwrap_or("")
            .to_string();
        if let Some((name, _)) = g.files_by_id.get(&id_part).cloned() {
            g.files_by_id
                .insert(id_part.clone(), (name, body.to_string()));
            drop(g);
            return ("200 OK", serde_json::json!({ "id": id_part }).to_string());
        }
    }
    drop(g);
    ("404 Not Found", "{}".to_string())
}

fn url_contains_decoded_name(path_and_q: &str, name: &str) -> bool {
    url::Url::parse(&format!("http://localhost{path_and_q}"))
        .is_ok_and(|u| u.query_pairs().any(|(_, v)| v.contains(name)))
}

#[tokio::test]
async fn vault_delta_sync_uploads_downloads_and_creates_conflict_copy() -> TestResult {
    let tmp = tempdir()?;
    let vault_dir = tmp.path().join("Vault");
    notoplus_storage::ensure_vault_structure(&vault_dir)?;
    let (origin, server_state) = spawn_vault_drive_mock()?;

    let drive = crate::DriveClient::new(
        crate::DriveEndpoints::from_mock_origin(&origin),
        Arc::new(StaticTokenSource("tok")),
    )?;

    let created = notoplus_storage::create_markdown_note(
        &vault_dir,
        Some("Work"),
        "Kế hoạch Vault",
        "Nội dung ban đầu v1",
    )?;
    let diary = notoplus_domain::models::DiaryEntry {
        id: "d-2026".to_string(),
        title: "Nhật ký".to_string(),
        body_markdown: "Nhật ký v1".to_string(),
        created_at: 1000,
        updated_at: 1000,
        ..Default::default()
    };
    notoplus_storage::save_diary_entry_atomic(&vault_dir, &diary)?;

    let pass1 = crate::sync_vault_markdown_files(&vault_dir, &drive, 10_000).await?;
    assert_eq!(pass1.uploaded_count, 2);
    assert!(pass1.conflicts.is_empty());

    // Immediate second sync is a delta no-op.
    let pass2 = crate::sync_vault_markdown_files(&vault_dir, &drive, 11_000).await?;
    assert_eq!(pass2.uploaded_count, 0);
    assert_eq!(pass2.downloaded_count, 0);

    // Concurrent remote + local edit on the Workspace note creates a non-destructive conflict copy.
    notoplus_storage::update_markdown_note_content(
        &vault_dir,
        &created.meta.rel_path,
        "Kế hoạch Vault",
        "Nội dung LOCAL thắng giữ nguyên",
    )?;
    let remote_text =
        "---\nid: conflict-remote\ntitle: Kế hoạch Vault\n---\nNội dung REMOTE bản sao xung đột\n";
    let remote_sha = crate::sha256_hex(remote_text.as_bytes());
    {
        let mut g = server_state.lock();
        let note_file_id = g
            .files_by_id
            .iter()
            .find(|(_, (name, _))| name.starts_with("notoplus_md_"))
            .map(|(id, _)| id.clone())
            .unwrap_or_default();
        if let Some((name, _)) = g.files_by_id.get(&note_file_id).cloned() {
            g.files_by_id
                .insert(note_file_id.clone(), (name, remote_text.to_string()));
        }
        let manifest_id = g
            .files_by_id
            .iter()
            .find(|(_, (name, _))| name == DRIVE_VAULT_MANIFEST_NAME)
            .map(|(id, _)| id.clone())
            .unwrap_or_default();
        if let Some((name, manifest_raw)) = g.files_by_id.get(&manifest_id).cloned()
            && let Ok(mut manifest) =
                serde_json::from_str::<crate::DriveVaultManifest>(&manifest_raw)
        {
            for item in &mut manifest.notes {
                if item.rel_path == created.meta.rel_path {
                    item.sha256 = Some(remote_sha.clone());
                    item.drive_file_id = Some(note_file_id.clone());
                }
            }
            if let Ok(updated_json) = serde_json::to_string(&manifest) {
                g.files_by_id.insert(manifest_id, (name, updated_json));
            }
        }
    }

    let pass3 = crate::sync_vault_markdown_files(&vault_dir, &drive, 999_999).await?;
    assert_eq!(pass3.conflicts.len(), 1);
    let local_after =
        std::fs::read_to_string(vault_dir.join("Workspace").join(&created.meta.rel_path))?;
    assert!(local_after.contains("Nội dung LOCAL thắng giữ nguyên"));
    let conflict_full = vault_dir.join("Workspace").join(&pass3.conflicts[0]);
    assert!(conflict_full.is_file());
    assert!(std::fs::read_to_string(conflict_full)?.contains("REMOTE bản sao xung đột"));
    Ok(())
}

#[tokio::test]
async fn vault_delta_sync_honors_local_delete_and_protects_first_sync_conflict() -> TestResult {
    let tmp = tempdir()?;
    let vault_dir = tmp.path().join("Vault");
    notoplus_storage::ensure_vault_structure(&vault_dir)?;
    let (origin, _server_state) = spawn_vault_drive_mock()?;

    let drive = crate::DriveClient::new(
        crate::DriveEndpoints::from_mock_origin(&origin),
        Arc::new(StaticTokenSource("tok")),
    )?;

    let created = notoplus_storage::create_markdown_note(
        &vault_dir,
        None,
        "Delete Test Note",
        "Initial body",
    )?;
    let pass1 = crate::sync_vault_markdown_files(&vault_dir, &drive, 1_000).await?;
    assert_eq!(pass1.uploaded_count, 1);

    // Permanently delete locally; next sync must NOT resurrect and must trash orphaned remote file.
    notoplus_storage::delete_markdown_note_permanently(&vault_dir, &created.meta.rel_path)?;
    let pass2 = crate::sync_vault_markdown_files(&vault_dir, &drive, 2_000).await?;
    assert_eq!(pass2.downloaded_count, 0);
    assert_eq!(pass2.trashed_remote_count, 1);
    assert!(
        !vault_dir
            .join("Workspace")
            .join(&created.meta.rel_path)
            .exists()
    );
    assert!(drive.trash_file("vd-nonexistent-404").await.is_ok());

    // Simulate a second PC with no local vault_sync_state.json syncing against an existing remote file.
    let shared = notoplus_storage::create_markdown_note(
        &vault_dir,
        None,
        "Shared Conflict",
        "Remote version text",
    )?;
    let _ = crate::sync_vault_markdown_files(&vault_dir, &drive, 3_000).await?;
    std::fs::remove_file(vault_dir.join(".localnote").join("vault_sync_state.json"))?;
    notoplus_storage::update_markdown_note_content(
        &vault_dir,
        &shared.meta.rel_path,
        "Shared Conflict",
        "Second PC local version",
    )?;

    let pass3 = crate::sync_vault_markdown_files(&vault_dir, &drive, 4_000).await?;
    assert_eq!(pass3.conflicts.len(), 1);
    let conflict_copy = vault_dir.join("Workspace").join(&pass3.conflicts[0]);
    assert!(std::fs::read_to_string(conflict_copy)?.contains("Remote version text"));
    Ok(())
}
