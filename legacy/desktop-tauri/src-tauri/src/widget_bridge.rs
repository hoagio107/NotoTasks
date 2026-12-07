use notify::RecursiveMode;
use notify_debouncer_mini::{DebouncedEventKind, Debouncer, new_debouncer};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_shell::ShellExt;

const SELF_WRITE_IGNORE_WINDOW_MS: u64 = 1200;
const WATCHER_DEBOUNCE_MS: u64 = 200;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActiveWorkspaceManifest {
    pub(crate) account_id: String,
    pub(crate) account_name: String,
    pub(crate) workspace_dir: String,
    pub(crate) tasks_path: String,
    pub(crate) theme: String,
    pub(crate) locale: String,
    pub(crate) updated_at: u64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TasksChangedPayload {
    sender_id: &'static str,
    updated_at: u64,
}

struct WatcherSlot {
    watched_tasks_path: Option<PathBuf>,
    debouncer: Option<Debouncer<notify::RecommendedWatcher>>,
}

pub(crate) struct TasksWatchState {
    slot: Mutex<WatcherSlot>,
    last_desktop_write_ms: Arc<AtomicU64>,
}

impl Default for TasksWatchState {
    fn default() -> Self {
        Self {
            slot: Mutex::new(WatcherSlot {
                watched_tasks_path: None,
                debouncer: None,
            }),
            last_desktop_write_ms: Arc::new(AtomicU64::new(0)),
        }
    }
}

fn current_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |dur| u64::try_from(dur.as_millis()).unwrap_or(u64::MAX))
}

fn atomic_write_json(path: &Path, json: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|err| format!("Failed to create manifest directory: {err}"))?;
    }
    let tmp_name = format!(
        "{}.{}.tmp",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("active_workspace.json"),
        uuid::Uuid::new_v4()
    );
    let tmp_path = path.with_file_name(tmp_name);
    std::fs::write(&tmp_path, json.as_bytes())
        .map_err(|err| format!("Failed writing temp manifest: {err}"))?;
    std::fs::rename(&tmp_path, path)
        .map_err(|err| format!("Failed renaming manifest into place: {err}"))
}

fn ensure_tasks_watcher(
    app: &AppHandle,
    state: &TasksWatchState,
    tasks_path: &Path,
) -> Result<(), String> {
    let Some(watch_dir) = tasks_path.parent().map(Path::to_path_buf) else {
        return Ok(());
    };
    if tasks_path.as_os_str().is_empty() {
        return Ok(());
    }

    let mut slot = state.slot.lock();
    if slot.watched_tasks_path.as_deref() == Some(tasks_path) && slot.debouncer.is_some() {
        return Ok(());
    }

    std::fs::create_dir_all(&watch_dir)
        .map_err(|err| format!("Failed creating tasks directory: {err}"))?;

    let target_file = tasks_path.to_path_buf();
    let app_handle = app.clone();
    let last_write = Arc::clone(&state.last_desktop_write_ms);

    let mut debouncer = new_debouncer(
        Duration::from_millis(WATCHER_DEBOUNCE_MS),
        move |result: notify_debouncer_mini::DebounceEventResult| {
            let Ok(events) = result else {
                return;
            };
            let target_touched = events.iter().any(|ev| {
                ev.kind == DebouncedEventKind::Any
                    && (ev.path == target_file || ev.path.file_name() == target_file.file_name())
            });
            if !target_touched {
                return;
            }
            let now = current_epoch_ms();
            let last = last_write.load(Ordering::Relaxed);
            if now.saturating_sub(last) < SELF_WRITE_IGNORE_WINDOW_MS {
                return;
            }
            let _ = app_handle.emit(
                "tasks-changed",
                TasksChangedPayload {
                    sender_id: "external-fs-watcher",
                    updated_at: now,
                },
            );
        },
    )
    .map_err(|err| format!("Failed initializing tasks watcher: {err}"))?;

    debouncer
        .watcher()
        .watch(&watch_dir, RecursiveMode::NonRecursive)
        .map_err(|err| format!("Failed watching tasks directory: {err}"))?;

    slot.watched_tasks_path = Some(tasks_path.to_path_buf());
    slot.debouncer = Some(debouncer);
    drop(slot);
    Ok(())
}

#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri command handler extracts owned AppHandle, State, and deserialized payload"
)]
pub(crate) fn write_active_workspace_manifest(
    app: AppHandle,
    watch_state: State<'_, TasksWatchState>,
    manifest: ActiveWorkspaceManifest,
) -> Result<(), String> {
    let base = app
        .path()
        .app_local_data_dir()
        .map_err(|err| format!("Failed to resolve app_local_data_dir: {err}"))?;
    let manifest_path = base.join("active_workspace.json");
    let json = serde_json::to_string_pretty(&manifest)
        .map_err(|err| format!("Failed serializing workspace manifest: {err}"))?;
    atomic_write_json(&manifest_path, &json)?;

    if !manifest.tasks_path.trim().is_empty() {
        ensure_tasks_watcher(&app, &watch_state, Path::new(&manifest.tasks_path))?;
    }
    Ok(())
}

#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri command handler extracts owned State"
)]
pub(crate) fn mark_desktop_tasks_write(watch_state: State<'_, TasksWatchState>) {
    watch_state
        .last_desktop_write_ms
        .store(current_epoch_ms(), Ordering::Relaxed);
}

#[tauri::command]
pub(crate) async fn launch_native_widget(
    app: AppHandle,
    mode: Option<String>,
) -> Result<(), String> {
    let mut cmd = app
        .shell()
        .sidecar("notoplus-widget")
        .map_err(|err| format!("Native widget binary not found: {err}"))?;
    if mode.as_deref() == Some("quick-add") {
        cmd = cmd.args(["--quick-add"]);
    }
    cmd.spawn()
        .map(|_| ())
        .map_err(|err| format!("Failed launching native widget: {err}"))
}
