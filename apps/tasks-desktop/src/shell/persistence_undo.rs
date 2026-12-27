use notoplus_domain::models::TasksFileSnapshot;
use notoplus_storage::{StorageResult, WorkspaceWatcher, save_tasks_snapshot};
use parking_lot::Mutex;
use std::collections::VecDeque;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_UNDO_HISTORY: usize = 50;

/// Serializes disk saves of `tasks.json` behind a dedicated `parking_lot::Mutex` and monotonic
/// sequence counter so concurrent async mutations or reminder triggers never overwrite newer state.
#[derive(Clone, Default)]
pub(crate) struct SerializedTasksWriter {
    io_lock: Arc<Mutex<()>>,
    latest_seq: Arc<AtomicU64>,
}

impl SerializedTasksWriter {
    pub(crate) fn next_sequence(&self) -> u64 {
        self.latest_seq.fetch_add(1, Ordering::AcqRel) + 1
    }

    /// Writes `snapshot` if `seq` is still the newest queued revision (coalescing stale writes).
    ///
    /// # Errors
    /// Returns `StorageError` when atomic disk persistence fails.
    pub(crate) fn write_if_latest(
        &self,
        seq: u64,
        tasks_path: &Path,
        snapshot: &TasksFileSnapshot,
        watcher: Option<&WorkspaceWatcher>,
    ) -> StorageResult<bool> {
        let _guard = self.io_lock.lock();
        if seq < self.latest_seq.load(Ordering::Acquire) {
            return Ok(false);
        }
        if let Some(w) = watcher {
            w.mark_self_write();
        }
        save_tasks_snapshot(tasks_path, snapshot)?;
        Ok(true)
    }

    /// Blocking flush (e.g. on window close), advancing sequence so any queued older writes skip.
    ///
    /// # Errors
    /// Returns `StorageError` when atomic disk persistence fails.
    pub(crate) fn write_blocking(
        &self,
        tasks_path: &Path,
        snapshot: &TasksFileSnapshot,
        watcher: Option<&WorkspaceWatcher>,
    ) -> StorageResult<()> {
        let _seq = self.next_sequence();
        let _guard = self.io_lock.lock();
        if let Some(w) = watcher {
            w.mark_self_write();
        }
        save_tasks_snapshot(tasks_path, snapshot)
    }
}

#[derive(Clone)]
struct UndoEntry {
    label: String,
    snapshot: TasksFileSnapshot,
}

/// Bounded in-memory Undo/Redo stack (`Ctrl+Z` / `Ctrl+Shift+Z`) for `TasksFileSnapshot` edits.
#[derive(Default)]
pub(crate) struct UndoRedoStack {
    undo: VecDeque<UndoEntry>,
    redo: Vec<UndoEntry>,
}

impl UndoRedoStack {
    pub(crate) fn record_before(&mut self, label: impl Into<String>, before: &TasksFileSnapshot) {
        if self.undo.len() >= MAX_UNDO_HISTORY {
            self.undo.pop_front();
        }
        self.undo.push_back(UndoEntry {
            label: label.into(),
            snapshot: before.clone(),
        });
        self.redo.clear();
    }

    pub(crate) fn undo(
        &mut self,
        current: &TasksFileSnapshot,
    ) -> Option<(String, TasksFileSnapshot)> {
        let entry = self.undo.pop_back()?;
        self.redo.push(UndoEntry {
            label: entry.label.clone(),
            snapshot: current.clone(),
        });
        Some((entry.label, entry.snapshot))
    }

    pub(crate) fn redo(
        &mut self,
        current: &TasksFileSnapshot,
    ) -> Option<(String, TasksFileSnapshot)> {
        let entry = self.redo.pop()?;
        if self.undo.len() >= MAX_UNDO_HISTORY {
            self.undo.pop_front();
        }
        self.undo.push_back(UndoEntry {
            label: entry.label.clone(),
            snapshot: current.clone(),
        });
        Some((entry.label, entry.snapshot))
    }

    #[must_use]
    pub(crate) fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
}
