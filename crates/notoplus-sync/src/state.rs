use crate::error::{SyncError, SyncResult};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::UNIX_EPOCH;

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

pub const AUTO_SYNC_DEBOUNCE_MS: i64 = 8_000;
pub const AUTO_SYNC_FOCUS_COOLDOWN_MS: i64 = 120_000;
pub const AUTO_SYNC_POLL_MS: i64 = 300_000;
/// Backwards-compatible alias for the default periodic background sync check interval (5 minutes).
pub const AUTO_SYNC_GTASKS_POLL_MS: i64 = AUTO_SYNC_POLL_MS;
/// Minimum elapsed time before rewriting `google_tasks_sync.json` solely to advance `lastSyncedAt`
/// when a poll returned zero Google Tasks changes.
pub const GTASKS_WATERMARK_WRITE_MIN_MS: i64 = 30 * 60_000;

pub type PCloudRevSig = (Option<u64>, Option<u64>, u64, Option<String>);
pub type DriveRevSig = (String, Option<String>, Option<String>, Option<i64>);
pub type LocalFileStamp = (u128, u64);

/// Returns a cheap `(modified_unix_nanos, byte_len)` fingerprint of `tasks.json` for change detection.
#[must_use]
pub fn tasks_file_stamp(tasks_path: &Path) -> Option<LocalFileStamp> {
    let meta = std::fs::metadata(tasks_path).ok()?;
    let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some((modified.as_nanos(), meta.len()))
}

#[derive(Debug, Default, Clone)]
struct CachedVaultRemoteState {
    pcloud_folder_id: Option<(String, u64)>,
    pcloud_last_sig: Option<(u64, PCloudRevSig)>,
    drive_last_sig: Option<DriveRevSig>,
    last_local_tasks_stamp: Option<LocalFileStamp>,
}

/// Process-local in-memory cache of the last synced remote revision signature and local `tasks.json`
/// fingerprint per vault, allowing no-op background checks to skip full downloads, JSON DOM
/// reconciliation, and disk rewrites when neither local nor remote state changed.
#[derive(Debug, Default, Clone)]
pub struct SyncRemoteCache {
    inner: Arc<Mutex<HashMap<PathBuf, CachedVaultRemoteState>>>,
}

impl SyncRemoteCache {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&self) {
        self.inner.lock().clear();
    }

    pub fn invalidate_vault(&self, vault_dir: &Path) {
        self.inner.lock().remove(vault_dir);
    }

    #[must_use]
    pub fn pcloud_folder_id(&self, vault_dir: &Path, api_base: &str) -> Option<u64> {
        self.inner
            .lock()
            .get(vault_dir)
            .and_then(|e| e.pcloud_folder_id.as_ref())
            .filter(|(cached_base, _)| cached_base == api_base)
            .map(|(_, fid)| *fid)
    }

    pub fn set_pcloud_folder_id(&self, vault_dir: &Path, api_base: &str, folder_id: u64) {
        self.inner
            .lock()
            .entry(vault_dir.to_path_buf())
            .or_default()
            .pcloud_folder_id = Some((api_base.to_string(), folder_id));
    }

    pub fn clear_pcloud_folder_id(&self, vault_dir: &Path) {
        if let Some(entry) = self.inner.lock().get_mut(vault_dir) {
            entry.pcloud_folder_id = None;
            entry.pcloud_last_sig = None;
        }
    }

    #[must_use]
    pub fn is_pcloud_unchanged(
        &self,
        vault_dir: &Path,
        folder_id: u64,
        sig: &PCloudRevSig,
        local_stamp: Option<LocalFileStamp>,
    ) -> bool {
        let Some(local_stamp) = local_stamp else {
            return false;
        };
        self.inner.lock().get(vault_dir).is_some_and(|entry| {
            entry.last_local_tasks_stamp == Some(local_stamp)
                && entry
                    .pcloud_last_sig
                    .as_ref()
                    .is_some_and(|(fid, cached)| *fid == folder_id && cached == sig)
        })
    }

    pub fn record_pcloud_synced(
        &self,
        vault_dir: &Path,
        folder_id: u64,
        sig: PCloudRevSig,
        local_stamp: Option<LocalFileStamp>,
    ) {
        let mut map = self.inner.lock();
        let entry = map.entry(vault_dir.to_path_buf()).or_default();
        entry.pcloud_last_sig = Some((folder_id, sig));
        entry.last_local_tasks_stamp = local_stamp;
        drop(map);
    }

    #[must_use]
    pub fn is_drive_unchanged(
        &self,
        vault_dir: &Path,
        sig: &DriveRevSig,
        local_stamp: Option<LocalFileStamp>,
    ) -> bool {
        let Some(local_stamp) = local_stamp else {
            return false;
        };
        self.inner.lock().get(vault_dir).is_some_and(|entry| {
            entry.last_local_tasks_stamp == Some(local_stamp)
                && entry.drive_last_sig.as_ref() == Some(sig)
        })
    }

    pub fn record_drive_synced(
        &self,
        vault_dir: &Path,
        sig: DriveRevSig,
        local_stamp: Option<LocalFileStamp>,
    ) {
        let mut map = self.inner.lock();
        let entry = map.entry(vault_dir.to_path_buf()).or_default();
        entry.drive_last_sig = Some(sig);
        entry.last_local_tasks_stamp = local_stamp;
        drop(map);
    }
}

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

impl SyncReport {
    /// Returns `true` if any local or remote task, Google Task, or vault file changed during sync.
    #[must_use]
    pub const fn has_changes(&self) -> bool {
        self.pulled_tasks > 0
            || self.pushed_tasks > 0
            || self.deduplicated_count > 0
            || self.google_tasks_pulled > 0
            || self.google_tasks_pushed > 0
            || self.google_tasks_deleted > 0
            || self.vault_files_synced > 0
    }
}

/// Result of a cache-aware sync pass: `snapshot` is `None` when the fast path proved both local
/// and remote snapshots were unchanged (eliminating redundant disk reads and UI replacements).
#[derive(Debug, Clone)]
pub struct CachedSyncOutcome {
    pub snapshot: Option<notoplus_domain::models::TasksFileSnapshot>,
    pub report: SyncReport,
}
