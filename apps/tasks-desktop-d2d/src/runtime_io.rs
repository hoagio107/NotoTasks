//! Serialized crash-safe persistence, panic logging, widget manifest sync, reminder daemon
//! startup sync, off-UI-thread due reminder & daily digest dispatcher, and audio chimes.

use crate::state::{ActiveAlarmAlert, AppState};
use chrono::{Local, Timelike};
use notoplus_auth::LOCAL_PROFILE_SUB;
use notoplus_domain::filters::filter_tasks_for_view;
use notoplus_domain::habits_ops::collect_due_habit_reminders;
use notoplus_domain::i18n::strings_for;
use notoplus_domain::models::{
    DesktopPrefs, LocaleMode, NotificationKind, NotificationSoundKind, StoredNotification,
    TasksFileSnapshot, WidgetViewMode,
};
use notoplus_domain::tasks_ops::{collect_due_timed_task_fallbacks, mark_due_reminders_triggered};
use notoplus_platform::{
    AlarmToastActions, TaskToastPayload, ToastAudioMode, dismiss_local_task_alarm_toast,
    launch_reminder_daemon, play_completion_chime, send_local_task_toast_with_alarm_actions,
    send_local_task_toast_with_audio, signal_stop_reminder_daemon, spawn_thread,
};
use notoplus_storage::{
    StorageResult, WorkspaceManifestInput, WorkspaceWatcher, save_tasks_snapshot,
    write_active_workspace_manifest,
};
use parking_lot::Mutex;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_STORED_NOTIFICATIONS: usize = 50;

/// Serializes disk writes of `tasks.json` behind a dedicated `parking_lot::Mutex` and monotonic
/// sequence number so concurrent rapid mutations never write out-of-order or trigger self-reloads.
#[derive(Clone, Default)]
pub(crate) struct SerializedTasksWriter {
    io_lock: Arc<Mutex<()>>,
    latest_seq: Arc<AtomicU64>,
}

impl SerializedTasksWriter {
    pub(crate) fn next_sequence(&self) -> u64 {
        self.latest_seq.fetch_add(1, Ordering::AcqRel) + 1
    }

    /// Persists `snapshot` only if `seq` is still the newest queued write (coalescing stale writes).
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

    /// Supersedes any queued background saves and waits for any active disk write to finish
    /// (used right before shared-PC cloud cache wiping so queued writes cannot recreate deleted files).
    pub(crate) fn invalidate_pending(&self) {
        let _seq = self.next_sequence();
        let _guard = self.io_lock.lock();
    }

    /// Blocking flush (e.g. on close or pre-sync), superseding any earlier queued writes.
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

/// Installs a panic hook writing crash diagnostics to `<data_dir>/crash.log`.
pub(crate) fn install_crash_panic_hook(data_dir: PathBuf) {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let log_path = data_dir.join("crash.log");
        let ts = Local::now().to_rfc3339();
        let entry = format!("[{ts}] nototasks-d2d panic: {info}\n");
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .and_then(|mut f| std::io::Write::write_all(&mut f, entry.as_bytes()));
        default_hook(info);
    }));
}

/// Maps `NotificationSettings` sound preferences to platform `ToastAudioMode`.
#[must_use]
pub(crate) const fn toast_audio_mode(prefs: &DesktopPrefs) -> ToastAudioMode {
    if !prefs.notifications.sound_enabled {
        return ToastAudioMode::Silent;
    }
    match prefs.notifications.sound_kind {
        NotificationSoundKind::Chime => ToastAudioMode::Chime,
        NotificationSoundKind::Pop => ToastAudioMode::Pop,
        NotificationSoundKind::Subtle => ToastAudioMode::Subtle,
    }
}

/// Plays the configured completion chime asynchronously (no-op when sound is muted or demo mode).
pub(crate) fn play_completion_sound(state: &AppState) {
    if !state.is_demo && state.prefs.notifications.sound_enabled {
        play_completion_chime(toast_audio_mode(&state.prefs));
    }
}

/// Writes `active_workspace.json` so sibling desktop widget & reminder daemon stay in sync.
pub(crate) fn sync_widget_manifest(state: &AppState) {
    if state.is_demo {
        return;
    }
    #[cfg(test)]
    let widget_root = Some(state.data_dir.as_path());
    #[cfg(not(test))]
    let widget_root: Option<&Path> = None;
    let now_ms = Local::now().timestamp_millis();
    let (account_id, account_name) = match &state.active_profile_key {
        notoplus_storage::VaultProfileKey::Local => {
            (LOCAL_PROFILE_SUB.to_string(), "Local".to_string())
        }
        notoplus_storage::VaultProfileKey::Google(sub) => {
            let label = state
                .active_google
                .as_ref()
                .filter(|g| g.google_sub == *sub)
                .map_or_else(|| sub.clone(), |g| g.email.clone());
            (sub.clone(), label)
        }
        notoplus_storage::VaultProfileKey::PCloud(uid) => {
            let label = state
                .pcloud_meta
                .as_ref()
                .filter(|p| p.uid == *uid)
                .map_or_else(|| format!("pcloud:{uid}"), |p| p.email.clone());
            (format!("pcloud:{uid}"), label)
        }
    };
    let _ = write_active_workspace_manifest(&WorkspaceManifestInput {
        widget_root,
        account_id: &account_id,
        account_name: &account_name,
        vault_dir: &state.vault_dir,
        theme: state.prefs.theme_mode,
        locale: state.prefs.locale,
        now_ms,
    });
}

/// Synchronizes the running headless reminder daemon lifecycle with prefs without overriding
/// the user's independent Windows startup selections.
pub(crate) fn sync_reminder_daemon(state: &AppState) {
    if state.is_demo {
        return;
    }
    if state.prefs.notifications.background_daemon_enabled {
        let _ = launch_reminder_daemon(Some(&state.vault_dir));
    } else {
        signal_stop_reminder_daemon();
    }
}

/// Prepends an in-app notification to both live state and persisted `prefs.notification_history`.
pub(crate) fn push_in_app_notification(
    state: &mut AppState,
    task_id: Option<String>,
    title: String,
    detail: String,
    kind: NotificationKind,
) {
    let now_ms = Local::now().timestamp_millis();
    let entry = StoredNotification {
        id: uuid::Uuid::new_v4().to_string(),
        task_id,
        title,
        detail,
        created_at_ms: now_ms,
        unread: true,
        kind,
    };
    state.notifications.insert(0, entry);
    state.notifications.truncate(MAX_STORED_NOTIFICATIONS);
    state
        .prefs
        .notification_history
        .clone_from(&state.notifications);
}

#[derive(Debug, Clone)]
pub(crate) struct QueuedOsToast {
    pub(crate) payload: TaskToastPayload,
    pub(crate) audio: ToastAudioMode,
    pub(crate) is_alarm: bool,
    pub(crate) alarm_actions: Option<AlarmToastActions>,
}

fn dispatch_os_toasts_bg(toasts: Vec<QueuedOsToast>) {
    if toasts.is_empty() {
        return;
    }
    let _ = spawn_thread("d2d-os-toasts", move || {
        for toast in toasts {
            if toast.is_alarm {
                let _ = send_local_task_toast_with_alarm_actions(
                    &toast.payload,
                    toast.audio,
                    true,
                    toast.alarm_actions.as_ref(),
                );
            } else {
                let _ = send_local_task_toast_with_audio(&toast.payload, toast.audio);
            }
        }
    });
}

/// Dismisses live Windows Action Center alarm toasts off the UI thread so looping alarm chimes
/// stop immediately when completed or dismissed on this device or via cross-device cloud sync.
pub(crate) fn dismiss_alarm_toasts_bg(resolved: Vec<(String, String)>) {
    if resolved.is_empty() {
        return;
    }
    let mut unique: Vec<(String, String)> = Vec::with_capacity(resolved.len());
    for pair in resolved {
        if !unique.contains(&pair) {
            unique.push(pair);
        }
    }
    let _ = spawn_thread("d2d-os-toast-dismiss", move || {
        for (task_id, reminder_id) in unique {
            let _ = dismiss_local_task_alarm_toast(&task_id, &reminder_id);
        }
    });
}

/// Sends a test OS notification and records it in the in-app Notification Center.
pub(crate) fn send_test_notification(state: &mut AppState) {
    let (title, body) = match state.prefs.locale {
        LocaleMode::Vi => (
            "Thông báo thử nghiệm".to_string(),
            "Hệ thống nhắc việc và chuông báo đang hoạt động bình thường.".to_string(),
        ),
        LocaleMode::En => (
            "Test Notification".to_string(),
            "Reminders and alert chimes are working normally.".to_string(),
        ),
    };
    push_in_app_notification(
        state,
        None,
        title.clone(),
        body.clone(),
        NotificationKind::System,
    );
    let audio = toast_audio_mode(&state.prefs);
    dispatch_os_toasts_bg(vec![QueuedOsToast {
        payload: TaskToastPayload {
            title,
            body,
            attribution: "NotoTasks".to_string(),
        },
        audio,
        is_alarm: false,
        alarm_actions: None,
    }]);
}

/// Evaluates due task reminders, timed-task fallbacks, habit reminders, and 08:00 Daily Digest.
/// Returns `(snapshot_dirty, prefs_dirty)`.
///
/// Alarms (`is_alarm == true`) explicitly bypass DND and `desktop_push == false`.
/// OS toast dispatch runs off the Win32 UI thread to avoid blocking frame presentation.
pub(crate) fn poll_due_reminders_and_digest(state: &mut AppState) -> (bool, bool) {
    if state.is_demo {
        return (false, false);
    }
    let (snap_dirty, prefs_dirty, os_toasts) =
        evaluate_due_reminders_and_digest_at(state, Local::now());
    dispatch_os_toasts_bg(os_toasts);
    (snap_dirty, prefs_dirty)
}

/// Pure deterministic reminder & digest evaluator at an injected local timestamp.
pub(crate) fn evaluate_due_reminders_and_digest_at(
    state: &mut AppState,
    now_local: chrono::DateTime<Local>,
) -> (bool, bool, Vec<QueuedOsToast>) {
    let now_mins = u16::try_from(now_local.hour() * 60 + now_local.minute()).unwrap_or(0);
    let in_dnd = state.prefs.notifications.is_within_dnd(now_mins);
    let allow_regular_push = state.prefs.notifications.desktop_push && !in_dnd;
    let audio = toast_audio_mode(&state.prefs);
    let now_ms = now_local.timestamp_millis();

    let mut snap_dirty = false;
    let mut prefs_dirty = false;
    let mut os_toasts: Vec<QueuedOsToast> = Vec::new();

    if state.prefs.notifications.task_reminders {
        poll_task_and_habit_reminders(
            state,
            now_local,
            now_ms,
            allow_regular_push,
            audio,
            &mut snap_dirty,
            &mut prefs_dirty,
            &mut os_toasts,
        );
    }

    let today = now_local.date_naive();
    if state.prefs.notifications.daily_digest
        && now_local.hour() >= 8
        && state.last_daily_digest_date != Some(today)
    {
        poll_daily_digest(
            state,
            today,
            now_ms,
            allow_regular_push,
            audio,
            &mut prefs_dirty,
            &mut os_toasts,
        );
    }

    if prefs_dirty {
        for key in &state.fired_due_keys {
            state
                .prefs
                .fired_due_keys
                .entry(key.clone())
                .or_insert(now_ms);
        }
        state.prefs.prune_fired_due_keys(now_ms);
    }
    (snap_dirty, prefs_dirty, os_toasts)
}

fn poll_task_and_habit_reminders(
    state: &mut AppState,
    now_local: chrono::DateTime<Local>,
    now_ms: i64,
    allow_regular_push: bool,
    audio: ToastAudioMode,
    snap_dirty: &mut bool,
    prefs_dirty: &mut bool,
    os_toasts: &mut Vec<QueuedOsToast>,
) {
    let triggered = mark_due_reminders_triggered(&mut state.snapshot, now_ms);
    if !triggered.is_empty() {
        *snap_dirty = true;
        *prefs_dirty = true;
    }
    for item in triggered {
        let task_id_for_alarm = item.task_id.clone();
        let rem_id_for_alarm = item.reminder_id.clone();
        let title_for_alarm = item.title.clone();
        let time_for_alarm = item.time_label.clone();
        push_in_app_notification(
            state,
            Some(item.task_id),
            item.title.clone(),
            item.time_label.clone(),
            NotificationKind::TaskReminder,
        );
        if item.is_alarm {
            let already = state
                .active_alarms
                .iter()
                .any(|a| a.task_id == task_id_for_alarm && a.reminder_id == rem_id_for_alarm);
            if !already {
                state.active_alarms.push(ActiveAlarmAlert {
                    task_id: task_id_for_alarm.clone(),
                    reminder_id: rem_id_for_alarm.clone(),
                    title: title_for_alarm,
                    time_label: time_for_alarm,
                    snooze_minutes: item.snooze_minutes.max(1),
                    constant: item.constant,
                });
            }
        }
        if item.is_alarm || allow_regular_push {
            let (complete_lbl, dismiss_lbl) = if state.prefs.locale == LocaleMode::Vi {
                ("Hoàn thành", "Tắt")
            } else {
                ("Complete", "Dismiss")
            };
            os_toasts.push(QueuedOsToast {
                payload: TaskToastPayload {
                    title: item.title,
                    body: item.time_label,
                    attribution: "NotoTasks".to_string(),
                },
                audio: if item.is_alarm {
                    ToastAudioMode::Chime
                } else {
                    audio
                },
                is_alarm: item.is_alarm,
                alarm_actions: item.is_alarm.then(|| AlarmToastActions {
                    task_id: task_id_for_alarm,
                    reminder_id: rem_id_for_alarm,
                    complete_label: complete_lbl.to_string(),
                    dismiss_label: dismiss_lbl.to_string(),
                }),
            });
        }
    }

    for fb in collect_due_timed_task_fallbacks(&state.snapshot, now_ms, &state.fired_due_keys) {
        state.fired_due_keys.insert(fb.reminder_id);
        *prefs_dirty = true;
        push_in_app_notification(
            state,
            Some(fb.task_id),
            fb.title.clone(),
            fb.time_label.clone(),
            NotificationKind::TaskDue,
        );
        if allow_regular_push {
            os_toasts.push(QueuedOsToast {
                payload: TaskToastPayload {
                    title: fb.title,
                    body: fb.time_label,
                    attribution: "NotoTasks".to_string(),
                },
                audio,
                is_alarm: false,
                alarm_actions: None,
            });
        }
    }

    for hb in collect_due_habit_reminders(&state.snapshot, now_local, &state.fired_due_keys) {
        state.fired_due_keys.insert(hb.alert_key);
        *prefs_dirty = true;
        push_in_app_notification(
            state,
            None,
            hb.title.clone(),
            hb.time_label.clone(),
            NotificationKind::TaskReminder,
        );
        if hb.is_alarm || allow_regular_push {
            os_toasts.push(QueuedOsToast {
                payload: TaskToastPayload {
                    title: hb.title,
                    body: hb.time_label,
                    attribution: "NotoTasks".to_string(),
                },
                audio: if hb.is_alarm {
                    ToastAudioMode::Chime
                } else {
                    audio
                },
                is_alarm: hb.is_alarm,
                alarm_actions: None,
            });
        }
    }
}

fn poll_daily_digest(
    state: &mut AppState,
    today: chrono::NaiveDate,
    now_ms: i64,
    allow_regular_push: bool,
    audio: ToastAudioMode,
    prefs_dirty: &mut bool,
    os_toasts: &mut Vec<QueuedOsToast>,
) {
    let today_ymd = today.format("%Y-%m-%d").to_string();
    let digest_key = format!("digest:{today_ymd}");
    state.last_daily_digest_date = Some(today);
    if state.prefs.last_daily_digest_date.as_deref() == Some(today_ymd.as_str()) {
        state.fired_due_keys.insert(digest_key);
        return;
    }
    if !state.fired_due_keys.insert(digest_key) {
        return;
    }
    state.prefs.last_daily_digest_date = Some(today_ymd);
    *prefs_dirty = true;
    let today_view = filter_tasks_for_view(
        &state.snapshot,
        WidgetViewMode::Timeline,
        today,
        None,
        false,
        today,
        now_ms,
        strings_for(state.prefs.locale),
    );
    let count = today_view.active.len();
    let overdue = today_view.overdue_count;
    let title = match state.prefs.locale {
        LocaleMode::Vi => "Tổng kết đầu ngày".to_string(),
        LocaleMode::En => "Daily Digest".to_string(),
    };
    let detail = match state.prefs.locale {
        LocaleMode::Vi => format!("{count} việc hôm nay · {overdue} quá hạn"),
        LocaleMode::En => format!("{count} tasks today · {overdue} overdue"),
    };
    push_in_app_notification(
        state,
        None,
        title.clone(),
        detail.clone(),
        NotificationKind::DailyDigest,
    );
    if allow_regular_push && (count > 0 || overdue > 0) {
        os_toasts.push(QueuedOsToast {
            payload: TaskToastPayload {
                title,
                body: detail,
                attribution: "NotoTasks".to_string(),
            },
            audio,
            is_alarm: false,
            alarm_actions: None,
        });
    }
}

/// Formats relative elapsed time for Notification Center items (`just now`, `5m`, `2h`, `3d`).
#[must_use]
pub(crate) fn format_relative_notif_time(
    created_at_ms: i64,
    now_ms: i64,
    locale: LocaleMode,
) -> String {
    let diff_secs = (now_ms - created_at_ms).max(0) / 1000;
    let is_vi = locale == LocaleMode::Vi;
    if diff_secs < 60 {
        if is_vi {
            "Vừa xong".to_string()
        } else {
            "Just now".to_string()
        }
    } else if diff_secs < 3600 {
        let m = diff_secs / 60;
        if is_vi {
            format!("{m} phút trước")
        } else {
            format!("{m}m ago")
        }
    } else if diff_secs < 86_400 {
        let h = diff_secs / 3600;
        if is_vi {
            format!("{h} giờ trước")
        } else {
            format!("{h}h ago")
        }
    } else {
        let d = diff_secs / 86_400;
        if is_vi {
            format!("{d} ngày trước")
        } else {
            format!("{d}d ago")
        }
    }
}
