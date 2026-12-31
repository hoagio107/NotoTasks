//! `NotoTasks` Desktop powered by clean-room MIT Direct2D + `DirectComposition` frosted-glass UI.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod copy;
mod layout;
mod modal_state;
mod mutators;
mod picker_mutators;
mod runtime_io;
mod state;
mod tray;
mod views;
mod workers;

#[cfg(test)]
mod unit_tests;

use crate::actions::Action;
use crate::copy::copy_for;
use crate::layout::render_app;
use crate::mutators::apply_local_action;
use crate::runtime_io::{
    dismiss_alarm_toasts_bg, install_crash_panic_hook, play_completion_sound,
    poll_due_reminders_and_digest, push_in_app_notification, send_test_notification,
    sync_reminder_daemon, sync_widget_manifest,
};
use crate::state::{
    AppState, GlobalKanbanMode, InputTarget, NavSection, SettingsCategory, TaskSubTab, WorkerEvent,
    WorkerQueue,
};
use crate::tray::DesktopTrayController;
use crate::workers::{
    cancel_active_oauth, complete_cloud_onboarding, disconnect_pcloud_now, flush_snapshot_blocking,
    handle_window_focus_sync, load_production_state, maybe_auto_check_updates_on_startup,
    persist_prefs_hlc, persist_snapshot_bg, persist_snapshot_local_only_bg, poll_auto_sync_tick,
    prepare_cloud_account_transition, reconcile_external_prefs, resolve_data_dir, spawn_cloud_sync,
    spawn_download_and_install_update, spawn_download_and_open_attachment, spawn_google_sign_in,
    spawn_pcloud_redirect_connect, spawn_pcloud_sign_in, spawn_refresh_google_lists,
    spawn_update_check, start_workspace_watcher, switch_local_vault_folder,
    switch_vault_after_sign_out,
};
use chrono::Local;
use notoplus_auth::AuthSessionManager;
use notoplus_d2d::backend::{
    AppDelegate, DWriteCache, WindowConfig, WindowHandle, read_clipboard_text,
    render_with_dwrite_to_png, run_window, write_clipboard_text,
};
use notoplus_d2d::color::GlassPalette;
use notoplus_d2d::draw::{ApproxTextMeasurer, DrawList, TextMeasurer};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::ui::{CursorKind, Event, Key, Modifiers, MouseButton, Ui, widget_id};
use notoplus_domain::models::{DesktopPrefs, GlassMode, LocaleMode, NotificationKind, Priority};
use notoplus_domain::recurrence::{auto_spawn_missed_tasks, toggle_task_completion};
use notoplus_domain::tasks_ops::{
    MatrixQuadrant, create_project_in_snapshot, dismiss_task_alarm_in_snapshot,
    snooze_task_alarm_in_snapshot,
};
use notoplus_platform::{
    AlarmUriCommand, SingleInstanceState, TASKS_START_MINIMIZED_FLAG,
    acquire_tasks_d2d_single_instance, dismiss_local_task_alarm_toast, is_tasks_app_running,
    launch_reminder_daemon, launch_widget_app, launch_widget_with_mode, open_external_url,
    open_folder_in_explorer, open_local_file_in_os, parse_nototasks_alarm_uri,
    pick_attachment_files, pick_vault_folder, read_clipboard_file_paths, read_clipboard_image_png,
    register_nototasks_protocol_handler, set_reminder_daemon_startup_enabled,
    set_tasks_startup_options, set_widget_startup_enabled, system_animations_enabled,
    system_prefers_dark,
};
use notoplus_storage::{
    WorkspaceWatcher, delete_attachment_file, existing_local_attachment_path,
    store_attachment_bytes, store_attachment_from_path,
};
use notoplus_sync::{
    GoogleTaskTargetType, load_google_tasks_sync_config, save_google_tasks_sync_config,
};
use parking_lot::Mutex;
use std::path::PathBuf;
use std::sync::Arc;

const DETAIL_AUTOSAVE_DEBOUNCE_MS: i64 = 550;

struct D2dTasksApp {
    state: AppState,
    auth_manager: Arc<AuthSessionManager>,
    queue: WorkerQueue,
    handle_slot: Arc<Mutex<Option<WindowHandle>>>,
    watcher: Option<Arc<WorkspaceWatcher>>,
    tray: Option<DesktopTrayController>,
    dwrite_measurer: Option<DWriteCache>,
    reminder_tick_counter: u32,
}

impl D2dTasksApp {
    fn sync_tray_labels(&self) {
        if let Some(tray) = &self.tray {
            tray.sync_labels(self.state.prefs.locale, self.state.startup_enabled);
        }
    }

    fn flush_detail_draft_if_dirty(&mut self) {
        if self.state.detail_dirty_since_ms.take().is_some() {
            let (sd, _) = apply_local_action(&mut self.state, &Action::SaveDetailDraft);
            if sd {
                persist_snapshot_bg(&self.state, self.watcher.clone());
            }
        }
    }

    fn cancel_settings_modal(&mut self) {
        if let Some(prev) = self.state.settings_draft_snapshot.take() {
            let live_focus = self.state.snapshot.focus_sessions.clone();
            let live_notifs = self.state.notifications.clone();
            let live_fired = self.state.prefs.fired_due_keys.clone();
            self.state.prefs = prev;
            self.state.prefs.focus_sessions = live_focus;
            self.state.prefs.notification_history = live_notifs;
            self.state.prefs.fired_due_keys = live_fired;
        }
        self.state.settings_open = false;
        // Replay any deferred external prefs change that arrived while Settings was open
        let external = self.state.known_disk_prefs.clone();
        reconcile_external_prefs(&mut self.state, external);
        sync_reminder_daemon(&self.state);
        self.sync_tray_labels();
    }

    fn reconcile_active_provider_vault(&mut self, handle: &WindowHandle, trigger_sync: bool) {
        let target_key = crate::workers::resolve_active_profile_key(
            self.state.prefs.cloud_sync_provider,
            self.state.active_google.as_ref(),
            self.state.pcloud_meta.as_ref(),
        );
        if target_key == self.state.active_profile_key {
            return;
        }
        match target_key {
            notoplus_storage::VaultProfileKey::Local => {
                if let Err(err) = switch_vault_after_sign_out(&mut self.state, None) {
                    self.state.push_toast(err, true);
                } else {
                    self.watcher = start_workspace_watcher(
                        &mut self.state,
                        Arc::clone(&self.queue),
                        handle.clone(),
                    );
                }
            }
            notoplus_storage::VaultProfileKey::Google(sub) => {
                let label = self
                    .state
                    .active_google
                    .as_ref()
                    .map_or_else(|| sub.clone(), |g| g.email.clone());
                self.activate_cloud_profile_and_sync(
                    notoplus_storage::VaultProfileKey::Google(sub),
                    label,
                    notoplus_domain::models::CloudSyncProvider::GoogleDrive,
                    handle,
                    !trigger_sync,
                );
            }
            notoplus_storage::VaultProfileKey::PCloud(uid) => {
                let label = self
                    .state
                    .pcloud_meta
                    .as_ref()
                    .map_or_else(|| format!("pcloud:{uid}"), |p| p.email.clone());
                self.activate_cloud_profile_and_sync(
                    notoplus_storage::VaultProfileKey::PCloud(uid),
                    label,
                    notoplus_domain::models::CloudSyncProvider::PCloud,
                    handle,
                    !trigger_sync,
                );
            }
        }
    }

    fn save_settings_modal(&mut self, handle: &WindowHandle) {
        let typed_repo = self.state.update_repo_buf.text().trim().to_string();
        if !typed_repo.is_empty() {
            self.state.prefs.update_repo = typed_repo;
        }
        self.state.settings_draft_snapshot = None;
        self.state.settings_open = false;
        self.reconcile_active_provider_vault(handle, false);
        persist_prefs_hlc(&mut self.state);
        sync_widget_manifest(&self.state);
        sync_reminder_daemon(&self.state);
        self.sync_tray_labels();
    }

    fn dispatch_action(&mut self, action: Action, handle: &WindowHandle) {
        match action {
            Action::WindowMinimize => handle.minimize(),
            Action::WindowToggleMaximize => {
                handle.toggle_maximize();
                self.state.window_is_maximized = handle.is_maximized();
            }
            Action::WindowClose => handle.request_close(),
            Action::DismissToast => self.state.toast = None,
            Action::CloseOverlays => self.close_all_overlays(),
            Action::OpenSettings(cat) => {
                if !self.state.settings_open {
                    self.state.settings_draft_snapshot = Some(self.state.prefs.clone());
                    self.state.refresh_startup_states();
                }
                self.state.settings_open = true;
                self.state.settings_category = cat;
                self.state.account_popover_open = false;
                self.state.notifications_open = false;
                self.state.search_modal_open = false;
                self.state.context_menu = None;
                self.state.context_submenu = None;
            }
            Action::ToggleAccountPopover => self.toggle_account_popover(),
            Action::CancelSettingsModal => self.cancel_settings_modal(),
            Action::SaveSettingsModal => self.save_settings_modal(handle),
            Action::ResetSettingsToDefaults => self.reset_settings_to_defaults(handle),
            Action::ToggleNotifications => {
                self.state.notifications_open = !self.state.notifications_open;
                self.state.account_popover_open = false;
                self.state.context_menu = None;
            }
            Action::SetNotificationsTab(tab) => {
                self.state.notifications_tab = tab;
            }
            Action::MarkAllNotificationsRead => {
                for n in &mut self.state.notifications {
                    n.unread = false;
                }
                self.state
                    .prefs
                    .notification_history
                    .clone_from(&self.state.notifications);
                persist_prefs_hlc(&mut self.state);
            }
            Action::ClearAllNotifications => {
                self.state.notifications.clear();
                self.state.prefs.notification_history.clear();
                persist_prefs_hlc(&mut self.state);
            }
            Action::ClickNotification(id) => self.handle_click_notification(&id),
            Action::ToggleSearchModal => {
                self.state.search_modal_open = !self.state.search_modal_open;
                self.state.settings_open = false;
                self.state.account_popover_open = false;
                if self.state.search_modal_open {
                    self.state.active_input = Some(InputTarget::Search);
                    self.state.ui_state.focused_id =
                        Some(widget_id(("input", InputTarget::Search)));
                }
            }
            Action::OpenWidgetApp => {
                sync_widget_manifest(&self.state);
                if let Err(err) = launch_widget_app() {
                    self.state.push_toast(err.to_string(), true);
                }
            }
            Action::OpenTaskContextMenu(tid) => {
                self.state.context_menu = Some(crate::state::ContextMenuState {
                    task_id: tid,
                    anchor: self.state.ui_state.pointer,
                });
                self.state.context_submenu = None;
                self.state.calendar_hover = None;
            }
            Action::OpenProjectContextMenu(pid) => {
                self.state.project_context_menu = Some((pid, self.state.ui_state.pointer));
                self.state.context_menu = None;
            }
            Action::SyncNow
            | Action::ForceFullGoogleTasksSync
            | Action::SignInWithGoogle
            | Action::SignInWithPCloud
            | Action::UseLocalAccount
            | Action::ConfirmCloudOnboarding { .. }
            | Action::RequestSignOutAndWipe(_)
            | Action::ConfirmSignOutAndWipe(_)
            | Action::CancelSignOutAndWipe
            | Action::ConnectGoogle
            | Action::DisconnectGoogle
            | Action::ConnectPCloud
            | Action::ConnectPCloudFromRedirect
            | Action::CancelOAuth
            | Action::DisconnectPCloud
            | Action::RefreshGoogleLists
            | Action::CheckForUpdates
            | Action::DownloadAndInstallUpdate
            | Action::OpenReleaseUrl
            | Action::OpenSupportUrl
            | Action::ChooseLocalVaultFolder
            | Action::OpenVaultInExplorer
            | Action::SendTestNotification
            | Action::QuickAddPickAttachments
            | Action::QuickAddRemoveAttachment(_)
            | Action::DetailPickAttachments
            | Action::DetailOpenAttachment { .. }
            | Action::DetailRemoveAttachment { .. }
            | Action::CompleteActiveAlarm { .. }
            | Action::SnoozeActiveAlarm { .. }
            | Action::DismissActiveAlarm { .. } => self.dispatch_io_action(&action, handle),
            other => self.dispatch_prefs_or_local(&other),
        }
    }

    fn handle_click_notification(&mut self, id: &str) {
        let mut target_task: Option<String> = None;
        for n in &mut self.state.notifications {
            if n.id == id {
                n.unread = false;
                target_task.clone_from(&n.task_id);
            }
        }
        self.state
            .prefs
            .notification_history
            .clone_from(&self.state.notifications);
        persist_prefs_hlc(&mut self.state);
        if let Some(tid) = target_task {
            self.state.notifications_open = false;
            self.state.active_section = NavSection::Tasks;
            self.state.task_tab = TaskSubTab::All;
            crate::mutators::select_task(&mut self.state, &tid);
        }
    }

    fn switch_to_local_account(&mut self, handle: &WindowHandle) {
        cancel_active_oauth(&mut self.state);
        self.flush_detail_draft_if_dirty();
        flush_snapshot_blocking(&self.state, self.watcher.as_deref());
        if self.state.active_google.is_some() {
            let _ = self.auth_manager.sign_out_active();
            self.state.active_google = None;
            self.state.gtasks_scope_required = false;
            self.state.google_tasks_config.is_enabled = false;
            let _ = save_google_tasks_sync_config(
                &self.state.vault_dir,
                &self.state.google_tasks_config,
            );
        }
        if self.state.pcloud_meta.is_some() {
            disconnect_pcloud_now(&mut self.state);
        }
        self.state.prefs.auto_sync_enabled = false;
        self.state.account_popover_open = false;
        self.state.pending_wipe_confirm = None;
        persist_prefs_hlc(&mut self.state);
        if let Err(err) = switch_vault_after_sign_out(&mut self.state, None) {
            self.state.push_toast(err, true);
        } else {
            self.watcher =
                start_workspace_watcher(&mut self.state, Arc::clone(&self.queue), handle.clone());
            let msg = match self.state.prefs.locale {
                LocaleMode::Vi => {
                    "Đang dùng tài khoản Local (có thể bật đồng bộ sau trong Cài đặt)"
                }
                LocaleMode::En => {
                    "Using Local account (you can connect cloud sync anytime in Settings)"
                }
            };
            self.state.push_toast(msg, false);
        }
    }

    fn close_all_overlays(&mut self) {
        if self.state.settings_open {
            self.cancel_settings_modal();
        }
        self.state.search_modal_open = false;
        self.state.account_popover_open = false;
        self.state.pending_wipe_confirm = None;
        self.state.notifications_open = false;
        self.state.show_toolbar_popover = false;
        self.state.toolbar_level2 = None;
        self.state.toolbar_filter_level3 = None;
        self.state.detail_popover = None;
        self.state.quick_add.modal_open = false;
        self.state.quick_add.active_sub_popover = None;
        self.state.new_project_modal_open = false;
        self.state.new_habit_modal_open = false;
        self.state.project_editor = None;
        self.state.habit_editor = None;
        self.state.tag_editor = None;
        self.state.move_tasks_modal_open = false;
        self.state.delete_confirm = None;
        self.state.confirm_modal = None;
        self.state.context_menu = None;
        self.state.context_submenu = None;
        self.state.project_context_menu = None;
        self.state.show_tag_sort_popover = false;
    }

    fn toggle_account_popover(&mut self) {
        self.state.account_popover_open = !self.state.account_popover_open;
        if self.state.account_popover_open {
            self.state.notifications_open = false;
            self.state.search_modal_open = false;
            self.state.context_menu = None;
            self.state.context_submenu = None;
        } else {
            self.state.pending_wipe_confirm = None;
        }
    }

    fn reset_settings_to_defaults(&mut self, handle: &WindowHandle) {
        self.state.prefs = DesktopPrefs {
            focus_sessions: self.state.snapshot.focus_sessions.clone(),
            notification_history: self.state.notifications.clone(),
            fired_due_keys: self.state.prefs.fired_due_keys.clone(),
            d2d_window_bounds: self.state.prefs.d2d_window_bounds.clone(),
            ..DesktopPrefs::default()
        };
        self.state
            .update_repo_buf
            .set_text(notoplus_sync::DEFAULT_UPDATE_REPO);
        sync_reminder_daemon(&self.state);
        self.sync_tray_labels();
        if !self.state.settings_open {
            self.reconcile_active_provider_vault(handle, false);
        }
    }

    fn activate_cloud_profile_and_sync(
        &mut self,
        key: notoplus_storage::VaultProfileKey,
        label: String,
        provider: notoplus_domain::models::CloudSyncProvider,
        handle: &WindowHandle,
        is_auto: bool,
    ) {
        self.flush_detail_draft_if_dirty();
        flush_snapshot_blocking(&self.state, self.watcher.as_deref());
        match prepare_cloud_account_transition(&mut self.state, key, label, provider) {
            Ok(true) => {
                self.watcher = start_workspace_watcher(
                    &mut self.state,
                    Arc::clone(&self.queue),
                    handle.clone(),
                );
                spawn_cloud_sync(
                    &mut self.state,
                    &self.auth_manager,
                    Arc::clone(&self.queue),
                    handle.clone(),
                    self.watcher.as_deref(),
                    false,
                    is_auto,
                );
            }
            Ok(false) => {
                // Waiting for user Merge-vs-Separate decision in `cloud_onboarding` modal.
            }
            Err(err) => self.state.push_toast(err, true),
        }
    }

    fn sign_out_cloud_provider(
        &mut self,
        provider: notoplus_domain::models::CloudSyncProvider,
        wipe_local_cache: bool,
        handle: &WindowHandle,
    ) {
        if wipe_local_cache && self.state.syncing {
            let msg = match self.state.prefs.locale {
                LocaleMode::Vi => "Đang đồng bộ — vui lòng đợi đồng bộ xong rồi xóa bản đệm",
                LocaleMode::En => "Sync is in progress — please wait before wiping local cache",
            };
            self.state.push_toast(msg, true);
            return;
        }
        self.flush_detail_draft_if_dirty();
        if !wipe_local_cache {
            flush_snapshot_blocking(&self.state, self.watcher.as_deref());
        }
        let wiped_key = match provider {
            notoplus_domain::models::CloudSyncProvider::GoogleDrive => {
                let prev_sub = self
                    .state
                    .active_google
                    .as_ref()
                    .map(|g| g.google_sub.clone());
                if wipe_local_cache && let Some(ref sub) = prev_sub {
                    let _ = self.auth_manager.remove_account(
                        sub,
                        self.state.prefs.theme_mode,
                        self.state.prefs.locale,
                    );
                } else {
                    let _ = self.auth_manager.sign_out_active();
                }
                self.state.active_google = None;
                self.state.gtasks_scope_required = false;
                self.state.google_tasks_config.is_enabled = false;
                let _ = save_google_tasks_sync_config(
                    &self.state.vault_dir,
                    &self.state.google_tasks_config,
                );
                prev_sub
                    .filter(|_| wipe_local_cache)
                    .map(notoplus_storage::VaultProfileKey::Google)
            }
            notoplus_domain::models::CloudSyncProvider::PCloud => {
                let prev_uid = self.state.pcloud_meta.as_ref().map(|p| p.uid);
                disconnect_pcloud_now(&mut self.state);
                prev_uid
                    .filter(|_| wipe_local_cache)
                    .map(notoplus_storage::VaultProfileKey::PCloud)
            }
        };
        self.state.pending_wipe_confirm = None;
        if let Err(err) = switch_vault_after_sign_out(&mut self.state, wiped_key.as_ref()) {
            self.state.push_toast(err, true);
        } else {
            persist_prefs_hlc(&mut self.state);
            self.watcher =
                start_workspace_watcher(&mut self.state, Arc::clone(&self.queue), handle.clone());
            if wipe_local_cache {
                let msg = match self.state.prefs.locale {
                    LocaleMode::Vi => "Đã đăng xuất & xóa bản đệm cục bộ trên máy này",
                    LocaleMode::En => "Signed out & wiped local cache on this device",
                };
                self.state.push_toast(msg, false);
            }
        }
    }

    fn dispatch_account_sign_in(&mut self, action: &Action, handle: &WindowHandle) {
        match action {
            Action::SignInWithGoogle => {
                self.state.prefs.cloud_sync_provider =
                    notoplus_domain::models::CloudSyncProvider::GoogleDrive;
                self.state.prefs.auto_sync_enabled = true;
                persist_prefs_hlc(&mut self.state);
                if let Some(acct) = self.state.active_google.clone() {
                    self.state.account_popover_open = false;
                    self.activate_cloud_profile_and_sync(
                        notoplus_storage::VaultProfileKey::Google(acct.google_sub),
                        acct.email,
                        notoplus_domain::models::CloudSyncProvider::GoogleDrive,
                        handle,
                        false,
                    );
                } else {
                    spawn_google_sign_in(
                        &mut self.state,
                        &self.auth_manager,
                        Arc::clone(&self.queue),
                        handle.clone(),
                    );
                }
            }
            Action::SignInWithPCloud => {
                self.state.prefs.cloud_sync_provider =
                    notoplus_domain::models::CloudSyncProvider::PCloud;
                self.state.prefs.auto_sync_enabled = true;
                persist_prefs_hlc(&mut self.state);
                if let Some(meta) = self.state.pcloud_meta.clone() {
                    self.state.account_popover_open = false;
                    self.activate_cloud_profile_and_sync(
                        notoplus_storage::VaultProfileKey::PCloud(meta.uid),
                        meta.email,
                        notoplus_domain::models::CloudSyncProvider::PCloud,
                        handle,
                        false,
                    );
                } else {
                    spawn_pcloud_sign_in(&mut self.state, Arc::clone(&self.queue), handle.clone());
                }
            }
            Action::UseLocalAccount => self.switch_to_local_account(handle),
            Action::ConfirmCloudOnboarding { merge_local } => {
                match complete_cloud_onboarding(&mut self.state, *merge_local) {
                    Ok(true) => {
                        self.watcher = start_workspace_watcher(
                            &mut self.state,
                            Arc::clone(&self.queue),
                            handle.clone(),
                        );
                        if self.state.active_google.is_some() {
                            spawn_refresh_google_lists(
                                &self.state,
                                &self.auth_manager,
                                Arc::clone(&self.queue),
                                handle.clone(),
                            );
                        }
                        spawn_cloud_sync(
                            &mut self.state,
                            &self.auth_manager,
                            Arc::clone(&self.queue),
                            handle.clone(),
                            self.watcher.as_deref(),
                            false,
                            false,
                        );
                    }
                    Ok(false) => {}
                    Err(err) => self.state.push_toast(err, true),
                }
            }
            Action::RequestSignOutAndWipe(prov) => {
                self.state.pending_wipe_confirm = Some(*prov);
            }
            Action::CancelSignOutAndWipe => {
                self.state.pending_wipe_confirm = None;
            }
            Action::ConfirmSignOutAndWipe(prov) => {
                self.sign_out_cloud_provider(*prov, true, handle);
            }
            Action::DisconnectGoogle => {
                self.sign_out_cloud_provider(
                    notoplus_domain::models::CloudSyncProvider::GoogleDrive,
                    false,
                    handle,
                );
            }
            Action::DisconnectPCloud => {
                self.sign_out_cloud_provider(
                    notoplus_domain::models::CloudSyncProvider::PCloud,
                    false,
                    handle,
                );
            }
            _ => {}
        }
    }

    fn handle_choose_local_vault_folder(&mut self, handle: &WindowHandle) {
        self.flush_detail_draft_if_dirty();
        if self.state.active_profile_key != notoplus_storage::VaultProfileKey::Local {
            let msg = match self.state.prefs.locale {
                LocaleMode::Vi => {
                    "Kho Cloud được cô lập theo tài khoản; hãy chuyển sang Local để đổi thư mục."
                }
                LocaleMode::En => {
                    "Cloud vaults are isolated per account; switch to Local to change folders."
                }
            };
            self.state.push_toast(msg, true);
            return;
        }
        let copy = copy_for(self.state.prefs.locale);
        if let Ok(Some(folder)) =
            pick_vault_folder(copy.settings_local_vault, Some(&self.state.vault_dir))
        {
            match switch_local_vault_folder(&mut self.state, folder) {
                Ok(()) => {
                    self.watcher = start_workspace_watcher(
                        &mut self.state,
                        Arc::clone(&self.queue),
                        handle.clone(),
                    );
                    self.state
                        .push_toast(self.state.vault_dir.to_string_lossy().to_string(), false);
                }
                Err(err) => self.state.push_toast(err, true),
            }
        }
    }

    fn dispatch_io_action(&mut self, action: &Action, handle: &WindowHandle) {
        match action {
            Action::SyncNow | Action::ForceFullGoogleTasksSync => {
                self.flush_detail_draft_if_dirty();
                if self.state.settings_open {
                    self.reconcile_active_provider_vault(handle, true);
                }
                let force = matches!(action, Action::ForceFullGoogleTasksSync);
                spawn_cloud_sync(
                    &mut self.state,
                    &self.auth_manager,
                    Arc::clone(&self.queue),
                    handle.clone(),
                    self.watcher.as_deref(),
                    force,
                    false,
                );
            }
            Action::SignInWithGoogle
            | Action::SignInWithPCloud
            | Action::UseLocalAccount
            | Action::ConfirmCloudOnboarding { .. }
            | Action::RequestSignOutAndWipe(_)
            | Action::ConfirmSignOutAndWipe(_)
            | Action::CancelSignOutAndWipe
            | Action::DisconnectGoogle
            | Action::DisconnectPCloud => self.dispatch_account_sign_in(action, handle),
            Action::ConnectGoogle => {
                spawn_google_sign_in(
                    &mut self.state,
                    &self.auth_manager,
                    Arc::clone(&self.queue),
                    handle.clone(),
                );
            }
            Action::ConnectPCloud => {
                spawn_pcloud_sign_in(&mut self.state, Arc::clone(&self.queue), handle.clone());
            }
            Action::ConnectPCloudFromRedirect => {
                spawn_pcloud_redirect_connect(
                    &mut self.state,
                    Arc::clone(&self.queue),
                    handle.clone(),
                );
            }
            Action::CancelOAuth => cancel_active_oauth(&mut self.state),
            Action::RefreshGoogleLists => {
                spawn_refresh_google_lists(
                    &self.state,
                    &self.auth_manager,
                    Arc::clone(&self.queue),
                    handle.clone(),
                );
            }
            Action::CheckForUpdates => {
                spawn_update_check(&mut self.state, Arc::clone(&self.queue), handle.clone());
            }
            Action::DownloadAndInstallUpdate => {
                spawn_download_and_install_update(
                    &mut self.state,
                    Arc::clone(&self.queue),
                    handle.clone(),
                );
            }
            Action::OpenReleaseUrl => {
                if let Some(url) = self.state.updater.release_url.as_deref() {
                    let _ = open_external_url(url);
                } else {
                    let repo = if self.state.prefs.update_repo.trim().is_empty() {
                        notoplus_sync::DEFAULT_UPDATE_REPO
                    } else {
                        self.state.prefs.update_repo.trim()
                    };
                    let _ = open_external_url(&format!("https://github.com/{repo}/releases"));
                }
            }
            Action::OpenSupportUrl => {
                let repo = if self.state.prefs.update_repo.trim().is_empty() {
                    notoplus_sync::DEFAULT_UPDATE_REPO
                } else {
                    self.state.prefs.update_repo.trim()
                };
                let _ = open_external_url(&format!("https://github.com/{repo}/issues"));
            }
            Action::ChooseLocalVaultFolder => self.handle_choose_local_vault_folder(handle),
            Action::OpenVaultInExplorer => {
                if let Err(err) = open_folder_in_explorer(&self.state.vault_dir) {
                    self.state.push_toast(err.to_string(), true);
                }
            }
            Action::SendTestNotification => {
                send_test_notification(&mut self.state);
                persist_prefs_hlc(&mut self.state);
            }
            Action::QuickAddPickAttachments
            | Action::QuickAddRemoveAttachment(_)
            | Action::DetailPickAttachments
            | Action::DetailOpenAttachment { .. }
            | Action::DetailRemoveAttachment { .. }
            | Action::CompleteActiveAlarm { .. }
            | Action::SnoozeActiveAlarm { .. }
            | Action::DismissActiveAlarm { .. } => {
                self.dispatch_attachment_or_alarm_io(action, handle);
            }
            _ => {}
        }
    }

    fn dispatch_attachment_or_alarm_io(&mut self, action: &Action, handle: &WindowHandle) {
        match action {
            Action::QuickAddPickAttachments => self.handle_quick_add_pick_attachments(),
            Action::QuickAddRemoveAttachment(att_id) => {
                if let Some(pos) = self
                    .state
                    .quick_add
                    .attachments
                    .iter()
                    .position(|a| a.id == *att_id)
                {
                    let rem = self.state.quick_add.attachments.remove(pos);
                    let _ = delete_attachment_file(&self.state.vault_dir, &rem);
                }
            }
            Action::DetailPickAttachments => self.handle_detail_pick_attachments(),
            Action::DetailOpenAttachment {
                task_id,
                attachment_id,
            } => self.handle_detail_open_attachment(task_id, attachment_id, handle),
            Action::DetailRemoveAttachment {
                task_id,
                attachment_id,
            } => self.handle_detail_remove_attachment(task_id, attachment_id),
            Action::CompleteActiveAlarm { task_id, .. } => {
                self.handle_complete_active_alarm(task_id);
            }
            Action::SnoozeActiveAlarm {
                task_id,
                reminder_id,
                minutes,
            } => self.handle_snooze_active_alarm(task_id, reminder_id, *minutes),
            Action::DismissActiveAlarm {
                task_id,
                reminder_id,
            } => self.handle_dismiss_active_alarm(task_id, reminder_id),
            _ => {}
        }
    }

    fn handle_complete_active_alarm(&mut self, task_id: &str) {
        let now_ms = Local::now().timestamp_millis();
        let mut to_dismiss: Vec<(String, String)> = self
            .state
            .active_alarms
            .iter()
            .filter(|a| a.task_id == task_id)
            .map(|a| (a.task_id.clone(), a.reminder_id.clone()))
            .collect();
        if let Some(rems) = self
            .state
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .and_then(|t| t.reminders.as_ref())
        {
            for rem in rems {
                if rem.is_alarm.unwrap_or(false) || rem.constant.unwrap_or(false) {
                    to_dismiss.push((task_id.to_string(), rem.id.clone()));
                }
            }
        }
        let already_done = self
            .state
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .is_some_and(|t| t.completed);
        let changed = if already_done {
            dismiss_task_alarm_in_snapshot(&mut self.state.snapshot, task_id, None, now_ms)
        } else {
            toggle_task_completion(&mut self.state.snapshot, task_id, now_ms).is_ok()
        };
        self.state.active_alarms.retain(|a| a.task_id != task_id);
        dismiss_alarm_toasts_bg(to_dismiss);
        if changed {
            play_completion_sound(&self.state);
            persist_snapshot_bg(&self.state, self.watcher.clone());
        }
    }

    fn handle_snooze_active_alarm(&mut self, task_id: &str, reminder_id: &str, minutes: u32) {
        let now_ms = Local::now().timestamp_millis();
        let changed = snooze_task_alarm_in_snapshot(
            &mut self.state.snapshot,
            task_id,
            Some(reminder_id),
            i64::from(minutes.max(1)),
            now_ms,
        );
        self.state
            .active_alarms
            .retain(|a| !(a.task_id == task_id && a.reminder_id == reminder_id));
        dismiss_alarm_toasts_bg(vec![(task_id.to_string(), reminder_id.to_string())]);
        if changed {
            persist_snapshot_bg(&self.state, self.watcher.clone());
        }
    }

    fn handle_dismiss_active_alarm(&mut self, task_id: &str, reminder_id: &str) {
        let now_ms = Local::now().timestamp_millis();
        let changed = dismiss_task_alarm_in_snapshot(
            &mut self.state.snapshot,
            task_id,
            Some(reminder_id),
            now_ms,
        );
        self.state
            .active_alarms
            .retain(|a| !(a.task_id == task_id && a.reminder_id == reminder_id));
        dismiss_alarm_toasts_bg(vec![(task_id.to_string(), reminder_id.to_string())]);
        if changed {
            persist_snapshot_bg(&self.state, self.watcher.clone());
        }
    }

    fn handle_quick_add_pick_attachments(&mut self) {
        let is_vi = self.state.prefs.locale == LocaleMode::Vi;
        let title = if is_vi {
            "Chọn tệp đính kèm"
        } else {
            "Select attachment files"
        };
        let Ok(paths) = pick_attachment_files(title, None) else {
            return;
        };
        let now_ms = Local::now().timestamp_millis();
        for src in paths {
            match store_attachment_from_path(&self.state.vault_dir, &src, now_ms) {
                Ok((rec, _)) => self.state.quick_add.attachments.push(rec),
                Err(err) => self.state.push_toast(err.to_string(), true),
            }
        }
    }

    fn handle_detail_pick_attachments(&mut self) {
        let Some(task_id) = self.state.detail_draft.as_ref().map(|d| d.task_id.clone()) else {
            return;
        };
        let is_vi = self.state.prefs.locale == LocaleMode::Vi;
        let title = if is_vi {
            "Chọn tệp đính kèm"
        } else {
            "Select attachment files"
        };
        let Ok(paths) = pick_attachment_files(title, None) else {
            return;
        };
        if paths.is_empty() {
            return;
        }
        let now_ms = Local::now().timestamp_millis();
        let mut added = 0_usize;
        for src in paths {
            match store_attachment_from_path(&self.state.vault_dir, &src, now_ms) {
                Ok((rec, _)) => {
                    if let Err(err) = notoplus_domain::tasks_ops::add_attachment_to_task_in_snapshot(
                        &mut self.state.snapshot,
                        &task_id,
                        rec.clone(),
                        now_ms,
                    ) {
                        let _ = delete_attachment_file(&self.state.vault_dir, &rec);
                        self.state.push_toast(err.to_string(), true);
                    } else {
                        added += 1;
                    }
                }
                Err(err) => self.state.push_toast(err.to_string(), true),
            }
        }
        if added > 0 {
            persist_snapshot_bg(&self.state, self.watcher.clone());
            self.state.push_toast(
                if is_vi {
                    format!("Đã đính kèm {added} tệp")
                } else {
                    format!("Attached {added} file(s)")
                },
                false,
            );
        }
    }

    fn try_paste_clipboard_attachments(&mut self) -> bool {
        let to_quick_add = self.state.quick_add.modal_open;
        let detail_task_id = (!to_quick_add)
            .then(|| self.state.detail_draft.as_ref().map(|d| d.task_id.clone()))
            .flatten();
        if !to_quick_add && detail_task_id.is_none() {
            return false;
        }
        let now_ms = Local::now().timestamp_millis();
        let is_vi = self.state.prefs.locale == LocaleMode::Vi;
        let (records, is_image) = if let Some(img) = read_clipboard_image_png() {
            match store_attachment_bytes(
                &self.state.vault_dir,
                &img.file_name,
                Some("image/png"),
                &img.png_bytes,
                now_ms,
            ) {
                Ok((rec, _)) => (vec![rec], true),
                Err(err) => {
                    self.state.push_toast(err.to_string(), true);
                    return true;
                }
            }
        } else {
            let paths = read_clipboard_file_paths();
            if paths.is_empty() {
                return false;
            }
            let mut out = Vec::new();
            for src in paths {
                match store_attachment_from_path(&self.state.vault_dir, &src, now_ms) {
                    Ok((rec, _)) => out.push(rec),
                    Err(err) => self.state.push_toast(err.to_string(), true),
                }
            }
            (out, false)
        };
        if records.is_empty() {
            return true;
        }
        let mut added = 0_usize;
        if to_quick_add {
            added = records.len();
            self.state.quick_add.attachments.extend(records);
        } else if let Some(task_id) = detail_task_id {
            for rec in records {
                if let Err(err) = notoplus_domain::tasks_ops::add_attachment_to_task_in_snapshot(
                    &mut self.state.snapshot,
                    &task_id,
                    rec.clone(),
                    now_ms,
                ) {
                    let _ = delete_attachment_file(&self.state.vault_dir, &rec);
                    self.state.push_toast(err.to_string(), true);
                } else {
                    added += 1;
                }
            }
            if added > 0 {
                persist_snapshot_bg(&self.state, self.watcher.clone());
            }
        }
        if added > 0 {
            let msg = match (is_vi, is_image) {
                (true, true) => "Đã dán ảnh đính kèm".to_string(),
                (false, true) => "Pasted image attachment".to_string(),
                (true, false) => format!("Đã dán {added} tệp đính kèm"),
                (false, false) => format!("Pasted {added} file attachment(s)"),
            };
            self.state.push_toast(msg, false);
        }
        true
    }

    fn handle_detail_open_attachment(
        &mut self,
        task_id: &str,
        attachment_id: &str,
        handle: &WindowHandle,
    ) {
        let Some(att) = self
            .state
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .and_then(|t| t.attachments.as_ref())
            .and_then(|list| list.iter().find(|a| a.id == attachment_id))
            .cloned()
        else {
            return;
        };
        if let Some(local) = existing_local_attachment_path(&self.state.vault_dir, &att) {
            if let Err(err) = open_local_file_in_os(&local) {
                self.state.push_toast(err.to_string(), true);
            }
            return;
        }
        let is_vi = self.state.prefs.locale == LocaleMode::Vi;
        self.state.push_toast(
            if is_vi {
                "Đang tải tệp đính kèm từ đám mây..."
            } else {
                "Downloading attachment from cloud..."
            },
            false,
        );
        spawn_download_and_open_attachment(
            &self.state,
            &self.auth_manager,
            att,
            Arc::clone(&self.queue),
            handle.clone(),
        );
    }

    fn handle_detail_remove_attachment(&mut self, task_id: &str, attachment_id: &str) {
        let now_ms = Local::now().timestamp_millis();
        match notoplus_domain::tasks_ops::remove_attachment_from_task_in_snapshot(
            &mut self.state.snapshot,
            task_id,
            attachment_id,
            now_ms,
        ) {
            Ok(Some(rem)) => {
                let still_used = self.state.snapshot.tasks.iter().any(|t| {
                    t.attachments
                        .as_ref()
                        .is_some_and(|list| list.iter().any(|a| a.id == rem.id))
                });
                if !still_used {
                    let _ = delete_attachment_file(&self.state.vault_dir, &rem);
                }
                persist_snapshot_bg(&self.state, self.watcher.clone());
            }
            Ok(None) => {}
            Err(err) => self.state.push_toast(err.to_string(), true),
        }
    }

    fn dispatch_prefs_or_local(&mut self, action: &Action) {
        if matches!(
            action,
            Action::SelectTask(_) | Action::CloseDetailDrawer | Action::SelectSection(_)
        ) {
            self.flush_detail_draft_if_dirty();
        }
        let mut prefs_dirty = false;
        let mut snap_dirty = false;
        let mut manifest_dirty = false;
        let mut play_chime = false;
        if let Some((pd, md)) = self.apply_general_or_appearance_pref(action) {
            prefs_dirty = pd;
            manifest_dirty = md;
        } else if let Some(sd) = self.apply_google_list_action(action) {
            snap_dirty = sd;
        } else if matches!(
            action,
            Action::ToggleDesktopPush
                | Action::ToggleBackgroundDaemon
                | Action::ToggleInAppBadges
                | Action::ToggleSoundEnabled
                | Action::SetNotificationSoundKind(_)
                | Action::ToggleTaskReminders
                | Action::ToggleDailyDigest
                | Action::ToggleDndEnabled
                | Action::SetDndStart(_)
                | Action::SetDndEnd(_)
                | Action::ToggleSyncAlerts
        ) {
            self.apply_notification_pref(action);
            prefs_dirty = true;
        } else {
            let was_done = if let Action::ToggleTaskComplete(tid) = action {
                self.state
                    .snapshot
                    .tasks
                    .iter()
                    .find(|t| t.id == *tid)
                    .is_some_and(|t| t.completed)
            } else {
                true
            };
            let (sd, pd) = apply_local_action(&mut self.state, action);
            snap_dirty = sd;
            prefs_dirty = pd;
            if matches!(action, Action::ToggleTaskComplete(_)) && !was_done && sd {
                play_chime = true;
            }
        }
        if snap_dirty {
            self.state.prune_resolved_active_alarms();
            persist_snapshot_bg(&self.state, self.watcher.clone());
        }
        // Only auto-persist prefs immediately when Settings modal is NOT open (Settings uses Save/Cancel draft)
        if prefs_dirty && !self.state.settings_open {
            persist_prefs_hlc(&mut self.state);
        }
        if manifest_dirty && !self.state.settings_open {
            sync_widget_manifest(&self.state);
        }
        if play_chime {
            play_completion_sound(&self.state);
        }
    }

    fn apply_general_or_appearance_pref(&mut self, action: &Action) -> Option<(bool, bool)> {
        match action {
            Action::SetLocale(l) => {
                self.state.prefs.locale = *l;
                self.sync_tray_labels();
                Some((true, true))
            }
            Action::SetDateFormat(df) => {
                self.state.prefs.date_format = *df;
                Some((true, false))
            }
            Action::SetThemeMode(m) => {
                self.state.prefs.theme_mode = *m;
                Some((true, true))
            }
            Action::SetDarkShade(ds) => {
                self.state.prefs.dark_shade = *ds;
                Some((true, false))
            }
            Action::SetGlassMode(g) => {
                self.state.prefs.glass_mode = *g;
                Some((true, false))
            }
            Action::SetGlassTint(t) => {
                self.state.prefs.glass_tint = t.clamp(0.35, 0.95);
                Some((true, false))
            }
            Action::ToggleAccentFromWallpaper => {
                self.state.prefs.accent_from_wallpaper = !self.state.prefs.accent_from_wallpaper;
                if self.state.prefs.accent_from_wallpaper {
                    self.state.refresh_wallpaper_accent();
                }
                Some((true, false))
            }
            Action::SetAccentPreset(ap) => {
                self.state.prefs.accent_from_wallpaper = false;
                self.state.prefs.accent_color = *ap;
                Some((true, false))
            }
            Action::SetMotionMode(mm) => {
                self.state.prefs.motion_mode = *mm;
                Some((true, false))
            }
            Action::SetUiZoom(z) => {
                self.state.prefs.ui_zoom = z.clamp(0.5, 2.0);
                Some((true, false))
            }
            Action::ToggleStartup => {
                let next = !self.state.startup_enabled;
                let minimized = next && self.state.startup_minimized;
                match set_tasks_startup_options(next, minimized) {
                    Ok(()) => {
                        self.state.startup_enabled = next;
                        if !next {
                            self.state.startup_minimized = false;
                        }
                        self.sync_tray_labels();
                    }
                    Err(err) => self.state.push_toast(err.to_string(), true),
                }
                Some((false, false))
            }
            Action::ToggleStartupMinimized => {
                let next_min = !self.state.startup_minimized;
                let target_enabled = self.state.startup_enabled || next_min;
                match set_tasks_startup_options(target_enabled, next_min) {
                    Ok(()) => {
                        self.state.startup_enabled = target_enabled;
                        self.state.startup_minimized = next_min;
                        self.sync_tray_labels();
                    }
                    Err(err) => self.state.push_toast(err.to_string(), true),
                }
                Some((false, false))
            }
            Action::ToggleWidgetStartup => {
                let next = !self.state.widget_startup_enabled;
                match set_widget_startup_enabled(next) {
                    Ok(()) => self.state.widget_startup_enabled = next,
                    Err(err) => self.state.push_toast(err.to_string(), true),
                }
                Some((false, false))
            }
            Action::ToggleReminderDaemonStartup => {
                let next = !self.state.reminder_daemon_startup_enabled;
                match set_reminder_daemon_startup_enabled(next) {
                    Ok(()) => {
                        self.state.reminder_daemon_startup_enabled = next;
                        if next && !self.state.prefs.notifications.background_daemon_enabled {
                            self.state.prefs.notifications.background_daemon_enabled = true;
                            sync_reminder_daemon(&self.state);
                            return Some((true, false));
                        }
                    }
                    Err(err) => self.state.push_toast(err.to_string(), true),
                }
                Some((false, false))
            }
            Action::ToggleCloseToTray => {
                self.state.prefs.close_to_tray = !self.state.prefs.close_to_tray;
                Some((true, false))
            }
            Action::ToggleAutoSync => {
                self.state.prefs.auto_sync_enabled = !self.state.prefs.auto_sync_enabled;
                Some((true, false))
            }
            Action::SetAutoSyncInterval(mins) => {
                self.state.prefs.auto_sync_interval_minutes = *mins;
                Some((true, false))
            }
            Action::ToggleAutoCheckUpdates => {
                self.state.prefs.auto_check_updates = !self.state.prefs.auto_check_updates;
                Some((true, false))
            }
            Action::SetCloudProvider(cp) => {
                self.state.prefs.cloud_sync_provider = *cp;
                Some((true, false))
            }
            _ => None,
        }
    }

    fn apply_google_list_action(&mut self, action: &Action) -> Option<bool> {
        let mut snap_dirty = false;
        match action {
            Action::ToggleGoogleTasksEnabled => {
                self.state.google_tasks_config.is_enabled =
                    !self.state.google_tasks_config.is_enabled;
            }
            Action::ToggleGoogleListMapping(lid) => {
                if let Some(m) = self
                    .state
                    .google_tasks_config
                    .mappings
                    .iter_mut()
                    .find(|m| m.google_task_list_id == *lid)
                {
                    m.is_enabled = !m.is_enabled;
                }
            }
            Action::CycleGoogleListTarget(lid) => {
                let projects = notoplus_domain::filters::active_projects(&self.state.snapshot);
                if let Some(m) = self
                    .state
                    .google_tasks_config
                    .mappings
                    .iter_mut()
                    .find(|m| m.google_task_list_id == *lid)
                {
                    if m.target_type == GoogleTaskTargetType::Inbox {
                        if let Some(first) = projects.first() {
                            m.target_type = GoogleTaskTargetType::Project;
                            m.project_id = Some(first.id.clone());
                        }
                    } else {
                        let cur_idx = m
                            .project_id
                            .as_deref()
                            .and_then(|pid| projects.iter().position(|p| p.id == pid));
                        if let Some(next_p) = cur_idx.and_then(|i| projects.get(i + 1)) {
                            m.project_id = Some(next_p.id.clone());
                        } else {
                            m.target_type = GoogleTaskTargetType::Inbox;
                            m.project_id = None;
                        }
                    }
                }
            }
            Action::AutoCreateProjectForGoogleList(lid) => {
                if let Some(m) = self
                    .state
                    .google_tasks_config
                    .mappings
                    .iter_mut()
                    .find(|m| m.google_task_list_id == *lid)
                {
                    let now_ms = Local::now().timestamp_millis();
                    if let Ok(pid) = create_project_in_snapshot(
                        &mut self.state.snapshot,
                        &m.google_task_list_title,
                        "#4772FA",
                        now_ms,
                    ) {
                        m.target_type = GoogleTaskTargetType::Project;
                        m.project_id = Some(pid);
                        m.is_enabled = true;
                        snap_dirty = true;
                    }
                }
            }
            _ => return None,
        }
        let _ =
            save_google_tasks_sync_config(&self.state.vault_dir, &self.state.google_tasks_config);
        Some(snap_dirty)
    }

    fn apply_notification_pref(&mut self, action: &Action) {
        let n = &mut self.state.prefs.notifications;
        match action {
            Action::ToggleDesktopPush => n.desktop_push = !n.desktop_push,
            Action::ToggleBackgroundDaemon => {
                let next = !n.background_daemon_enabled;
                n.background_daemon_enabled = next;
                if !next && self.state.reminder_daemon_startup_enabled {
                    if let Err(err) = set_reminder_daemon_startup_enabled(false) {
                        self.state.push_toast(err.to_string(), true);
                    } else {
                        self.state.reminder_daemon_startup_enabled = false;
                    }
                }
                sync_reminder_daemon(&self.state);
            }
            Action::ToggleInAppBadges => n.in_app_badges = !n.in_app_badges,
            Action::ToggleSoundEnabled => n.sound_enabled = !n.sound_enabled,
            Action::SetNotificationSoundKind(k) => n.sound_kind = *k,
            Action::ToggleTaskReminders => n.task_reminders = !n.task_reminders,
            Action::ToggleDailyDigest => n.daily_digest = !n.daily_digest,
            Action::ToggleDndEnabled => n.dnd_enabled = !n.dnd_enabled,
            Action::SetDndStart(s) => n.dnd_start.clone_from(s),
            Action::SetDndEnd(e) => n.dnd_end.clone_from(e),
            Action::ToggleSyncAlerts => n.sync_alerts = !n.sync_alerts,
            _ => {}
        }
    }

    fn handle_drop(&mut self, task_id: String, drop_target: &str) {
        if let Some(target_id) = drop_target.strip_prefix("reorder:") {
            self.dispatch_prefs_or_local(&Action::ReorderSiblingTask {
                dragged_id: task_id,
                target_id: target_id.to_string(),
            });
            return;
        }
        if let Some(sec) = drop_target.strip_prefix("section:") {
            let section_id = (sec != "none").then(|| sec.to_string());
            self.dispatch_prefs_or_local(&Action::MoveTaskToSection {
                task_id,
                section_id,
            });
            return;
        }
        if let Some(proj) = drop_target.strip_prefix("proj:") {
            let project_id = (proj != "none").then(|| proj.to_string());
            self.dispatch_prefs_or_local(&Action::MoveTaskToProject {
                task_id,
                project_id,
            });
            return;
        }
        if let Some(sched) = drop_target.strip_prefix("sched:") {
            let today = Local::now().date_naive();
            let date = match sched {
                "today" => Some(today),
                "tomorrow" => Some(today + chrono::Days::new(1)),
                "next7" => Some(today + chrono::Days::new(2)),
                "later" => Some(today + chrono::Days::new(7)),
                _ => None,
            };
            self.dispatch_prefs_or_local(&Action::MoveTaskToSchedule { task_id, date });
            return;
        }
        if let Some(pr) = drop_target.strip_prefix("prio:") {
            let priority = match pr {
                "Urgent" => Priority::Urgent,
                "High" => Priority::High,
                "Medium" => Priority::Medium,
                "Low" => Priority::Low,
                _ => Priority::None,
            };
            self.dispatch_prefs_or_local(&Action::MoveTaskToPriority { task_id, priority });
            return;
        }
        let quadrant = match drop_target {
            "matrix:Q1" => Some(MatrixQuadrant::UrgentImportant),
            "matrix:Q2" => Some(MatrixQuadrant::NotUrgentImportant),
            "matrix:Q3" => Some(MatrixQuadrant::UrgentNotImportant),
            "matrix:Q4" => Some(MatrixQuadrant::NotUrgentNotImportant),
            _ => None,
        };
        if let Some(q) = quadrant {
            self.dispatch_prefs_or_local(&Action::MoveTaskToQuadrant {
                task_id,
                quadrant: q,
            });
        }
    }

    fn try_close_top_modal(&mut self) -> bool {
        if self.state.context_submenu.take().is_some()
            || self.state.context_menu.take().is_some()
            || self.state.project_context_menu.take().is_some()
        {
            return true;
        }
        if self.state.confirm_modal.is_some() || self.state.delete_confirm.is_some() {
            self.state.confirm_modal = None;
            self.state.delete_confirm = None;
            return true;
        }
        if self.state.habit_editor.is_some() || self.state.new_habit_modal_open {
            self.state.habit_editor = None;
            self.state.new_habit_modal_open = false;
            return true;
        }
        if self.state.project_editor.is_some() || self.state.new_project_modal_open {
            self.state.project_editor = None;
            self.state.new_project_modal_open = false;
            return true;
        }
        if self.state.tag_editor.take().is_some() {
            return true;
        }
        if self.state.move_tasks_modal_open {
            self.state.move_tasks_modal_open = false;
            return true;
        }
        if self.state.settings_open {
            self.cancel_settings_modal();
            return true;
        }
        false
    }

    fn try_close_top_popover(&mut self) -> bool {
        if self.state.quick_add.active_sub_popover.take().is_some() {
            return true;
        }
        if self.state.quick_add.modal_open {
            self.state.quick_add.modal_open = false;
            return true;
        }
        if self.state.search_modal_open {
            self.state.search_modal_open = false;
            return true;
        }
        if self.state.detail_picker.repeat_custom.open {
            self.state.detail_picker.repeat_custom.open = false;
            return true;
        }
        if self.state.detail_popover.take().is_some() {
            return true;
        }
        if self.state.show_toolbar_popover {
            self.state.show_toolbar_popover = false;
            self.state.toolbar_level2 = None;
            self.state.toolbar_filter_level3 = None;
            return true;
        }
        if self.state.pending_wipe_confirm.take().is_some() {
            return true;
        }
        if self.state.account_popover_open {
            self.state.account_popover_open = false;
            return true;
        }
        if self.state.show_tag_sort_popover {
            self.state.show_tag_sort_popover = false;
            return true;
        }
        if self.state.notifications_open {
            self.state.notifications_open = false;
            return true;
        }
        false
    }

    fn handle_escape_layer(&mut self, handle: &WindowHandle) {
        if self.state.cloud_onboarding.is_some() {
            return;
        }
        // Strict 1-layer-per-Escape priority chain matching GPUI `shell.rs:1781-1861`
        if self.try_close_top_modal() || self.try_close_top_popover() {
            return;
        }
        if self.state.active_input.is_some() {
            self.flush_detail_draft_if_dirty();
            self.state.active_input = None;
            self.state.ui_state.focused_id = None;
        } else if self.state.is_selecting_mode {
            self.state.is_selecting_mode = false;
            self.state.selected_task_ids.clear();
        } else if self.state.detail_draft.is_some() {
            self.dispatch_action(Action::CloseDetailDrawer, handle);
        }
    }

    fn handle_key_down(&mut self, key: Key, mods: Modifiers, handle: &WindowHandle) -> bool {
        if self.state.cloud_onboarding.is_some() {
            return true;
        }
        let editing_text = self.state.active_input.is_some();
        if mods.ctrl {
            match key {
                Key::Char('k') => {
                    self.dispatch_action(Action::ToggleSearchModal, handle);
                    return true;
                }
                Key::Char(',') => {
                    if self.state.settings_open {
                        self.cancel_settings_modal();
                    } else {
                        self.dispatch_action(
                            Action::OpenSettings(self.state.settings_category),
                            handle,
                        );
                    }
                    return true;
                }
                Key::Char('s') if mods.shift => {
                    self.dispatch_action(Action::SyncNow, handle);
                    return true;
                }
                Key::Char('=' | '+') => {
                    let next = (self.state.prefs.normalized_ui_zoom() + 0.1).min(2.0);
                    self.dispatch_action(Action::SetUiZoom(next), handle);
                    return true;
                }
                Key::Char('-') => {
                    let next = (self.state.prefs.normalized_ui_zoom() - 0.1).max(0.5);
                    self.dispatch_action(Action::SetUiZoom(next), handle);
                    return true;
                }
                Key::Char('0') => {
                    self.dispatch_action(Action::SetUiZoom(1.0), handle);
                    return true;
                }
                Key::Char('n') if !editing_text => {
                    self.dispatch_action(Action::ToggleQuickAddModal, handle);
                    return true;
                }
                Key::Char('b') if !editing_text => {
                    self.dispatch_action(Action::ToggleSecondarySidebar, handle);
                    return true;
                }
                Key::Char('z') if mods.shift && !editing_text => {
                    self.dispatch_action(Action::Redo, handle);
                    return true;
                }
                Key::Char('z') if !editing_text => {
                    self.dispatch_action(Action::Undo, handle);
                    return true;
                }
                Key::Char('y') if !editing_text => {
                    self.dispatch_action(Action::Redo, handle);
                    return true;
                }
                Key::Char('v') if !editing_text => {
                    if self.try_paste_clipboard_attachments() {
                        return true;
                    }
                }
                Key::Enter if editing_text => {
                    if matches!(
                        self.state.active_input,
                        Some(InputTarget::QuickAddTitle | InputTarget::QuickAddDesc)
                    ) {
                        self.dispatch_action(Action::SubmitQuickAdd, handle);
                        return true;
                    }
                    if matches!(
                        self.state.active_input,
                        Some(InputTarget::DetailTitle | InputTarget::DetailDesc)
                    ) {
                        self.dispatch_action(Action::SaveDetailDraft, handle);
                        return true;
                    }
                }
                _ => {}
            }
        }
        if key == Key::Escape {
            self.handle_escape_layer(handle);
            return true;
        }
        if key == Key::Tab && self.try_tab_between_fields(mods.shift) {
            return true;
        }
        if key == Key::Enter && !mods.shift && self.try_submit_active_input(handle) {
            return true;
        }
        self.handle_text_edit_key(key, mods)
    }

    fn try_tab_between_fields(&mut self, reverse: bool) -> bool {
        let next = match (self.state.active_input, reverse) {
            (Some(InputTarget::QuickAddTitle), false) => Some(InputTarget::QuickAddDesc),
            (Some(InputTarget::QuickAddDesc), true) => Some(InputTarget::QuickAddTitle),
            (Some(InputTarget::DetailTitle), false) => Some(InputTarget::DetailDesc),
            (Some(InputTarget::DetailDesc), true) => Some(InputTarget::DetailTitle),
            _ => None,
        };
        if let Some(target) = next {
            self.state.active_input = Some(target);
            self.state.ui_state.focused_id = Some(widget_id(("input", target)));
            return true;
        }
        false
    }

    fn try_submit_active_input(&mut self, handle: &WindowHandle) -> bool {
        match self.state.active_input {
            Some(InputTarget::QuickAddTitle) => {
                self.dispatch_action(Action::SubmitQuickAdd, handle);
                true
            }
            Some(InputTarget::QuickAddSubtask) => {
                self.dispatch_action(Action::QuickAddAddSubtask, handle);
                true
            }
            Some(InputTarget::QuickAddNestedSub) => {
                if let Some(idx) = self.state.quick_add.adding_child_for {
                    self.dispatch_action(Action::QuickAddAddNestedSub(idx), handle);
                }
                true
            }
            Some(InputTarget::QuickAddCustomDur) => {
                self.dispatch_action(
                    Action::PickerDurationApplyCustom(crate::modal_state::PickerOwner::QuickAdd),
                    handle,
                );
                true
            }
            Some(InputTarget::QuickAddTimeHh | InputTarget::QuickAddTimeMm) => {
                self.dispatch_action(
                    Action::PickerTimeConfirm(crate::modal_state::PickerOwner::QuickAdd),
                    handle,
                );
                true
            }
            Some(InputTarget::SubtaskAdd) => {
                self.dispatch_action(Action::AddSubtaskToSelected, handle);
                true
            }
            Some(InputTarget::DetailSubtaskRename) => {
                self.dispatch_action(Action::CommitRenameSubtask, handle);
                true
            }
            Some(InputTarget::DetailNestedSub) => {
                self.dispatch_action(Action::CommitAddNestedSubtask, handle);
                true
            }
            Some(InputTarget::DetailCustomDur) => {
                self.dispatch_action(
                    Action::PickerDurationApplyCustom(crate::modal_state::PickerOwner::Detail),
                    handle,
                );
                true
            }
            Some(InputTarget::DetailTimeHh | InputTarget::DetailTimeMm) => {
                self.dispatch_action(
                    Action::PickerTimeConfirm(crate::modal_state::PickerOwner::Detail),
                    handle,
                );
                true
            }
            Some(InputTarget::ProjectName) => {
                self.dispatch_action(Action::CreateProjectSubmit, handle);
                true
            }
            Some(InputTarget::ProjectEditorName) => {
                self.dispatch_action(Action::ProjectEditorSubmit, handle);
                true
            }
            Some(InputTarget::InlineSectionRename) => {
                self.dispatch_action(Action::CommitInlineSectionRename, handle);
                true
            }
            Some(InputTarget::InlineSectionAddTask) => {
                self.dispatch_action(Action::CommitInlineSectionAddTask, handle);
                true
            }
            Some(InputTarget::HabitName) => {
                self.dispatch_action(Action::CreateHabitSubmit, handle);
                true
            }
            Some(InputTarget::HabitEditorName) => {
                self.dispatch_action(Action::HabitEditorSubmit, handle);
                true
            }
            Some(InputTarget::TagEditorName) => {
                self.dispatch_action(Action::TagEditorSubmit, handle);
                true
            }
            Some(InputTarget::FocusPresetName) => {
                self.dispatch_action(Action::FocusCreatePresetSubmit, handle);
                true
            }
            Some(InputTarget::SectionName) => {
                if let Some(pid) = self.state.selected_project_id.clone() {
                    self.dispatch_action(Action::CreateSectionSubmit(pid), handle);
                }
                true
            }
            Some(InputTarget::DetailTitle) => {
                self.dispatch_action(Action::SaveDetailDraft, handle);
                true
            }
            Some(InputTarget::PCloudRedirectUrl) => {
                self.dispatch_action(Action::ConnectPCloudFromRedirect, handle);
                true
            }
            Some(InputTarget::HabitNote) => {
                self.dispatch_action(Action::SaveHabitNote, handle);
                true
            }
            Some(InputTarget::UpdateRepo) => {
                let typed = self.state.update_repo_buf.text().trim().to_string();
                if !typed.is_empty() {
                    self.state.prefs.update_repo = typed;
                }
                self.dispatch_action(Action::CheckForUpdates, handle);
                true
            }
            _ => false,
        }
    }

    fn mark_detail_dirty_if_editing(&mut self) {
        if matches!(
            self.state.active_input,
            Some(InputTarget::DetailTitle | InputTarget::DetailDesc)
        ) {
            self.state.detail_dirty_since_ms = Some(Local::now().timestamp_millis());
        }
    }

    fn handle_text_edit_key(&mut self, key: Key, mods: Modifiers) -> bool {
        let Some(buf) = self.state.active_buffer_mut() else {
            return false;
        };
        let mut mutated = false;
        if mods.ctrl {
            match key {
                Key::Char('a') => buf.select_all(),
                Key::Char('c') => {
                    let sel = buf.selected_text().to_string();
                    if !sel.is_empty() {
                        write_clipboard_text(&sel);
                    }
                }
                Key::Char('x') => {
                    let sel = buf.selected_text().to_string();
                    if !sel.is_empty() {
                        write_clipboard_text(&sel);
                        buf.backspace(false);
                        mutated = true;
                    }
                }
                Key::Char('v') => {
                    if let Some(clip) = read_clipboard_text() {
                        buf.insert_str(&clip);
                        mutated = true;
                    } else {
                        let _ = self.try_paste_clipboard_attachments();
                        return true;
                    }
                }
                Key::Char('z') if mods.shift => {
                    mutated = buf.redo();
                }
                Key::Char('z') => {
                    mutated = buf.undo();
                }
                Key::Char('y') => {
                    mutated = buf.redo();
                }
                Key::Backspace => {
                    buf.backspace(true);
                    mutated = true;
                }
                Key::Delete => {
                    buf.delete_forward(true);
                    mutated = true;
                }
                Key::Left => buf.move_left(true, mods.shift),
                Key::Right => buf.move_right(true, mods.shift),
                _ => return false,
            }
        } else {
            match key {
                Key::Backspace => {
                    buf.backspace(false);
                    mutated = true;
                }
                Key::Delete => {
                    buf.delete_forward(false);
                    mutated = true;
                }
                Key::Left => buf.move_left(false, mods.shift),
                Key::Right => buf.move_right(false, mods.shift),
                Key::Up => buf.move_up(mods.shift),
                Key::Down => buf.move_down(mods.shift),
                Key::Home => buf.move_home(mods.shift),
                Key::End => buf.move_end(mods.shift),
                Key::Enter if buf.is_multiline() => {
                    buf.insert_str("\n");
                    mutated = true;
                }
                _ => return false,
            }
        }
        if mutated {
            self.mark_detail_dirty_if_editing();
        }
        true
    }

    fn place_caret_at_point(&mut self, spot_id: u64, pos: Point, keep_selection: bool) {
        let Some(geom) = self.state.ui_state.text_input_boxes.get(&spot_id).copied() else {
            return;
        };
        let x_rel = (pos.x - geom.inner.x) + geom.scroll_x;
        let y_rel = pos.y - geom.inner.y;
        let fallback = ApproxTextMeasurer;
        let measurer: &dyn TextMeasurer = self
            .dwrite_measurer
            .as_ref()
            .map_or(&fallback, |dw| dw as &dyn TextMeasurer);
        if let Some(buf) = self.state.active_buffer_mut() {
            let byte =
                buf.hit_test_byte_offset(x_rel, y_rel, geom.font_size, geom.weight, measurer);
            buf.set_cursor(byte, keep_selection);
        }
    }

    fn handle_pointer_down(
        &mut self,
        pos: Point,
        button: MouseButton,
        mods: Modifiers,
        handle: &WindowHandle,
    ) {
        self.state.ui_state.pointer = pos;
        let hit = self.state.last_frame.hit_test(pos).cloned();
        self.state.ui_state.pressed_id = hit.as_ref().map(|h| h.id);
        if button == MouseButton::Right {
            if let Some(act) = hit.and_then(|h| h.alt_action) {
                self.dispatch_action(act, handle);
            } else {
                self.state.context_menu = None;
                self.state.context_submenu = None;
                self.state.project_context_menu = None;
            }
            return;
        }
        if button == MouseButton::Left {
            let clicked_act = hit.as_ref().and_then(|h| h.action.as_ref());
            dismiss_empty_subtask_inputs(&mut self.state, clicked_act);
            if let Some(h) = &hit {
                if h.is_text_input {
                    self.state.ui_state.focused_id = Some(h.id);
                    self.state.ui_state.text_selecting_id = Some(h.id);
                    self.state.ui_state.caret_blink_visible = true;
                    self.state.ui_state.caret_blink_accum = 0.0;
                    if let Some(act) = h.action.clone() {
                        self.dispatch_action(act, handle);
                    }
                    self.place_caret_at_point(h.id, pos, mods.shift);
                } else {
                    self.flush_detail_draft_if_dirty();
                    self.state.active_input = None;
                    self.state.ui_state.focused_id = None;
                    self.state.ui_state.text_selecting_id = None;
                }
                if let Some(src) = &h.drag_source {
                    self.state.ui_state.dragging_payload = Some(src.clone());
                    self.state.ui_state.drag_origin = Some(pos);
                    self.state.ui_state.drag_active = false;
                    self.state.ui_state.drag_ghost_label = self
                        .state
                        .snapshot
                        .tasks
                        .iter()
                        .find(|t| t.id == *src)
                        .map(|t| t.title.clone());
                }
            } else {
                self.flush_detail_draft_if_dirty();
                self.state.active_input = None;
                self.state.ui_state.focused_id = None;
                self.state.ui_state.text_selecting_id = None;
                self.state.context_menu = None;
                self.state.context_submenu = None;
                self.state.project_context_menu = None;
            }
        }
    }

    fn handle_double_click(&mut self, pos: Point, button: MouseButton, handle: &WindowHandle) {
        if button != MouseButton::Left {
            return;
        }
        let Some(hit) = self.state.last_frame.hit_test(pos).cloned() else {
            return;
        };
        if !hit.is_text_input {
            return;
        }
        if let Some(act) = hit.action {
            self.dispatch_action(act, handle);
        }
        let Some(geom) = self.state.ui_state.text_input_boxes.get(&hit.id).copied() else {
            return;
        };
        let x_rel = (pos.x - geom.inner.x) + geom.scroll_x;
        let y_rel = pos.y - geom.inner.y;
        let fallback = ApproxTextMeasurer;
        let measurer: &dyn TextMeasurer = self
            .dwrite_measurer
            .as_ref()
            .map_or(&fallback, |dw| dw as &dyn TextMeasurer);
        if let Some(buf) = self.state.active_buffer_mut() {
            let byte =
                buf.hit_test_byte_offset(x_rel, y_rel, geom.font_size, geom.weight, measurer);
            buf.select_word_at(byte);
        }
    }

    fn handle_pointer_up(&mut self, pos: Point, button: MouseButton, handle: &WindowHandle) {
        self.state.ui_state.pointer = pos;
        self.state.ui_state.text_selecting_id = None;
        let pressed = self.state.ui_state.pressed_id.take();
        let dragged = self.state.ui_state.dragging_payload.take();
        let origin = self.state.ui_state.drag_origin.take();
        let was_active_drag = std::mem::take(&mut self.state.ui_state.drag_active);
        self.state.ui_state.drag_ghost_label = None;
        if button != MouseButton::Left {
            return;
        }
        if let (Some(payload), Some(orig)) = (dragged, origin)
            && (was_active_drag || (pos.x - orig.x).hypot(pos.y - orig.y) > 12.0)
            && let Some(target) = self
                .state
                .last_frame
                .spots
                .iter()
                .rev()
                .find(|s| s.drop_target.is_some() && s.rect.contains(pos))
                .and_then(|s| s.drop_target.clone())
        {
            self.handle_drop(payload, &target);
            return;
        }
        let hit = self.state.last_frame.hit_test(pos).cloned();
        if let Some(h) = hit
            && pressed == Some(h.id)
            && !h.is_text_input
            && let Some(act) = h.action
        {
            self.dispatch_action(act, handle);
        }
    }

    fn handle_sync_finished(
        &mut self,
        generation: u64,
        start_rev: u64,
        result: Result<
            (
                Option<Box<notoplus_domain::models::TasksFileSnapshot>>,
                notoplus_sync::SyncReport,
            ),
            String,
        >,
        is_auto: bool,
        handle: &WindowHandle,
    ) {
        self.state.syncing = false;
        let now_ms = Local::now().timestamp_millis();
        self.state.auto_sync.last_gtasks_poll_ms = now_ms;
        self.state.auto_sync.last_focus_sync_ms = now_ms;
        if generation != self.state.vault_generation {
            log::info!("Dropped stale SyncFinished from prior vault generation {generation}");
            return;
        }
        let copy = copy_for(self.state.prefs.locale);
        match result {
            Ok((snap_opt, rep)) => {
                self.state.gtasks_scope_required = false;
                if let Some(snap) = snap_opt {
                    let next_snap = if self.state.dirty_tracker.current_revision() > start_rev {
                        notoplus_sync::reconcile_tasks_sync_data(
                            &self.state.snapshot,
                            Some(&snap),
                            now_ms,
                        )
                        .merged
                    } else {
                        *snap
                    };
                    let focus_changed = self.state.prefs.focus_sessions != next_snap.focus_sessions;
                    let mut resolved_toasts = AppState::collect_newly_resolved_alarm_reminders(
                        &self.state.snapshot,
                        &next_snap,
                    );
                    self.state.snapshot = next_snap;
                    resolved_toasts.extend(self.state.prune_resolved_active_alarms());
                    dismiss_alarm_toasts_bg(resolved_toasts);
                    if focus_changed {
                        self.state
                            .prefs
                            .focus_sessions
                            .clone_from(&self.state.snapshot.focus_sessions);
                        persist_prefs_hlc(&mut self.state);
                    }
                }
                if !is_auto
                    || rep.google_tasks_pulled > 0
                    || rep.google_tasks_pushed > 0
                    || rep.google_tasks_deleted > 0
                {
                    self.state.google_tasks_config =
                        load_google_tasks_sync_config(&self.state.vault_dir).unwrap_or_default();
                }
                let summary = format!(
                    "↓{} ↑{} · GT {}",
                    rep.pulled_tasks, rep.pushed_tasks, rep.google_tasks_pulled
                );
                if !is_auto || rep.has_changes() || self.state.last_sync_report.is_none() {
                    self.state.last_sync_report = Some(rep);
                }
                if !is_auto {
                    self.state.push_toast(copy.sync_now, false);
                }
                if self.state.prefs.notifications.sync_alerts && !is_auto {
                    push_in_app_notification(
                        &mut self.state,
                        None,
                        copy.sync_now.to_string(),
                        summary,
                        NotificationKind::SyncAlert,
                    );
                    persist_prefs_hlc(&mut self.state);
                }
                if !handle.is_visible_or_detached() {
                    notoplus_platform::trim_process_working_set();
                }
            }
            Err(err) => {
                if err.contains("403") || err.to_lowercase().contains("scope") {
                    self.state.gtasks_scope_required = true;
                }
                if !is_auto {
                    self.state.push_toast(err.clone(), true);
                }
                if self.state.prefs.notifications.sync_alerts {
                    push_in_app_notification(
                        &mut self.state,
                        None,
                        copy.sync_now.to_string(),
                        err,
                        NotificationKind::SyncAlert,
                    );
                    persist_prefs_hlc(&mut self.state);
                }
            }
        }
    }

    fn handle_tray_worker_event(&mut self, ev: &WorkerEvent, handle: &WindowHandle) {
        match ev {
            WorkerEvent::TrayToggleShowHide => {
                if handle.is_visible() {
                    handle.hide();
                } else {
                    handle.show_and_focus();
                }
            }
            WorkerEvent::TrayQuickAddTask => {
                handle.show_and_focus();
                if !self.state.quick_add.modal_open {
                    self.dispatch_action(Action::ToggleQuickAddModal, handle);
                }
            }
            WorkerEvent::TrayLaunchWidgetQuickAdd => {
                sync_widget_manifest(&self.state);
                let _ = launch_widget_with_mode(true);
            }
            WorkerEvent::TraySync => self.dispatch_action(Action::SyncNow, handle),
            WorkerEvent::TrayToggleStartup => self.dispatch_action(Action::ToggleStartup, handle),
            WorkerEvent::TrayQuit => {
                self.flush_detail_draft_if_dirty();
                flush_snapshot_blocking(&self.state, self.watcher.as_deref());
                if let Some(bounds) = handle.current_bounds() {
                    self.state.prefs.d2d_window_bounds = Some(bounds);
                    persist_prefs_hlc(&mut self.state);
                }
                self.state.prefs_watcher = None;
                if self.state.prefs.notifications.background_daemon_enabled {
                    let _ = launch_reminder_daemon(Some(&self.state.vault_dir));
                }
                self.state.force_quit = true;
                handle.force_destroy();
            }
            _ => {}
        }
    }

    fn handle_google_connected_event(
        &mut self,
        res: Result<notoplus_auth::PublicGoogleAccount, String>,
        handle: &WindowHandle,
    ) {
        let copy = copy_for(self.state.prefs.locale);
        self.state.connecting_auth = false;
        self.state.oauth_cancel_flag = None;
        match res {
            Ok(acct) => {
                let sub = acct.google_sub.clone();
                let email = acct.email.clone();
                self.state.active_google = Some(acct);
                self.state.account_popover_open = false;
                self.state.gtasks_scope_required = false;
                self.state.push_toast(copy.settings_connected, false);
                if self.state.prefs.cloud_sync_provider
                    == notoplus_domain::models::CloudSyncProvider::GoogleDrive
                {
                    self.activate_cloud_profile_and_sync(
                        notoplus_storage::VaultProfileKey::Google(sub),
                        email,
                        notoplus_domain::models::CloudSyncProvider::GoogleDrive,
                        handle,
                        true,
                    );
                } else {
                    sync_widget_manifest(&self.state);
                }
                if self.state.cloud_onboarding.is_none() {
                    spawn_refresh_google_lists(
                        &self.state,
                        &self.auth_manager,
                        Arc::clone(&self.queue),
                        handle.clone(),
                    );
                }
            }
            Err(err) => self.state.push_toast(err, true),
        }
    }

    fn handle_worker_event(&mut self, ev: WorkerEvent, handle: &WindowHandle) {
        let copy = copy_for(self.state.prefs.locale);
        match ev {
            WorkerEvent::ExternalTasksReloaded {
                generation,
                snapshot,
            } => {
                if generation == self.state.vault_generation
                    && !self.state.syncing
                    && self.state.detail_dirty_since_ms.is_none()
                {
                    let user_content_changed =
                        external_snapshot_has_user_changes(&self.state.snapshot, &snapshot);
                    let mut resolved_toasts = AppState::collect_newly_resolved_alarm_reminders(
                        &self.state.snapshot,
                        &snapshot,
                    );
                    self.state.snapshot = *snapshot;
                    resolved_toasts.extend(self.state.prune_resolved_active_alarms());
                    dismiss_alarm_toasts_bg(resolved_toasts);
                    if user_content_changed {
                        let _ = self.state.dirty_tracker.mark_dirty();
                    }
                }
            }
            WorkerEvent::ExternalPrefsReloaded(p) => {
                reconcile_external_prefs(&mut self.state, *p);
                self.sync_tray_labels();
            }
            WorkerEvent::SyncFinished {
                generation,
                start_rev,
                result,
                is_auto,
            } => {
                self.handle_sync_finished(generation, start_rev, result, is_auto, handle);
            }
            WorkerEvent::GoogleConnected(res) => self.handle_google_connected_event(res, handle),
            WorkerEvent::PCloudConnected(res) => {
                self.state.connecting_auth = false;
                self.state.oauth_cancel_flag = None;
                match res {
                    Ok(meta) => {
                        let uid = meta.uid;
                        let email = meta.email.clone();
                        self.state.pcloud_meta = Some(meta);
                        self.state.account_popover_open = false;
                        self.state.pcloud_redirect_buf.clear();
                        self.state.push_toast(copy.settings_connected, false);
                        if self.state.prefs.cloud_sync_provider
                            == notoplus_domain::models::CloudSyncProvider::PCloud
                        {
                            self.activate_cloud_profile_and_sync(
                                notoplus_storage::VaultProfileKey::PCloud(uid),
                                email,
                                notoplus_domain::models::CloudSyncProvider::PCloud,
                                handle,
                                true,
                            );
                        } else {
                            sync_widget_manifest(&self.state);
                        }
                    }
                    Err(err) => self.state.push_toast(err, true),
                }
            }
            WorkerEvent::GoogleListsRefreshed { generation, result } => {
                if generation != self.state.vault_generation {
                    return;
                }
                match result {
                    Ok(cfg) => self.state.google_tasks_config = cfg,
                    Err(err) => {
                        if err.contains("403") || err.to_lowercase().contains("scope") {
                            self.state.gtasks_scope_required = true;
                        }
                        self.state.push_toast(err, true);
                    }
                }
            }
            WorkerEvent::UpdateChecked(res) => {
                self.state.updater.checking = false;
                match res {
                    Ok((ver, url, notes, rel, msg)) => {
                        self.state.updater.latest_version = ver;
                        self.state.updater.release_url = url;
                        self.state.updater.release_notes = notes;
                        self.state.updater.available_release = rel;
                        self.state.updater.status_message = msg;
                    }
                    Err(err) => self.state.updater.status_message = err,
                }
            }
            WorkerEvent::UpdateInstalled(res) => {
                self.state.updater.downloading = false;
                match res {
                    Ok(tag) => {
                        self.state.updater.restarting = true;
                        self.state.updater.status_message = format!("Installing {tag}...");
                        self.state.force_quit = true;
                        handle.force_destroy();
                    }
                    Err(err) => {
                        self.state.updater.status_message.clone_from(&err);
                        self.state.push_toast(err, true);
                    }
                }
            }
            WorkerEvent::AttachmentDownloaded(res) => match res {
                Ok(path) => {
                    if let Err(err) = open_local_file_in_os(&path) {
                        self.state.push_toast(err.to_string(), true);
                    }
                }
                Err(err) => self.state.push_toast(err, true),
            },
            tray_ev => self.handle_tray_worker_event(&tray_ev, handle),
        }
    }

    fn handle_pointer_move(&mut self, pos: Point, handle: &WindowHandle) -> bool {
        self.state.ui_state.pointer = pos;
        self.state.ui_state.pointer_inside = true;
        if let Some(sel_id) = self.state.ui_state.text_selecting_id {
            self.place_caret_at_point(sel_id, pos, true);
            return true;
        }
        if let Some(orig) = self.state.ui_state.drag_origin
            && !self.state.ui_state.drag_active
            && (pos.x - orig.x).hypot(pos.y - orig.y) > 12.0
        {
            self.state.ui_state.drag_active = true;
        }
        let next_spot = self.state.last_frame.hit_test(pos).cloned();
        let next_hover = next_spot.as_ref().map(|s| s.id);
        let hover_changed = self.state.ui_state.set_hovered_id(next_hover);
        if let Some(spot) = &next_spot
            && let Some(hover_act) = &spot.hover_action
        {
            self.dispatch_action(hover_act.clone(), handle);
        } else if self.state.calendar_hover.is_some() {
            self.state.calendar_hover = None;
        }
        hover_changed || self.state.ui_state.drag_active
    }

    fn handle_wheel(&mut self, pos: Point, delta_y: f32, modifiers: Modifiers) -> bool {
        let target_horiz = modifiers.shift;
        let region = self
            .state
            .last_frame
            .scroll_at_axis(pos, target_horiz)
            .or_else(|| self.state.last_frame.scroll_at_axis(pos, !target_horiz))
            .copied();
        if let Some(reg) = region {
            let cur = self.state.ui_state.scroll_of(reg.id);
            self.state
                .ui_state
                .set_scroll(reg.id, cur - delta_y * 48.0, reg.max_scroll);
            return true;
        }
        false
    }
}

impl AppDelegate for D2dTasksApp {
    fn on_init(&mut self, handle: WindowHandle) {
        *self.handle_slot.lock() = Some(handle.clone());
        self.state.window_is_maximized = handle.is_maximized();
        sync_widget_manifest(&self.state);
        sync_reminder_daemon(&self.state);
        self.watcher =
            start_workspace_watcher(&mut self.state, Arc::clone(&self.queue), handle.clone());
        let (sd, pd) = poll_due_reminders_and_digest(&mut self.state);
        if sd {
            persist_snapshot_bg(&self.state, self.watcher.clone());
        }
        if pd {
            persist_prefs_hlc(&mut self.state);
        }
        maybe_auto_check_updates_on_startup(&mut self.state, Arc::clone(&self.queue), handle);
    }

    fn on_event(&mut self, event: Event, handle: &WindowHandle) -> bool {
        match event {
            Event::PointerMove(pos) => self.handle_pointer_move(pos, handle),
            Event::PointerLeave => {
                self.state.ui_state.pointer_inside = false;
                let _ = self.state.ui_state.set_hovered_id(None);
                true
            }
            Event::PointerDown {
                pos,
                button,
                modifiers,
            } => {
                self.handle_pointer_down(pos, button, modifiers, handle);
                true
            }
            Event::DoubleClick { pos, button, .. } => {
                self.handle_double_click(pos, button, handle);
                true
            }
            Event::PointerUp { pos, button, .. } => {
                self.handle_pointer_up(pos, button, handle);
                true
            }
            Event::Wheel {
                pos,
                delta_y,
                modifiers,
            } => self.handle_wheel(pos, delta_y, modifiers),
            Event::KeyDown { key, modifiers } => self.handle_key_down(key, modifiers, handle),
            Event::CharInput(s) => {
                if let Some(buf) = self.state.active_buffer_mut() {
                    buf.insert_str(&s);
                    self.state.ui_state.caret_blink_visible = true;
                    self.mark_detail_dirty_if_editing();
                    return true;
                }
                false
            }
            Event::ImeComposition { text, cursor_byte } => {
                if let Some(buf) = self.state.active_buffer_mut() {
                    buf.set_composition(&text, cursor_byte);
                    return true;
                }
                false
            }
            Event::ImeCommit(committed) => {
                if let Some(buf) = self.state.active_buffer_mut() {
                    buf.commit_composition(&committed);
                    self.mark_detail_dirty_if_editing();
                    return true;
                }
                false
            }
            Event::ImeEnd => {
                if let Some(buf) = self.state.active_buffer_mut() {
                    buf.cancel_composition();
                    return true;
                }
                false
            }
            Event::WindowActivated(active) => {
                let changed = self.state.window_active != active;
                self.state.window_active = active;
                if active {
                    handle_window_focus_sync(
                        &mut self.state,
                        &self.auth_manager,
                        &self.queue,
                        handle,
                        self.watcher.as_deref(),
                    );
                }
                changed
            }
            Event::FocusLost => {
                self.flush_detail_draft_if_dirty();
                self.state.ui_state.pressed_id = None;
                self.state.ui_state.dragging_payload = None;
                self.state.ui_state.drag_active = false;
                self.state.ui_state.drag_ghost_label = None;
                self.state.ui_state.text_selecting_id = None;
                true
            }
            Event::Resize { width, .. } => {
                self.state.window_is_maximized = handle.is_maximized();
                let is_tablet = width <= 1024.0;
                if is_tablet != self.state.was_tablet_viewport {
                    self.state.was_tablet_viewport = is_tablet;
                    if is_tablet {
                        self.state.tablet_sidebar_open = false;
                    } else if matches!(
                        self.state.task_tab,
                        TaskSubTab::Tomorrow | TaskSubTab::Next7Days
                    ) {
                        self.state.task_tab = TaskSubTab::Today;
                    }
                }
                true
            }
            Event::DpiChanged(_) | Event::ImeStart => true,
        }
    }

    fn on_wake(&mut self, handle: &WindowHandle) -> bool {
        let events: Vec<WorkerEvent> = {
            let mut q = self.queue.lock();
            std::mem::take(&mut *q)
        };
        if events.is_empty() {
            return false;
        }
        for ev in events {
            self.handle_worker_event(ev, handle);
        }
        true
    }

    fn on_tick(&mut self, dt_secs: f32, _handle: &WindowHandle) -> bool {
        let prev_el = self.state.ui_state.hover_elapsed;
        let keep = self.state.ui_state.tick(
            dt_secs,
            self.state.prefs.motion_mode,
            self.state.system_animations,
        );
        // Trigger repaint when tooltip crosses threshold (0.45s or 1.0s)
        let crossed = (prev_el < 0.45 && self.state.ui_state.hover_elapsed >= 0.45)
            || (prev_el < 1.0 && self.state.ui_state.hover_elapsed >= 1.0);
        keep || crossed
    }

    fn on_caret_tick(&mut self, _handle: &WindowHandle) -> bool {
        self.state.window_active && self.state.ui_state.blink_caret()
    }

    fn on_second_tick(&mut self, handle: &WindowHandle) -> bool {
        let mut repaint = false;
        let now_ms = Local::now().timestamp_millis();
        if let Some(dirty_since) = self.state.detail_dirty_since_ms
            && now_ms.saturating_sub(dirty_since) >= DETAIL_AUTOSAVE_DEBOUNCE_MS
        {
            self.flush_detail_draft_if_dirty();
            repaint = true;
        }
        if self.state.pomodoro.running {
            if self.state.pomodoro.is_stopwatch {
                self.state.pomodoro.elapsed_secs =
                    self.state.pomodoro.elapsed_secs.saturating_add(1);
            } else if self.state.pomodoro.remaining_secs > 1 {
                self.state.pomodoro.remaining_secs -= 1;
            } else {
                self.state.pomodoro.remaining_secs = 0;
                self.state.pomodoro.running = false;
                let mins = (self.state.pomodoro.total_secs / 60).max(1);
                if crate::mutators::record_pomodoro_session(&mut self.state, mins) {
                    persist_snapshot_bg(&self.state, self.watcher.clone());
                    persist_prefs_hlc(&mut self.state);
                }
                play_completion_sound(&self.state);
                let msg = match self.state.prefs.locale {
                    LocaleMode::Vi => format!("Hoàn thành phiên Focus ({mins} phút)"),
                    LocaleMode::En => format!("Focus session complete ({mins}m)"),
                };
                self.state.push_toast(msg, false);
            }
            repaint = true;
        }
        poll_auto_sync_tick(
            &mut self.state,
            &self.auth_manager,
            &self.queue,
            handle,
            self.watcher.as_deref(),
        );
        self.reminder_tick_counter = self.reminder_tick_counter.wrapping_add(1);
        if self.reminder_tick_counter.is_multiple_of(15) {
            let today = Local::now().date_naive();
            if self.state.last_auto_spawn_date != Some(today) {
                self.state.last_auto_spawn_date = Some(today);
                if auto_spawn_missed_tasks(&mut self.state.snapshot, now_ms) {
                    persist_snapshot_bg(&self.state, self.watcher.clone());
                    repaint = true;
                }
            }
            let prev_active_alarms = self.state.active_alarms.len();
            let (sd, pd) = poll_due_reminders_and_digest(&mut self.state);
            if sd {
                persist_snapshot_local_only_bg(&self.state, self.watcher.clone());
                repaint = true;
            }
            if pd {
                persist_prefs_hlc(&mut self.state);
                repaint = true;
            }
            if self.state.active_alarms.len() > prev_active_alarms {
                // Immediately check Cloud when a new alarm fires so a completion made seconds
                // earlier on Android silences this Windows alarm without waiting for the next poll.
                poll_auto_sync_tick(
                    &mut self.state,
                    &self.auth_manager,
                    &self.queue,
                    handle,
                    self.watcher.as_deref(),
                );
            }
        }
        repaint
    }

    fn on_system_setting_changed(&mut self, _handle: &WindowHandle) {
        self.state.system_dark = system_prefers_dark();
        self.state.system_animations = system_animations_enabled();
        self.state.system_transparency = notoplus_platform::system_transparency_enabled();
        if self.state.prefs.accent_from_wallpaper {
            self.state.refresh_wallpaper_accent();
        }
    }

    fn on_close_requested(&mut self, handle: &WindowHandle) -> bool {
        self.flush_detail_draft_if_dirty();
        flush_snapshot_blocking(&self.state, self.watcher.as_deref());
        if let Some(bounds) = handle.current_bounds() {
            self.state.prefs.d2d_window_bounds = Some(bounds);
            persist_prefs_hlc(&mut self.state);
        }
        if self.state.force_quit || !self.state.prefs.close_to_tray {
            self.state.prefs_watcher = None;
            if self.state.prefs.notifications.background_daemon_enabled {
                let _ = launch_reminder_daemon(Some(&self.state.vault_dir));
            }
            true
        } else {
            false
        }
    }

    fn backdrop_config(&self) -> (bool, GlassMode, f32) {
        (
            self.state.is_dark(),
            self.state.effective_glass_mode(),
            self.state.prefs.normalized_glass_tint(),
        )
    }

    fn ui_zoom(&self) -> f32 {
        self.state.prefs.normalized_ui_zoom()
    }

    fn render(
        &mut self,
        viewport: Rect,
        measurer: &dyn TextMeasurer,
    ) -> (DrawList, GlassPalette, Option<Rect>, bool) {
        let palette = self.state.palette();
        let mut ui_state = std::mem::take(&mut self.state.ui_state);
        ui_state.begin_frame();
        let mut ui = Ui::<Action>::new(palette, viewport, &mut ui_state, measurer);
        render_app(&mut ui, &self.state);
        // Render hovered tooltip pill (post-dwell) & floating drag ghost at top layer
        if let Some(hid) = ui.state.hovered_id
            && ui.state.hover_elapsed >= 0.45
            && let Some(spot) = ui.out.spots.iter().rev().find(|s| s.id == hid)
            && let Some(tip) = spot.tooltip.clone()
        {
            let anchor = spot.rect;
            notoplus_d2d::widgets::render_tooltip_overlay(&mut ui, &tip, anchor, None);
        }
        if ui.state.drag_active
            && let Some(lbl) = ui.state.drag_ghost_label.clone()
        {
            let ptr = ui.state.pointer;
            notoplus_d2d::widgets::render_drag_ghost(&mut ui, ptr, &lbl);
        }
        let frame = ui.finish();
        self.state.ui_state = ui_state;
        let caret = frame.active_caret_rect;
        let draw = frame.draw.clone();
        self.state.last_frame = frame;
        let needs_anim = self.state.ui_state.needs_animation();
        (draw, palette, caret, needs_anim)
    }

    fn is_caption(&self, pos: Point) -> bool {
        self.state.last_frame.is_caption(pos)
    }

    fn is_maximize_button(&self, pos: Point) -> bool {
        self.state.last_frame.is_maximize_button(pos)
    }

    fn prefers_wallpaper_backdrop(&self) -> bool {
        self.state.uses_wallpaper_backdrop()
    }

    fn cursor_at(&self, pos: Point) -> CursorKind {
        self.state.last_frame.cursor_at(pos)
    }
}

fn configure_smoke_route(state: &mut AppState, view_name: &str) {
    match view_name {
        "inbox" => {
            state.active_section = NavSection::Tasks;
            state.task_tab = TaskSubTab::Inbox;
        }
        "overdue" => {
            state.active_section = NavSection::Tasks;
            state.task_tab = TaskSubTab::Overdue;
        }
        "quickadd" | "quickadd-cal" => {
            state.active_section = NavSection::Tasks;
            state.task_tab = TaskSubTab::Today;
            state.quick_add.modal_open = true;
            state.quick_add.title.set_text("Họp kế hoạch 9h mai #ui !1");
            state.quick_add.show_subtasks_area = true;
            state.quick_add.subtasks = vec![
                crate::modal_state::QuickAddSubtaskDraft {
                    title: "Kiểm tra 4 cột Fern".to_string(),
                    completed: true,
                    children: vec![("Kiểm tra sub-subtask".to_string(), false)],
                },
                crate::modal_state::QuickAddSubtaskDraft {
                    title: "Kiểm tra kính mờ Smooth".to_string(),
                    completed: false,
                    children: Vec::new(),
                },
            ];
            if view_name == "quickadd-cal" {
                state.quick_add.active_sub_popover =
                    Some(crate::state::QuickAddSubPopover::Schedule);
            }
        }
        "projects" | "projects-editor" => {
            state.active_section = NavSection::Projects;
            state.selected_project_id = Some("proj-work".to_string());
            if view_name == "projects-editor" {
                let _ = apply_local_action(state, &Action::OpenNewProjectModal);
            }
        }
        "habits" | "habits-editor" => {
            state.active_section = NavSection::Habits;
            if view_name == "habits-editor" {
                let _ = apply_local_action(state, &Action::OpenNewHabitModal);
            }
        }
        "pomodoro" | "focus" | "focus-tasks" | "focus-stats" => {
            state.active_section = NavSection::Focus;
            state.pomodoro.total_secs = 25 * 60;
            state.pomodoro.remaining_secs = 16 * 60 + 40;
            state.pomodoro.linked_task_id = state.snapshot.tasks.first().map(|t| t.id.clone());
            if view_name == "focus-tasks" {
                state.focus_side_panel = crate::modal_state::FocusSidePanel::Tasks;
            } else if view_name == "focus-stats" {
                state.focus_side_panel = crate::modal_state::FocusSidePanel::Stats;
            }
        }
        "calendar" | "calendar-week" | "calendar-hover" => {
            state.active_section = NavSection::Calendar;
            state.calendar_mode = crate::state::CalendarMode::Week;
            if view_name == "calendar-hover"
                && let Some(first) = state.snapshot.tasks.first()
            {
                state.calendar_hover = Some(crate::modal_state::CalendarHoverState {
                    task_id: first.id.clone(),
                    anchor: Point::new(560.0, 260.0),
                    is_virtual: false,
                });
            }
        }
        "calendar-month" => {
            state.active_section = NavSection::Calendar;
            state.calendar_mode = crate::state::CalendarMode::Month;
        }
        "kanban" => {
            state.active_section = NavSection::Kanban;
            state.global_kanban_mode = GlobalKanbanMode::ByProject;
        }
        "kanban-schedule" => {
            state.active_section = NavSection::Kanban;
            state.global_kanban_mode = GlobalKanbanMode::BySchedule;
        }
        "matrix" => {
            state.active_section = NavSection::Kanban;
            state.global_kanban_mode = GlobalKanbanMode::Eisenhower;
        }
        "gantt" => {
            state.active_section = NavSection::Calendar;
            state.calendar_mode = crate::state::CalendarMode::Gantt;
        }
        other => configure_smoke_overlay_route(state, other),
    }
}

fn configure_smoke_overlay_route(state: &mut AppState, view_name: &str) {
    match view_name {
        "recurring" => {
            state.active_section = NavSection::Recurring;
            if let Some(rec) = state
                .snapshot
                .tasks
                .iter()
                .find(|t| t.repeat_config.is_some())
            {
                state
                    .expanded_recurring_series
                    .insert(rec.series_id.clone().unwrap_or_else(|| rec.id.clone()));
            }
        }
        "tags" | "tags-editor" => {
            state.active_section = NavSection::Tasks;
            state.task_tab = TaskSubTab::TagFilter;
            state.selected_tag_filter = None;
            if view_name == "tags-editor" {
                let first_tag = state
                    .snapshot
                    .tags
                    .first()
                    .map(|t| t.name.clone())
                    .or_else(|| {
                        state
                            .snapshot
                            .tasks
                            .iter()
                            .filter_map(|t| t.tags.as_deref())
                            .flatten()
                            .next()
                            .cloned()
                    })
                    .unwrap_or_else(|| "rust".to_string());
                let _ = apply_local_action(state, &Action::OpenEditTagModal(first_tag));
            }
        }
        "stats" | "stats-line" => {
            state.active_section = NavSection::Statistics;
            if view_name == "stats-line" {
                state.stats_chart_mode = crate::modal_state::StatsChartMode::Line;
            }
        }
        "notifications" => {
            state.active_section = NavSection::Tasks;
            state.notifications_open = true;
        }
        "account" => {
            state.active_section = NavSection::Tasks;
            state.account_popover_open = true;
        }
        "onboarding" => {
            state.active_section = NavSection::Tasks;
            state.cloud_onboarding = Some(crate::modal_state::CloudOnboardingPrompt {
                account_label: "alice@example.com".to_string(),
                provider: notoplus_domain::models::CloudSyncProvider::GoogleDrive,
                target_key: notoplus_storage::VaultProfileKey::Google("sub-demo".to_string()),
                target_vault_dir: PathBuf::from("demo/vaults/google_demo"),
                local_vault_dir: PathBuf::from("demo/vaults/local"),
                local_tasks: 5,
                local_projects: 2,
                local_habits: 2,
                local_focus: 3,
            });
        }
        "toolbar" => {
            state.active_section = NavSection::Tasks;
            state.show_toolbar_popover = true;
            state.toolbar_level2 = Some(crate::modal_state::ToolbarLevel2::FilterBy);
            state.toolbar_filter_level3 = Some(crate::modal_state::ToolbarFilterLevel3::Priority);
        }
        "search" => state.search_modal_open = true,
        "settings" | "settings-appearance" => {
            state.settings_open = true;
            state.settings_category = SettingsCategory::Appearance;
        }
        "settings-general" => {
            state.settings_open = true;
            state.settings_category = SettingsCategory::General;
        }
        "settings-sync" => {
            state.settings_open = true;
            state.settings_category = SettingsCategory::Sync;
        }
        "settings-notifications" => {
            state.settings_open = true;
            state.settings_category = SettingsCategory::Notifications;
        }
        "detail" | "detail-repeat" | "detail-tags" => {
            state.active_section = NavSection::Tasks;
            state.task_tab = TaskSubTab::Today;
            if let Some(first) = state.snapshot.tasks.first().map(|t| t.id.clone()) {
                crate::mutators::select_task(state, &first);
                state.expanded_subtasks.insert(first);
                if view_name == "detail-repeat" {
                    state.detail_popover = Some(crate::state::DetailPopoverKind::Repeat);
                    let _ = apply_local_action(state, &Action::OpenRepeatCustomBuilder);
                } else if view_name == "detail-tags" {
                    state.detail_popover = Some(crate::state::DetailPopoverKind::Tags);
                }
            }
        }
        _ => {
            state.active_section = NavSection::Tasks;
            state.task_tab = TaskSubTab::Today;
        }
    }
}

fn maybe_run_render_smoke() -> Option<anyhow::Result<()>> {
    let args: Vec<String> = std::env::args().collect();
    let idx = args.iter().position(|a| a == "--render-smoke")?;
    let view_name = args.get(idx + 1).map_or("today", String::as_str);
    let out_path = PathBuf::from(args.get(idx + 2).map_or("smoke.png", String::as_str));
    let is_light = args.iter().any(|a| a == "--light");
    let dpi_scale = args
        .iter()
        .position(|a| a == "--dpi")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(1.0);
    let width = args
        .iter()
        .position(|a| a == "--width")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(1360.0);
    let height = args
        .iter()
        .position(|a| a == "--height")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(840.0);

    let mut state = AppState::new_demo(!is_light, LocaleMode::Vi);
    if let Some(g_idx) = args.iter().position(|a| a == "--glass")
        && let Some(g_val) = args.get(g_idx + 1)
    {
        state.prefs.glass_mode = match g_val.as_str() {
            "solid" => GlassMode::Solid,
            "wallpaper" => GlassMode::Wallpaper,
            _ => GlassMode::Live,
        };
    }
    if let Some(t_idx) = args.iter().position(|a| a == "--tint")
        && let Some(t_val) = args.get(t_idx + 1).and_then(|s| s.parse::<f32>().ok())
    {
        state.prefs.glass_tint = t_val.clamp(0.35, 0.95);
    }
    if let Some(h_idx) = args.iter().position(|a| a == "--hover-tl")
        && let Some(h_val) = args.get(h_idx + 1)
    {
        let key = match h_val.as_str() {
            "min" => Some("win-tl-min"),
            "max" => Some("win-tl-max"),
            "close" => Some("win-tl-close"),
            _ => None,
        };
        if let Some(k) = key {
            state.ui_state.hovered_id = Some(widget_id(("titlebar", k)));
        }
    }
    configure_smoke_route(&mut state, view_name);
    let palette = state.palette();
    let vp = Rect::new(0.0, 0.0, width, height);
    Some(
        render_with_dwrite_to_png(palette, vp.w, vp.h, dpi_scale, &out_path, |measurer| {
            let mut ui_state = std::mem::take(&mut state.ui_state);
            let mut ui = Ui::<Action>::new(palette, vp, &mut ui_state, measurer);
            render_app(&mut ui, &state);
            ui.finish().draw
        })
        .map_err(Into::into),
    )
}

fn external_snapshot_has_user_changes(
    prev: &notoplus_domain::models::TasksFileSnapshot,
    next: &notoplus_domain::models::TasksFileSnapshot,
) -> bool {
    if prev.tasks.len() != next.tasks.len()
        || prev.projects.len() != next.projects.len()
        || prev.tags.len() != next.tags.len()
        || prev.sections.len() != next.sections.len()
        || prev.habits.len() != next.habits.len()
        || prev.habit_logs.len() != next.habit_logs.len()
        || prev.focus_sessions.len() != next.focus_sessions.len()
        || serde_json::to_string(&prev.tombstones).ok()
            != serde_json::to_string(&next.tombstones).ok()
    {
        return true;
    }
    let max_task_ts = |s: &notoplus_domain::models::TasksFileSnapshot| {
        s.tasks
            .iter()
            .map(|t| (t.updated_at, t.completed))
            .collect::<Vec<_>>()
    };
    max_task_ts(prev) != max_task_ts(next)
}

fn try_handle_alarm_protocol_cli() -> bool {
    let Some(cmd) = std::env::args()
        .skip(1)
        .find_map(|arg| parse_nototasks_alarm_uri(&arg))
    else {
        return false;
    };
    let Ok(ws) = notoplus_storage::resolve_default_workspace() else {
        return false;
    };
    let Ok(mut snap) = notoplus_storage::load_tasks_snapshot(&ws.tasks_path) else {
        return false;
    };
    let now_ms = Local::now().timestamp_millis();
    let mut to_dismiss: Vec<(String, String)> = Vec::new();
    let changed = match cmd {
        AlarmUriCommand::Complete { task_id } => {
            if let Some(rems) = snap
                .tasks
                .iter()
                .find(|t| t.id == task_id)
                .and_then(|t| t.reminders.as_ref())
            {
                for rem in rems {
                    if rem.is_alarm.unwrap_or(false) || rem.constant.unwrap_or(false) {
                        to_dismiss.push((task_id.clone(), rem.id.clone()));
                    }
                }
            }
            let already_done = snap
                .tasks
                .iter()
                .find(|t| t.id == task_id)
                .is_some_and(|t| t.completed);
            if already_done {
                dismiss_task_alarm_in_snapshot(&mut snap, &task_id, None, now_ms)
            } else {
                toggle_task_completion(&mut snap, &task_id, now_ms).is_ok()
            }
        }
        AlarmUriCommand::Dismiss {
            task_id,
            reminder_id,
        } => {
            if let Some(rid) = &reminder_id {
                to_dismiss.push((task_id.clone(), rid.clone()));
            }
            dismiss_task_alarm_in_snapshot(&mut snap, &task_id, reminder_id.as_deref(), now_ms)
        }
        AlarmUriCommand::Snooze {
            task_id,
            reminder_id,
            minutes,
        } => {
            if let Some(rid) = &reminder_id {
                to_dismiss.push((task_id.clone(), rid.clone()));
            }
            snooze_task_alarm_in_snapshot(
                &mut snap,
                &task_id,
                reminder_id.as_deref(),
                minutes,
                now_ms,
            )
        }
    };
    if changed {
        let _ = notoplus_storage::save_tasks_snapshot(&ws.tasks_path, &snap);
    }
    for (tid, rid) in to_dismiss {
        let _ = dismiss_local_task_alarm_toast(&tid, &rid);
    }
    // If Desktop is already running, its WorkspaceWatcher immediately picks up the disk write,
    // closes any ringing in-app alarm modal, and pushes to Cloud within 4 seconds.
    is_tasks_app_running()
}

fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    install_crash_panic_hook(resolve_data_dir());
    if let Some(smoke_res) = maybe_run_render_smoke() {
        return smoke_res;
    }
    if try_handle_alarm_protocol_cli() {
        return Ok(());
    }
    if acquire_tasks_d2d_single_instance() == SingleInstanceState::ExistingActivated {
        return Ok(());
    }
    if let Ok(exe) = std::env::current_exe() {
        let _ = register_nototasks_protocol_handler(&exe);
    }

    let start_minimized =
        std::env::args().any(|a| a.eq_ignore_ascii_case(TASKS_START_MINIMIZED_FLAG));
    let (state, auth_manager) = load_production_state();
    let bounds = state.prefs.d2d_window_bounds.clone();
    let cfg = WindowConfig {
        title: "NotoTasks".to_string(),
        class_name: "NotoTasksDirect2DWindowClass".to_string(),
        #[expect(
            clippy::cast_possible_truncation,
            reason = "Window bounds in logical pixels fit cleanly in i32"
        )]
        width: bounds
            .as_ref()
            .map_or(1180, |b| (b.width.round() as i32).max(860)),
        #[expect(
            clippy::cast_possible_truncation,
            reason = "Window bounds in logical pixels fit cleanly in i32"
        )]
        height: bounds
            .as_ref()
            .map_or(760, |b| (b.height.round() as i32).max(560)),
        #[expect(clippy::cast_possible_truncation, reason = "Screen X fits in i32")]
        x: bounds.as_ref().map(|b| b.x.round() as i32),
        #[expect(clippy::cast_possible_truncation, reason = "Screen Y fits in i32")]
        y: bounds.as_ref().map(|b| b.y.round() as i32),
        maximized: bounds.as_ref().is_some_and(|b| b.is_maximized),
        start_minimized,
        min_width: None,
        min_height: None,
        tool_window: false,
    };

    let queue: WorkerQueue = Arc::new(Mutex::new(Vec::new()));
    let handle_slot: Arc<Mutex<Option<WindowHandle>>> = Arc::new(Mutex::new(None));
    let tray = DesktopTrayController::new(
        state.prefs.locale,
        state.startup_enabled,
        Arc::clone(&queue),
        Arc::clone(&handle_slot),
    );

    let app = D2dTasksApp {
        state,
        auth_manager,
        queue,
        handle_slot,
        watcher: None,
        tray,
        dwrite_measurer: DWriteCache::create_standalone().ok(),
        reminder_tick_counter: 0,
    };
    run_window(&cfg, app)?;
    Ok(())
}

/// Auto-cancels any open Quick Add or Detail subtask input row when the user clicks
/// elsewhere while its buffer is empty; preserves the input box whenever text is present.
pub(crate) fn dismiss_empty_subtask_inputs(state: &mut AppState, clicked_action: Option<&Action>) {
    let keep_qa_sub = matches!(
        clicked_action,
        Some(
            Action::FocusInput(InputTarget::QuickAddSubtask)
                | Action::QuickAddAddSubtask
                | Action::QuickAddToggleSubtasksArea
                | Action::QuickAddToggleSubtask(_)
                | Action::QuickAddRemoveSubtask(_)
        )
    );
    if state.quick_add.show_subtasks_area
        && !keep_qa_sub
        && state.quick_add.subtask_input.text().trim().is_empty()
    {
        state.quick_add.show_subtasks_area = false;
    }

    let keep_qa_nested = matches!(
        clicked_action,
        Some(
            Action::FocusInput(InputTarget::QuickAddNestedSub)
                | Action::QuickAddAddNestedSub(_)
                | Action::QuickAddStartNestedSub(_)
        )
    );
    if state.quick_add.adding_child_for.is_some()
        && !keep_qa_nested
        && state.quick_add.nested_sub_input.text().trim().is_empty()
    {
        state.quick_add.adding_child_for = None;
    }

    let keep_detail_nested = matches!(
        clicked_action,
        Some(
            Action::FocusInput(InputTarget::DetailNestedSub)
                | Action::CommitAddNestedSubtask
                | Action::StartAddNestedSubtask(_)
        )
    );
    if !keep_detail_nested
        && let Some(draft) = state.detail_draft.as_mut()
        && draft
            .adding_child_for
            .as_ref()
            .is_some_and(|(_, b)| b.text().trim().is_empty())
    {
        draft.adding_child_for = None;
    }
}
