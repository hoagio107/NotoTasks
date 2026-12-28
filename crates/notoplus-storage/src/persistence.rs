use crate::error::{StorageError, StorageResult};
use notoplus_domain::dedup::sanitize_and_deduplicate_tasks;
use notoplus_domain::models::{DesktopPrefs, HlcStamp, TasksFileSnapshot, WidgetConfig};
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

/// Creates standard `NotoPlus` Vault subdirectories on disk (idempotent).
///
/// # Errors
/// Returns `StorageError::Io` if creating any Vault directory fails.
pub fn ensure_vault_structure(vault_dir: &Path) -> StorageResult<()> {
    for rel in [
        "",
        ".localnote",
        ".localnote/backups",
        "Workspace",
        "templates",
        "attachments",
        "diary",
        "task",
    ] {
        let dir = if rel.is_empty() {
            vault_dir.to_path_buf()
        } else {
            vault_dir.join(rel)
        };
        std::fs::create_dir_all(&dir).map_err(|err| io_err(&dir, err))?;
    }
    Ok(())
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

/// Loads desktop application preferences JSON cleanly, returning defaults if absent or empty.
///
/// # Errors
/// Returns `StorageError::Io` on read failure or `StorageError::Json` on malformed JSON.
pub fn load_desktop_prefs(prefs_path: &Path) -> StorageResult<DesktopPrefs> {
    if !prefs_path.exists() {
        return Ok(DesktopPrefs::default());
    }
    let content = std::fs::read_to_string(prefs_path).map_err(|err| io_err(prefs_path, err))?;
    if content.trim().is_empty() {
        return Ok(DesktopPrefs::default());
    }
    serde_json::from_str::<DesktopPrefs>(&content).map_err(|source| StorageError::Json {
        context: "desktop_prefs.json",
        source,
    })
}

/// Persists desktop application preferences atomically to `prefs_path`.
///
/// # Errors
/// Returns `StorageError::Json` on serialization failure or `StorageError::Io` on write failure.
pub fn save_desktop_prefs(prefs_path: &Path, prefs: &DesktopPrefs) -> StorageResult<()> {
    let json = serde_json::to_string_pretty(prefs).map_err(|source| StorageError::Json {
        context: "desktop_prefs.json serialize",
        source,
    })?;
    atomic_write_bytes(prefs_path, json.as_bytes())
}

fn prefs_lock_path(prefs_path: &Path) -> std::path::PathBuf {
    let base_name = prefs_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("desktop_prefs.json");
    prefs_path.with_file_name(format!("{base_name}.lock"))
}

/// Acquires an exclusive cross-process OS file lock on `<prefs_path>.lock`, loads the latest
/// `DesktopPrefs` from disk, applies `mutate`, and writes the result back atomically.
///
/// Prevents lost updates and races when multiple processes (e.g. `NotoTasks` Desktop and
/// `Smooth`) modify `tasks_desktop_prefs.json` within the same millisecond window.
///
/// # Errors
/// Returns `StorageError::Io` if creating/locking the lockfile or writing fails, or
/// `StorageError::Json` if existing prefs JSON cannot be parsed or serialized.
pub fn update_desktop_prefs_locked<F>(prefs_path: &Path, mutate: F) -> StorageResult<DesktopPrefs>
where
    F: FnOnce(&mut DesktopPrefs),
{
    if let Some(parent) = prefs_path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| io_err(parent, err))?;
    }
    let lock_path = prefs_lock_path(prefs_path);
    let lock_file = std::fs::OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&lock_path)
        .map_err(|err| io_err(&lock_path, err))?;
    lock_file.lock().map_err(|err| io_err(&lock_path, err))?;

    let mut prefs = load_desktop_prefs(prefs_path)?;
    mutate(&mut prefs);
    save_desktop_prefs(prefs_path, &prefs)?;
    let _ = lock_file.unlock();
    Ok(prefs)
}

/// Returns a stable, local-only HLC node identifier persisted next to `prefs_path`
/// (never synced inside `tasks_desktop_prefs.json` so every device keeps a unique ID).
#[must_use]
pub fn resolve_local_hlc_node_id(prefs_path: &Path) -> String {
    let node_path = prefs_path.with_file_name(".nototasks_node_id");
    if let Ok(existing) = std::fs::read_to_string(&node_path) {
        let trimmed = existing.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    let generated = format!("node-{}", uuid::Uuid::new_v4());
    if let Some(parent) = node_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = atomic_write_bytes(&node_path, generated.as_bytes());
    generated
}

struct LwwCtx<'a> {
    disk_ts: &'a mut std::collections::BTreeMap<String, HlcStamp>,
    local_ts: &'a std::collections::BTreeMap<String, HlcStamp>,
    fallback_stamp: HlcStamp,
}

fn canonical_tiebreak<T: serde::Serialize>(val: &T) -> String {
    serde_json::to_string(val).unwrap_or_default()
}

fn apply_lww<T: PartialEq + Clone + serde::Serialize>(
    ctx: &mut LwwCtx<'_>,
    key: &str,
    disk: &mut T,
    base: &T,
    local: &T,
) {
    if local == base {
        return;
    }
    let local_t = ctx
        .local_ts
        .get(key)
        .cloned()
        .unwrap_or_else(|| ctx.fallback_stamp.clone());
    if disk == base {
        disk.clone_from(local);
        ctx.disk_ts.insert(key.to_string(), local_t);
        return;
    }
    let disk_t = ctx.disk_ts.get(key).cloned().unwrap_or_else(HlcStamp::zero);
    if local == disk {
        ctx.disk_ts.insert(key.to_string(), disk_t.max(local_t));
        return;
    }
    let local_wins = match local_t.cmp(&disk_t) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => canonical_tiebreak(local) > canonical_tiebreak(disk),
    };
    if local_wins {
        disk.clone_from(local);
        ctx.disk_ts.insert(key.to_string(), local_t);
    }
}

fn apply_f32_lww(ctx: &mut LwwCtx<'_>, key: &str, disk: &mut f32, base: f32, local: f32) {
    if (local - base).abs() <= f32::EPSILON {
        return;
    }
    let local_t = ctx
        .local_ts
        .get(key)
        .cloned()
        .unwrap_or_else(|| ctx.fallback_stamp.clone());
    if (*disk - base).abs() <= f32::EPSILON {
        *disk = local;
        ctx.disk_ts.insert(key.to_string(), local_t);
        return;
    }
    let disk_t = ctx.disk_ts.get(key).cloned().unwrap_or_else(HlcStamp::zero);
    if (local - *disk).abs() <= f32::EPSILON {
        ctx.disk_ts.insert(key.to_string(), disk_t.max(local_t));
        return;
    }
    let local_wins = match local_t.cmp(&disk_t) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => local.total_cmp(disk) == std::cmp::Ordering::Greater,
    };
    if local_wins {
        *disk = local;
        ctx.disk_ts.insert(key.to_string(), local_t);
    }
}

fn stamp_if_diff<T: PartialEq>(
    ts: &mut std::collections::BTreeMap<String, HlcStamp>,
    base_ts: &std::collections::BTreeMap<String, HlcStamp>,
    key: &str,
    base_val: &T,
    local_val: &T,
    stamp: &HlcStamp,
) {
    if local_val != base_val && ts.get(key) == base_ts.get(key) {
        ts.insert(key.to_string(), stamp.clone());
    }
}

fn stamp_f32_if_diff(
    ts: &mut std::collections::BTreeMap<String, HlcStamp>,
    base_ts: &std::collections::BTreeMap<String, HlcStamp>,
    key: &str,
    base_val: f32,
    local_val: f32,
    stamp: &HlcStamp,
) {
    if (local_val - base_val).abs() > f32::EPSILON && ts.get(key) == base_ts.get(key) {
        ts.insert(key.to_string(), stamp.clone());
    }
}

macro_rules! for_each_lww_prefs_field {
    ($cb:ident) => {
        $cb!(eq, theme_mode, "themeMode");
        $cb!(eq, theme_preset, "themePreset");
        $cb!(eq, follow_system_theme, "followSystemTheme");
        $cb!(f32, lists_panel_width, "listsPanelWidth");
        $cb!(eq, accent_color, "accentColor");
        $cb!(eq, window_material, "windowMaterial");
        $cb!(eq, glass_mode, "glassMode");
        $cb!(f32, glass_tint, "glassTint");
        $cb!(eq, accent_from_wallpaper, "accentFromWallpaper");
        $cb!(eq, motion_mode, "motionMode");
        $cb!(eq, dark_shade, "darkShade");
        $cb!(f32, ui_zoom, "uiZoom");
        $cb!(eq, locale, "locale");
        $cb!(eq, date_format, "dateFormat");
        $cb!(eq, sidebar_collapsed, "sidebarCollapsed");
        $cb!(eq, auto_sync_enabled, "autoSyncEnabled");
        $cb!(eq, auto_sync_interval_minutes, "autoSyncIntervalMinutes");
        $cb!(eq, close_to_tray, "closeToTray");
        $cb!(eq, nlp_quick_add_enabled, "nlpQuickAddEnabled");
        $cb!(eq, recent_note_ids, "recentNoteIds");
        $cb!(eq, window_bounds, "windowBounds");
        $cb!(eq, d2d_window_bounds, "d2dWindowBounds");
        $cb!(eq, notifications, "notifications");
        $cb!(eq, notification_history, "notificationHistory");
        $cb!(eq, workspace_tabs, "workspaceTabs");
        $cb!(eq, last_daily_digest_date, "lastDailyDigestDate");
        $cb!(eq, task_view_prefs, "taskViewPrefs");
        $cb!(eq, cloud_sync_provider, "cloudSyncProvider");
        $cb!(eq, focus_presets, "focusPresets");
        $cb!(eq, focus_daily_goal_minutes, "focusDailyGoalMinutes");
        $cb!(eq, auto_check_updates, "autoCheckUpdates");
        $cb!(eq, update_repo, "updateRepo");
        $cb!(eq, last_update_check_ms, "lastUpdateCheckMs");
    };
}

/// Stamps a causally monotonic Hybrid Logical Clock (`HlcStamp`) into `local.field_updated_at`
/// for every scalar/struct field that changed relative to `base`, advancing strictly past any
/// previously observed remote clock even if `physical_ms` lags behind a skewed remote device.
pub fn stamp_changed_desktop_prefs_fields_hlc(
    base: &DesktopPrefs,
    local: &mut DesktopPrefs,
    physical_ms: i64,
    node_id: &str,
) {
    let observed_max = match (base.max_hlc(), local.max_hlc()) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };
    let next_stamp = HlcStamp::tick_local(observed_max, physical_ms, node_id);
    macro_rules! stamp_one {
        (eq, $field:ident, $key:literal) => {
            stamp_if_diff(
                &mut local.field_updated_at,
                &base.field_updated_at,
                $key,
                &base.$field,
                &local.$field,
                &next_stamp,
            );
        };
        (f32, $field:ident, $key:literal) => {
            stamp_f32_if_diff(
                &mut local.field_updated_at,
                &base.field_updated_at,
                $key,
                base.$field,
                local.$field,
                &next_stamp,
            );
        };
    }
    for_each_lww_prefs_field!(stamp_one);
}

/// Convenience wrapper around [`stamp_changed_desktop_prefs_fields_hlc`] using `"local"` node ID.
pub fn stamp_changed_desktop_prefs_fields(
    base: &DesktopPrefs,
    local: &mut DesktopPrefs,
    edited_at_ms: i64,
) {
    stamp_changed_desktop_prefs_fields_hlc(base, local, edited_at_ms, "local");
}

fn current_epoch_ms_i64() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

fn merge_focus_sessions_three_way(
    disk: &[notoplus_domain::models::FocusSessionRecord],
    base: &[notoplus_domain::models::FocusSessionRecord],
    local: &[notoplus_domain::models::FocusSessionRecord],
) -> Vec<notoplus_domain::models::FocusSessionRecord> {
    use std::collections::HashMap;
    let base_map: HashMap<&str, &notoplus_domain::models::FocusSessionRecord> =
        base.iter().map(|s| (s.id.as_str(), s)).collect();
    let disk_map: HashMap<&str, &notoplus_domain::models::FocusSessionRecord> =
        disk.iter().map(|s| (s.id.as_str(), s)).collect();
    let local_map: HashMap<&str, &notoplus_domain::models::FocusSessionRecord> =
        local.iter().map(|s| (s.id.as_str(), s)).collect();

    let mut merged = Vec::with_capacity(local.len().max(disk.len()));
    for local_rec in local {
        let id = local_rec.id.as_str();
        let base_rec = base_map.get(id).copied();
        match disk_map.get(id).copied() {
            Some(disk_rec) => {
                if base_rec == Some(local_rec) {
                    merged.push(disk_rec.clone());
                } else {
                    merged.push(local_rec.clone());
                }
            }
            None => {
                // Only drop if it existed unchanged since base (external process deleted it).
                if base_rec != Some(local_rec) {
                    merged.push(local_rec.clone());
                }
            }
        }
    }
    for disk_rec in disk {
        let id = disk_rec.id.as_str();
        if !local_map.contains_key(id) && !base_map.contains_key(id) {
            merged.push(disk_rec.clone());
        }
    }
    merged.sort_by(|a, b| {
        (a.started_at_ms, a.ended_at_ms, &a.id).cmp(&(b.started_at_ms, b.ended_at_ms, &b.id))
    });
    merged
}

fn merge_fired_due_keys_three_way(
    disk: &mut std::collections::HashMap<String, i64>,
    base: &std::collections::HashMap<String, i64>,
    local: &std::collections::HashMap<String, i64>,
) {
    if local == base {
        return;
    }
    for (k, &v) in local {
        disk.entry(k.clone())
            .and_modify(|cur| *cur = (*cur).max(v))
            .or_insert(v);
    }
    for k in base.keys() {
        if !local.contains_key(k) {
            disk.remove(k);
        }
    }
}

fn merge_extra_map_three_way(
    disk: &mut std::collections::BTreeMap<String, serde_json::Value>,
    base: &std::collections::BTreeMap<String, serde_json::Value>,
    local: &std::collections::BTreeMap<String, serde_json::Value>,
) {
    if local == base {
        return;
    }
    for (k, v) in local {
        if base.get(k) != Some(v) {
            disk.insert(k.clone(), v.clone());
        }
    }
    for k in base.keys() {
        if !local.contains_key(k) {
            disk.remove(k);
        }
    }
}

/// Performs an exhaustive field-level 3-way CRDT LWW-Register merge of `local` onto `disk`
/// relative to `base`, using Hybrid Logical Clock (`HlcStamp`) timestamps `(wall_ms, logical, node_id)`
/// so causal updates survive cross-device clock skew and concurrent same-field edits converge
/// commutatively regardless of lock or sync delivery order.
pub fn merge_desktop_prefs_three_way_hlc(
    disk: &mut DesktopPrefs,
    base: &DesktopPrefs,
    local: &DesktopPrefs,
    physical_ms: i64,
    node_id: &str,
) {
    // Exhaustive destructuring ensures compile-time notification if a new field is added.
    let DesktopPrefs {
        theme_mode: _,
        theme_preset: _,
        follow_system_theme: _,
        lists_panel_width: _,
        accent_color: _,
        window_material: _,
        glass_mode: _,
        glass_tint: _,
        accent_from_wallpaper: _,
        motion_mode: _,
        dark_shade: _,
        ui_zoom: _,
        locale: _,
        date_format: _,
        sidebar_collapsed: _,
        auto_sync_enabled: _,
        auto_sync_interval_minutes: _,
        close_to_tray: _,
        nlp_quick_add_enabled: _,
        recent_note_ids: _,
        window_bounds: _,
        d2d_window_bounds: _,
        notifications: _,
        notification_history: _,
        workspace_tabs: _,
        last_daily_digest_date: _,
        task_view_prefs: _,
        cloud_sync_provider: _,
        fired_due_keys,
        focus_presets: _,
        focus_sessions,
        focus_daily_goal_minutes: _,
        auto_check_updates: _,
        update_repo: _,
        last_update_check_ms: _,
        field_updated_at,
        extra,
    } = local;

    let fallback_stamp = HlcStamp::tick_local(base.max_hlc(), physical_ms, node_id);
    let mut ctx = LwwCtx {
        disk_ts: &mut disk.field_updated_at,
        local_ts: field_updated_at,
        fallback_stamp,
    };

    macro_rules! merge_one {
        (eq, $field:ident, $key:literal) => {
            apply_lww(
                &mut ctx,
                $key,
                &mut disk.$field,
                &base.$field,
                &local.$field,
            );
        };
        (f32, $field:ident, $key:literal) => {
            apply_f32_lww(&mut ctx, $key, &mut disk.$field, base.$field, local.$field);
        };
    }
    for_each_lww_prefs_field!(merge_one);

    merge_fired_due_keys_three_way(
        &mut disk.fired_due_keys,
        &base.fired_due_keys,
        fired_due_keys,
    );
    merge_extra_map_three_way(&mut disk.extra, &base.extra, extra);
    disk.focus_sessions =
        merge_focus_sessions_three_way(&disk.focus_sessions, &base.focus_sessions, focus_sessions);
}

/// Convenience wrapper around [`merge_desktop_prefs_three_way_hlc`] using `"local"` node ID.
pub fn merge_desktop_prefs_three_way_at(
    disk: &mut DesktopPrefs,
    base: &DesktopPrefs,
    local: &DesktopPrefs,
    local_write_ms: i64,
) {
    merge_desktop_prefs_three_way_hlc(disk, base, local, local_write_ms, "local");
}

/// Convenience wrapper around [`merge_desktop_prefs_three_way_hlc`] using current epoch ms.
pub fn merge_desktop_prefs_three_way(
    disk: &mut DesktopPrefs,
    base: &DesktopPrefs,
    local: &DesktopPrefs,
) {
    merge_desktop_prefs_three_way_hlc(disk, base, local, current_epoch_ms_i64(), "local");
}

/// Persists `local` desktop preferences under an exclusive cross-process file lock using a
/// field-level 3-way HLC LWW-Register merge against `base` and the latest on-disk state.
///
/// # Errors
/// Returns `StorageError::Io` or `StorageError::Json` on lock, read, or write failure.
pub fn save_desktop_prefs_three_way_locked_hlc(
    prefs_path: &Path,
    base: &DesktopPrefs,
    local: &DesktopPrefs,
    physical_ms: i64,
    node_id: &str,
) -> StorageResult<DesktopPrefs> {
    update_desktop_prefs_locked(prefs_path, |disk| {
        merge_desktop_prefs_three_way_hlc(disk, base, local, physical_ms, node_id);
    })
}

/// Convenience wrapper around [`save_desktop_prefs_three_way_locked_hlc`] using `"local"` node ID.
///
/// # Errors
/// Returns `StorageError::Io` or `StorageError::Json` on lock, read, or write failure.
pub fn save_desktop_prefs_three_way_locked_at(
    prefs_path: &Path,
    base: &DesktopPrefs,
    local: &DesktopPrefs,
    local_write_ms: i64,
) -> StorageResult<DesktopPrefs> {
    save_desktop_prefs_three_way_locked_hlc(prefs_path, base, local, local_write_ms, "local")
}

/// Convenience wrapper around [`save_desktop_prefs_three_way_locked_hlc`] using current epoch ms.
///
/// # Errors
/// Returns `StorageError::Io` or `StorageError::Json` on lock, read, or write failure.
pub fn save_desktop_prefs_three_way_locked(
    prefs_path: &Path,
    base: &DesktopPrefs,
    local: &DesktopPrefs,
) -> StorageResult<DesktopPrefs> {
    save_desktop_prefs_three_way_locked_hlc(
        prefs_path,
        base,
        local,
        current_epoch_ms_i64(),
        "local",
    )
}

/// Merges `local` desktop preferences onto the latest `disk` preferences while preserving any
/// `focus_sessions` added externally (present on `disk` but absent from `known_disk_focus_ids`)
/// and honoring explicit local deletions (present in `known_disk_focus_ids` and removed locally).
pub fn merge_local_desktop_prefs_onto_disk<S: std::hash::BuildHasher>(
    disk: &mut DesktopPrefs,
    local: &DesktopPrefs,
    known_disk_focus_ids: &std::collections::HashSet<String, S>,
) {
    let mut merged_sessions = local.focus_sessions.clone();
    for disk_rec in &disk.focus_sessions {
        if !known_disk_focus_ids.contains(&disk_rec.id)
            && !merged_sessions
                .iter()
                .any(|existing| existing.id == disk_rec.id)
        {
            merged_sessions.push(disk_rec.clone());
        }
    }
    merged_sessions.sort_by(|a, b| {
        (a.started_at_ms, a.ended_at_ms, &a.id).cmp(&(b.started_at_ms, b.ended_at_ms, &b.id))
    });
    disk.clone_from(local);
    disk.focus_sessions = merged_sessions;
}

/// Persists `local` desktop preferences under an exclusive cross-process file lock, merging any
/// concurrently written external `focus_sessions` before writing atomically.
///
/// # Errors
/// Returns `StorageError::Io` or `StorageError::Json` on lock, read, or write failure.
pub fn save_desktop_prefs_merged_locked<S: std::hash::BuildHasher>(
    prefs_path: &Path,
    local: &DesktopPrefs,
    known_disk_focus_ids: &std::collections::HashSet<String, S>,
) -> StorageResult<DesktopPrefs> {
    update_desktop_prefs_locked(prefs_path, |disk| {
        merge_local_desktop_prefs_onto_disk(disk, local, known_disk_focus_ids);
    })
}
