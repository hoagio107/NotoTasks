use crate::error::StorageResult;
#[cfg(not(target_os = "android"))]
use notify::RecursiveMode;
#[cfg(not(target_os = "android"))]
use notify_debouncer_mini::{DebouncedEventKind, Debouncer, new_debouncer};
use std::path::Path;
#[cfg(not(target_os = "android"))]
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(not(target_os = "android"))]
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(not(target_os = "android"))]
const WATCH_DEBOUNCE_MS: u64 = 180;
const SELF_WRITE_IGNORE_MS: u64 = 1200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchSignal {
    TasksChanged,
    ManifestChanged,
}

pub struct WorkspaceWatcher {
    #[cfg(not(target_os = "android"))]
    _debouncer: Debouncer<notify::RecommendedWatcher>,
    last_widget_write_ms: Arc<AtomicU64>,
}

fn current_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |dur| u64::try_from(dur.as_millis()).unwrap_or(u64::MAX))
}

impl WorkspaceWatcher {
    /// Starts a debounced filesystem watcher on `manifest_dir` and `tasks_path`'s parent directory.
    ///
    /// # Errors
    /// Returns `StorageError::Watcher` if OS file watching fails to initialize or register paths.
    pub fn start<F>(manifest_dir: &Path, tasks_path: &Path, on_signal: F) -> StorageResult<Self>
    where
        F: Fn(WatchSignal) + Send + Sync + 'static,
    {
        #[cfg(target_os = "android")]
        {
            let _ = (manifest_dir, tasks_path, on_signal);
            Ok(Self {
                last_widget_write_ms: Arc::new(AtomicU64::new(0)),
            })
        }
        #[cfg(not(target_os = "android"))]
        {
            let last_write = Arc::new(AtomicU64::new(0));
            let last_write_cb = Arc::clone(&last_write);
            let target_tasks: PathBuf = tasks_path.to_path_buf();
            let target_manifest_name = std::ffi::OsStr::new("active_workspace.json").to_os_string();
            let target_tasks_name = target_tasks
                .file_name()
                .unwrap_or_else(|| std::ffi::OsStr::new("tasks.json"))
                .to_os_string();

            let mut debouncer = new_debouncer(
                Duration::from_millis(WATCH_DEBOUNCE_MS),
                move |res: notify_debouncer_mini::DebounceEventResult| {
                    let Ok(events) = res else {
                        return;
                    };
                    let mut saw_manifest = false;
                    let mut saw_tasks = false;
                    for ev in &events {
                        if ev.kind != DebouncedEventKind::Any {
                            continue;
                        }
                        let fname = ev.path.file_name();
                        if fname == Some(target_manifest_name.as_os_str()) {
                            saw_manifest = true;
                        }
                        if ev.path == target_tasks || fname == Some(target_tasks_name.as_os_str()) {
                            saw_tasks = true;
                        }
                    }
                    if saw_manifest {
                        on_signal(WatchSignal::ManifestChanged);
                    }
                    if saw_tasks {
                        let now = current_epoch_ms();
                        let recent = last_write_cb.load(Ordering::Relaxed);
                        if now.saturating_sub(recent) >= SELF_WRITE_IGNORE_MS {
                            on_signal(WatchSignal::TasksChanged);
                        }
                    }
                },
            )?;

            if manifest_dir.exists() {
                debouncer
                    .watcher()
                    .watch(manifest_dir, RecursiveMode::NonRecursive)?;
            }
            if let Some(tasks_dir) = tasks_path.parent()
                && tasks_dir != manifest_dir
            {
                if !tasks_dir.exists() {
                    let _ = std::fs::create_dir_all(tasks_dir);
                }
                if tasks_dir.exists() {
                    debouncer
                        .watcher()
                        .watch(tasks_dir, RecursiveMode::NonRecursive)?;
                }
            }

            Ok(Self {
                _debouncer: debouncer,
                last_widget_write_ms: last_write,
            })
        }
    }

    /// Starts a debounced filesystem watcher strictly for a single target file (e.g. `tasks.json` or `tasks_desktop_prefs.json`).
    ///
    /// # Errors
    /// Returns `StorageError::Watcher` if OS file watching fails to register `target_path`'s directory.
    pub fn watch_file<F>(target_path: &Path, on_changed: F) -> StorageResult<Self>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let parent = target_path.parent().unwrap_or_else(|| Path::new("."));
        if !parent.exists() {
            let _ = std::fs::create_dir_all(parent);
        }
        Self::start(parent, target_path, move |signal| {
            if signal == WatchSignal::TasksChanged {
                on_changed();
            }
        })
    }

    /// Starts a debounced filesystem watcher strictly for a Vault's `tasks.json` file.
    ///
    /// # Errors
    /// Returns `StorageError::Watcher` if OS file watching fails to register `tasks_path`'s directory.
    pub fn watch_vault_tasks<F>(tasks_path: &Path, on_tasks_changed: F) -> StorageResult<Self>
    where
        F: Fn() + Send + Sync + 'static,
    {
        Self::watch_file(tasks_path, on_tasks_changed)
    }

    pub fn mark_self_write(&self) {
        self.last_widget_write_ms
            .store(current_epoch_ms(), Ordering::Relaxed);
    }

    #[must_use]
    pub fn should_ignore_recent_self_write(&self) -> bool {
        let now = current_epoch_ms();
        let recent = self.last_widget_write_ms.load(Ordering::Relaxed);
        now.saturating_sub(recent) < SELF_WRITE_IGNORE_MS
    }
}
