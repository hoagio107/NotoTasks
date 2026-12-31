//! Background Tokio workers, `WorkspaceWatcher`, serialized `tasks.json` persistence, HLC prefs
//! reconciliation, dual-cloud & auto-sync, OAuth sign-in, GitHub Release updater, and reminders.

use crate::modal_state::CloudOnboardingPrompt;
use crate::runtime_io::sync_widget_manifest;
use crate::state::{AppState, ProjectViewMode, WorkerEvent, WorkerQueue};
use chrono::Local;
use notoplus_auth::{
    AuthSessionManager, GoogleOAuthClientConfig, GoogleOAuthEndpoints, LOCAL_PROFILE_SUB,
    PCloudAccountMeta, PublicGoogleAccount, connect_pcloud_from_redirect_url_async,
    disconnect_pcloud, load_active_pcloud_bearer, load_client_config, load_pcloud_account_meta,
    load_pcloud_client_id, run_google_pkce_sign_in_async, run_pcloud_token_sign_in_async,
    save_pcloud_client_id,
};
use notoplus_d2d::backend::WindowHandle;
use notoplus_domain::filters::active_projects;
use notoplus_domain::models::{
    AttachmentRecord, CloudSyncProvider, DesktopPrefs, LocaleMode, TasksFileSnapshot, ThemeMode,
};
use notoplus_domain::recurrence::auto_spawn_missed_tasks;
use notoplus_platform::{
    OsCredentialStore, resolve_desktop_app_data_root, resolve_tasks_app_data_root, spawn_thread,
    system_animations_enabled, system_prefers_dark,
};
use notoplus_storage::{
    PendingOnboardingMarker, VaultProfileKey, WatchSignal, WorkspaceWatcher,
    claim_legacy_vault_if_unowned, clear_pending_onboarding_marker, ensure_vault_structure,
    inspect_vault_data, load_desktop_prefs, load_pending_onboarding_marker, load_tasks_snapshot,
    merge_local_vault_into_target, resolve_local_hlc_node_id,
    save_desktop_prefs_three_way_locked_hlc, save_pending_onboarding_marker, save_tasks_snapshot,
    stamp_changed_desktop_prefs_fields_hlc, vault_dir_for_profile, wipe_cloud_profile_vault_cache,
};
use notoplus_sync::{
    AUTO_SYNC_DEBOUNCE_MS, AUTO_SYNC_FOCUS_COOLDOWN_MS, AUTO_UPDATE_CHECK_COOLDOWN_MS,
    AccessTokenSource, AuthTokenSourceAdapter, DEFAULT_UPDATE_REPO, DriveClient, DriveEndpoints,
    GoogleTasksApi as _, GoogleTasksEndpoints, GoogleTasksHttpClient, ManualSyncEndpoints,
    ManualSyncParams, PCloudClient, ReleaseInfo, SyncError, SyncRemoteCache, UpdateCheckOutcome,
    check_latest_github_release_blocking, download_and_stage_update_blocking,
    ensure_attachment_downloaded_drive, ensure_attachment_downloaded_pcloud, is_nsis_installed,
    launch_staged_update, load_google_tasks_sync_config, merge_discovered_google_lists,
    run_manual_sync_cached_async, save_google_tasks_sync_config,
    sync_tasks_via_pcloud_and_gtasks_cached, validate_github_repo,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

fn shared_tokio_runtime() -> Result<&'static tokio::runtime::Runtime, String> {
    static RT: OnceLock<Result<tokio::runtime::Runtime, String>> = OnceLock::new();
    let res = RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|e| e.to_string())
    });
    match res {
        Ok(rt) => Ok(rt),
        Err(err) => Err(err.clone()),
    }
}

/// Resolves `%LOCALAPPDATA%\NotoTasks` matching `apps/tasks-desktop` seamlessly.
#[must_use]
pub(crate) fn resolve_data_dir() -> PathBuf {
    let target =
        resolve_tasks_app_data_root().unwrap_or_else(|_| std::env::temp_dir().join("NotoTasks"));
    let _ = std::fs::create_dir_all(&target);
    let sentinel = target.join(".legacy_pcloud_imported");
    if !sentinel.is_file()
        && let Ok(legacy_dir) = resolve_desktop_app_data_root()
        && legacy_dir != target
    {
        for name in ["pcloud_account.json", "pcloud_client_id.txt"] {
            let src = legacy_dir.join(name);
            let dst = target.join(name);
            if src.is_file() && !dst.is_file() {
                let _ = std::fs::copy(&src, &dst);
            }
        }
        let _ = std::fs::write(&sentinel, b"1");
    }
    target
}

fn load_persisted_vault_dir(app_root: &std::path::Path) -> Option<PathBuf> {
    let raw = std::fs::read_to_string(app_root.join("vault_dir.txt")).ok()?;
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| PathBuf::from(trimmed))
}

/// Resolves the Local offline account's vault (honoring any user-picked custom folder in `vault_dir.txt`).
#[must_use]
pub(crate) fn resolve_local_vault_dir(data_dir: &std::path::Path) -> PathBuf {
    load_persisted_vault_dir(data_dir)
        .unwrap_or_else(|| vault_dir_for_profile(data_dir, &VaultProfileKey::Local))
}

/// Resolves the canonical active account profile key from current sync provider & signed-in sessions.
#[must_use]
pub(crate) fn resolve_active_profile_key(
    provider: CloudSyncProvider,
    active_google: Option<&PublicGoogleAccount>,
    pcloud_meta: Option<&PCloudAccountMeta>,
) -> VaultProfileKey {
    match provider {
        CloudSyncProvider::GoogleDrive => {
            if let Some(g) = active_google {
                VaultProfileKey::Google(g.google_sub.clone())
            } else if let Some(p) = pcloud_meta {
                VaultProfileKey::PCloud(p.uid)
            } else {
                VaultProfileKey::Local
            }
        }
        CloudSyncProvider::PCloud => {
            if let Some(p) = pcloud_meta {
                VaultProfileKey::PCloud(p.uid)
            } else if let Some(g) = active_google {
                VaultProfileKey::Google(g.google_sub.clone())
            } else {
                VaultProfileKey::Local
            }
        }
    }
}

fn persist_active_vault_marker(data_dir: &std::path::Path, vault_dir: &std::path::Path) {
    let _ = std::fs::write(
        data_dir.join("active_vault_dir.txt"),
        vault_dir.to_string_lossy().as_bytes(),
    );
}

/// Switches the active vault to `target_vault` for `profile_key`, reloads `tasks.json` + Google Tasks
/// config cleanly (fail-closed on corrupt file), and notifies Widget + Reminder Daemon.
///
/// # Errors
/// Returns an error string if `target_vault/task/tasks.json` is corrupt or unreadable.
pub(crate) fn activate_vault_dir_for_state(
    state: &mut AppState,
    target_vault: PathBuf,
    profile_key: VaultProfileKey,
) -> Result<(), String> {
    let tasks_path = target_vault.join("task").join("tasks.json");
    let mut snapshot = load_tasks_snapshot(&tasks_path).map_err(|err| {
        log::error!("Refusing profile vault switch due to unreadable tasks.json: {err}");
        err.to_string()
    })?;
    let _ = ensure_vault_structure(&target_vault);
    if !state.is_demo {
        persist_active_vault_marker(&state.data_dir, &target_vault);
    }
    let now_ms = Local::now().timestamp_millis();
    if auto_spawn_missed_tasks(&mut snapshot, now_ms) {
        let _ = save_tasks_snapshot(&tasks_path, &snapshot);
    }
    let google_tasks_config = load_google_tasks_sync_config(&target_vault).unwrap_or_default();
    state.vault_dir = target_vault;
    state.active_profile_key = profile_key;
    state.vault_generation = state.vault_generation.wrapping_add(1);
    state.sync_remote_cache.clear();
    state.auto_sync.last_dirty_rev = state.dirty_tracker.current_revision();
    state.auto_sync.dirty_since_ms = None;
    state.snapshot = snapshot;
    state.corrupt_tasks_load_error = None;
    state.google_tasks_config = google_tasks_config;
    state.undo_stack.clear();
    state.redo_stack.clear();
    state.detail_draft = None;
    state.detail_dirty_since_ms = None;
    state.selected_habit_id = None;
    state.last_sync_report = None;
    // Isolate per-account notifications, digest keys, and Pomodoro focus mirror across vault switches.
    state.notifications.clear();
    state.fired_due_keys.clear();
    state.last_daily_digest_date = None;
    state.prefs.notification_history.clear();
    state.prefs.fired_due_keys.clear();
    state.prefs.last_daily_digest_date = None;
    state
        .prefs
        .focus_sessions
        .clone_from(&state.snapshot.focus_sessions);
    state
        .known_disk_prefs
        .focus_sessions
        .clone_from(&state.snapshot.focus_sessions);
    state.selected_project_id = active_projects(&state.snapshot)
        .first()
        .map(|p| p.id.clone());
    sync_widget_manifest(state);
    Ok(())
}

/// Switches the active local vault folder (Local account only), persists `vault_dir.txt` +
/// `active_vault_dir.txt` + `active_workspace.json`, and reloads `tasks.json` cleanly.
///
/// # Errors
/// Returns an error message if currently signed into a Cloud profile or if `tasks.json` is corrupt.
pub(crate) fn switch_local_vault_folder(
    state: &mut AppState,
    folder: PathBuf,
) -> Result<(), String> {
    if state.active_profile_key != VaultProfileKey::Local {
        return Err(match state.prefs.locale {
            LocaleMode::Vi => {
                "Kho Cloud được cô lập tự động theo tài khoản; hãy chuyển sang tài khoản Local để đổi thư mục."
                    .to_string()
            }
            LocaleMode::En => {
                "Cloud vaults are automatically isolated per account; switch to Local account to change folders."
                    .to_string()
            }
        });
    }
    let folder_str = folder.to_string_lossy().into_owned();
    activate_vault_dir_for_state(state, folder, VaultProfileKey::Local)?;
    if !state.is_demo {
        let _ = std::fs::write(state.data_dir.join("vault_dir.txt"), folder_str.as_bytes());
    }
    Ok(())
}

/// Evaluates whether signing into `target_key` can switch immediately (`Ok(true)`) or must pause
/// to show the Local Merge-vs-Separate onboarding modal (`Ok(false)`).
/// Switching from Cloud User A -> Cloud User B NEVER merges User A's vault into User B.
///
/// # Errors
/// Returns an error string if inspecting or loading the target vault fails.
pub(crate) fn prepare_cloud_account_transition(
    state: &mut AppState,
    target_key: VaultProfileKey,
    account_label: String,
    provider: CloudSyncProvider,
) -> Result<bool, String> {
    if state.active_profile_key == target_key {
        return Ok(true);
    }
    let target_vault = vault_dir_for_profile(&state.data_dir, &target_key);
    let target_has_data = target_vault.join("task").join("tasks.json").is_file()
        && inspect_vault_data(&target_vault)
            .map_err(|e| e.to_string())?
            .has_meaningful_data();

    if !target_has_data && state.active_profile_key == VaultProfileKey::Local {
        let local_summary = match inspect_vault_data(&state.vault_dir) {
            Ok(s) => s,
            Err(err) => {
                log::warn!(
                    "Local tasks.json unreadable during cloud sign-in; skipping merge prompt: {err}"
                );
                notoplus_storage::VaultDataSummary::default()
            }
        };
        if local_summary.has_meaningful_data() {
            if !state.is_demo {
                let marker = PendingOnboardingMarker {
                    account_label: account_label.clone(),
                    provider_wire: match provider {
                        CloudSyncProvider::GoogleDrive => "google_drive".to_string(),
                        CloudSyncProvider::PCloud => "pcloud".to_string(),
                    },
                    target_key: target_key.clone(),
                    local_vault_dir: state.vault_dir.clone(),
                    target_vault_dir: target_vault.clone(),
                };
                if let Err(err) = save_pending_onboarding_marker(&state.data_dir, &marker) {
                    log::warn!("Failed persisting pending onboarding marker: {err}");
                }
            }
            state.settings_open = false;
            state.account_popover_open = false;
            state.cloud_onboarding = Some(CloudOnboardingPrompt {
                account_label,
                provider,
                target_key,
                target_vault_dir: target_vault,
                local_vault_dir: state.vault_dir.clone(),
                local_tasks: local_summary.task_count,
                local_projects: local_summary.project_count,
                local_habits: local_summary.habit_count,
                local_focus: local_summary.focus_count,
            });
            return Ok(false);
        }
    }

    if !state.is_demo {
        let _ = clear_pending_onboarding_marker(&state.data_dir);
    }
    activate_vault_dir_for_state(state, target_vault, target_key)?;
    Ok(true)
}

/// Completes the Merge-vs-Separate onboarding modal choice, keeping the onboarding guard active
/// if merging or activating the target vault fails so auto-sync can never leak Local to Cloud.
///
/// # Errors
/// Returns an error string if merging or activating the target vault fails.
pub(crate) fn complete_cloud_onboarding(
    state: &mut AppState,
    merge_local: bool,
) -> Result<bool, String> {
    let Some(prompt) = state.cloud_onboarding.clone() else {
        return Ok(false);
    };
    let now_ms = Local::now().timestamp_millis();
    if merge_local {
        merge_local_vault_into_target(&prompt.local_vault_dir, &prompt.target_vault_dir, now_ms)
            .map_err(|e| e.to_string())?;
    }
    activate_vault_dir_for_state(state, prompt.target_vault_dir, prompt.target_key)?;
    state.cloud_onboarding = None;
    if !state.is_demo {
        let _ = clear_pending_onboarding_marker(&state.data_dir);
    }
    Ok(true)
}

/// Switches cleanly back to the remaining active cloud account or Local vault after sign-out,
/// auto-aligning `cloud_sync_provider` and optionally wiping the signed-out cloud account's cache.
///
/// # Errors
/// Returns an error string if activating the fallback vault or wiping cache fails.
pub(crate) fn switch_vault_after_sign_out(
    state: &mut AppState,
    wiped_cloud_key: Option<&VaultProfileKey>,
) -> Result<(), String> {
    state.cloud_onboarding = None;
    if !state.is_demo {
        let _ = clear_pending_onboarding_marker(&state.data_dir);
    }
    let next_key = resolve_active_profile_key(
        state.prefs.cloud_sync_provider,
        state.active_google.as_ref(),
        state.pcloud_meta.as_ref(),
    );
    match &next_key {
        VaultProfileKey::Google(_) => {
            state.prefs.cloud_sync_provider = CloudSyncProvider::GoogleDrive;
        }
        VaultProfileKey::PCloud(_) => {
            state.prefs.cloud_sync_provider = CloudSyncProvider::PCloud;
        }
        VaultProfileKey::Local => {}
    }
    let next_vault = if next_key == VaultProfileKey::Local {
        resolve_local_vault_dir(&state.data_dir)
    } else {
        vault_dir_for_profile(&state.data_dir, &next_key)
    };
    if wiped_cloud_key.is_some() {
        state.tasks_writer.invalidate_pending();
    }
    activate_vault_dir_for_state(state, next_vault, next_key)?;
    if let Some(key) = wiped_cloud_key {
        let _ = wipe_cloud_profile_vault_cache(&state.data_dir, key).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Reconciles external changes written to `tasks_desktop_prefs.json` (by Smooth or GPUI)
/// into live D2D state without leaking another account's `focus_sessions`, `notifications`,
/// or silently flipping `cloud_sync_provider` out from under the active isolated vault.
pub(crate) fn reconcile_external_prefs(state: &mut AppState, disk_prefs: DesktopPrefs) {
    let prev_disk_ids: std::collections::HashSet<&str> = state
        .known_disk_prefs
        .focus_sessions
        .iter()
        .map(|s| s.id.as_str())
        .collect();
    let new_ext_sessions: Vec<_> = disk_prefs
        .focus_sessions
        .iter()
        .filter(|s| !prev_disk_ids.contains(s.id.as_str()))
        .cloned()
        .collect();
    for sess in new_ext_sessions {
        if !state
            .snapshot
            .focus_sessions
            .iter()
            .any(|cur| cur.id == sess.id)
        {
            state.snapshot.focus_sessions.push(sess);
        }
    }
    state
        .snapshot
        .focus_sessions
        .sort_by_key(|a| std::cmp::Reverse(a.ended_at_ms));
    state.known_disk_prefs = disk_prefs.clone();
    if state.settings_open {
        state
            .prefs
            .focus_sessions
            .clone_from(&state.snapshot.focus_sessions);
        return;
    }
    let active_provider = state.prefs.cloud_sync_provider;
    state.sidebar_collapsed = disk_prefs.task_view_prefs.tasks_sidebar_collapsed;
    state.project_view_mode = if disk_prefs.task_view_prefs.kanban_view {
        ProjectViewMode::Kanban
    } else {
        ProjectViewMode::List
    };
    state.prefs = disk_prefs;
    // Never let external prefs silently switch cloud_sync_provider without a vault transition.
    state.prefs.cloud_sync_provider = active_provider;
    state
        .prefs
        .focus_sessions
        .clone_from(&state.snapshot.focus_sessions);
}

fn restore_pending_onboarding_prompt(
    data_dir: &std::path::Path,
    profile_key: &mut VaultProfileKey,
) -> Option<CloudOnboardingPrompt> {
    let marker = load_pending_onboarding_marker(data_dir)?;
    if marker.target_key == *profile_key {
        let summary = inspect_vault_data(&marker.local_vault_dir).unwrap_or_default();
        if summary.has_meaningful_data() {
            *profile_key = VaultProfileKey::Local;
            return Some(CloudOnboardingPrompt {
                account_label: marker.account_label,
                provider: if marker.provider_wire == "google_drive" {
                    CloudSyncProvider::GoogleDrive
                } else {
                    CloudSyncProvider::PCloud
                },
                target_key: marker.target_key,
                target_vault_dir: marker.target_vault_dir,
                local_vault_dir: marker.local_vault_dir,
                local_tasks: summary.task_count,
                local_projects: summary.project_count,
                local_habits: summary.habit_count,
                local_focus: summary.focus_count,
            });
        }
    }
    let _ = clear_pending_onboarding_marker(data_dir);
    None
}

/// Boots production `AppState` sharing 100% storage with `NotoTasks` Desktop & `Smooth`,
/// failing closed into read-only mode on corrupt `tasks.json` (never leaking demo data).
#[must_use]
pub(crate) fn load_production_state() -> (AppState, Arc<AuthSessionManager>) {
    let data_dir = resolve_data_dir();
    let prefs_path = data_dir.join("tasks_desktop_prefs.json");
    let mut prefs = load_desktop_prefs(&prefs_path).unwrap_or_default();
    let hlc_node_id = resolve_local_hlc_node_id(&prefs_path);

    let creds: Arc<dyn notoplus_platform::CredentialStore> = Arc::new(OsCredentialStore);
    let auth_manager = Arc::new(AuthSessionManager::with_paths(
        data_dir.clone(),
        None,
        creds,
    ));
    let active_google = auth_manager
        .load_offline_active_session()
        .ok()
        .flatten()
        .filter(|a| a.google_sub != LOCAL_PROFILE_SUB);
    let client_config = load_client_config(&data_dir, &OsCredentialStore)
        .ok()
        .flatten();
    let pcloud_meta = load_pcloud_account_meta(&data_dir).filter(|_| {
        load_active_pcloud_bearer(&data_dir, &OsCredentialStore)
            .ok()
            .flatten()
            .is_some()
    });
    let pcloud_cid = load_pcloud_client_id(&data_dir).unwrap_or_default();

    let mut profile_key = resolve_active_profile_key(
        prefs.cloud_sync_provider,
        active_google.as_ref(),
        pcloud_meta.as_ref(),
    );
    match &profile_key {
        VaultProfileKey::Google(_) => prefs.cloud_sync_provider = CloudSyncProvider::GoogleDrive,
        VaultProfileKey::PCloud(_) => prefs.cloud_sync_provider = CloudSyncProvider::PCloud,
        VaultProfileKey::Local => {}
    }
    let restored_onboarding = restore_pending_onboarding_prompt(&data_dir, &mut profile_key);

    let cli_vault = std::env::args().find_map(|a| a.strip_prefix("--vault=").map(PathBuf::from));
    let has_cli_vault = cli_vault.is_some();
    let vault_dir = cli_vault.unwrap_or_else(|| {
        if let Some(ref onb) = restored_onboarding {
            onb.local_vault_dir.clone()
        } else if profile_key == VaultProfileKey::Local {
            resolve_local_vault_dir(&data_dir)
        } else {
            vault_dir_for_profile(&data_dir, &profile_key)
        }
    });
    if !has_cli_vault {
        let legacy_vault = data_dir.join("vault");
        if let Err(err) =
            claim_legacy_vault_if_unowned(&legacy_vault, &vault_dir, &profile_key.owner_tag())
        {
            log::warn!("Legacy vault migration skipped: {err}");
        }
    }
    let _ = ensure_vault_structure(&vault_dir);
    persist_active_vault_marker(&data_dir, &vault_dir);

    let tasks_path = vault_dir.join("task").join("tasks.json");
    let now_ms = Local::now().timestamp_millis();
    let (snapshot, corrupt_err) = match load_tasks_snapshot(&tasks_path) {
        Ok(mut snap) => {
            if auto_spawn_missed_tasks(&mut snap, now_ms) {
                let _ = save_tasks_snapshot(&tasks_path, &snap);
            }
            (snap, None)
        }
        Err(err) => {
            log::error!("Corrupt tasks.json — entering read-only protection: {err}");
            (TasksFileSnapshot::default(), Some(err.to_string()))
        }
    };
    let google_tasks_config = load_google_tasks_sync_config(&vault_dir).unwrap_or_default();
    prefs.focus_sessions.clone_from(&snapshot.focus_sessions);

    let mut state = AppState::new_production_base(
        data_dir,
        vault_dir,
        prefs_path,
        hlc_node_id,
        snapshot,
        prefs,
        system_prefers_dark(),
    );
    state.active_profile_key = profile_key;
    state.cloud_onboarding = restored_onboarding;
    state.corrupt_tasks_load_error = corrupt_err;
    if let Some(err) = state.corrupt_tasks_load_error.clone() {
        state.push_toast(format!("Read-only: {err}"), true);
    }
    state.system_animations = system_animations_enabled();
    state.active_google = active_google;
    state.client_config = client_config;
    state.pcloud_meta = pcloud_meta;
    if !pcloud_cid.is_empty() {
        state.pcloud_client_id_buf.set_text(pcloud_cid);
    }
    state.google_tasks_config = google_tasks_config;
    state.refresh_startup_states();
    state.refresh_wallpaper_accent();
    (state, auth_manager)
}

/// Persists `tasks.json` off-thread via `SerializedTasksWriter` (coalescing stale writes,
/// suppressing self-write watcher reloads, and marking `dirty_tracker` for auto-sync).
/// Refuses to overwrite if `corrupt_tasks_load_error` is active.
pub(crate) fn persist_snapshot_bg(state: &AppState, watcher: Option<Arc<WorkspaceWatcher>>) {
    persist_snapshot_bg_inner(state, watcher, true);
}

/// Persists `tasks.json` locally (e.g. passive reminder trigger status) without marking the
/// sync `DirtyTracker` dirty so idle local alarm ticks never trigger unnecessary cloud pushes.
pub(crate) fn persist_snapshot_local_only_bg(
    state: &AppState,
    watcher: Option<Arc<WorkspaceWatcher>>,
) {
    persist_snapshot_bg_inner(state, watcher, false);
}

fn persist_snapshot_bg_inner(
    state: &AppState,
    watcher: Option<Arc<WorkspaceWatcher>>,
    mark_dirty: bool,
) {
    if state.is_demo || state.cloud_onboarding.is_some() {
        return;
    }
    if state.corrupt_tasks_load_error.is_some() {
        log::warn!("Blocked tasks.json save while corrupt-file read-only protection is active");
        return;
    }
    if mark_dirty {
        let _ = state.dirty_tracker.mark_dirty();
    }
    let path = state.vault_dir.join("task").join("tasks.json");
    let snap = state.snapshot.clone();
    let writer = state.tasks_writer.clone();
    let seq = writer.next_sequence();
    let _ = spawn_thread("d2d-save-tasks", move || {
        if let Err(err) = writer.write_if_latest(seq, &path, &snap, watcher.as_deref()) {
            log::error!("Failed saving tasks.json: {err}");
        }
    });
}

/// Blocking flush used on window close and immediately before cloud sync.
pub(crate) fn flush_snapshot_blocking(state: &AppState, watcher: Option<&WorkspaceWatcher>) {
    if state.is_demo || state.corrupt_tasks_load_error.is_some() {
        return;
    }
    let path = state.vault_dir.join("task").join("tasks.json");
    if let Err(err) = state
        .tasks_writer
        .write_blocking(&path, &state.snapshot, watcher)
    {
        log::error!("Failed blocking flush of tasks.json: {err}");
    }
}

pub(crate) fn persist_prefs_hlc(state: &mut AppState) {
    if state.is_demo || state.cloud_onboarding.is_some() || state.settings_open {
        return;
    }
    let now_ms = Local::now().timestamp_millis();
    stamp_changed_desktop_prefs_fields_hlc(
        &state.known_disk_prefs,
        &mut state.prefs,
        now_ms,
        &state.hlc_node_id,
    );
    if let Some(watcher) = state.prefs_watcher.as_ref() {
        watcher.mark_self_write();
    }
    let path = state.prefs_path.clone();
    let base = state.known_disk_prefs.clone();
    let local = state.prefs.clone();
    let node_id = state.hlc_node_id.clone();
    if let Ok(merged) =
        save_desktop_prefs_three_way_locked_hlc(&path, &base, &local, now_ms, &node_id)
    {
        state.known_disk_prefs = merged.clone();
        state.prefs = merged;
    }
}

/// Starts event-driven OS watchers for external edits to `tasks.json` and `tasks_desktop_prefs.json`
/// (zero periodic polling threads; cleanly replaces prior watchers on vault switches).
pub(crate) fn start_workspace_watcher(
    state: &mut AppState,
    queue: WorkerQueue,
    handle: WindowHandle,
) -> Option<Arc<WorkspaceWatcher>> {
    if state.is_demo {
        return None;
    }
    state.prefs_watcher = None;
    let tasks_path = state.vault_dir.join("task").join("tasks.json");
    let tasks_path_watch = tasks_path.clone();
    let prefs_path = state.prefs_path.clone();
    let watch_gen = state.vault_generation;
    let q_tasks = Arc::clone(&queue);
    let h_tasks = handle.clone();
    let watcher = WorkspaceWatcher::start(&state.vault_dir, &tasks_path_watch, move |sig| {
        if matches!(sig, WatchSignal::TasksChanged)
            && let Ok(snap) = load_tasks_snapshot(&tasks_path)
        {
            q_tasks.lock().push(WorkerEvent::ExternalTasksReloaded {
                generation: watch_gen,
                snapshot: Box::new(snap),
            });
            h_tasks.wake();
        }
    })
    .ok()
    .map(Arc::new);

    let prefs_path_cb = prefs_path.clone();
    state.prefs_watcher = WorkspaceWatcher::watch_file(&prefs_path, move || {
        if let Ok(p) = load_desktop_prefs(&prefs_path_cb) {
            queue
                .lock()
                .push(WorkerEvent::ExternalPrefsReloaded(Box::new(p)));
            handle.wake();
        }
    })
    .ok()
    .map(Arc::new);
    watcher
}

pub(crate) fn spawn_cloud_sync(
    state: &mut AppState,
    auth_manager: &Arc<AuthSessionManager>,
    queue: WorkerQueue,
    handle: WindowHandle,
    watcher: Option<&WorkspaceWatcher>,
    force_full_gtasks: bool,
    is_auto: bool,
) {
    if state.is_demo
        || state.syncing
        || state.corrupt_tasks_load_error.is_some()
        || state.cloud_onboarding.is_some()
    {
        return;
    }
    let expected_key = resolve_active_profile_key(
        state.prefs.cloud_sync_provider,
        state.active_google.as_ref(),
        state.pcloud_meta.as_ref(),
    );
    if expected_key == VaultProfileKey::Local || state.active_profile_key != expected_key {
        log::warn!(
            "Blocked cloud sync because active vault ({:?}) does not match expected profile ({:?})",
            state.active_profile_key,
            expected_key
        );
        return;
    }
    // Only flush tasks.json to disk when local edits are actually pending; writing an unchanged
    // snapshot on idle checks wakes sibling processes (Smooth, Widget, Reminder Daemon) for nothing.
    if state.dirty_tracker.pending_changes() > 0 {
        flush_snapshot_blocking(state, watcher);
    }
    if force_full_gtasks {
        state.sync_remote_cache.invalidate_vault(&state.vault_dir);
    }
    let Ok(rt) = shared_tokio_runtime() else {
        log::error!("Failed initializing shared Tokio runtime for cloud sync");
        return;
    };
    state.syncing = true;
    let generation = state.vault_generation;
    let start_rev = state.dirty_tracker.current_revision();
    let provider = state.prefs.cloud_sync_provider;
    let data_dir = state.data_dir.clone();
    let vault_dir = state.vault_dir.clone();
    let google_cfg = state.client_config.clone();
    let has_google = state.active_google.is_some();
    let pcloud_meta = state.pcloud_meta.clone();
    let manager = Arc::clone(auth_manager);
    let dirty = state.dirty_tracker.clone();
    let flight = state.single_flight.clone();
    let remote_cache = state.sync_remote_cache.clone();
    let theme = state.prefs.theme_mode;
    let locale = state.prefs.locale;

    rt.spawn(async move {
        let outcome = run_sync_job_async(
            provider,
            &data_dir,
            &vault_dir,
            &manager,
            google_cfg.as_ref(),
            has_google,
            pcloud_meta.as_ref(),
            &dirty,
            &flight,
            &remote_cache,
            theme,
            locale,
            force_full_gtasks,
        )
        .await;
        queue.lock().push(WorkerEvent::SyncFinished {
            generation,
            start_rev,
            result: outcome,
            is_auto,
        });
        handle.wake();
    });
}

/// Fast cloud-check interval (12s) used ONLY while an alarm is actively ringing on Desktop so
/// completing or dismissing the task on Android silences the Windows alarm within seconds.
pub(crate) const ACTIVE_ALARM_SYNC_POLL_MS: i64 = 12_000;
const TRAY_IDLE_SYNC_MIN_MS: i64 = 120_000;

/// Computes the active cloud auto-sync polling interval in milliseconds.
///
/// While at least one alarm is actively ringing (`has_active_alarms == true`), overrides idle
/// tray throttling and multi-minute intervals with `ACTIVE_ALARM_SYNC_POLL_MS` (12s) using
/// lightweight cached remote metadata checks.
#[must_use]
pub(crate) fn effective_auto_sync_interval_ms(
    prefs: &DesktopPrefs,
    has_active_alarms: bool,
    window_visible: bool,
) -> Option<i64> {
    if has_active_alarms {
        return Some(ACTIVE_ALARM_SYNC_POLL_MS);
    }
    let tray_min_ms = if window_visible {
        0_i64
    } else {
        TRAY_IDLE_SYNC_MIN_MS
    };
    prefs
        .normalized_auto_sync_interval_ms()
        .map(|interval_ms| interval_ms.max(tray_min_ms))
}

/// Evaluates startup sync, 4s dirty-edit debounce, 12s active-alarm watch, and configurable
/// periodic cloud checks (default 5 min, >= 2 min when hidden to tray).
pub(crate) fn poll_auto_sync_tick(
    state: &mut AppState,
    auth_manager: &Arc<AuthSessionManager>,
    queue: &WorkerQueue,
    handle: &WindowHandle,
    watcher: Option<&WorkspaceWatcher>,
) {
    if state.is_demo
        || !state.prefs.auto_sync_enabled
        || !state.sync_provider_connected()
        || state.corrupt_tasks_load_error.is_some()
        || state.cloud_onboarding.is_some()
    {
        return;
    }
    let now_ms = Local::now().timestamp_millis();
    if !state.auto_sync.startup_synced {
        state.auto_sync.startup_synced = true;
        state.auto_sync.last_gtasks_poll_ms = now_ms;
        state.auto_sync.last_focus_sync_ms = now_ms;
        spawn_cloud_sync(
            state,
            auth_manager,
            Arc::clone(queue),
            handle.clone(),
            watcher,
            false,
            true,
        );
        return;
    }
    let current_rev = state.dirty_tracker.current_revision();
    if current_rev != state.auto_sync.last_dirty_rev {
        state.auto_sync.last_dirty_rev = current_rev;
        if state.dirty_tracker.pending_changes() > 0 {
            state.auto_sync.dirty_since_ms = Some(now_ms);
        }
    }
    if let Some(since) = state.auto_sync.dirty_since_ms
        && now_ms.saturating_sub(since) >= AUTO_SYNC_DEBOUNCE_MS
        && !state.syncing
    {
        state.auto_sync.dirty_since_ms = None;
        state.auto_sync.last_gtasks_poll_ms = now_ms;
        spawn_cloud_sync(
            state,
            auth_manager,
            Arc::clone(queue),
            handle.clone(),
            watcher,
            false,
            true,
        );
        return;
    }
    let has_active_alarms = !state.active_alarms.is_empty();
    if let Some(interval_ms) = effective_auto_sync_interval_ms(
        &state.prefs,
        has_active_alarms,
        handle.is_visible_or_detached(),
    ) && !state.syncing
        && now_ms.saturating_sub(state.auto_sync.last_gtasks_poll_ms) >= interval_ms
    {
        state.auto_sync.last_gtasks_poll_ms = now_ms;
        spawn_cloud_sync(
            state,
            auth_manager,
            Arc::clone(queue),
            handle.clone(),
            watcher,
            false,
            true,
        );
    }
}

/// Refreshes pCloud account metadata and triggers focus auto-sync on window activation (with 2m cooldown).
pub(crate) fn handle_window_focus_sync(
    state: &mut AppState,
    auth_manager: &Arc<AuthSessionManager>,
    queue: &WorkerQueue,
    handle: &WindowHandle,
    watcher: Option<&WorkspaceWatcher>,
) {
    if state.is_demo || state.cloud_onboarding.is_some() || state.settings_open {
        return;
    }
    let disk_pcloud = load_pcloud_account_meta(&state.data_dir);
    if disk_pcloud.as_ref().map(|m| m.uid) == state.pcloud_meta.as_ref().map(|m| m.uid) {
        state.pcloud_meta = disk_pcloud;
    }
    let now_ms = Local::now().timestamp_millis();
    let last_activity_ms = state
        .auto_sync
        .last_focus_sync_ms
        .max(state.auto_sync.last_gtasks_poll_ms);
    if state.prefs.auto_sync_enabled
        && state.sync_provider_connected()
        && !state.syncing
        && now_ms.saturating_sub(last_activity_ms) >= AUTO_SYNC_FOCUS_COOLDOWN_MS
    {
        state.auto_sync.last_focus_sync_ms = now_ms;
        state.auto_sync.last_gtasks_poll_ms = now_ms;
        spawn_cloud_sync(
            state,
            auth_manager,
            Arc::clone(queue),
            handle.clone(),
            watcher,
            false,
            true,
        );
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Sync background job receives explicit owned/borrowed sync parameters"
)]
async fn run_sync_job_async(
    provider: CloudSyncProvider,
    data_dir: &std::path::Path,
    vault_dir: &std::path::Path,
    manager: &Arc<AuthSessionManager>,
    google_cfg: Option<&GoogleOAuthClientConfig>,
    has_google: bool,
    pcloud_meta: Option<&PCloudAccountMeta>,
    dirty: &notoplus_sync::DirtyTracker,
    flight: &notoplus_sync::SyncSingleFlight,
    remote_cache: &SyncRemoteCache,
    theme: ThemeMode,
    locale: LocaleMode,
    force_full_gtasks: bool,
) -> Result<(Option<Box<TasksFileSnapshot>>, notoplus_sync::SyncReport), String> {
    let outcome = match provider {
        CloudSyncProvider::GoogleDrive => {
            let cfg = google_cfg
                .filter(|_| has_google)
                .ok_or_else(|| "Google account not connected".to_string())?;
            let endpoints = ManualSyncEndpoints::default();
            run_manual_sync_cached_async(
                ManualSyncParams {
                    vault_dir,
                    auth_manager: Arc::clone(manager),
                    client_cfg: cfg,
                    endpoints: &endpoints,
                    dirty_tracker: dirty,
                    single_flight: flight,
                    widget_root_override: None,
                    theme,
                    locale,
                    now_ms: None,
                    force_full_google_tasks_sync: force_full_gtasks,
                },
                Some(remote_cache),
            )
            .await
            .map_err(|e| e.to_string())?
        }
        CloudSyncProvider::PCloud => {
            let pcloud = if let Some(meta) = pcloud_meta {
                let bearer = load_active_pcloud_bearer(data_dir, &OsCredentialStore)
                    .map_err(|e| e.to_string())?
                    .ok_or_else(|| SyncError::Unauthorized.to_string())?;
                Some(PCloudClient::new(&meta.api_hostname, bearer).map_err(|e| e.to_string())?)
            } else {
                None
            };
            let gtasks = if has_google && let Some(cfg) = google_cfg {
                let adapter = Arc::new(
                    AuthTokenSourceAdapter::new(
                        Arc::clone(manager),
                        cfg.clone(),
                        GoogleOAuthEndpoints::default(),
                    )
                    .map_err(|e| e.to_string())?,
                );
                let token_dyn: Arc<dyn AccessTokenSource> = adapter;
                Some(
                    GoogleTasksHttpClient::new(GoogleTasksEndpoints::default(), token_dyn)
                        .map_err(|e| e.to_string())?,
                )
            } else {
                None
            };
            if pcloud.is_none() && gtasks.is_none() {
                return Err("No cloud provider connected".to_string());
            }
            let gt_ref = gtasks
                .as_ref()
                .map(|c| c as &dyn notoplus_sync::GoogleTasksApi);
            sync_tasks_via_pcloud_and_gtasks_cached(
                vault_dir,
                pcloud.as_ref(),
                gt_ref,
                dirty,
                flight,
                None,
                force_full_gtasks,
                Some(remote_cache),
            )
            .await
            .map_err(|e| e.to_string())?
        }
    };
    Ok((outcome.snapshot.map(Box::new), outcome.report))
}

pub(crate) fn spawn_google_sign_in(
    state: &mut AppState,
    auth_manager: &Arc<AuthSessionManager>,
    queue: WorkerQueue,
    handle: WindowHandle,
) {
    let Some(cfg) = state.client_config.clone() else {
        state.push_toast("Google OAuth Client ID missing", true);
        return;
    };
    if state.connecting_auth {
        return;
    }
    state.connecting_auth = true;
    let cancel = Arc::new(AtomicBool::new(false));
    state.oauth_cancel_flag = Some(Arc::clone(&cancel));
    let manager = Arc::clone(auth_manager);
    let theme = state.prefs.theme_mode;
    let locale = state.prefs.locale;
    let _ = spawn_thread("d2d-google-oauth", move || {
        let res = (|| -> Result<notoplus_auth::PublicGoogleAccount, String> {
            let rt = shared_tokio_runtime()?;
            let acct = rt
                .block_on(run_google_pkce_sign_in_async(
                    &manager, &cfg, None, locale, theme, cancel,
                ))
                .map_err(|e| e.to_string())?;
            Ok(acct)
        })();
        queue.lock().push(WorkerEvent::GoogleConnected(res));
        handle.wake();
    });
}

pub(crate) fn spawn_pcloud_sign_in(state: &mut AppState, queue: WorkerQueue, handle: WindowHandle) {
    let typed_cid = state.pcloud_client_id_buf.text().trim().to_string();
    if !typed_cid.is_empty() {
        let _ = save_pcloud_client_id(&state.data_dir, &typed_cid);
    }
    let client_id = load_pcloud_client_id(&state.data_dir).unwrap_or(typed_cid);
    if client_id.is_empty() {
        state.push_toast("pCloud Client ID missing", true);
        return;
    }
    if state.connecting_auth {
        return;
    }
    state.connecting_auth = true;
    let cancel = Arc::new(AtomicBool::new(false));
    state.oauth_cancel_flag = Some(Arc::clone(&cancel));
    let data_dir = state.data_dir.clone();
    let _ = spawn_thread("d2d-pcloud-oauth", move || {
        let res = (|| -> Result<PCloudAccountMeta, String> {
            let rt = shared_tokio_runtime()?;
            rt.block_on(run_pcloud_token_sign_in_async(
                &data_dir,
                &OsCredentialStore,
                &client_id,
                cancel,
            ))
            .map_err(|e| e.to_string())
        })();
        queue.lock().push(WorkerEvent::PCloudConnected(res));
        handle.wake();
    });
}

pub(crate) fn spawn_pcloud_redirect_connect(
    state: &mut AppState,
    queue: WorkerQueue,
    handle: WindowHandle,
) {
    let raw_url = state.pcloud_redirect_buf.text().trim().to_string();
    if raw_url.is_empty() || state.connecting_auth {
        return;
    }
    let typed_cid = state.pcloud_client_id_buf.text().trim().to_string();
    let client_id = load_pcloud_client_id(&state.data_dir).unwrap_or(typed_cid);
    state.connecting_auth = true;
    let data_dir = state.data_dir.clone();
    let _ = spawn_thread("d2d-pcloud-redirect", move || {
        let res = (|| -> Result<PCloudAccountMeta, String> {
            let rt = shared_tokio_runtime()?;
            rt.block_on(connect_pcloud_from_redirect_url_async(
                &data_dir,
                &OsCredentialStore,
                &client_id,
                &raw_url,
                None,
            ))
            .map_err(|e| e.to_string())
        })();
        queue.lock().push(WorkerEvent::PCloudConnected(res));
        handle.wake();
    });
}

pub(crate) fn cancel_active_oauth(state: &mut AppState) {
    if let Some(flag) = state.oauth_cancel_flag.take() {
        flag.store(true, Ordering::SeqCst);
    }
    state.connecting_auth = false;
}

pub(crate) fn disconnect_pcloud_now(state: &mut AppState) {
    let _ = disconnect_pcloud(&state.data_dir, &OsCredentialStore);
    state.pcloud_meta = None;
}

pub(crate) fn spawn_refresh_google_lists(
    state: &AppState,
    auth_manager: &Arc<AuthSessionManager>,
    queue: WorkerQueue,
    handle: WindowHandle,
) {
    let Some(cfg) = state.client_config.clone() else {
        return;
    };
    if state.active_google.is_none() {
        return;
    }
    let manager = Arc::clone(auth_manager);
    let vault = state.vault_dir.clone();
    let generation = state.vault_generation;
    let projects = active_projects(&state.snapshot);
    let _ = spawn_thread("d2d-gtasks-lists", move || {
        let res = (|| -> Result<notoplus_sync::GoogleTasksSyncConfig, String> {
            let rt = shared_tokio_runtime()?;
            let adapter = Arc::new(
                AuthTokenSourceAdapter::new(manager, cfg, GoogleOAuthEndpoints::default())
                    .map_err(|e| e.to_string())?,
            );
            let token_dyn: Arc<dyn AccessTokenSource> = adapter;
            let client = GoogleTasksHttpClient::new(GoogleTasksEndpoints::default(), token_dyn)
                .map_err(|e| e.to_string())?;
            let lists = rt
                .block_on(client.list_task_lists())
                .map_err(|e| e.to_string())?;
            let mut gcfg = load_google_tasks_sync_config(&vault).unwrap_or_default();
            gcfg.mappings = merge_discovered_google_lists(&gcfg.mappings, &lists, &projects);
            save_google_tasks_sync_config(&vault, &gcfg).map_err(|e| e.to_string())?;
            Ok(gcfg)
        })();
        queue.lock().push(WorkerEvent::GoogleListsRefreshed {
            generation,
            result: res,
        });
        handle.wake();
    });
}

pub(crate) fn maybe_auto_check_updates_on_startup(
    state: &mut AppState,
    queue: WorkerQueue,
    handle: WindowHandle,
) {
    if state.is_demo || !state.prefs.auto_check_updates {
        return;
    }
    let now_ms = Local::now().timestamp_millis();
    let last_ms = state.prefs.last_update_check_ms.unwrap_or(0);
    if now_ms.saturating_sub(last_ms) < AUTO_UPDATE_CHECK_COOLDOWN_MS {
        return;
    }
    state.prefs.last_update_check_ms = Some(now_ms);
    persist_prefs_hlc(state);
    spawn_update_check(state, queue, handle);
}

pub(crate) fn spawn_update_check(state: &mut AppState, queue: WorkerQueue, handle: WindowHandle) {
    if state.updater.checking {
        return;
    }
    state.updater.checking = true;
    let typed = state.update_repo_buf.text().trim().to_string();
    let raw_repo = if !typed.is_empty() {
        typed
    } else if state.prefs.update_repo.trim().is_empty() {
        DEFAULT_UPDATE_REPO.to_string()
    } else {
        state.prefs.update_repo.clone()
    };
    let locale = state.prefs.locale;
    let prefer_setup = std::env::current_exe().is_ok_and(|p| is_nsis_installed(&p));
    let _ = spawn_thread("d2d-update-check", move || {
        type CheckRes = (
            Option<String>,
            Option<String>,
            Option<String>,
            Option<Box<ReleaseInfo>>,
            String,
        );
        let res = (|| -> Result<CheckRes, String> {
            let clean = validate_github_repo(&raw_repo).map_err(|e| e.to_string())?;
            match check_latest_github_release_blocking(
                &clean,
                env!("CARGO_PKG_VERSION"),
                prefer_setup,
            )
            .map_err(|e| e.to_string())?
            {
                UpdateCheckOutcome::UpToDate { latest, .. } => {
                    let msg = match locale {
                        LocaleMode::Vi => format!("Đang ở bản mới nhất (v{latest})"),
                        LocaleMode::En => format!("Up to date (v{latest})"),
                    };
                    Ok((Some(latest.to_string()), None, None, None, msg))
                }
                UpdateCheckOutcome::Available(info) => {
                    let msg = match locale {
                        LocaleMode::Vi => format!("Có bản mới {} trên GitHub", info.tag_name),
                        LocaleMode::En => {
                            format!("New version {} available on GitHub", info.tag_name)
                        }
                    };
                    let ver = Some(info.tag_name.clone());
                    let url = Some(info.html_url.clone());
                    let notes = (!info.body.trim().is_empty()).then(|| info.body.clone());
                    Ok((ver, url, notes, Some(info), msg))
                }
            }
        })();
        queue.lock().push(WorkerEvent::UpdateChecked(res));
        handle.wake();
    });
}

pub(crate) fn spawn_download_and_install_update(
    state: &mut AppState,
    queue: WorkerQueue,
    handle: WindowHandle,
) {
    let Some(release) = state.updater.available_release.clone() else {
        return;
    };
    if state.updater.downloading || state.updater.restarting {
        return;
    }
    state.updater.downloading = true;
    let _ = spawn_thread("d2d-update-install", move || {
        let res = (|| -> Result<String, String> {
            let staged = download_and_stage_update_blocking(&release, env!("CARGO_PKG_VERSION"))
                .map_err(|e| e.to_string())?;
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            launch_staged_update(&staged, &exe, std::process::id()).map_err(|e| e.to_string())?;
            Ok(release.tag_name.clone())
        })();
        queue.lock().push(WorkerEvent::UpdateInstalled(res));
        handle.wake();
    });
}

/// Downloads a cloud-only attachment lazily on a background thread (Drive or pCloud), verifies SHA-256,
/// saves it atomically inside `<vault_dir>/attachments/`, and posts `WorkerEvent::AttachmentDownloaded`.
pub(crate) fn spawn_download_and_open_attachment(
    state: &AppState,
    auth_manager: &Arc<AuthSessionManager>,
    attachment: AttachmentRecord,
    queue: WorkerQueue,
    handle: WindowHandle,
) {
    let vault_dir = state.vault_dir.clone();
    let data_dir = state.data_dir.clone();
    let provider_tag = attachment.cloud_provider.clone().unwrap_or_else(|| {
        match state.prefs.cloud_sync_provider {
            CloudSyncProvider::GoogleDrive => "gdrive".to_string(),
            CloudSyncProvider::PCloud => "pcloud".to_string(),
        }
    });
    let auth_mgr = Arc::clone(auth_manager);
    let pcloud_meta = state.pcloud_meta.clone();
    let _ = spawn_thread("d2d-att-download", move || {
        let res = (|| -> Result<PathBuf, String> {
            let rt = shared_tokio_runtime()?;
            if provider_tag == "gdrive" {
                let cfg = load_client_config(&data_dir, &OsCredentialStore)
                    .map_err(|e| e.to_string())?
                    .ok_or_else(|| {
                        "Google OAuth client not configured for Drive download".to_string()
                    })?;
                let token_adapter = Arc::new(
                    AuthTokenSourceAdapter::new(auth_mgr, cfg, GoogleOAuthEndpoints::default())
                        .map_err(|e| e.to_string())?,
                );
                let token_dyn: Arc<dyn AccessTokenSource> = token_adapter;
                let drive = DriveClient::new(DriveEndpoints::default(), token_dyn)
                    .map_err(|e| e.to_string())?;
                rt.block_on(ensure_attachment_downloaded_drive(
                    &vault_dir,
                    &attachment,
                    &drive,
                ))
                .map_err(|e| e.to_string())
            } else {
                let meta = pcloud_meta.ok_or_else(|| "pCloud account not connected".to_string())?;
                let bearer = load_active_pcloud_bearer(&data_dir, &OsCredentialStore)
                    .map_err(|e| e.to_string())?
                    .ok_or_else(|| "pCloud access token missing".to_string())?;
                let pc =
                    PCloudClient::new(&meta.api_hostname, bearer).map_err(|e| e.to_string())?;
                rt.block_on(ensure_attachment_downloaded_pcloud(
                    &vault_dir,
                    &attachment,
                    &pc,
                ))
                .map_err(|e| e.to_string())
            }
        })();
        queue.lock().push(WorkerEvent::AttachmentDownloaded(res));
        handle.wake();
    });
}
