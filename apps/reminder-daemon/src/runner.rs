use chrono::{DateTime, Local, Timelike};
use notoplus_domain::habits_ops::collect_due_habit_reminders;
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::models::{
    DesktopPrefs, LocaleMode, NotificationKind, NotificationSoundKind, StoredNotification,
    TasksFileSnapshot,
};
use notoplus_domain::tasks_ops::{
    collect_due_timed_task_fallbacks, compute_daily_digest_counts, mark_due_reminders_triggered,
};
use notoplus_platform::{AlarmToastActions, TaskToastPayload, ToastAudioMode};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const MAX_NOTIFICATION_HISTORY: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DaemonToastDispatch {
    pub(crate) payload: TaskToastPayload,
    pub(crate) audio: ToastAudioMode,
    pub(crate) is_alarm: bool,
    pub(crate) alarm_actions: Option<AlarmToastActions>,
}

#[derive(Debug, Default)]
pub(crate) struct DaemonTickOutcome {
    pub(crate) snapshot_changed: bool,
    pub(crate) prefs_changed: bool,
    pub(crate) dispatches: Vec<DaemonToastDispatch>,
}

#[must_use]
pub(crate) fn resolve_vault_dir(app_root: &Path) -> PathBuf {
    notoplus_storage::resolve_nototasks_fallback_vault_dir(app_root)
}

#[must_use]
pub(crate) fn toast_audio_mode(prefs: &DesktopPrefs) -> ToastAudioMode {
    if !prefs.notifications.sound_enabled {
        return ToastAudioMode::Silent;
    }
    match prefs.notifications.sound_kind {
        NotificationSoundKind::Chime => ToastAudioMode::Chime,
        NotificationSoundKind::Pop => ToastAudioMode::Pop,
        NotificationSoundKind::Subtle => ToastAudioMode::Subtle,
    }
}

fn push_history(prefs: &mut DesktopPrefs, item: StoredNotification) {
    prefs.notification_history.insert(0, item);
    prefs
        .notification_history
        .truncate(MAX_NOTIFICATION_HISTORY);
}

fn evaluate_task_reminders(
    snapshot: &mut TasksFileSnapshot,
    prefs: &mut DesktopPrefs,
    now_ms: i64,
    dnd_active: bool,
    audio: ToastAudioMode,
    out: &mut DaemonTickOutcome,
) {
    if !prefs.notifications.task_reminders {
        return;
    }
    let fired = mark_due_reminders_triggered(snapshot, now_ms);
    if !fired.is_empty() {
        out.snapshot_changed = true;
        out.prefs_changed = true;
        for item in fired {
            let body = format!("{} • {}", item.time_label, item.project_label);
            let task_id_for_toast = item.task_id.clone();
            let rem_id_for_toast = item.reminder_id.clone();
            push_history(
                prefs,
                StoredNotification {
                    id: format!("rem-{}-{}-{now_ms}", item.task_id, item.reminder_id),
                    task_id: Some(item.task_id),
                    title: item.title.clone(),
                    detail: body.clone(),
                    created_at_ms: now_ms,
                    unread: true,
                    kind: NotificationKind::TaskReminder,
                },
            );
            let should_dispatch =
                item.is_alarm || (prefs.notifications.desktop_push && !dnd_active);
            if should_dispatch {
                let effective_audio = if item.is_alarm {
                    ToastAudioMode::Chime
                } else {
                    audio
                };
                let (complete_lbl, dismiss_lbl) = if prefs.locale == LocaleMode::Vi {
                    ("Hoàn thành", "Tắt")
                } else {
                    ("Complete", "Dismiss")
                };
                out.dispatches.push(DaemonToastDispatch {
                    payload: TaskToastPayload {
                        title: item.title,
                        body,
                        attribution: item.project_label,
                    },
                    audio: effective_audio,
                    is_alarm: item.is_alarm,
                    alarm_actions: item.is_alarm.then(|| AlarmToastActions {
                        task_id: task_id_for_toast,
                        reminder_id: rem_id_for_toast,
                        complete_label: complete_lbl.to_string(),
                        dismiss_label: dismiss_lbl.to_string(),
                    }),
                });
            }
        }
    }

    let fired_keys: HashSet<String> = prefs.fired_due_keys.keys().cloned().collect();
    let fallbacks = collect_due_timed_task_fallbacks(snapshot, now_ms, &fired_keys);
    let mut fired_any_fallback = false;
    for fb in fallbacks {
        prefs.fired_due_keys.insert(fb.reminder_id.clone(), now_ms);
        fired_any_fallback = true;
        out.prefs_changed = true;
        push_history(
            prefs,
            StoredNotification {
                id: format!("due-{}-{}-{now_ms}", fb.task_id, fb.reminder_id),
                task_id: Some(fb.task_id),
                title: fb.title.clone(),
                detail: fb.time_label.clone(),
                created_at_ms: now_ms,
                unread: true,
                kind: NotificationKind::TaskDue,
            },
        );
        if prefs.notifications.desktop_push && !dnd_active {
            out.dispatches.push(DaemonToastDispatch {
                payload: TaskToastPayload {
                    title: fb.title,
                    body: fb.time_label,
                    attribution: fb.project_label,
                },
                audio,
                is_alarm: false,
                alarm_actions: None,
            });
        }
    }
    if fired_any_fallback {
        prefs.prune_fired_due_keys(now_ms);
    }
}

fn evaluate_habit_reminders(
    snapshot: &TasksFileSnapshot,
    prefs: &mut DesktopPrefs,
    now_local: DateTime<Local>,
    now_ms: i64,
    dnd_active: bool,
    audio: ToastAudioMode,
    out: &mut DaemonTickOutcome,
) {
    if !prefs.notifications.task_reminders {
        return;
    }
    let fired_keys: HashSet<String> = prefs.fired_due_keys.keys().cloned().collect();
    let alerts = collect_due_habit_reminders(snapshot, now_local, &fired_keys);
    let mut any_fired = false;
    let attr = desktop_strings_for(prefs.locale).habits_title.to_string();
    for item in alerts {
        prefs.fired_due_keys.insert(item.alert_key.clone(), now_ms);
        any_fired = true;
        out.prefs_changed = true;
        let detail = format!("{} • {attr}", item.time_label);
        push_history(
            prefs,
            StoredNotification {
                id: format!("hab-{}-{now_ms}", item.habit_id),
                task_id: None,
                title: item.title.clone(),
                detail: detail.clone(),
                created_at_ms: now_ms,
                unread: true,
                kind: NotificationKind::TaskReminder,
            },
        );
        let should_dispatch = item.is_alarm || (prefs.notifications.desktop_push && !dnd_active);
        if should_dispatch {
            let effective_audio = if item.is_alarm {
                ToastAudioMode::Chime
            } else {
                audio
            };
            out.dispatches.push(DaemonToastDispatch {
                payload: TaskToastPayload {
                    title: item.title,
                    body: detail,
                    attribution: attr.clone(),
                },
                audio: effective_audio,
                is_alarm: item.is_alarm,
                alarm_actions: None,
            });
        }
    }
    if any_fired {
        prefs.prune_fired_due_keys(now_ms);
    }
}

fn evaluate_daily_digest(
    snapshot: &TasksFileSnapshot,
    prefs: &mut DesktopPrefs,
    now_local: DateTime<Local>,
    now_ms: i64,
    dnd_active: bool,
    audio: ToastAudioMode,
    out: &mut DaemonTickOutcome,
) {
    let today = now_local.date_naive();
    let today_ymd = today.format("%Y-%m-%d").to_string();
    if prefs.notifications.daily_digest
        && now_local.hour() >= 8
        && prefs.last_daily_digest_date.as_deref() != Some(today_ymd.as_str())
    {
        prefs.last_daily_digest_date = Some(today_ymd);
        out.prefs_changed = true;
        let (today_cnt, overdue_cnt) = compute_daily_digest_counts(snapshot, today);
        if today_cnt > 0 || overdue_cnt > 0 {
            let strings = desktop_strings_for(prefs.locale);
            let title = strings.notif_daily_digest_title.to_string();
            let detail = match prefs.locale {
                LocaleMode::Vi => format!("{today_cnt} việc hôm nay • {overdue_cnt} quá hạn"),
                LocaleMode::En => format!("{today_cnt} due today • {overdue_cnt} overdue"),
            };
            push_history(
                prefs,
                StoredNotification {
                    id: format!("digest-{now_ms}"),
                    task_id: None,
                    title: title.clone(),
                    detail: detail.clone(),
                    created_at_ms: now_ms,
                    unread: true,
                    kind: NotificationKind::DailyDigest,
                },
            );
            if prefs.notifications.desktop_push && !dnd_active {
                out.dispatches.push(DaemonToastDispatch {
                    payload: TaskToastPayload {
                        title,
                        body: detail,
                        attribution: strings.tasks_app_title.to_string(),
                    },
                    audio,
                    is_alarm: false,
                    alarm_actions: None,
                });
            }
        }
    }
}

#[must_use]
pub(crate) fn evaluate_daemon_tick(
    snapshot: &mut TasksFileSnapshot,
    prefs: &mut DesktopPrefs,
    now_local: DateTime<Local>,
) -> DaemonTickOutcome {
    let now_ms = now_local.timestamp_millis();
    let now_minutes = u16::try_from(now_local.hour() * 60 + now_local.minute()).unwrap_or(0);
    let dnd_active = prefs.notifications.is_within_dnd(now_minutes);
    let audio = toast_audio_mode(prefs);
    let mut out = DaemonTickOutcome::default();

    evaluate_task_reminders(snapshot, prefs, now_ms, dnd_active, audio, &mut out);
    evaluate_habit_reminders(
        snapshot, prefs, now_local, now_ms, dnd_active, audio, &mut out,
    );
    evaluate_daily_digest(
        snapshot, prefs, now_local, now_ms, dnd_active, audio, &mut out,
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use notoplus_domain::models::{ReminderRecord, TaskRecord};

    fn make_local_dt(hour: u32, min: u32) -> DateTime<Local> {
        Local
            .with_ymd_and_hms(2026, 12, 25, hour, min, 0)
            .single()
            .unwrap_or_else(Local::now)
    }

    #[test]
    fn alarm_bypasses_dnd_while_normal_notification_respects_dnd() {
        let now_local = make_local_dt(23, 0);
        let now_ms = now_local.timestamp_millis();

        let mut snapshot = TasksFileSnapshot::default();
        snapshot.tasks.push(TaskRecord {
            id: "t-alarm".to_string(),
            title: "Uống thuốc".to_string(),
            reminders: Some(vec![ReminderRecord {
                id: "r-alarm".to_string(),
                r#type: "once".to_string(),
                time: now_ms - 1_000,
                is_alarm: Some(true),
                ..ReminderRecord::default()
            }]),
            ..TaskRecord::default()
        });
        snapshot.tasks.push(TaskRecord {
            id: "t-notif".to_string(),
            title: "Đọc sách".to_string(),
            reminders: Some(vec![ReminderRecord {
                id: "r-notif".to_string(),
                r#type: "once".to_string(),
                time: now_ms - 1_000,
                is_alarm: Some(false),
                ..ReminderRecord::default()
            }]),
            ..TaskRecord::default()
        });

        let mut prefs = DesktopPrefs::default();
        prefs.notifications.dnd_enabled = true;
        prefs.notifications.dnd_start = "22:00".to_string();
        prefs.notifications.dnd_end = "07:00".to_string();
        prefs.notifications.sound_enabled = false;
        prefs.notifications.daily_digest = false;

        let out = evaluate_daemon_tick(&mut snapshot, &mut prefs, now_local);
        assert!(out.snapshot_changed);
        assert!(out.prefs_changed);
        assert_eq!(prefs.notification_history.len(), 2);
        assert_eq!(out.dispatches.len(), 1);
        assert_eq!(out.dispatches[0].payload.title, "Uống thuốc");
        assert!(out.dispatches[0].is_alarm);
        assert_eq!(out.dispatches[0].audio, ToastAudioMode::Chime);
    }

    #[test]
    fn disabled_task_reminders_does_not_mark_or_dispatch_reminders() {
        let now_local = make_local_dt(10, 0);
        let now_ms = now_local.timestamp_millis();

        let mut snapshot = TasksFileSnapshot::default();
        snapshot.tasks.push(TaskRecord {
            id: "t-1".to_string(),
            title: "Meeting".to_string(),
            reminders: Some(vec![ReminderRecord {
                id: "r-1".to_string(),
                r#type: "once".to_string(),
                time: now_ms - 1_000,
                is_alarm: Some(true),
                ..ReminderRecord::default()
            }]),
            ..TaskRecord::default()
        });

        let mut prefs = DesktopPrefs::default();
        prefs.notifications.task_reminders = false;
        prefs.notifications.daily_digest = false;

        let out = evaluate_daemon_tick(&mut snapshot, &mut prefs, now_local);
        assert!(!out.snapshot_changed);
        assert!(!out.prefs_changed);
        assert_eq!(out.dispatches.len(), 0);
        assert_eq!(
            snapshot.tasks[0]
                .reminders
                .as_ref()
                .and_then(|r| r.first())
                .and_then(|r| r.status.as_deref()),
            None
        );
    }

    #[test]
    fn resolve_vault_dir_prefers_active_marker_then_vault_dir_then_local_profile() {
        let tmp = tempfile::tempdir();
        assert!(tmp.is_ok());
        let Ok(dir) = tmp else { return };

        // Fresh directory defaults to isolated vaults/local.
        let local_prof = dir.path().join("vaults").join("local");
        assert_eq!(resolve_vault_dir(dir.path()), local_prof);

        // Unclaimed legacy vault/task/tasks.json is honored when vaults/local doesn't exist yet.
        let legacy = dir.path().join("vault");
        assert!(std::fs::create_dir_all(legacy.join("task")).is_ok());
        assert!(std::fs::write(legacy.join("task").join("tasks.json"), b"{}").is_ok());
        assert_eq!(resolve_vault_dir(dir.path()), legacy);

        // Once isolated vaults/local exists, prefer it over legacy vault.
        assert!(std::fs::create_dir_all(local_prof.join("task")).is_ok());
        assert!(std::fs::write(local_prof.join("task").join("tasks.json"), b"{}").is_ok());
        assert_eq!(resolve_vault_dir(dir.path()), local_prof);

        // Existing custom folder in vault_dir.txt takes precedence.
        let custom = dir.path().join("custom_vault");
        assert!(std::fs::create_dir_all(&custom).is_ok());
        assert!(
            std::fs::write(
                dir.path().join("vault_dir.txt"),
                custom.to_string_lossy().as_bytes()
            )
            .is_ok()
        );
        assert_eq!(resolve_vault_dir(dir.path()), custom);

        // Existing active account marker takes highest priority.
        let active_cloud = dir.path().join("vaults").join("pcloud_9001");
        assert!(std::fs::create_dir_all(&active_cloud).is_ok());
        assert!(
            std::fs::write(
                dir.path().join("active_vault_dir.txt"),
                active_cloud.to_string_lossy().as_bytes()
            )
            .is_ok()
        );
        assert_eq!(resolve_vault_dir(dir.path()), active_cloud);

        // If active_vault_dir.txt points to a wiped/deleted directory, safely fall back instead of stalling.
        assert!(std::fs::remove_dir_all(&active_cloud).is_ok());
        assert_eq!(resolve_vault_dir(dir.path()), custom);
    }
}
