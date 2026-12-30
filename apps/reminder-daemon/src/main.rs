#![cfg_attr(
    all(not(debug_assertions), not(test), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod runner;

use chrono::Local;
use notoplus_platform::{
    SingleInstanceState, acquire_reminder_daemon_single_instance, is_tasks_app_running,
    reset_reminder_daemon_stop_signal, resolve_tasks_app_data_root,
    send_local_task_toast_with_alarm_actions, wait_reminder_daemon_stop,
};
use notoplus_storage::{
    load_desktop_prefs, load_tasks_snapshot, resolve_local_hlc_node_id,
    save_desktop_prefs_three_way_locked_hlc, save_tasks_snapshot,
    stamp_changed_desktop_prefs_fields_hlc,
};
use runner::{evaluate_daemon_tick, resolve_vault_dir};
use std::path::Path;

const POLL_INTERVAL_MS: u32 = 10_000;

fn run_single_cycle(app_root: &Path) -> bool {
    if is_tasks_app_running() {
        return true;
    }
    let prefs_path = app_root.join("tasks_desktop_prefs.json");
    let base_prefs = load_desktop_prefs(&prefs_path).unwrap_or_default();
    let mut prefs = base_prefs.clone();
    if !prefs.notifications.background_daemon_enabled {
        return false;
    }

    let vault_dir = resolve_vault_dir(app_root);
    let tasks_path = vault_dir.join("task").join("tasks.json");
    if !tasks_path.is_file() {
        return true;
    }
    let mut snapshot = match load_tasks_snapshot(&tasks_path) {
        Ok(snap) => snap,
        Err(err) => {
            log::warn!("Reminder daemon skipped unreadable tasks.json: {err}");
            return true;
        }
    };

    let now_local = Local::now();
    let outcome = evaluate_daemon_tick(&mut snapshot, &mut prefs, now_local);
    if outcome.snapshot_changed
        && let Err(err) = save_tasks_snapshot(&tasks_path, &snapshot)
    {
        log::warn!("Reminder daemon failed persisting tasks.json: {err}");
    }
    if outcome.prefs_changed {
        let now_ms = now_local.timestamp_millis();
        let node_id = resolve_local_hlc_node_id(&prefs_path);
        stamp_changed_desktop_prefs_fields_hlc(&base_prefs, &mut prefs, now_ms, &node_id);
        if let Err(err) = save_desktop_prefs_three_way_locked_hlc(
            &prefs_path,
            &base_prefs,
            &prefs,
            now_ms,
            &node_id,
        ) {
            log::warn!("Reminder daemon failed persisting prefs via HLC lock: {err}");
        }
    }
    for dispatch in outcome.dispatches {
        if let Err(err) = send_local_task_toast_with_alarm_actions(
            &dispatch.payload,
            dispatch.audio,
            dispatch.is_alarm,
            dispatch.alarm_actions.as_ref(),
        ) {
            log::warn!("Reminder daemon failed dispatching Windows toast: {err}");
        }
    }
    true
}

fn main() {
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn"))
        .try_init();

    if acquire_reminder_daemon_single_instance() == SingleInstanceState::ExistingActivated {
        return;
    }
    reset_reminder_daemon_stop_signal();

    let app_root =
        resolve_tasks_app_data_root().unwrap_or_else(|_| std::env::temp_dir().join("NotoTasks"));

    loop {
        if !run_single_cycle(&app_root) {
            break;
        }
        if wait_reminder_daemon_stop(POLL_INTERVAL_MS) {
            break;
        }
    }
}
