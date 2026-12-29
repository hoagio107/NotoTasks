//! Per-account isolated vault path resolution, one-time atomic legacy vault claiming,
//! lossless LWW Local -> Cloud merging, crash-safe onboarding marker persistence,
//! shared-PC cloud cache wiping, and chronological rotating pre-sync `tasks.json` backups.

use crate::error::{StorageError, StorageResult};
use crate::persistence::{
    atomic_write_bytes, ensure_vault_structure, load_tasks_snapshot, save_tasks_snapshot,
};
use chrono::Utc;
use notoplus_domain::dedup::sanitize_and_deduplicate_tasks;
use notoplus_domain::models::{TasksFileSnapshot, TombstonesRecord};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Default number of rotating pre-sync `tasks.json` backups retained inside `.localnote/backups/`.
pub const DEFAULT_MAX_TASK_BACKUPS: usize = 10;

const VAULTS_SUBDIR: &str = "vaults";
const LEGACY_OWNER_MARKER_REL: &str = ".localnote/vault_migrated_owner.txt";
const GTASKS_CONFIG_REL: &str = ".localnote/google_tasks_sync.json";
const BACKUPS_REL: &str = ".localnote/backups";
const PENDING_ONBOARDING_FILE: &str = "pending_cloud_onboarding.json";

static BACKUP_SEQUENCE: AtomicU64 = AtomicU64::new(1);

fn io_err(path: &Path, source: std::io::Error) -> StorageError {
    StorageError::Io {
        path: path.display().to_string(),
        source,
    }
}

fn normalized_path_key(path: &Path) -> String {
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let raw = resolved.to_string_lossy().replace('\\', "/");
    let trimmed = raw.trim_end_matches('/');
    #[cfg(windows)]
    {
        trimmed.to_ascii_lowercase()
    }
    #[cfg(not(windows))]
    {
        trimmed.to_string()
    }
}

fn paths_refer_to_same_location(a: &Path, b: &Path) -> bool {
    normalized_path_key(a) == normalized_path_key(b)
}

/// Canonical owner identity used to isolate local vault directories on shared devices.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum VaultProfileKey {
    /// Offline-only local account (`<data_dir>/vaults/local`).
    Local,
    /// Google account keyed by immutable OIDC `sub` (`<data_dir>/vaults/google_<sha256_16>`).
    Google(String),
    /// pCloud account keyed by immutable numeric `uid` (`<data_dir>/vaults/pcloud_<uid>`).
    PCloud(u64),
}

impl VaultProfileKey {
    /// Returns the filesystem-safe, collision-resistant directory slug for this account profile.
    #[must_use]
    pub fn folder_slug(&self) -> String {
        match self {
            Self::Local => "local".to_string(),
            Self::Google(sub) => {
                let mut hasher = Sha256::new();
                hasher.update(sub.trim().as_bytes());
                let digest = hasher.finalize();
                let mut hex = String::with_capacity(16);
                for b in &digest[..8] {
                    use std::fmt::Write as _;
                    let _ = write!(&mut hex, "{b:02x}");
                }
                format!("google_{hex}")
            }
            Self::PCloud(uid) => format!("pcloud_{uid}"),
        }
    }

    /// Returns a human-readable stable owner marker string (`local`, `google:<sub_hash>`, `pcloud:<uid>`).
    #[must_use]
    pub fn owner_tag(&self) -> String {
        match self {
            Self::Local => "local".to_string(),
            Self::Google(_) => {
                let slug = self.folder_slug();
                let hash = slug.strip_prefix("google_").unwrap_or(&slug);
                format!("google:{hash}")
            }
            Self::PCloud(uid) => format!("pcloud:{uid}"),
        }
    }
}

/// Resolves `<data_dir>/vaults/<profile_slug>` for strict multi-account isolation on the same OS user.
#[must_use]
pub fn vault_dir_for_profile(data_dir: &Path, key: &VaultProfileKey) -> PathBuf {
    data_dir.join(VAULTS_SUBDIR).join(key.folder_slug())
}

/// Reports whether a legacy single-vault folder has already been claimed by an isolated account.
#[must_use]
pub fn is_legacy_vault_claimed(legacy_vault: &Path) -> bool {
    legacy_vault.join(LEGACY_OWNER_MARKER_REL).is_file()
}

/// Canonical fallback vault resolver shared by Widget, Smooth, and Reminder Daemon:
/// 1. `active_vault_dir.txt` (when target directory or `tasks.json` exists)
/// 2. `vault_dir.txt` (when target directory or `tasks.json` exists)
/// 3. `vaults/local` (when `vaults/local/task/tasks.json` exists or legacy `vault` is already claimed)
/// 4. legacy `vault` (only when unclaimed and `vault/task/tasks.json` exists)
/// 5. default `vaults/local`
#[must_use]
pub fn resolve_nototasks_fallback_vault_dir(app_root: &Path) -> PathBuf {
    for marker in ["active_vault_dir.txt", "vault_dir.txt"] {
        if let Ok(raw) = std::fs::read_to_string(app_root.join(marker)) {
            let trimmed = raw.trim();
            if !trimmed.is_empty() {
                let candidate = PathBuf::from(trimmed);
                if candidate.is_dir() || candidate.join("task").join("tasks.json").is_file() {
                    return candidate;
                }
            }
        }
    }
    let local_profile = vault_dir_for_profile(app_root, &VaultProfileKey::Local);
    if local_profile.join("task").join("tasks.json").is_file() {
        return local_profile;
    }
    let legacy_vault = app_root.join("vault");
    if !is_legacy_vault_claimed(&legacy_vault)
        && legacy_vault.join("task").join("tasks.json").is_file()
    {
        return legacy_vault;
    }
    local_profile
}

/// Crash-safe on-disk marker written while a Local -> Cloud Merge-vs-Separate decision is pending.
/// Survives app close / Android process death so Local data is never silently orphaned or synced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingOnboardingMarker {
    pub account_label: String,
    pub provider_wire: String,
    pub target_key: VaultProfileKey,
    pub local_vault_dir: PathBuf,
    pub target_vault_dir: PathBuf,
}

/// Persists `pending_cloud_onboarding.json` atomically inside `data_dir`.
///
/// # Errors
/// Returns `StorageError` if serialization or atomic file write fails.
pub fn save_pending_onboarding_marker(
    data_dir: &Path,
    marker: &PendingOnboardingMarker,
) -> StorageResult<()> {
    let path = data_dir.join(PENDING_ONBOARDING_FILE);
    let json = serde_json::to_vec_pretty(marker).map_err(|source| StorageError::Json {
        context: PENDING_ONBOARDING_FILE,
        source,
    })?;
    atomic_write_bytes(&path, &json)
}

/// Reads `pending_cloud_onboarding.json` from `data_dir` if present and valid.
#[must_use]
pub fn load_pending_onboarding_marker(data_dir: &Path) -> Option<PendingOnboardingMarker> {
    let raw = std::fs::read_to_string(data_dir.join(PENDING_ONBOARDING_FILE)).ok()?;
    serde_json::from_str(&raw).ok()
}

/// Deletes `pending_cloud_onboarding.json` from `data_dir` (idempotent when missing).
///
/// # Errors
/// Returns `StorageError::Io` if removing an existing marker fails.
pub fn clear_pending_onboarding_marker(data_dir: &Path) -> StorageResult<()> {
    let path = data_dir.join(PENDING_ONBOARDING_FILE);
    match std::fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(io_err(&path, err)),
    }
}

/// Summary of user-authored items inside a vault (used to decide whether to show Merge-vs-Separate).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VaultDataSummary {
    pub task_count: usize,
    pub project_count: usize,
    pub habit_count: usize,
    pub focus_count: usize,
}

impl VaultDataSummary {
    #[must_use]
    pub const fn has_meaningful_data(&self) -> bool {
        self.task_count > 0
            || self.project_count > 0
            || self.habit_count > 0
            || self.focus_count > 0
    }
}

/// Counts active user-authored tasks, projects, habits, and focus sessions in `vault_dir/task/tasks.json`.
///
/// # Errors
/// Returns `StorageError` if `tasks.json` exists but is unreadable or corrupt.
pub fn inspect_vault_data(vault_dir: &Path) -> StorageResult<VaultDataSummary> {
    let tasks_path = vault_dir.join("task").join("tasks.json");
    if !tasks_path.is_file() {
        return Ok(VaultDataSummary::default());
    }
    let snap = load_tasks_snapshot(&tasks_path)?;
    Ok(VaultDataSummary {
        task_count: snap.tasks.iter().filter(|t| !t.is_trashed()).count(),
        project_count: snap.projects.len(),
        habit_count: snap.habits.len(),
        focus_count: snap.focus_sessions.len(),
    })
}

pub(crate) fn classify_claim_marker_open_error(
    marker_path: &Path,
    err: std::io::Error,
) -> StorageResult<bool> {
    if err.kind() == std::io::ErrorKind::AlreadyExists {
        Ok(false)
    } else {
        Err(io_err(marker_path, err))
    }
}

/// Non-destructively migrates an unowned legacy single-vault folder (`<data_dir>/vault`) into
/// `target_vault` ONCE using an OS-atomic (`create_new`) owner marker before copying so concurrent
/// launches or partial failures can never double-migrate into a second account.
///
/// # Errors
/// Returns `StorageError` if claiming the marker or copying vault files fails.
pub fn claim_legacy_vault_if_unowned(
    legacy_vault: &Path,
    target_vault: &Path,
    owner_tag: &str,
) -> StorageResult<bool> {
    if paths_refer_to_same_location(legacy_vault, target_vault) {
        return Ok(false);
    }
    let target_tasks = target_vault.join("task").join("tasks.json");
    if target_tasks.is_file() {
        return Ok(false);
    }
    let legacy_tasks = legacy_vault.join("task").join("tasks.json");
    if !legacy_tasks.is_file() {
        return Ok(false);
    }
    let marker_path = legacy_vault.join(LEGACY_OWNER_MARKER_REL);
    if let Some(parent) = marker_path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| io_err(parent, err))?;
    }
    let mut marker_file = match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&marker_path)
    {
        Ok(file) => file,
        Err(err) => return classify_claim_marker_open_error(&marker_path, err),
    };

    if let Err(err) = marker_file
        .write_all(owner_tag.as_bytes())
        .and_then(|()| marker_file.sync_all())
    {
        drop(marker_file);
        let _ = std::fs::remove_file(&marker_path);
        return Err(io_err(&marker_path, err));
    }
    drop(marker_file);

    let copy_res = (|| -> StorageResult<()> {
        ensure_vault_structure(target_vault)?;
        let raw_tasks = std::fs::read(&legacy_tasks).map_err(|err| io_err(&legacy_tasks, err))?;
        atomic_write_bytes(&target_tasks, &raw_tasks)?;
        let legacy_bridge_cfg = legacy_vault.join(GTASKS_CONFIG_REL);
        if legacy_bridge_cfg.is_file() {
            match std::fs::read(&legacy_bridge_cfg) {
                Ok(raw_gt) => {
                    if let Err(err) =
                        atomic_write_bytes(&target_vault.join(GTASKS_CONFIG_REL), &raw_gt)
                    {
                        log::warn!("Failed copying legacy google_tasks_sync.json: {err}");
                    }
                }
                Err(err) => log::warn!("Failed reading legacy google_tasks_sync.json: {err}"),
            }
        }
        Ok(())
    })();

    if let Err(err) = copy_res {
        let _ = std::fs::remove_file(&marker_path);
        return Err(err);
    }
    Ok(true)
}

fn merge_tombstone_maps(dst: &mut HashMap<String, i64>, src: HashMap<String, i64>) {
    for (k, ts) in src {
        dst.entry(k)
            .and_modify(|cur| *cur = (*cur).max(ts))
            .or_insert(ts);
    }
}

fn merge_tombstones(
    dst: Option<TombstonesRecord>,
    src: Option<TombstonesRecord>,
) -> Option<TombstonesRecord> {
    if dst.is_none() && src.is_none() {
        return None;
    }
    let mut out = dst.unwrap_or_default();
    if let Some(s) = src {
        merge_tombstone_maps(&mut out.tasks, s.tasks);
        merge_tombstone_maps(&mut out.projects, s.projects);
        merge_tombstone_maps(&mut out.tags, s.tags);
        merge_tombstone_maps(&mut out.sections, s.sections);
        merge_tombstone_maps(&mut out.habits, s.habits);
        merge_tombstone_maps(&mut out.habit_logs, s.habit_logs);
        merge_tombstone_maps(&mut out.focus_sessions, s.focus_sessions);
        for (k, v) in s.extra {
            out.extra.entry(k).or_insert(v);
        }
    }
    Some(out)
}

fn merge_vec_lww<T, FId, FTs>(
    dst: &mut Vec<T>,
    src: Vec<T>,
    tombstones: &HashMap<String, i64>,
    id_of: FId,
    ts_of: FTs,
) where
    FId: Fn(&T) -> &str,
    FTs: Fn(&T) -> i64,
{
    let mut index: HashMap<String, usize> = dst
        .iter()
        .enumerate()
        .map(|(i, item)| (id_of(item).to_string(), i))
        .collect();
    for item in src {
        let id = id_of(&item).to_string();
        let item_ts = ts_of(&item);
        if tombstones
            .get(&id)
            .is_some_and(|&tomb_ts| tomb_ts >= item_ts)
        {
            continue;
        }
        if let Some(&pos) = index.get(&id) {
            if item_ts > ts_of(&dst[pos]) {
                dst[pos] = item;
            }
        } else {
            index.insert(id, dst.len());
            dst.push(item);
        }
    }
    dst.retain(|item| {
        let id = id_of(item);
        tombstones
            .get(id)
            .is_none_or(|&tomb_ts| tomb_ts < ts_of(item))
    });
}

/// Non-destructively merges `source_local/task/tasks.json` into `target_vault/task/tasks.json`
/// using LWW (`updated_at`) conflict resolution, tombstone preservation, pre-overwrite rotating
/// backup of `target_vault`, and lossless unknown-field (`extra`) retention.
///
/// # Errors
/// Returns `StorageError` if reading, validating, backing up, or saving fails.
pub fn merge_local_vault_into_target(
    source_local: &Path,
    target_vault: &Path,
    now_ms: i64,
) -> StorageResult<TasksFileSnapshot> {
    let src_path = source_local.join("task").join("tasks.json");
    let dst_path = target_vault.join("task").join("tasks.json");
    if paths_refer_to_same_location(source_local, target_vault) {
        return load_tasks_snapshot(&dst_path);
    }

    // Validate both snapshots BEFORE creating target directories or modifying disk.
    let src = load_tasks_snapshot(&src_path)?;
    let mut dst = load_tasks_snapshot(&dst_path)?;

    ensure_vault_structure(target_vault)?;
    if dst_path.is_file()
        && let Err(err) = create_rotating_tasks_backup(target_vault, DEFAULT_MAX_TASK_BACKUPS)
    {
        log::warn!("Failed creating pre-merge backup for target vault: {err}");
    }

    let merged_tombs = merge_tombstones(dst.tombstones.take(), src.tombstones);
    let empty_map = HashMap::new();
    let t_tasks = merged_tombs.as_ref().map_or(&empty_map, |t| &t.tasks);
    let t_projs = merged_tombs.as_ref().map_or(&empty_map, |t| &t.projects);
    let t_secs = merged_tombs.as_ref().map_or(&empty_map, |t| &t.sections);
    let t_tags = merged_tombs.as_ref().map_or(&empty_map, |t| &t.tags);
    let t_habits = merged_tombs.as_ref().map_or(&empty_map, |t| &t.habits);
    let t_logs = merged_tombs.as_ref().map_or(&empty_map, |t| &t.habit_logs);
    let t_focus = merged_tombs
        .as_ref()
        .map_or(&empty_map, |t| &t.focus_sessions);

    merge_vec_lww(
        &mut dst.tasks,
        src.tasks,
        t_tasks,
        |t| t.id.as_str(),
        |t| t.updated_at.max(t.created_at),
    );
    merge_vec_lww(
        &mut dst.projects,
        src.projects,
        t_projs,
        |p| p.id.as_str(),
        |p| p.updated_at.or(p.created_at).unwrap_or(0),
    );
    merge_vec_lww(
        &mut dst.sections,
        src.sections,
        t_secs,
        |s| s.id.as_str(),
        |s| s.updated_at.or(s.created_at).unwrap_or(0),
    );
    merge_vec_lww(
        &mut dst.tags,
        src.tags,
        t_tags,
        |t| t.id.as_str(),
        |t| t.updated_at.max(t.created_at),
    );
    merge_vec_lww(
        &mut dst.habits,
        src.habits,
        t_habits,
        |h| h.id.as_str(),
        |h| h.updated_at.max(h.created_at),
    );
    merge_vec_lww(
        &mut dst.habit_logs,
        src.habit_logs,
        t_logs,
        |l| l.id.as_str(),
        |l| l.updated_at.max(l.created_at),
    );
    merge_vec_lww(
        &mut dst.focus_sessions,
        src.focus_sessions,
        t_focus,
        |f| f.id.as_str(),
        |f| f.ended_at_ms.max(f.started_at_ms),
    );

    dst.tombstones = merged_tombs;
    for (k, v) in src.extra {
        dst.extra.entry(k).or_insert(v);
    }
    dst.updated_at = dst.updated_at.max(src.updated_at).max(now_ms);
    sanitize_and_deduplicate_tasks(&mut dst);
    if let Err(err) = crate::attachments::copy_vault_attachments(source_local, target_vault) {
        log::warn!("Failed copying local vault attachments during merge: {err}");
    }
    save_tasks_snapshot(&dst_path, &dst)?;
    Ok(dst)
}

/// Removes the isolated local cache directory for a Cloud profile (for shared/public PCs).
/// Refuses to delete `VaultProfileKey::Local` or any directory outside `<data_dir>/vaults/`.
///
/// # Errors
/// Returns `StorageError::Io` if removing the cloud cache directory fails.
pub fn wipe_cloud_profile_vault_cache(
    data_dir: &Path,
    key: &VaultProfileKey,
) -> StorageResult<bool> {
    if matches!(key, VaultProfileKey::Local) {
        return Ok(false);
    }
    let vaults_root = data_dir.join(VAULTS_SUBDIR);
    let target = vault_dir_for_profile(data_dir, key);
    if target.parent() != Some(vaults_root.as_path()) || !target.exists() {
        return Ok(false);
    }
    std::fs::remove_dir_all(&target).map_err(|err| io_err(&target, err))?;
    Ok(true)
}

/// Creates a strictly chronological rotating backup of `<vault_dir>/task/tasks.json` inside
/// `<vault_dir>/.localnote/backups/` and prunes oldest backups beyond `max_keep`.
///
/// # Errors
/// Returns `StorageError::Io` if reading `tasks.json` or writing the backup snapshot fails.
pub fn create_rotating_tasks_backup(
    vault_dir: &Path,
    max_keep: usize,
) -> StorageResult<Option<PathBuf>> {
    let tasks_path = vault_dir.join("task").join("tasks.json");
    if !tasks_path.is_file() {
        return Ok(None);
    }
    let bytes = std::fs::read(&tasks_path).map_err(|err| io_err(&tasks_path, err))?;
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Ok(None);
    }

    let backups_dir = vault_dir.join(BACKUPS_REL);
    std::fs::create_dir_all(&backups_dir).map_err(|err| io_err(&backups_dir, err))?;

    let stamp = Utc::now().format("%Y%m%d_%H%M%S_%3f");
    let seq = BACKUP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let backup_path = backups_dir.join(format!("tasks_{stamp}_{seq:08}.json"));
    atomic_write_bytes(&backup_path, &bytes)?;

    let keep = max_keep.max(1);
    let mut existing: Vec<PathBuf> = std::fs::read_dir(&backups_dir)
        .map_err(|err| io_err(&backups_dir, err))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("tasks_"))
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        })
        .collect();
    existing.sort();
    let mut to_remove = existing.len().saturating_sub(keep);
    for stale in existing {
        if to_remove == 0 {
            break;
        }
        if stale == backup_path {
            continue;
        }
        if let Err(err) = std::fs::remove_file(&stale) {
            log::warn!(
                "Failed pruning stale tasks backup {}: {err}",
                stale.display()
            );
        }
        to_remove -= 1;
    }

    Ok(Some(backup_path))
}
