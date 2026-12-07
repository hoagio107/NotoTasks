use crate::error::{StorageError, StorageResult};
use notoplus_domain::dedup::sanitize_and_deduplicate_tasks;
use notoplus_domain::models::{TasksFileSnapshot, WidgetConfig};
use std::path::Path;
use std::time::Duration;

const RENAME_RETRIES: usize = 6;
const RENAME_RETRY_DELAY_MS: u64 = 45;

fn io_err(path: &Path, source: std::io::Error) -> StorageError {
    StorageError::Io {
        path: path.display().to_string(),
        source,
    }
}

/// Atomically writes `bytes` to `path` via a UUID-suffixed temporary file and bounded rename retries.
///
/// # Errors
/// Returns `StorageError::Io` if creating directories, writing the temp file, or renaming fails.
pub fn atomic_write_bytes(path: &Path, bytes: &[u8]) -> StorageResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| io_err(parent, err))?;
    }
    let base_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("data.json");
    let tmp_path = path.with_file_name(format!("{base_name}.{}.tmp", uuid::Uuid::new_v4()));
    std::fs::write(&tmp_path, bytes).map_err(|err| io_err(&tmp_path, err))?;

    for attempt in 0..=RENAME_RETRIES {
        match std::fs::rename(&tmp_path, path) {
            Ok(()) => return Ok(()),
            Err(err) if attempt < RENAME_RETRIES => {
                log::debug!(
                    "atomic_write_bytes rename retry {} for {}: {err}",
                    attempt + 1,
                    path.display()
                );
                std::thread::sleep(Duration::from_millis(RENAME_RETRY_DELAY_MS));
            }
            Err(err) => {
                let _ = std::fs::remove_file(&tmp_path);
                return Err(io_err(path, err));
            }
        }
    }
    Ok(())
}

/// Loads `tasks.json` losslessly and runs 4-layer deduplication/tombstone sanitization.
///
/// # Errors
/// Returns `StorageError::Io` on read errors or `StorageError::Json` on malformed JSON.
pub fn load_tasks_snapshot(tasks_path: &Path) -> StorageResult<TasksFileSnapshot> {
    if !tasks_path.exists() {
        return Ok(TasksFileSnapshot::default());
    }
    let content = std::fs::read_to_string(tasks_path).map_err(|err| io_err(tasks_path, err))?;
    if content.trim().is_empty() {
        return Ok(TasksFileSnapshot::default());
    }
    let mut snapshot: TasksFileSnapshot =
        serde_json::from_str(&content).map_err(|source| StorageError::Json {
            context: "tasks.json",
            source,
        })?;
    sanitize_and_deduplicate_tasks(&mut snapshot);
    Ok(snapshot)
}

/// Serializes `snapshot` and writes it atomically to `tasks_path`.
///
/// # Errors
/// Returns `StorageError::Json` on serialization failure or `StorageError::Io` on write failure.
pub fn save_tasks_snapshot(tasks_path: &Path, snapshot: &TasksFileSnapshot) -> StorageResult<()> {
    let json = serde_json::to_string_pretty(snapshot).map_err(|source| StorageError::Json {
        context: "tasks.json serialize",
        source,
    })?;
    atomic_write_bytes(tasks_path, json.as_bytes())
}

/// Loads widget configuration JSON cleanly, returning defaults if the file is absent or empty.
///
/// # Errors
/// Returns `StorageError::Io` on read failure or `StorageError::Json` on invalid JSON.
pub fn load_widget_config(config_path: &Path) -> StorageResult<WidgetConfig> {
    if !config_path.exists() {
        return Ok(WidgetConfig::default());
    }
    let content = std::fs::read_to_string(config_path).map_err(|err| io_err(config_path, err))?;
    if content.trim().is_empty() {
        return Ok(WidgetConfig::default());
    }
    serde_json::from_str::<WidgetConfig>(&content).map_err(|source| StorageError::Json {
        context: "rust_widgets.json",
        source,
    })
}

/// Persists `config` atomically to `config_path`.
///
/// # Errors
/// Returns `StorageError::Json` on serialization failure or `StorageError::Io` on write failure.
pub fn save_widget_config(config_path: &Path, config: &WidgetConfig) -> StorageResult<()> {
    let json = serde_json::to_string_pretty(config).map_err(|source| StorageError::Json {
        context: "rust_widgets.json serialize",
        source,
    })?;
    atomic_write_bytes(config_path, json.as_bytes())
}
