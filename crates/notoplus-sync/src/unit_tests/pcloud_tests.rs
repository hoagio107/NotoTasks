use crate::pcloud_client::PCloudClient;
use crate::pcloud_tasks_sync::{
    sync_tasks_via_pcloud_and_gtasks, sync_tasks_via_pcloud_and_gtasks_cached,
};
use crate::state::{DirtyTracker, SyncRemoteCache, SyncSingleFlight, tasks_file_stamp};
use notoplus_domain::models::{TaskRecord, TasksFileSnapshot};
use notoplus_storage::{ensure_vault_structure, load_tasks_snapshot, save_tasks_snapshot};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;
use tempfile::tempdir;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpListener;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct MockPCloudFile {
    file_id: u64,
    folder_id: u64,
    name: String,
    bytes: Vec<u8>,
    hash: u64,
}

struct MockPCloudState {
    host_addr: String,
    next_id: u64,
    folders: HashMap<(u64, String), u64>,
    files: HashMap<u64, MockPCloudFile>,
    createfolder_calls: usize,
    list_calls: usize,
    getfilelink_calls: usize,
    download_calls: usize,
    upload_calls: usize,
    concurrent_inject_on_list_call: Option<(usize, Vec<u8>)>,
}

impl MockPCloudState {
    fn new(host_addr: String) -> Self {
        Self {
            host_addr,
            next_id: 100,
            folders: HashMap::new(),
            files: HashMap::new(),
            createfolder_calls: 0,
            list_calls: 0,
            getfilelink_calls: 0,
            download_calls: 0,
            upload_calls: 0,
            concurrent_inject_on_list_call: None,
        }
    }

    fn alloc_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }
}

fn spawn_mock_pcloud_server() -> std::io::Result<(String, Arc<Mutex<MockPCloudState>>)> {
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    std_listener.set_nonblocking(true)?;
    let addr = std_listener.local_addr()?.to_string();
    let listener = TcpListener::from_std(std_listener)?;
    let state = Arc::new(Mutex::new(MockPCloudState::new(addr.clone())));
    let shared = Arc::clone(&state);

    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let st = Arc::clone(&shared);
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
                let body = &buf[header_end..(header_end + content_len).min(buf.len())];
                let (status, content_type, resp_bytes) = handle_pcloud_req(&st, &head, body);
                let header = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    resp_bytes.len()
                );
                let _ = socket.write_all(header.as_bytes()).await;
                let _ = socket.write_all(&resp_bytes).await;
            });
        }
    });

    Ok((format!("http://{addr}"), state))
}

fn parse_query_map(path_and_q: &str) -> (String, HashMap<String, String>) {
    if let Ok(u) = url::Url::parse(&format!("http://localhost{path_and_q}")) {
        let map = u.query_pairs().into_owned().collect();
        (u.path().to_string(), map)
    } else {
        (path_and_q.to_string(), HashMap::new())
    }
}

fn parse_multipart_file(body: &[u8]) -> (String, Vec<u8>) {
    let Some(hdr_end) = body.windows(4).position(|w| w == b"\r\n\r\n") else {
        return ("file.bin".to_string(), body.to_vec());
    };
    let hdr = String::from_utf8_lossy(&body[..hdr_end]);
    let fname = hdr
        .split("filename=\"")
        .nth(1)
        .and_then(|s| s.split('"').next())
        .unwrap_or("file.bin")
        .to_string();
    let payload_start = hdr_end + 4;
    let payload_slice = &body[payload_start..];
    let payload_end = payload_slice
        .windows(18)
        .position(|w| w == b"\r\n--notoplus_pclou")
        .unwrap_or(payload_slice.len());
    (fname, payload_slice[..payload_end].to_vec())
}

fn handle_pcloud_upload(
    g: &mut MockPCloudState,
    folder_id: u64,
    body: &[u8],
) -> (&'static str, &'static str, Vec<u8>) {
    let (name, bytes) = parse_multipart_file(body);
    let existing_id = g
        .files
        .values()
        .find(|f| f.folder_id == folder_id && f.name == name)
        .map(|f| f.file_id);
    let file_id = existing_id.unwrap_or_else(|| g.alloc_id());
    let next_hash = g.alloc_id();
    let size = bytes.len();
    g.upload_calls += 1;
    g.files.insert(
        file_id,
        MockPCloudFile {
            file_id,
            folder_id,
            name: name.clone(),
            bytes,
            hash: next_hash,
        },
    );
    let json = serde_json::json!({
        "result": 0,
        "metadata": [{ "fileid": file_id, "name": name, "isfolder": false, "size": size, "hash": next_hash }]
    })
    .to_string();
    ("200 OK", "application/json", json.into_bytes())
}

fn handle_pcloud_list_folder(
    g: &mut MockPCloudState,
    fid: u64,
) -> (&'static str, &'static str, Vec<u8>) {
    g.list_calls += 1;
    if let Some((trigger_n, injected_bytes)) = g.concurrent_inject_on_list_call.clone()
        && g.list_calls == trigger_n
    {
        g.concurrent_inject_on_list_call = None;
        let bumped_hash = g.alloc_id();
        if let Some(f) = g
            .files
            .values_mut()
            .find(|f| f.folder_id == fid && f.name == "nototasks_data.json")
        {
            f.bytes = injected_bytes;
            f.hash = bumped_hash;
        }
    }
    let contents: Vec<_> = g
        .files
        .values()
        .filter(|f| f.folder_id == fid)
        .map(|f| {
            serde_json::json!({
                "fileid": f.file_id,
                "name": f.name,
                "isfolder": false,
                "size": f.bytes.len(),
                "hash": f.hash
            })
        })
        .collect();
    let json = serde_json::json!({
        "result": 0,
        "metadata": { "folderid": fid, "contents": contents }
    })
    .to_string();
    ("200 OK", "application/json", json.into_bytes())
}

fn handle_pcloud_req(
    state: &Arc<Mutex<MockPCloudState>>,
    head: &str,
    body: &[u8],
) -> (&'static str, &'static str, Vec<u8>) {
    let first = head.lines().next().unwrap_or("");
    let path_and_q = first.split_whitespace().nth(1).unwrap_or("/");
    let (path, q) = parse_query_map(path_and_q);

    if let Some(id_str) = path.strip_prefix("/dl/") {
        let fid = id_str.parse::<u64>().unwrap_or(0);
        let found = {
            let mut g = state.lock();
            g.download_calls += 1;
            g.files.get(&fid).map(|f| f.bytes.clone())
        };
        return found.map_or_else(
            || ("404 Not Found", "text/plain", b"not found".to_vec()),
            |bytes| ("200 OK", "application/octet-stream", bytes),
        );
    }

    let auth_ok = head.lines().any(|l| {
        l.to_ascii_lowercase().starts_with("authorization:") && l.contains("Bearer test-pc-token")
    });
    if !auth_ok {
        return (
            "401 Unauthorized",
            "application/json",
            br#"{"result":1000,"error":"Log in required."}"#.to_vec(),
        );
    }

    let mut g = state.lock();
    match path.as_str() {
        "/createfolderifnotexists" => {
            g.createfolder_calls += 1;
            let parent = q.get("folderid").and_then(|s| s.parse().ok()).unwrap_or(0);
            let name = q.get("name").cloned().unwrap_or_default();
            let fid = if let Some(&existing) = g.folders.get(&(parent, name.clone())) {
                existing
            } else {
                let id = g.alloc_id();
                g.folders.insert((parent, name.clone()), id);
                id
            };
            let json = serde_json::json!({
                "result": 0,
                "metadata": { "folderid": fid, "name": name, "isfolder": true }
            })
            .to_string();
            ("200 OK", "application/json", json.into_bytes())
        }
        "/listfolder" => {
            let fid = q.get("folderid").and_then(|s| s.parse().ok()).unwrap_or(0);
            handle_pcloud_list_folder(&mut g, fid)
        }
        "/uploadfile" => {
            let folder_id = q.get("folderid").and_then(|s| s.parse().ok()).unwrap_or(0);
            handle_pcloud_upload(&mut g, folder_id, body)
        }
        "/getfilelink" => {
            g.getfilelink_calls += 1;
            let file_id = q.get("fileid").and_then(|s| s.parse().ok()).unwrap_or(0);
            let host = g.host_addr.clone();
            if g.files.contains_key(&file_id) {
                let json = serde_json::json!({
                    "result": 0,
                    "hosts": [host],
                    "path": format!("/dl/{file_id}")
                })
                .to_string();
                ("200 OK", "application/json", json.into_bytes())
            } else {
                (
                    "200 OK",
                    "application/json",
                    br#"{"result":2009,"error":"File not found."}"#.to_vec(),
                )
            }
        }
        "/deletefile" => {
            let file_id = q.get("fileid").and_then(|s| s.parse().ok()).unwrap_or(0);
            g.files.remove(&file_id);
            drop(g);
            ("200 OK", "application/json", br#"{"result":0}"#.to_vec())
        }
        _ => {
            drop(g);
            (
                "404 Not Found",
                "application/json",
                br#"{"result":404}"#.to_vec(),
            )
        }
    }
}

#[tokio::test]
async fn pcloud_tasks_sync_reconciles_remote_and_pushes_merged_snapshot() -> TestResult {
    let tmp = tempdir()?;
    let vault_a = tmp.path().join("VaultA");
    let vault_b = tmp.path().join("VaultB");
    ensure_vault_structure(&vault_a)?;
    ensure_vault_structure(&vault_b)?;

    let (origin, _state) = spawn_mock_pcloud_server()?;
    let client = PCloudClient::new(&origin, "test-pc-token".to_string())?;
    let dirty = DirtyTracker::new();
    let flight = SyncSingleFlight::new();

    // Device A saves task-a and pushes to pCloud /tasks/notoplus_data.json
    save_tasks_snapshot(
        &vault_a.join("task/tasks.json"),
        &TasksFileSnapshot {
            schema_version: 2,
            updated_at: 1000,
            tasks: vec![TaskRecord {
                id: "task-a".to_string(),
                title: "From Desktop A".to_string(),
                created_at: 1000,
                updated_at: 1000,
                ..TaskRecord::default()
            }],
            ..TasksFileSnapshot::default()
        },
    )?;
    let _ = dirty.mark_dirty();
    let (snap_a, rep_a) = sync_tasks_via_pcloud_and_gtasks(
        &vault_a,
        Some(&client),
        None,
        &dirty,
        &flight,
        Some(2000),
        false,
    )
    .await?;
    assert_eq!(snap_a.tasks.len(), 1);
    assert_eq!(rep_a.pushed_tasks, 1);
    assert_eq!(dirty.pending_changes(), 0);

    // Device B has local task-b, pulls task-a from pCloud, merges both, and uploads back
    save_tasks_snapshot(
        &vault_b.join("task/tasks.json"),
        &TasksFileSnapshot {
            schema_version: 2,
            updated_at: 3000,
            tasks: vec![TaskRecord {
                id: "task-b".to_string(),
                title: "From Mobile B".to_string(),
                created_at: 3000,
                updated_at: 3000,
                ..TaskRecord::default()
            }],
            ..TasksFileSnapshot::default()
        },
    )?;
    let (snap_b, rep_b) = sync_tasks_via_pcloud_and_gtasks(
        &vault_b,
        Some(&client),
        None,
        &dirty,
        &flight,
        Some(4000),
        false,
    )
    .await?;
    assert_eq!(rep_b.pulled_tasks, 1);
    assert_eq!(snap_b.tasks.len(), 2);
    let disk_b = load_tasks_snapshot(&vault_b.join("task/tasks.json"))?;
    assert!(disk_b.tasks.iter().any(|t| t.id == "task-a"));
    assert!(disk_b.tasks.iter().any(|t| t.id == "task-b"));
    Ok(())
}

#[tokio::test]
async fn pcloud_tasks_sync_fails_closed_on_corrupt_local_tasks_json() -> TestResult {
    let dir = tempdir()?;
    let vault = dir.path().join("vault");
    ensure_vault_structure(&vault)?;
    let tasks_path = vault.join("task/tasks.json");
    std::fs::write(&tasks_path, b"{ invalid tasks json")?;

    let (origin, _state) = spawn_mock_pcloud_server()?;
    let client = PCloudClient::new(&origin, "test-pc-token".to_string())?;
    let dirty = DirtyTracker::new();
    let flight = SyncSingleFlight::new();

    let res = sync_tasks_via_pcloud_and_gtasks(
        &vault,
        Some(&client),
        None,
        &dirty,
        &flight,
        Some(5_000),
        false,
    )
    .await;
    assert!(
        res.is_err(),
        "Corrupt local tasks.json must fail closed instead of wiping"
    );
    assert_eq!(std::fs::read(&tasks_path)?, b"{ invalid tasks json");
    Ok(())
}

#[tokio::test]
async fn pcloud_tasks_sync_migrates_legacy_notoplus_data_json_to_nototasks_data_json() -> TestResult
{
    let dir = tempdir()?;
    let vault = dir.path().join("vault");
    ensure_vault_structure(&vault)?;

    let (origin, state) = spawn_mock_pcloud_server()?;
    let client = PCloudClient::new(&origin, "test-pc-token".to_string())?;

    // Seed remote pCloud /tasks/ with ONLY legacy `notoplus_data.json`.
    let folder_id = client.ensure_subfolder(0, "tasks").await?;
    let legacy_snap = TasksFileSnapshot {
        schema_version: 2,
        updated_at: 1000,
        tasks: vec![TaskRecord {
            id: "legacy-task-1".to_string(),
            title: "Migrated from legacy pCloud".to_string(),
            created_at: 1000,
            updated_at: 1000,
            ..TaskRecord::default()
        }],
        ..TasksFileSnapshot::default()
    };
    let legacy_bytes = serde_json::to_vec(&legacy_snap)?;
    client
        .upload_bytes(folder_id, "notoplus_data.json", &legacy_bytes)
        .await?;

    // Local device adds a new task and syncs: must pull legacy task AND push `nototasks_data.json`.
    save_tasks_snapshot(
        &vault.join("task/tasks.json"),
        &TasksFileSnapshot {
            schema_version: 2,
            updated_at: 2000,
            tasks: vec![TaskRecord {
                id: "new-task-2".to_string(),
                title: "Created on NotoTasks".to_string(),
                created_at: 2000,
                updated_at: 2000,
                ..TaskRecord::default()
            }],
            ..TasksFileSnapshot::default()
        },
    )?;

    let dirty = DirtyTracker::new();
    let flight = SyncSingleFlight::new();
    let (merged, rep) = sync_tasks_via_pcloud_and_gtasks(
        &vault,
        Some(&client),
        None,
        &dirty,
        &flight,
        Some(3000),
        false,
    )
    .await?;

    assert_eq!(rep.pulled_tasks, 1);
    assert_eq!(merged.tasks.len(), 2);
    assert!(merged.tasks.iter().any(|t| t.id == "legacy-task-1"));
    assert!(merged.tasks.iter().any(|t| t.id == "new-task-2"));

    // Verify `/tasks/nototasks_data.json` was written on remote pCloud.
    let has_new_file = state
        .lock()
        .files
        .values()
        .any(|f| f.folder_id == folder_id && f.name == "nototasks_data.json");
    assert!(
        has_new_file,
        "Expected pCloud sync to write nototasks_data.json"
    );
    Ok(())
}

#[tokio::test]
async fn pcloud_sync_creates_rotating_backup_and_recovers_from_mid_sync_revision_conflict()
-> TestResult {
    let (base_url, state) = spawn_mock_pcloud_server()?;
    let client = PCloudClient::new(&base_url, "test-pc-token".to_string())?;
    let tmp = tempdir()?;
    let vault = tmp.path().join("Vault");
    ensure_vault_structure(&vault)?;

    // Seed initial remote v1 with task-1.
    let folder_id = client.ensure_subfolder(0, "tasks").await?;
    let remote_v1 = TasksFileSnapshot {
        schema_version: 2,
        updated_at: 1000,
        tasks: vec![TaskRecord {
            id: "task-1".to_string(),
            title: "Initial synced task".to_string(),
            created_at: 1000,
            updated_at: 1000,
            ..TaskRecord::default()
        }],
        ..TasksFileSnapshot::default()
    };
    client
        .upload_bytes(
            folder_id,
            "nototasks_data.json",
            &serde_json::to_vec(&remote_v1)?,
        )
        .await?;

    // Device A creates task-a locally.
    save_tasks_snapshot(
        &vault.join("task/tasks.json"),
        &TasksFileSnapshot {
            schema_version: 2,
            updated_at: 2000,
            tasks: vec![TaskRecord {
                id: "task-a".to_string(),
                title: "Device A offline task".to_string(),
                created_at: 2000,
                updated_at: 2000,
                ..TaskRecord::default()
            }],
            ..TasksFileSnapshot::default()
        },
    )?;

    // Inject concurrent Device B push (`task-b`) right when Device A runs its pre-push revision check (2nd listfolder).
    let remote_v2_device_b = TasksFileSnapshot {
        schema_version: 2,
        updated_at: 2500,
        tasks: vec![
            remote_v1.tasks[0].clone(),
            TaskRecord {
                id: "task-b".to_string(),
                title: "Device B concurrent task".to_string(),
                created_at: 2500,
                updated_at: 2500,
                ..TaskRecord::default()
            },
        ],
        ..TasksFileSnapshot::default()
    };
    state.lock().concurrent_inject_on_list_call =
        Some((2, serde_json::to_vec(&remote_v2_device_b)?));

    let dirty = DirtyTracker::new();
    let flight = SyncSingleFlight::new();
    let (merged, _rep) = sync_tasks_via_pcloud_and_gtasks(
        &vault,
        Some(&client),
        None,
        &dirty,
        &flight,
        Some(3000),
        false,
    )
    .await?;

    // Must preserve ALL THREE tasks (initial + Device A + concurrent Device B) with ZERO clobbering!
    assert_eq!(merged.tasks.len(), 3);
    assert!(merged.tasks.iter().any(|t| t.id == "task-1"));
    assert!(merged.tasks.iter().any(|t| t.id == "task-a"));
    assert!(merged.tasks.iter().any(|t| t.id == "task-b"));

    // Assert the UPLOADED remote pCloud file also contains ALL THREE tasks (no theater!).
    let uploaded_bytes = state
        .lock()
        .files
        .values()
        .find(|f| f.name == "nototasks_data.json")
        .map(|f| f.bytes.clone())
        .ok_or("Expected uploaded nototasks_data.json in mock pCloud")?;
    let uploaded_snap: TasksFileSnapshot = serde_json::from_slice(&uploaded_bytes)?;
    assert_eq!(uploaded_snap.tasks.len(), 3);
    assert!(uploaded_snap.tasks.iter().any(|t| t.id == "task-b"));

    // Must have written a rotating pre-sync backup snapshot before overwriting local tasks.json.
    let backup_count = std::fs::read_dir(vault.join(".localnote/backups"))?
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_str()
                .is_some_and(|n| n.starts_with("tasks_"))
                && e.path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        })
        .count();
    assert!(
        backup_count >= 1,
        "Pre-sync rotating backup must be created"
    );
    Ok(())
}

#[tokio::test]
async fn pcloud_cached_sync_skips_download_and_disk_write_on_noop() -> TestResult {
    let dir = tempdir()?;
    let vault = dir.path().join("vault");
    ensure_vault_structure(&vault)?;
    let tasks_path = vault.join("task/tasks.json");

    let (origin, state) = spawn_mock_pcloud_server()?;
    let client = PCloudClient::new(&origin, "test-pc-token".to_string())?;
    let dirty = DirtyTracker::new();
    let flight = SyncSingleFlight::new();
    let cache = SyncRemoteCache::new();

    save_tasks_snapshot(
        &tasks_path,
        &TasksFileSnapshot {
            schema_version: 2,
            updated_at: 1000,
            tasks: vec![TaskRecord {
                id: "task-1".to_string(),
                title: "Initial task".to_string(),
                created_at: 1000,
                updated_at: 1000,
                ..TaskRecord::default()
            }],
            ..TasksFileSnapshot::default()
        },
    )?;
    let _ = dirty.mark_dirty();
    let first = sync_tasks_via_pcloud_and_gtasks_cached(
        &vault,
        Some(&client),
        None,
        &dirty,
        &flight,
        Some(2000),
        false,
        Some(&cache),
    )
    .await?;
    assert!(first.snapshot.is_some());
    assert_eq!(first.report.pushed_tasks, 1);
    let stamp_after_first = tasks_file_stamp(&tasks_path);

    let second = sync_tasks_via_pcloud_and_gtasks_cached(
        &vault,
        Some(&client),
        None,
        &dirty,
        &flight,
        Some(3000),
        false,
        Some(&cache),
    )
    .await?;
    assert!(second.snapshot.is_none());
    assert!(!second.report.has_changes());
    assert_eq!(tasks_file_stamp(&tasks_path), stamp_after_first);
    let g = state.lock();
    assert_eq!(g.createfolder_calls, 1);
    assert_eq!(g.getfilelink_calls, 0);
    assert_eq!(g.download_calls, 0);
    assert_eq!(g.upload_calls, 1);
    Ok(())
}

#[tokio::test]
async fn pcloud_cached_sync_busts_on_external_disk_edit_and_remote_update() -> TestResult {
    let dir = tempdir()?;
    let vault = dir.path().join("vault");
    ensure_vault_structure(&vault)?;
    let tasks_path = vault.join("task/tasks.json");

    let (origin, state) = spawn_mock_pcloud_server()?;
    let client = PCloudClient::new(&origin, "test-pc-token".to_string())?;
    let dirty = DirtyTracker::new();
    let flight = SyncSingleFlight::new();
    let cache = SyncRemoteCache::new();

    save_tasks_snapshot(
        &tasks_path,
        &TasksFileSnapshot {
            schema_version: 2,
            updated_at: 1000,
            tasks: vec![TaskRecord {
                id: "task-1".to_string(),
                title: "Initial".to_string(),
                created_at: 1000,
                updated_at: 1000,
                ..TaskRecord::default()
            }],
            ..TasksFileSnapshot::default()
        },
    )?;
    let _ = sync_tasks_via_pcloud_and_gtasks_cached(
        &vault,
        Some(&client),
        None,
        &dirty,
        &flight,
        Some(2000),
        false,
        Some(&cache),
    )
    .await?;

    // External disk edit (e.g. Widget/Smooth) without bumping Desktop dirty_tracker busts cache.
    std::thread::sleep(std::time::Duration::from_millis(20));
    let mut external_snap = load_tasks_snapshot(&tasks_path)?;
    external_snap.updated_at = 4000;
    external_snap.tasks.push(TaskRecord {
        id: "task-widget".to_string(),
        title: "Added from Widget".to_string(),
        created_at: 4000,
        updated_at: 4000,
        ..TaskRecord::default()
    });
    save_tasks_snapshot(&tasks_path, &external_snap)?;
    let third = sync_tasks_via_pcloud_and_gtasks_cached(
        &vault,
        Some(&client),
        None,
        &dirty,
        &flight,
        Some(4500),
        false,
        Some(&cache),
    )
    .await?;
    assert!(third.snapshot.is_some());
    assert_eq!(third.report.pushed_tasks, 1);
    assert_eq!(state.lock().upload_calls, 2);

    // Remote device uploads a newer revision -> busts cache and downloads new task.
    let mut remote_snap = load_tasks_snapshot(&tasks_path)?;
    remote_snap.updated_at = 5000;
    remote_snap.tasks.push(TaskRecord {
        id: "task-phone".to_string(),
        title: "Added on Android".to_string(),
        created_at: 5000,
        updated_at: 5000,
        ..TaskRecord::default()
    });
    let folder_id = cache
        .pcloud_folder_id(&vault, client.api_base())
        .ok_or("Expected cached pCloud folder_id")?;
    let _ = client
        .upload_bytes(
            folder_id,
            "nototasks_data.json",
            &serde_json::to_vec(&remote_snap)?,
        )
        .await?;
    let fourth = sync_tasks_via_pcloud_and_gtasks_cached(
        &vault,
        Some(&client),
        None,
        &dirty,
        &flight,
        Some(5500),
        false,
        Some(&cache),
    )
    .await?;
    let merged = fourth
        .snapshot
        .ok_or("Expected downloaded snapshot after remote change")?;
    assert_eq!(fourth.report.pulled_tasks, 1);
    assert!(merged.tasks.iter().any(|t| t.id == "task-phone"));
    assert_eq!(state.lock().download_calls, 2);
    Ok(())
}
