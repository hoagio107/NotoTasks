use crate::error::{SyncError, SyncResult};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Tracks unsynced local revision increments without triggering any automatic background pushes.
#[derive(Debug, Clone)]
pub struct DirtyTracker {
    dirty_revision: Arc<AtomicU64>,
    last_synced_revision: Arc<AtomicU64>,
}

impl Default for DirtyTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl DirtyTracker {
    #[must_use]
    pub fn new() -> Self {
        Self {
            dirty_revision: Arc::new(AtomicU64::new(0)),
            last_synced_revision: Arc::new(AtomicU64::new(0)),
        }
    }

    #[must_use]
    pub fn mark_dirty(&self) -> u64 {
        self.dirty_revision.fetch_add(1, Ordering::AcqRel) + 1
    }

    #[must_use]
    pub fn current_revision(&self) -> u64 {
        self.dirty_revision.load(Ordering::Acquire)
    }

    #[must_use]
    pub fn pending_changes(&self) -> u64 {
        let dirty = self.dirty_revision.load(Ordering::Acquire);
        let synced = self.last_synced_revision.load(Ordering::Acquire);
        dirty.saturating_sub(synced)
    }

    pub fn mark_synced_up_to(&self, synced_revision: u64) {
        let mut current = self.last_synced_revision.load(Ordering::Acquire);
        while synced_revision > current {
            match self.last_synced_revision.compare_exchange_weak(
                current,
                synced_revision,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => break,
                Err(actual) => current = actual,
            }
        }
    }
}

/// Lock-free single-flight guard ensuring manual sync runs at most once concurrently.
#[derive(Debug, Default, Clone)]
pub struct SyncSingleFlight {
    in_flight: Arc<AtomicBool>,
}

impl SyncSingleFlight {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Acquires exclusive permission for one sync run or returns `SyncError::SyncInProgress`.
    ///
    /// # Errors
    /// Returns `SyncError::SyncInProgress` if another manual sync run is already active.
    pub fn try_acquire(&self) -> SyncResult<SyncFlightGuard> {
        if self
            .in_flight
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Err(SyncError::SyncInProgress);
        }
        Ok(SyncFlightGuard {
            in_flight: Arc::clone(&self.in_flight),
        })
    }

    #[must_use]
    pub fn is_busy(&self) -> bool {
        self.in_flight.load(Ordering::Acquire)
    }
}

pub struct SyncFlightGuard {
    in_flight: Arc<AtomicBool>,
}

impl Drop for SyncFlightGuard {
    fn drop(&mut self) {
        self.in_flight.store(false, Ordering::Release);
    }
}

pub const AUTO_SYNC_DEBOUNCE_MS: i64 = 2_500;
pub const AUTO_SYNC_FOCUS_COOLDOWN_MS: i64 = 10_000;
pub const AUTO_SYNC_GTASKS_POLL_MS: i64 = 30_000;

/// Shared auto-sync scheduler runtime state used by desktop shells.
#[derive(Debug, Default, Clone)]
pub struct AutoSyncRuntimeState {
    pub last_dirty_rev: u64,
    pub dirty_since_ms: Option<i64>,
    pub pending_retry: bool,
    pub last_focus_sync_ms: i64,
    pub last_gtasks_poll_ms: i64,
    pub startup_synced: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncReport {
    pub pulled_tasks: usize,
    pub pushed_tasks: usize,
    pub deduplicated_count: usize,
    pub google_tasks_pulled: usize,
    pub google_tasks_pushed: usize,
    pub google_tasks_deleted: usize,
    pub vault_files_synced: usize,
    pub synced_at_ms: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}
