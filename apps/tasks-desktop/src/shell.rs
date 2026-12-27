use crate::shell::chrome::{
    NotificationsFilterTab, TrafficLightBtn, render_fern_icon_rail, render_notifications_popover,
    render_traffic_light_tooltip,
};
use crate::shell::desktop_tray::{DesktopTrayCommand, DesktopTrayController};
use crate::shell::persistence_undo::{SerializedTasksWriter, UndoRedoStack};
use crate::shell::settings_modal::{
    SettingsSyncSubTab, TasksSettingsTab, render_settings_modal_overlay,
};
use crate::shell::sidebar::{NavSection, TaskSubTab, svg_icon};
use crate::shell::sync_actions::tasks_pcloud_data_dir;
use crate::shell::tasks_state::{
    CompletedVisibility, ConfirmModalState, DeleteConfirmState, DetailPopoverKind,
    TABLET_BREAKPOINT_PX, TasksUiState,
};
use crate::theme::px;
use crate::theme::{
    ArkeFont as _, ArkeSurface, FS_SM, NotoPalette, apply_arke_theme, current_ui_zoom,
    palette_for_arke, set_ui_zoom,
};
use crate::views::habits::editor_modal::{
    render_habit_delete_confirm_overlay, render_habit_editor_modal_overlay,
};
use crate::views::tasks::calendar_hover::render_calendar_hover_popover;
use crate::views::tasks::context_menu::{
    render_board_project_menu_overlay, render_global_confirm_modal_overlay,
    render_repeat_edit_scope_overlay, render_task_context_menu_overlay,
    render_task_delete_confirm_overlay,
};
use crate::views::tasks::modals::{
    render_edit_global_tag_modal_overlay, render_edit_project_modal_overlay,
    render_move_tasks_to_project_modal_overlay,
};
use crate::views::tasks::quick_add::{
    render_floating_quick_add_fab, render_rich_quick_add_modal_overlay,
};
use crate::views::tasks::render_tasks_workspace;
use crate::views::tasks::search_modal::render_search_modal_overlay;
use chrono::{Local, NaiveDate, Timelike};
use gpui::{
    App, AppContext as _, Context, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement,
    ParentElement, Render, StatefulInteractiveElement, Styled, Subscription, Window, WindowBounds,
    div,
};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::slider::{SliderEvent, SliderState};
use notoplus_auth::{
    AuthSessionManager, GoogleOAuthClientConfig, PCloudAccountMeta, PublicGoogleAccount,
    has_embedded_pcloud_client_id, load_client_config, load_pcloud_account_meta,
    load_pcloud_client_id,
};
use notoplus_domain::filters::{FilteredTasksView, filter_tasks_for_view};
use notoplus_domain::habits_ops::collect_due_habit_reminders;
use notoplus_domain::i18n::{desktop_strings_for, strings_for};
use notoplus_domain::models::{
    AccentPreset, DarkShade, DesktopPrefs, FocusPresetRecord, FocusSessionRecord, LocaleMode,
    NotificationKind, NotificationSoundKind, PersistedWindowBounds, StoredNotification,
    TasksFileSnapshot, ThemeMode, WidgetViewMode, WindowMaterial,
};
use notoplus_domain::tasks_ops::{
    collect_due_timed_task_fallbacks, compute_daily_digest_counts, mark_due_reminders_triggered,
};
use notoplus_platform::{
    TaskToastPayload, ToastAudioMode, find_tasks_window_handle, hide_window,
    is_reminder_daemon_startup_enabled, is_tasks_startup_enabled, is_window_visible,
    launch_reminder_daemon, launch_widget_with_mode, pick_vault_folder,
    send_local_task_toast_with_alarm, send_local_task_toast_with_audio,
    set_reminder_daemon_startup_enabled, set_tasks_startup_enabled, show_and_focus_window,
    signal_stop_reminder_daemon, system_prefers_dark, toggle_maximize_window,
};
use notoplus_storage::{
    WorkspaceManifestInput, atomic_write_bytes, ensure_vault_structure, load_tasks_snapshot,
    resolve_local_hlc_node_id, save_desktop_prefs_three_way_locked_hlc,
    stamp_changed_desktop_prefs_fields_hlc, write_active_workspace_manifest,
};
use notoplus_sync::{
    AutoSyncRuntimeState, DirtyTracker, GoogleTasksSyncConfig, SyncReport, SyncSingleFlight,
    load_google_tasks_sync_config,
};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub(crate) mod chrome;
pub(crate) mod desktop_tray;
pub(crate) mod habits_actions;
pub(crate) mod persistence_undo;
pub(crate) mod settings_modal;
pub(crate) mod sidebar;
pub(crate) mod sync_actions;
pub(crate) mod tasks_actions;
pub(crate) mod tasks_ops_actions;
pub(crate) mod tasks_state;
pub(crate) mod ui_kit;
pub(crate) mod update_actions;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SandboxMode {
    Production,
    IsolatedDemo,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SyncRunState {
    Idle,
    Syncing,
}

pub(crate) fn init_component_system(cx: &mut App) {
    gpui_component::init(cx);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum StatusTone {
    Info,
    Error,
}

#[derive(Clone)]
pub(crate) struct StatusBanner {
    pub(crate) text: String,
    pub(crate) tone: StatusTone,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Tracks orthogonal top-level Tasks chrome, modal, tray, and OAuth flags"
)]
pub(crate) struct NotoShell {
    pub(crate) is_dark: bool,
    pub(crate) locale: LocaleMode,
    pub(crate) active_section: NavSection,
    pub(crate) task_tab: TaskSubTab,
    pub(crate) viewport_width: f32,
    pub(crate) viewport_height: f32,
    pub(crate) notifications_open: bool,
    pub(crate) notifications_filter_tab: NotificationsFilterTab,
    pub(crate) settings_modal_open: bool,
    pub(crate) settings_tab: TasksSettingsTab,
    pub(crate) settings_sync_subtab: SettingsSyncSubTab,
    pub(crate) settings_draft_snapshot: Option<DesktopPrefs>,
    pub(crate) pending_external_prefs: Option<DesktopPrefs>,
    pub(crate) known_disk_prefs: Box<DesktopPrefs>,
    pub(crate) hlc_node_id: String,
    pub(crate) last_prefs_file_stamp: Arc<parking_lot::Mutex<Option<(std::time::SystemTime, u64)>>>,
    pub(crate) prefs: DesktopPrefs,
    pub(crate) prefs_path: PathBuf,
    pub(crate) vault_dir: PathBuf,
    pub(crate) notifications: Vec<StoredNotification>,
    pub(crate) fired_due_keys: HashSet<String>,
    pub(crate) auth_manager: Arc<AuthSessionManager>,
    pub(crate) active_account: Option<PublicGoogleAccount>,
    pub(crate) client_config: Option<GoogleOAuthClientConfig>,
    pub(crate) pcloud_meta: Option<PCloudAccountMeta>,
    pub(crate) pcloud_client_id_input: Entity<InputState>,
    pub(crate) pcloud_callback_input: Entity<InputState>,
    pub(crate) pcloud_connecting: bool,
    pub(crate) pcloud_cancel_flag: Option<Arc<AtomicBool>>,
    pub(crate) google_connecting: bool,
    pub(crate) oauth_cancel_flag: Option<Arc<AtomicBool>>,
    pub(crate) show_byo_oauth_form: bool,
    pub(crate) oauth_client_id_input: Entity<InputState>,
    pub(crate) oauth_secret_input: Entity<InputState>,
    pub(crate) gtasks_scope_required: bool,
    pub(crate) auto_sync: AutoSyncRuntimeState,
    pub(crate) desktop_tray: Option<DesktopTrayController>,
    pub(crate) tray_force_quit: bool,
    pub(crate) desktop_startup_enabled: bool,
    pub(crate) snapshot: TasksFileSnapshot,
    pub(crate) corrupt_tasks_load_error: Option<String>,
    pub(crate) cached_view: FilteredTasksView,
    pub(crate) status_note: Option<StatusBanner>,
    pub(crate) dirty_tracker: DirtyTracker,
    pub(crate) tasks_writer: SerializedTasksWriter,
    pub(crate) undo_stack: UndoRedoStack,
    pub(crate) single_flight: SyncSingleFlight,
    pub(crate) sync_state: SyncRunState,
    pub(crate) google_tasks_config: GoogleTasksSyncConfig,
    pub(crate) last_sync_report: Option<SyncReport>,
    pub(crate) sandbox_mode: SandboxMode,
    pub(crate) tasks_ui: TasksUiState,
    pub(crate) traffic_hovered: Option<TrafficLightBtn>,
    pub(crate) traffic_tooltip_shown: Option<TrafficLightBtn>,
    traffic_hover_seq: u64,
    pub(crate) ui_zoom_slider: Entity<SliderState>,
    pub(crate) ui_zoom_preview_pct: Option<u32>,
    pub(crate) update_state: update_actions::UpdateUiState,
    pub(crate) update_repo_input: Entity<InputState>,
    focus_handle: FocusHandle,
    subscriptions: Vec<Subscription>,
}

#[must_use]
pub(crate) fn clamp_zoom_pct(val: f32) -> u32 {
    if !val.is_finite() {
        return 100;
    }
    (50_u32..=200_u32)
        .min_by(|&a, &b| {
            let da = (f32::from(u16::try_from(a).unwrap_or(100)) - val).abs();
            let db = (f32::from(u16::try_from(b).unwrap_or(100)) - val).abs();
            da.total_cmp(&db)
        })
        .unwrap_or(100)
}

fn compute_view(
    snapshot: &TasksFileSnapshot,
    task_tab: TaskSubTab,
    selected_date: NaiveDate,
    hide_completed: bool,
    locale: LocaleMode,
) -> FilteredTasksView {
    let widget_strings = strings_for(locale);
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let mode = match task_tab {
        TaskSubTab::Inbox => WidgetViewMode::Inbox,
        TaskSubTab::Overdue => WidgetViewMode::Overdue,
        TaskSubTab::Today
        | TaskSubTab::Tomorrow
        | TaskSubTab::Next7Days
        | TaskSubTab::All
        | TaskSubTab::TagFilter
        | TaskSubTab::Completed
        | TaskSubTab::WontDo
        | TaskSubTab::Trash => WidgetViewMode::Timeline,
    };
    filter_tasks_for_view(
        snapshot,
        mode,
        selected_date,
        None,
        hide_completed,
        today,
        now_ms,
        widget_strings,
    )
}

fn subscribe_core_task_inputs(
    tasks_ui: &TasksUiState,
    window: &mut Window,
    cx: &mut Context<NotoShell>,
) -> Vec<Subscription> {
    vec![
        cx.subscribe_in(
            &tasks_ui.quick_add_input,
            window,
            |this, _, ev, w, c| match ev {
                InputEvent::PressEnter { .. } => {
                    this.submit_rich_quick_add(w, c);
                }
                InputEvent::Change => c.notify(),
                _ => {}
            },
        ),
        cx.subscribe_in(&tasks_ui.new_project_input, window, |this, _, ev, w, c| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                this.create_project_from_input(w, c);
            }
        }),
        cx.subscribe_in(&tasks_ui.new_tag_input, window, |this, _, ev, w, c| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                this.create_tag_from_input(w, c);
            }
        }),
        cx.subscribe_in(
            &tasks_ui.board_filter_input,
            window,
            |this, st, ev, _, c| {
                if matches!(ev, InputEvent::Change) {
                    this.tasks_ui.board_filter_query = st.read(c).value().to_string();
                    c.notify();
                }
            },
        ),
        cx.subscribe_in(&tasks_ui.tag_search_input, window, |this, st, ev, _, c| {
            if matches!(ev, InputEvent::Change) {
                this.tasks_ui.tag_filter_query = st.read(c).value().to_string();
                c.notify();
            }
        }),
        cx.subscribe_in(
            &tasks_ui.detail_subtask_input,
            window,
            |this, _, ev, w, c| {
                if matches!(ev, InputEvent::PressEnter { .. }) {
                    this.add_subtask_to_selected(w, c);
                }
            },
        ),
        cx.subscribe_in(&tasks_ui.new_section_input, window, |this, _, ev, w, c| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                this.submit_new_section_from_input(w, c);
            }
        }),
        cx.subscribe_in(
            &tasks_ui.rename_section_input,
            window,
            |this, _, ev, _, c| {
                if matches!(ev, InputEvent::PressEnter { .. }) {
                    this.submit_rename_section_from_input(c);
                }
            },
        ),
        cx.subscribe_in(
            &tasks_ui.inline_section_task_input,
            window,
            |this, _, ev, w, c| {
                if matches!(ev, InputEvent::PressEnter { .. })
                    && let (Some(pid), Some(sec)) = (
                        this.tasks_ui.selected_project_id.clone(),
                        this.tasks_ui.inline_section_quick_add.clone(),
                    )
                {
                    this.submit_inline_section_task(&pid, sec.into_option(), w, c);
                }
            },
        ),
        cx.subscribe_in(
            &tasks_ui.focus_ui.new_preset_input,
            window,
            |this, _, ev, w, c| {
                if matches!(ev, InputEvent::PressEnter { .. }) {
                    this.add_focus_preset_from_input(w, c);
                }
            },
        ),
        cx.subscribe_in(&tasks_ui.detail_tag_input, window, |this, _, ev, w, c| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                this.add_tag_to_selected(w, c);
            }
        }),
        cx.subscribe_in(&tasks_ui.tag_rename_input, window, |this, _, ev, _, c| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                if this.tasks_ui.edit_tag_modal_open {
                    this.commit_edit_global_tag_modal(c);
                } else {
                    this.commit_inline_tag_rename(c);
                }
            }
        }),
    ]
}

fn build_zoom_slider(
    init_zoom: f32,
    window: &mut Window,
    cx: &mut Context<NotoShell>,
) -> (Entity<SliderState>, Subscription) {
    let init_zoom_pct = clamp_zoom_pct(init_zoom * 100.0);
    let slider = cx.new(|_| {
        SliderState::new()
            .min(50.0)
            .max(200.0)
            .step(5.0)
            .default_value(f32::from(u16::try_from(init_zoom_pct).unwrap_or(100)))
    });
    let sub = cx.subscribe_in(
        &slider,
        window,
        |this, _, ev: &SliderEvent, w, c| match ev {
            SliderEvent::Change(val) => {
                this.ui_zoom_preview_pct = Some(clamp_zoom_pct(val.end()));
                c.notify();
            }
            SliderEvent::Release(val) => {
                this.ui_zoom_preview_pct = None;
                this.set_ui_zoom_pct(clamp_zoom_pct(val.end()), w, c);
            }
        },
    );
    (slider, sub)
}

fn create_auth_inputs(
    saved_pcloud_cid: String,
    strings: &notoplus_domain::i18n::DesktopStrings,
    window: &mut Window,
    cx: &mut Context<NotoShell>,
) -> (
    Entity<InputState>,
    Entity<InputState>,
    Entity<InputState>,
    Entity<InputState>,
) {
    let pcloud_client_id_input = cx.new(|c| {
        let mut st = InputState::new(window, c).placeholder(strings.pcloud_client_id_ph);
        if !saved_pcloud_cid.is_empty() {
            st.set_value(saved_pcloud_cid, window, c);
        }
        st
    });
    let pcloud_callback_input =
        cx.new(|c| InputState::new(window, c).placeholder(strings.pcloud_paste_url_ph));
    let oauth_client_id_input =
        cx.new(|c| InputState::new(window, c).placeholder(strings.oauth_client_id_ph));
    let oauth_secret_input = cx.new(|c| {
        InputState::new(window, c)
            .placeholder(strings.oauth_secret_ph)
            .masked(true)
    });
    (
        pcloud_client_id_input,
        pcloud_callback_input,
        oauth_client_id_input,
        oauth_secret_input,
    )
}

fn create_update_repo_input(
    saved_repo: String,
    window: &mut Window,
    cx: &mut Context<NotoShell>,
) -> Entity<InputState> {
    cx.new(|c| {
        let mut st = InputState::new(window, c).placeholder("hoagio107/NotoTasks");
        st.set_value(saved_repo, window, c);
        st
    })
}

fn load_initial_tasks_snapshot(vault_dir: &std::path::Path) -> (TasksFileSnapshot, Option<String>) {
    match load_tasks_snapshot(&vault_dir.join("task/tasks.json")) {
        Ok(snap) => (snap, None),
        Err(err) => {
            log::error!(
                "Failed loading tasks.json from {}: {err}",
                vault_dir.display()
            );
            (TasksFileSnapshot::default(), Some(err.to_string()))
        }
    }
}

impl NotoShell {
    pub(crate) fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        mut prefs: DesktopPrefs,
        prefs_path: PathBuf,
        vault_dir: &std::path::Path,
        auth_manager: Arc<AuthSessionManager>,
        is_dark: bool,
        locale: LocaleMode,
    ) -> Self {
        let strings = desktop_strings_for(locale);
        let _ = ensure_vault_structure(vault_dir);
        let (snapshot, corrupt_tasks_load_error) = load_initial_tasks_snapshot(vault_dir);
        let gtasks_config = load_google_tasks_sync_config(vault_dir).unwrap_or_default();
        let active_account = auth_manager.load_offline_active_session().ok().flatten();
        let client_config =
            load_client_config(auth_manager.data_dir(), auth_manager.credential_store())
                .ok()
                .flatten();

        let pcloud_dir = tasks_pcloud_data_dir();
        let pcloud_meta = load_pcloud_account_meta(&pcloud_dir);
        let saved_pcloud_cid = if has_embedded_pcloud_client_id() {
            String::new()
        } else {
            load_pcloud_client_id(&pcloud_dir).unwrap_or_default()
        };

        let (
            pcloud_client_id_input,
            pcloud_callback_input,
            oauth_client_id_input,
            oauth_secret_input,
        ) = create_auth_inputs(saved_pcloud_cid, strings, window, cx);

        let mut tasks_ui = TasksUiState::new(window, cx, strings);
        tasks_ui.sync_from_task_view_prefs(&prefs.task_view_prefs);
        let cached_view = compute_view(
            &snapshot,
            TaskSubTab::Today,
            tasks_ui.selected_date,
            tasks_ui.completed_visibility == CompletedVisibility::Hide,
            locale,
        );
        let startup_enabled = is_tasks_startup_enabled();
        let desktop_tray = DesktopTrayController::new(locale, startup_enabled);
        let notifications = prefs.notification_history.clone();
        let now_boot_ms = Local::now().timestamp_millis();
        prefs.prune_fired_due_keys(now_boot_ms);
        let fired_due_keys: HashSet<String> = prefs.fired_due_keys.keys().cloned().collect();

        let (ui_zoom_slider, zoom_sub) = build_zoom_slider(prefs.normalized_ui_zoom(), window, cx);
        let update_repo_input = create_update_repo_input(prefs.update_repo.clone(), window, cx);
        let mut subs = subscribe_core_task_inputs(&tasks_ui, window, cx);
        subs.extend(Self::subscribe_milestone_b_task_inputs(
            window, cx, &tasks_ui,
        ));
        subs.push(zoom_sub);

        let mut shell = Self {
            is_dark,
            locale,
            active_section: NavSection::Tasks,
            task_tab: TaskSubTab::Today,
            viewport_width: 1160.0,
            viewport_height: 760.0,
            notifications_open: false,
            notifications_filter_tab: NotificationsFilterTab::All,
            settings_modal_open: false,
            settings_tab: TasksSettingsTab::General,
            settings_sync_subtab: SettingsSyncSubTab::PCloud,
            settings_draft_snapshot: None,
            pending_external_prefs: None,
            known_disk_prefs: Box::new(prefs.clone()),
            hlc_node_id: resolve_local_hlc_node_id(&prefs_path),
            last_prefs_file_stamp: Arc::new(parking_lot::Mutex::new(
                tasks_actions::read_file_stamp(&prefs_path),
            )),
            prefs,
            prefs_path,
            vault_dir: vault_dir.to_path_buf(),
            notifications,
            fired_due_keys,
            auth_manager,
            active_account,
            client_config,
            pcloud_meta,
            pcloud_client_id_input,
            pcloud_callback_input,
            pcloud_connecting: false,
            pcloud_cancel_flag: None,
            google_connecting: false,
            oauth_cancel_flag: None,
            show_byo_oauth_form: false,
            oauth_client_id_input,
            oauth_secret_input,
            gtasks_scope_required: false,
            auto_sync: AutoSyncRuntimeState::default(),
            desktop_tray,
            tray_force_quit: false,
            desktop_startup_enabled: startup_enabled,
            snapshot,
            status_note: corrupt_tasks_load_error.as_ref().map(|e| StatusBanner {
                text: format!("Read-only protection (tasks.json load error): {e}"),
                tone: StatusTone::Error,
            }),
            corrupt_tasks_load_error,
            cached_view,
            dirty_tracker: DirtyTracker::new(),
            tasks_writer: SerializedTasksWriter::default(),
            undo_stack: UndoRedoStack::default(),
            single_flight: SyncSingleFlight::new(),
            sync_state: SyncRunState::Idle,
            google_tasks_config: gtasks_config,
            last_sync_report: None,
            sandbox_mode: SandboxMode::Production,
            tasks_ui,
            traffic_hovered: None,
            traffic_tooltip_shown: None,
            traffic_hover_seq: 0,
            ui_zoom_slider,
            ui_zoom_preview_pct: None,
            update_state: update_actions::UpdateUiState::Idle,
            update_repo_input,
            focus_handle: cx.focus_handle(),
            subscriptions: subs,
        };

        shell.initialize_runtime(vault_dir, window, cx);
        shell
    }

    fn initialize_runtime(
        &mut self,
        vault_dir: &std::path::Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.refresh_view_cache();
        self.wire_window_events(window, cx);
        window.focus(&self.focus_handle, cx);
        self.sync_widget_manifest_now();
        if self.corrupt_tasks_load_error.is_none() {
            self.run_auto_spawn_if_needed(cx);
        }
        self.start_tasks_file_watcher(vault_dir, cx);
        self.start_prefs_file_watcher(window, cx);
        self.sync_reminder_daemon_on_startup(cx);
        self.maybe_auto_check_updates_on_startup(cx);
        Self::start_background_schedulers(window, cx);
    }

    pub(crate) fn set_status_info(&mut self, text: impl Into<String>) {
        self.status_note = Some(StatusBanner {
            text: text.into(),
            tone: StatusTone::Info,
        });
    }

    pub(crate) fn set_status_error(&mut self, text: impl Into<String>) {
        self.status_note = Some(StatusBanner {
            text: text.into(),
            tone: StatusTone::Error,
        });
    }

    pub(crate) fn clear_status(&mut self) {
        self.status_note = None;
    }

    pub(crate) fn sync_widget_manifest_now(&self) {
        let (acc_id, acc_name) = self.active_account.as_ref().map_or_else(
            || ("local".to_string(), "NotoTasks".to_string()),
            |a| (a.google_sub.clone(), a.name.clone()),
        );
        let theme = if self.is_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        let widget_root =
            (self.sandbox_mode == SandboxMode::IsolatedDemo).then(|| self.auth_manager.data_dir());
        let _ = write_active_workspace_manifest(&WorkspaceManifestInput {
            widget_root,
            account_id: &acc_id,
            account_name: &acc_name,
            vault_dir: &self.vault_dir,
            theme,
            locale: self.locale,
            now_ms: Local::now().timestamp_millis(),
        });
    }

    fn capture_window_bounds(&mut self, window: &Window) {
        let (bounds, is_maximized) = match window.window_bounds() {
            WindowBounds::Windowed(b) => (b, false),
            WindowBounds::Maximized(b) | WindowBounds::Fullscreen(b) => (b, true),
        };
        let width = f32::from(bounds.size.width).max(820.0);
        let height = f32::from(bounds.size.height).max(560.0);
        self.prefs.window_bounds = Some(PersistedWindowBounds {
            x: f32::from(bounds.origin.x),
            y: f32::from(bounds.origin.y),
            width,
            height,
            is_maximized,
        });
    }

    fn persist_prefs_blocking(&mut self) {
        if let Some(watcher) = &self.tasks_ui.prefs_watcher {
            watcher.mark_self_write();
        }
        let now_ms = Local::now().timestamp_millis();
        let mut prefs = self.prefs.clone();
        prefs.notification_history = self.notifications.iter().take(50).cloned().collect();
        stamp_changed_desktop_prefs_fields_hlc(
            &self.known_disk_prefs,
            &mut prefs,
            now_ms,
            &self.hlc_node_id,
        );
        if let Ok(saved) = save_desktop_prefs_three_way_locked_hlc(
            &self.prefs_path,
            &self.known_disk_prefs,
            &prefs,
            now_ms,
            &self.hlc_node_id,
        ) {
            (*self.known_disk_prefs).clone_from(&saved);
            self.prefs.focus_sessions = saved.focus_sessions;
            self.prefs.field_updated_at = saved.field_updated_at;
            let stamp = tasks_actions::read_file_stamp(&self.prefs_path);
            *self.last_prefs_file_stamp.lock() = stamp;
        }
        if let Some(watcher) = &self.tasks_ui.prefs_watcher {
            watcher.mark_self_write();
        }
    }

    fn perform_close_or_hide_to_tray(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        self.flush_detail_auto_save_blocking(cx);
        self.capture_window_bounds(window);
        self.persist_prefs_blocking();
        if self.prefs.close_to_tray
            && !self.tray_force_quit
            && let Some(hwnd) = find_tasks_window_handle()
        {
            hide_window(hwnd);
            return false;
        }
        if self.prefs.notifications.background_daemon_enabled
            && let Err(err) = launch_reminder_daemon(None)
        {
            log::debug!("Background reminder daemon launch skipped on exit: {err}");
        }
        true
    }

    pub(crate) fn clear_traffic_hover(&mut self, cx: &mut Context<Self>) {
        self.traffic_hover_seq = self.traffic_hover_seq.wrapping_add(1);
        self.traffic_hovered = None;
        self.traffic_tooltip_shown = None;
        cx.notify();
    }

    pub(crate) fn set_traffic_light_hover(
        &mut self,
        btn: TrafficLightBtn,
        hovered: bool,
        cx: &mut Context<Self>,
    ) {
        if hovered {
            if self.traffic_hovered == Some(btn) {
                return;
            }
            self.traffic_hover_seq = self.traffic_hover_seq.wrapping_add(1);
            let seq = self.traffic_hover_seq;
            self.traffic_hovered = Some(btn);
            self.traffic_tooltip_shown = None;
            cx.notify();
            cx.spawn(async move |weak, async_cx| {
                async_cx
                    .background_executor()
                    .timer(std::time::Duration::from_secs(1))
                    .await;
                let _ = weak.update(async_cx, |this, inner_cx| {
                    if this.traffic_hover_seq == seq && this.traffic_hovered == Some(btn) {
                        this.traffic_tooltip_shown = Some(btn);
                        inner_cx.notify();
                    }
                });
            })
            .detach();
        } else if self.traffic_hovered == Some(btn) {
            self.clear_traffic_hover(cx);
        }
    }

    pub(crate) fn handle_traffic_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_traffic_hover(cx);
        if self.perform_close_or_hide_to_tray(window, cx) {
            window.remove_window();
        }
    }

    pub(crate) fn handle_traffic_minimize(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_traffic_hover(cx);
        window.minimize_window();
    }

    pub(crate) fn handle_traffic_maximize(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_traffic_hover(cx);
        if let Some(hwnd) = find_tasks_window_handle() {
            toggle_maximize_window(hwnd);
        } else {
            window.zoom_window();
        }
    }

    fn wire_window_events(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let entity = cx.entity().downgrade();
        window.on_window_should_close(cx, move |win, app_cx| {
            entity
                .update(app_cx, |shell, inner_cx| {
                    shell.perform_close_or_hide_to_tray(win, inner_cx)
                })
                .unwrap_or(true)
        });
        self.subscriptions.push(
            cx.observe_window_activation(window, |_this, _win, inner_cx| {
                Self::handle_window_focus_sync(inner_cx);
            }),
        );
    }

    fn start_background_schedulers(window: &mut Window, cx: &mut Context<Self>) {
        let entity = cx.entity().downgrade();
        window
            .spawn(cx, async move |async_cx| {
                let mut tick_count: u64 = 0;
                loop {
                    async_cx
                        .background_executor()
                        .timer(std::time::Duration::from_millis(250))
                        .await;
                    tick_count = tick_count.wrapping_add(1);
                    let keep_alive = entity.update(async_cx, |shell, inner_cx| {
                        shell.drain_tray_commands(inner_cx);
                        if tick_count.is_multiple_of(4) {
                            shell.poll_auto_sync_tick(inner_cx);
                            shell.tick_focus_timer(inner_cx);
                        }
                        if tick_count == 1 || tick_count.is_multiple_of(60) {
                            shell.run_auto_spawn_if_needed(inner_cx);
                            shell.poll_due_reminders_and_digest(inner_cx);
                        }
                    });
                    if keep_alive.is_err() {
                        break;
                    }
                }
            })
            .detach();
    }

    fn drain_tray_commands(&mut self, cx: &mut Context<Self>) {
        let Some(cmds) = self
            .desktop_tray
            .as_ref()
            .map(DesktopTrayController::drain_commands)
        else {
            return;
        };
        for cmd in cmds {
            match cmd {
                DesktopTrayCommand::ToggleShowHide => {
                    if let Some(hwnd) = find_tasks_window_handle() {
                        if is_window_visible(hwnd) {
                            hide_window(hwnd);
                        } else {
                            show_and_focus_window(hwnd);
                        }
                    }
                }
                DesktopTrayCommand::QuickAddTask => {
                    if let Some(hwnd) = find_tasks_window_handle() {
                        show_and_focus_window(hwnd);
                    }
                    self.tasks_ui.quick_add_rich.modal_open = true;
                    cx.notify();
                }
                DesktopTrayCommand::LaunchWidgetQuickAdd => {
                    let _ = launch_widget_with_mode(true);
                }
                DesktopTrayCommand::SyncNow => {
                    self.trigger_manual_sync(cx);
                }
                DesktopTrayCommand::ToggleStartup => {
                    self.toggle_startup(cx);
                }
                DesktopTrayCommand::Quit => {
                    self.tray_force_quit = true;
                    cx.quit();
                }
            }
        }
    }

    fn poll_due_reminders_and_digest(&mut self, cx: &mut Context<Self>) {
        let now_local = Local::now();
        let now_ms = now_local.timestamp_millis();
        let now_minutes = u16::try_from(now_local.hour() * 60 + now_local.minute()).unwrap_or(0);
        let dnd_active = self.prefs.notifications.is_within_dnd(now_minutes);
        let audio = self.toast_audio_mode();

        self.poll_task_reminders(now_ms, dnd_active, audio, cx);
        self.poll_habit_reminders(now_local, now_ms, dnd_active, audio, cx);
        self.poll_daily_digest(now_local, now_ms, dnd_active, audio, cx);
    }

    fn poll_habit_reminders(
        &mut self,
        now_local: chrono::DateTime<Local>,
        now_ms: i64,
        dnd_active: bool,
        audio: ToastAudioMode,
        cx: &mut Context<Self>,
    ) {
        if !self.prefs.notifications.task_reminders {
            return;
        }
        let alerts = collect_due_habit_reminders(&self.snapshot, now_local, &self.fired_due_keys);
        let mut fired_any = false;
        let attr = desktop_strings_for(self.locale).habits_title.to_string();
        for item in alerts {
            self.fired_due_keys.insert(item.alert_key.clone());
            self.prefs
                .fired_due_keys
                .insert(item.alert_key.clone(), now_ms);
            fired_any = true;
            let detail = format!("{} • {attr}", item.time_label);
            self.push_notification_entry(
                StoredNotification {
                    id: format!("hab-{}-{now_ms}", item.habit_id),
                    task_id: None,
                    title: item.title.clone(),
                    detail: detail.clone(),
                    created_at_ms: now_ms,
                    unread: true,
                    kind: NotificationKind::TaskReminder,
                },
                cx,
            );
            let should_dispatch =
                item.is_alarm || (self.prefs.notifications.desktop_push && !dnd_active);
            if should_dispatch {
                let payload = TaskToastPayload {
                    title: item.title,
                    body: detail,
                    attribution: attr.clone(),
                };
                let is_alarm = item.is_alarm;
                let effective_audio = if is_alarm {
                    ToastAudioMode::Chime
                } else {
                    audio
                };
                cx.background_executor()
                    .spawn(async move {
                        if let Err(err) =
                            send_local_task_toast_with_alarm(&payload, effective_audio, is_alarm)
                        {
                            log::warn!("Failed dispatching habit reminder toast: {err}");
                        }
                    })
                    .detach();
            }
        }
        if fired_any {
            self.prefs.prune_fired_due_keys(now_ms);
            self.persist_prefs_async(cx);
        }
    }

    fn poll_task_reminders(
        &mut self,
        now_ms: i64,
        dnd_active: bool,
        audio: ToastAudioMode,
        cx: &mut Context<Self>,
    ) {
        if !self.prefs.notifications.task_reminders {
            return;
        }
        let fired = mark_due_reminders_triggered(&mut self.snapshot, now_ms);
        if !fired.is_empty() {
            self.persist_snapshot_change(cx);
            for item in fired {
                let body = format!("{} • {}", item.time_label, item.project_label);
                self.push_notification_entry(
                    StoredNotification {
                        id: format!("rem-{}-{}-{now_ms}", item.task_id, item.reminder_id),
                        task_id: Some(item.task_id),
                        title: item.title.clone(),
                        detail: body.clone(),
                        created_at_ms: now_ms,
                        unread: true,
                        kind: NotificationKind::TaskReminder,
                    },
                    cx,
                );
                let should_dispatch =
                    item.is_alarm || (self.prefs.notifications.desktop_push && !dnd_active);
                if should_dispatch {
                    let payload = TaskToastPayload {
                        title: item.title,
                        body,
                        attribution: item.project_label,
                    };
                    let is_alarm = item.is_alarm;
                    let effective_audio = if is_alarm {
                        ToastAudioMode::Chime
                    } else {
                        audio
                    };
                    cx.background_executor()
                        .spawn(async move {
                            if let Err(err) = send_local_task_toast_with_alarm(
                                &payload,
                                effective_audio,
                                is_alarm,
                            ) {
                                log::warn!("Failed dispatching task reminder toast: {err}");
                            }
                        })
                        .detach();
                }
            }
        }

        let fallbacks =
            collect_due_timed_task_fallbacks(&self.snapshot, now_ms, &self.fired_due_keys);
        let mut fired_any_fallback = false;
        for fb in fallbacks {
            self.fired_due_keys.insert(fb.reminder_id.clone());
            self.prefs
                .fired_due_keys
                .insert(fb.reminder_id.clone(), now_ms);
            fired_any_fallback = true;
            if self.prefs.notifications.desktop_push && !dnd_active {
                let payload = TaskToastPayload {
                    title: fb.title.clone(),
                    body: fb.time_label.clone(),
                    attribution: fb.project_label.clone(),
                };
                cx.background_executor()
                    .spawn(async move {
                        if let Err(err) = send_local_task_toast_with_audio(&payload, audio) {
                            log::warn!("Failed dispatching due task toast: {err}");
                        }
                    })
                    .detach();
            }
            self.push_notification_entry(
                StoredNotification {
                    id: format!("due-{}-{}-{now_ms}", fb.task_id, fb.reminder_id),
                    task_id: Some(fb.task_id),
                    title: fb.title,
                    detail: fb.time_label,
                    created_at_ms: now_ms,
                    unread: true,
                    kind: NotificationKind::TaskDue,
                },
                cx,
            );
        }
        if fired_any_fallback {
            self.prefs.prune_fired_due_keys(now_ms);
            self.persist_prefs_async(cx);
        }
    }

    fn poll_daily_digest(
        &mut self,
        now_local: chrono::DateTime<Local>,
        now_ms: i64,
        dnd_active: bool,
        audio: ToastAudioMode,
        cx: &mut Context<Self>,
    ) {
        let today = now_local.date_naive();
        let today_ymd = today.format("%Y-%m-%d").to_string();
        if self.prefs.notifications.daily_digest
            && now_local.hour() >= 8
            && self.prefs.last_daily_digest_date.as_deref() != Some(today_ymd.as_str())
        {
            self.prefs.last_daily_digest_date = Some(today_ymd);
            let (today_cnt, overdue_cnt) = compute_daily_digest_counts(&self.snapshot, today);
            if today_cnt > 0 || overdue_cnt > 0 {
                let strings = desktop_strings_for(self.locale);
                let title = strings.notif_daily_digest_title.to_string();
                let detail = match self.locale {
                    LocaleMode::Vi => format!("{today_cnt} việc hôm nay • {overdue_cnt} quá hạn"),
                    LocaleMode::En => format!("{today_cnt} due today • {overdue_cnt} overdue"),
                };
                if self.prefs.notifications.desktop_push && !dnd_active {
                    let payload = TaskToastPayload {
                        title: title.clone(),
                        body: detail.clone(),
                        attribution: strings.tasks_app_title.to_string(),
                    };
                    cx.background_executor()
                        .spawn(async move {
                            if let Err(err) = send_local_task_toast_with_audio(&payload, audio) {
                                log::warn!("Failed dispatching daily digest toast: {err}");
                            }
                        })
                        .detach();
                }
                self.push_notification_entry(
                    StoredNotification {
                        id: format!("digest-{now_ms}"),
                        task_id: None,
                        title,
                        detail,
                        created_at_ms: now_ms,
                        unread: true,
                        kind: NotificationKind::DailyDigest,
                    },
                    cx,
                );
            }
            self.persist_prefs_async(cx);
        }
    }

    pub(crate) fn active_vault_path(&self) -> PathBuf {
        self.vault_dir.clone()
    }

    pub(crate) fn refresh_view_cache(&mut self) {
        self.cached_view = compute_view(
            &self.snapshot,
            self.task_tab,
            self.tasks_ui.selected_date,
            self.tasks_ui.completed_visibility == CompletedVisibility::Hide,
            self.locale,
        );
        self.tasks_ui.derived_cache = crate::shell::tasks_state::TasksDerivedCache::compute(
            &self.snapshot,
            self.tasks_ui.stats_range,
        );
    }

    pub(crate) fn persist_prefs_async(&self, cx: &mut Context<Self>) {
        if let Some(watcher) = &self.tasks_ui.prefs_watcher {
            watcher.mark_self_write();
        }
        let now_ms = Local::now().timestamp_millis();
        let mut prefs = self.prefs.clone();
        prefs.notification_history = self.notifications.iter().take(50).cloned().collect();
        let path = self.prefs_path.clone();
        let base = (*self.known_disk_prefs).clone();
        let node_id = self.hlc_node_id.clone();
        stamp_changed_desktop_prefs_fields_hlc(&base, &mut prefs, now_ms, &node_id);
        let watcher = self.tasks_ui.prefs_watcher.clone();
        let stamp_slot = Arc::clone(&self.last_prefs_file_stamp);
        cx.spawn(async move |this, async_cx| {
            let outcome = async_cx
                .background_executor()
                .spawn(async move {
                    if let Some(w) = &watcher {
                        w.mark_self_write();
                    }
                    let res = save_desktop_prefs_three_way_locked_hlc(
                        &path, &base, &prefs, now_ms, &node_id,
                    );
                    let has_external_ui_diff = res.as_ref().is_ok_and(|saved| {
                        tasks_actions::has_appearance_or_locale_diff(&prefs, saved)
                    });
                    *stamp_slot.lock() = if has_external_ui_diff {
                        None
                    } else {
                        tasks_actions::read_file_stamp(&path)
                    };
                    if let Some(w) = &watcher {
                        w.mark_self_write();
                    }
                    (res, base)
                })
                .await;
            let (Ok(saved), pre_save_base) = outcome else {
                return;
            };
            let _ = this.update(async_cx, |shell, inner_cx| {
                (*shell.known_disk_prefs).clone_from(&saved);
                shell
                    .prefs
                    .field_updated_at
                    .clone_from(&saved.field_updated_at);
                let pre_ids: HashSet<&str> = pre_save_base
                    .focus_sessions
                    .iter()
                    .map(|s| s.id.as_str())
                    .collect();
                let mut merged_external = false;
                for rec in saved.focus_sessions {
                    if !pre_ids.contains(rec.id.as_str())
                        && !shell
                            .prefs
                            .focus_sessions
                            .iter()
                            .any(|existing| existing.id == rec.id)
                    {
                        shell.prefs.focus_sessions.push(rec);
                        merged_external = true;
                    }
                }
                if merged_external {
                    shell.prefs.focus_sessions.sort_by(|a, b| {
                        (a.started_at_ms, a.ended_at_ms, &a.id).cmp(&(
                            b.started_at_ms,
                            b.ended_at_ms,
                            &b.id,
                        ))
                    });
                    inner_cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn push_notification_entry(
        &mut self,
        item: StoredNotification,
        cx: &mut Context<Self>,
    ) {
        self.notifications.insert(0, item);
        self.notifications.truncate(50);
        self.persist_prefs_async(cx);
        cx.notify();
    }

    pub(crate) fn mark_notification_read(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(n) = self.notifications.iter_mut().find(|n| n.id == id) {
            n.unread = false;
        }
        self.persist_prefs_async(cx);
        cx.notify();
    }

    pub(crate) fn mark_all_notifications_read(&mut self, cx: &mut Context<Self>) {
        for n in &mut self.notifications {
            n.unread = false;
        }
        self.persist_prefs_async(cx);
        cx.notify();
    }

    pub(crate) fn clear_all_notifications(&mut self, cx: &mut Context<Self>) {
        self.notifications.clear();
        self.persist_prefs_async(cx);
        cx.notify();
    }

    pub(crate) fn toast_audio_mode(&self) -> ToastAudioMode {
        if !self.prefs.notifications.sound_enabled {
            return ToastAudioMode::Silent;
        }
        match self.prefs.notifications.sound_kind {
            NotificationSoundKind::Chime => ToastAudioMode::Chime,
            NotificationSoundKind::Pop => ToastAudioMode::Pop,
            NotificationSoundKind::Subtle => ToastAudioMode::Subtle,
        }
    }

    fn sync_reminder_daemon_on_startup(&self, cx: &mut Context<Self>) {
        if !self.prefs.notifications.background_daemon_enabled {
            return;
        }
        cx.background_executor()
            .spawn(async move {
                if !is_reminder_daemon_startup_enabled()
                    && let Err(err) = set_reminder_daemon_startup_enabled(true)
                {
                    log::debug!("Background reminder daemon startup registration skipped: {err}");
                }
                if let Err(err) = launch_reminder_daemon(None) {
                    log::debug!("Background reminder daemon auto-launch skipped: {err}");
                }
            })
            .detach();
    }

    pub(crate) fn toggle_background_reminder_daemon(&mut self, cx: &mut Context<Self>) {
        let next = !self.prefs.notifications.background_daemon_enabled;
        self.prefs.notifications.background_daemon_enabled = next;
        self.persist_prefs_async(cx);
        cx.spawn(async move |this, async_cx| {
            let res = async_cx
                .background_executor()
                .spawn(async move {
                    if next {
                        set_reminder_daemon_startup_enabled(true)?;
                        launch_reminder_daemon(None)
                    } else {
                        signal_stop_reminder_daemon();
                        set_reminder_daemon_startup_enabled(false)
                    }
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                if let Err(err) = res {
                    log::warn!("Failed toggling background reminder daemon: {err}");
                    let prefix = match shell.locale {
                        LocaleMode::Vi => "Không thể cập nhật tiến trình báo thức ngầm",
                        LocaleMode::En => "Failed to update background alarm service",
                    };
                    shell.set_status_error(format!("{prefix}: {err}"));
                }
                inner_cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn send_test_notification(&mut self, cx: &mut Context<Self>) {
        let strings = desktop_strings_for(self.locale);
        let now_ms = Local::now().timestamp_millis();
        let title = strings.tasks_app_title.to_string();
        let body = strings.detail_toast_sent_note.to_string();
        let payload = TaskToastPayload {
            title: title.clone(),
            body: body.clone(),
            attribution: title.clone(),
        };
        let audio = self.toast_audio_mode();
        cx.spawn(async move |this, async_cx| {
            let res = async_cx
                .background_executor()
                .spawn(async move { send_local_task_toast_with_audio(&payload, audio) })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                match res {
                    Ok(()) => {
                        shell.push_notification_entry(
                            StoredNotification {
                                id: format!("test-{now_ms}"),
                                task_id: None,
                                title,
                                detail: body.clone(),
                                created_at_ms: now_ms,
                                unread: true,
                                kind: NotificationKind::TaskReminder,
                            },
                            inner_cx,
                        );
                        shell.set_status_info(body);
                    }
                    Err(err) => {
                        log::warn!("Failed dispatching test toast: {err}");
                        let prefix = match shell.locale {
                            LocaleMode::Vi => "Không gửi được thông báo Windows",
                            LocaleMode::En => "Failed to dispatch Windows notification",
                        };
                        shell.set_status_error(format!("{prefix}: {err}"));
                    }
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    #[must_use]
    pub(crate) fn active_arke_surface(&self) -> ArkeSurface {
        ArkeSurface::resolve(
            self.prefs.theme_mode,
            self.prefs.dark_shade,
            system_prefers_dark(),
        )
    }

    #[must_use]
    pub(crate) fn current_palette(&self) -> NotoPalette {
        palette_for_arke(
            self.active_arke_surface(),
            self.prefs.accent_color,
            self.prefs.window_material,
        )
    }

    pub(crate) fn apply_active_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        set_ui_zoom(self.prefs.normalized_ui_zoom());
        let surface = self.active_arke_surface();
        self.is_dark = surface.is_dark();
        apply_arke_theme(
            surface,
            self.prefs.accent_color,
            self.prefs.window_material,
            Some(window),
            cx,
        );
        self.sync_widget_manifest_now();
    }

    pub(crate) fn set_ui_zoom_pct(
        &mut self,
        pct: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let clamped = pct.clamp(50, 200);
        let pct_f32 = f32::from(u16::try_from(clamped).unwrap_or(100));
        self.prefs.ui_zoom = set_ui_zoom(pct_f32 / 100.0);
        self.ui_zoom_preview_pct = None;
        let slider = self.ui_zoom_slider.clone();
        slider.update(cx, |st, c| st.set_value(pct_f32, window, c));
        self.apply_active_theme(window, cx);
        self.sync_viewport_bounds(window);
        self.persist_prefs_async(cx);
        cx.notify();
    }

    pub(crate) fn step_ui_zoom(
        &mut self,
        delta_pct: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cur =
            i32::try_from(clamp_zoom_pct(self.prefs.normalized_ui_zoom() * 100.0)).unwrap_or(100);
        let next = u32::try_from((cur + delta_pct).clamp(50, 200)).unwrap_or(100);
        self.set_ui_zoom_pct(next, window, cx);
    }

    pub(crate) fn set_theme_mode(
        &mut self,
        mode: ThemeMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prefs.theme_mode = mode;
        self.prefs.follow_system_theme = mode == ThemeMode::System;
        self.apply_active_theme(window, cx);
        self.persist_prefs_async(cx);
        cx.notify();
    }

    pub(crate) fn set_dark_shade(
        &mut self,
        shade: DarkShade,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prefs.dark_shade = shade;
        self.apply_active_theme(window, cx);
        self.persist_prefs_async(cx);
        cx.notify();
    }

    pub(crate) fn set_accent_color(
        &mut self,
        accent: AccentPreset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prefs.accent_color = accent;
        self.apply_active_theme(window, cx);
        self.persist_prefs_async(cx);
        cx.notify();
    }

    pub(crate) fn set_window_material(
        &mut self,
        material: WindowMaterial,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prefs.window_material = material;
        self.apply_active_theme(window, cx);
        self.persist_prefs_async(cx);
        cx.notify();
    }

    pub(crate) fn start_focus_session(
        &mut self,
        label: String,
        task_id: Option<String>,
        target_seconds: u32,
        cx: &mut Context<Self>,
    ) {
        let now_ms = Local::now().timestamp_millis();
        let fu = &mut self.tasks_ui.focus_ui;
        fu.active_label = label;
        fu.active_task_id = task_id;
        fu.target_seconds = target_seconds.max(60);
        fu.elapsed_seconds = 0;
        fu.started_at_ms = Some(now_ms);
        fu.is_running = true;
        fu.side_panel = crate::shell::tasks_state::FocusSidePanel::None;
        fu.duration_picker_open = false;
        cx.notify();
    }

    pub(crate) fn reset_focus_timer(&mut self, cx: &mut Context<Self>) {
        let fu = &mut self.tasks_ui.focus_ui;
        fu.is_running = false;
        fu.elapsed_seconds = 0;
        fu.started_at_ms = None;
        cx.notify();
    }

    pub(crate) fn set_focus_target_minutes(&mut self, mins: u32, cx: &mut Context<Self>) {
        let fu = &mut self.tasks_ui.focus_ui;
        fu.target_seconds = mins.clamp(1, 180) * 60;
        fu.elapsed_seconds = 0;
        fu.is_running = false;
        fu.started_at_ms = None;
        fu.duration_picker_open = false;
        cx.notify();
    }

    pub(crate) fn launch_pomodoro_for_task(&mut self, task_id: &str, cx: &mut Context<Self>) {
        let Some(task) = self.snapshot.tasks.iter().find(|t| t.id == task_id) else {
            return;
        };
        let label = task.title.clone();
        let dur_mins = task
            .duration
            .and_then(|d| u32::try_from(d).ok())
            .filter(|&m| m >= 5)
            .map_or(25, |m| m.clamp(5, 180));
        self.tasks_ui.calendar_hover = None;
        self.tasks_ui.calendar_hover_seq = self.tasks_ui.calendar_hover_seq.wrapping_add(1);
        self.tasks_ui.focus_ui.mode = crate::shell::tasks_state::FocusMode::Pomodoro;
        self.tasks_ui.focus_ui.side_panel = crate::shell::tasks_state::FocusSidePanel::None;
        self.active_section = NavSection::Focus;
        self.start_focus_session(label, Some(task_id.to_string()), dur_mins * 60, cx);
    }

    pub(crate) fn schedule_calendar_hover_close(&mut self, delay_ms: u64, cx: &mut Context<Self>) {
        if self
            .tasks_ui
            .calendar_hover
            .as_ref()
            .is_some_and(|h| h.hovering_popover)
        {
            return;
        }
        self.tasks_ui.calendar_hover_seq = self.tasks_ui.calendar_hover_seq.wrapping_add(1);
        let seq = self.tasks_ui.calendar_hover_seq;
        cx.spawn(async move |weak, async_cx| {
            async_cx
                .background_executor()
                .timer(std::time::Duration::from_millis(delay_ms))
                .await;
            let _ = weak.update(async_cx, |shell, inner_cx| {
                let hovering_pop = shell
                    .tasks_ui
                    .calendar_hover
                    .as_ref()
                    .is_some_and(|h| h.hovering_popover);
                if shell.tasks_ui.calendar_hover_seq == seq && !hovering_pop {
                    shell.tasks_ui.calendar_hover = None;
                    inner_cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn toggle_focus_running(&mut self, cx: &mut Context<Self>) {
        let fu = &mut self.tasks_ui.focus_ui;
        fu.is_running = !fu.is_running;
        if fu.is_running && fu.started_at_ms.is_none() {
            fu.started_at_ms = Some(Local::now().timestamp_millis());
        }
        cx.notify();
    }

    pub(crate) fn stop_and_save_focus_session(&mut self, cx: &mut Context<Self>) {
        let now_ms = Local::now().timestamp_millis();
        let (elapsed, label, task_id, started_ms, is_sw) = {
            let fu = &mut self.tasks_ui.focus_ui;
            let e = fu.elapsed_seconds;
            let lbl = fu.active_label.clone();
            let tid = fu.active_task_id.clone();
            let st = fu
                .started_at_ms
                .unwrap_or_else(|| now_ms - i64::from(e) * 1000);
            let sw = fu.mode == crate::shell::tasks_state::FocusMode::Stopwatch;
            fu.is_running = false;
            fu.elapsed_seconds = 0;
            fu.started_at_ms = None;
            (e, lbl, tid, st, sw)
        };
        let mins = elapsed / 60;
        if mins >= 1 {
            let rec = FocusSessionRecord {
                id: uuid::Uuid::new_v4().to_string(),
                task_id,
                label: label.clone(),
                started_at_ms: started_ms,
                ended_at_ms: now_ms,
                duration_minutes: mins,
                is_stopwatch: is_sw,
            };
            self.prefs.focus_sessions.push(rec.clone());
            self.snapshot.focus_sessions.push(rec);
            self.persist_prefs_async(cx);
            self.persist_snapshot_change(cx);
            self.set_status_info(format!("{label} • {mins}m"));
        }
        cx.notify();
    }

    pub(crate) fn tick_focus_timer(&mut self, cx: &mut Context<Self>) {
        if !self.tasks_ui.focus_ui.is_running {
            return;
        }
        self.tasks_ui.focus_ui.elapsed_seconds =
            self.tasks_ui.focus_ui.elapsed_seconds.saturating_add(1);
        let done_pomo = self.tasks_ui.focus_ui.mode
            == crate::shell::tasks_state::FocusMode::Pomodoro
            && self.tasks_ui.focus_ui.elapsed_seconds >= self.tasks_ui.focus_ui.target_seconds;
        if done_pomo {
            if self.tasks_ui.focus_ui.ticking_sound || self.prefs.notifications.sound_enabled {
                let audio = self.toast_audio_mode();
                cx.background_executor()
                    .spawn(async move { notoplus_platform::play_completion_chime(audio) })
                    .detach();
            }
            self.stop_and_save_focus_session(cx);
            return;
        }
        cx.notify();
    }

    pub(crate) fn add_focus_preset_from_input(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = self
            .tasks_ui
            .focus_ui
            .new_preset_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if !name.is_empty() {
            let palette = ["#4C7DF0", "#10B981", "#F59E0B", "#EC4899", "#8B5CF6"];
            let color = palette[self.prefs.focus_presets.len() % palette.len()];
            self.prefs.focus_presets.push(FocusPresetRecord {
                id: uuid::Uuid::new_v4().to_string(),
                name,
                duration_minutes: 25,
                color_hex: color.to_string(),
                archived: false,
            });
            self.tasks_ui
                .focus_ui
                .new_preset_input
                .update(cx, |s, c| s.set_value("", window, c));
            self.tasks_ui.focus_ui.adding_preset = false;
            self.persist_prefs_async(cx);
        }
        cx.notify();
    }

    pub(crate) fn toggle_focus_preset_archive(&mut self, preset_id: &str, cx: &mut Context<Self>) {
        if let Some(pr) = self
            .prefs
            .focus_presets
            .iter_mut()
            .find(|p| p.id == preset_id)
        {
            pr.archived = !pr.archived;
            self.persist_prefs_async(cx);
            cx.notify();
        }
    }

    pub(crate) fn set_locale(
        &mut self,
        locale: LocaleMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.locale = locale;
        self.prefs.locale = locale;
        let strings = desktop_strings_for(locale);
        self.tasks_ui
            .refresh_placeholders(strings, locale, window, cx);
        if let Some(tray) = self.desktop_tray.as_ref() {
            tray.sync_labels(locale, self.desktop_startup_enabled);
        }
        self.sync_widget_manifest_now();
        self.refresh_view_cache();
        self.persist_prefs_async(cx);
        cx.notify();
    }

    pub(crate) fn toggle_startup(&mut self, cx: &mut Context<Self>) {
        let next = !self.desktop_startup_enabled;
        cx.spawn(async move |this, async_cx| {
            let res = async_cx
                .background_executor()
                .spawn(async move { set_tasks_startup_enabled(next) })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                match res {
                    Ok(()) => {
                        shell.desktop_startup_enabled = next;
                        if let Some(tray) = shell.desktop_tray.as_ref() {
                            tray.sync_labels(shell.locale, next);
                        }
                    }
                    Err(err) => {
                        log::warn!("Failed updating startup registry setting: {err}");
                        shell.set_status_error(err.to_string());
                    }
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn pick_custom_vault_dir(&mut self, cx: &mut Context<Self>) {
        let title = desktop_strings_for(self.locale)
            .auth_choose_vault
            .to_string();
        let current = self.vault_dir.clone();
        let app_root = self.prefs_path.parent().map(std::path::Path::to_path_buf);
        cx.spawn(async move |this, async_cx| {
            let outcome = async_cx
                .background_executor()
                .spawn(async move {
                    let Some(new_dir) =
                        pick_vault_folder(&title, Some(&current)).map_err(|e| e.to_string())?
                    else {
                        return Ok(None);
                    };
                    ensure_vault_structure(&new_dir).map_err(|e| e.to_string())?;
                    let snap = load_tasks_snapshot(&new_dir.join("task/tasks.json"))
                        .map_err(|e| format!("Cannot open vault tasks.json: {e}"))?;
                    let gt_cfg = load_google_tasks_sync_config(&new_dir).unwrap_or_default();
                    if let Some(root) = app_root {
                        let vault_file = root.join("vault_dir.txt");
                        if let Err(err) =
                            atomic_write_bytes(&vault_file, new_dir.to_string_lossy().as_bytes())
                        {
                            log::warn!("Failed persisting vault_dir.txt: {err}");
                        }
                    }
                    Ok::<_, String>(Some((new_dir, snap, gt_cfg)))
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                match outcome {
                    Ok(Some((new_dir, snap, gt_cfg))) => {
                        shell.vault_dir.clone_from(&new_dir);
                        shell.snapshot = snap;
                        shell.corrupt_tasks_load_error = None;
                        shell.clear_status();
                        shell.google_tasks_config = gt_cfg;
                        shell.tasks_ui.selected_task_id = None;
                        shell.tasks_ui.detail_dirty = false;
                        shell.sync_widget_manifest_now();
                        shell.refresh_view_cache();
                        shell.start_tasks_file_watcher(&new_dir, inner_cx);
                        shell.run_auto_spawn_if_needed(inner_cx);
                    }
                    Ok(None) => {}
                    Err(err) => {
                        log::error!("Vault switch aborted: {err}");
                        shell.set_status_error(err);
                    }
                }
                inner_cx.notify();
            });
        })
        .detach();
    }
    pub(crate) fn open_settings_modal(&mut self, tab: TasksSettingsTab, cx: &mut Context<Self>) {
        if !self.settings_modal_open {
            self.settings_draft_snapshot = Some(self.prefs.clone());
            self.pending_external_prefs = None;
        }
        self.settings_modal_open = true;
        self.settings_tab = tab;
        cx.notify();
    }

    pub(crate) fn cancel_settings_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settings_modal_open = false;
        let pending_external = self.pending_external_prefs.take();
        if let Some(prev) = self.settings_draft_snapshot.take() {
            tasks_actions::restore_cancelled_settings_prefs(
                &mut self.prefs,
                prev,
                pending_external.as_ref(),
            );
            self.locale = self.prefs.locale;
            self.ui_zoom_preview_pct = None;
            let pct_f32 = f32::from(
                u16::try_from(clamp_zoom_pct(self.prefs.normalized_ui_zoom() * 100.0))
                    .unwrap_or(100),
            );
            let slider = self.ui_zoom_slider.clone();
            slider.update(cx, |st, c| st.set_value(pct_f32, window, c));
            self.apply_active_theme(window, cx);
            self.sync_viewport_bounds(window);
            let strings = desktop_strings_for(self.locale);
            self.tasks_ui
                .refresh_placeholders(strings, self.locale, window, cx);
            if let Some(tray) = self.desktop_tray.as_ref() {
                tray.sync_labels(self.locale, self.desktop_startup_enabled);
            }
            self.refresh_view_cache();
            self.persist_prefs_async(cx);
        } else if let Some(external) = pending_external {
            self.apply_external_desktop_prefs(&external, window, cx);
        }
        cx.notify();
    }

    pub(crate) fn save_settings_modal(&mut self, cx: &mut Context<Self>) {
        let _ = self.commit_update_repo_input(cx);
        self.settings_draft_snapshot = None;
        self.pending_external_prefs = None;
        self.settings_modal_open = false;
        self.persist_prefs_async(cx);
        cx.notify();
    }

    pub(crate) fn reset_settings_to_defaults(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut next = DesktopPrefs::default();
        next.notification_history
            .clone_from(&self.prefs.notification_history);
        next.window_bounds.clone_from(&self.prefs.window_bounds);
        next.workspace_tabs.clone_from(&self.prefs.workspace_tabs);
        next.task_view_prefs.clone_from(&self.prefs.task_view_prefs);
        next.fired_due_keys.clone_from(&self.prefs.fired_due_keys);
        next.focus_presets.clone_from(&self.prefs.focus_presets);
        next.focus_sessions.clone_from(&self.prefs.focus_sessions);
        self.prefs = next;
        self.locale = self.prefs.locale;
        self.ui_zoom_preview_pct = None;
        let slider = self.ui_zoom_slider.clone();
        slider.update(cx, |st, c| st.set_value(100.0, window, c));
        self.apply_active_theme(window, cx);
        self.sync_viewport_bounds(window);
        let strings = desktop_strings_for(self.locale);
        self.tasks_ui
            .refresh_placeholders(strings, self.locale, window, cx);
        cx.notify();
    }

    fn handle_escape_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.tasks_ui.calendar_hover = None;
        if self.tasks_ui.context_menu.is_some() {
            self.tasks_ui.context_menu = None;
        } else if !matches!(self.tasks_ui.confirm_modal, ConfirmModalState::None)
            || !matches!(self.tasks_ui.delete_confirm, DeleteConfirmState::None)
            || self.tasks_ui.bulk_delete_confirm
            || self.tasks_ui.confirm_delete_project_id.is_some()
            || self.tasks_ui.confirm_delete_tag_name.is_some()
            || self.tasks_ui.habits_ui.confirm_delete_habit_id.is_some()
        {
            self.tasks_ui.confirm_modal = ConfirmModalState::None;
            self.tasks_ui.delete_confirm = DeleteConfirmState::None;
            self.tasks_ui.bulk_delete_confirm = false;
            self.tasks_ui.confirm_delete_project_id = None;
            self.tasks_ui.confirm_delete_tag_name = None;
            self.tasks_ui.habits_ui.confirm_delete_habit_id = None;
        } else if self.tasks_ui.habits_ui.editor_open {
            self.tasks_ui.habits_ui.editor_open = false;
        } else if self.settings_modal_open {
            self.cancel_settings_modal(window, cx);
            return;
        } else if self.tasks_ui.quick_add_rich.active_sub_popover.is_some() {
            self.tasks_ui.quick_add_rich.active_sub_popover = None;
        } else if self.tasks_ui.board_ui.project_modal_sub_picker.is_some() {
            self.tasks_ui.board_ui.project_modal_sub_picker = None;
        } else if self.tasks_ui.edit_tag_color_picker_open {
            self.tasks_ui.edit_tag_color_picker_open = false;
        } else if self.tasks_ui.search_modal_open {
            self.tasks_ui.search_modal_open = false;
        } else if self.tasks_ui.quick_add_rich.modal_open
            || self.tasks_ui.board_ui.creating_project
            || self.tasks_ui.board_ui.editing_project_id.is_some()
            || self.tasks_ui.edit_tag_modal_open
            || self.tasks_ui.show_bulk_move_popover
        {
            self.tasks_ui.quick_add_rich.modal_open = false;
            self.tasks_ui.quick_add_rich.active_sub_popover = None;
            self.tasks_ui.board_ui.creating_project = false;
            self.tasks_ui.board_ui.editing_project_id = None;
            self.tasks_ui.board_ui.project_modal_sub_picker = None;
            self.tasks_ui.edit_tag_modal_open = false;
            self.tasks_ui.edit_tag_color_picker_open = false;
            self.tasks_ui.show_bulk_move_popover = false;
        } else if self.notifications_open
            || self.tasks_ui.show_toolbar_popover
            || self.tasks_ui.show_tag_sort_menu
            || self.tasks_ui.board_ui.project_menu_id.is_some()
            || self.tasks_ui.show_date_jump_popover
            || self.tasks_ui.detail_popovers.kind != DetailPopoverKind::None
            || self.tasks_ui.color_picking_tag.is_some()
        {
            self.notifications_open = false;
            self.tasks_ui.show_toolbar_popover = false;
            self.tasks_ui.toolbar_open_sub = None;
            self.tasks_ui.toolbar_filter_sub = None;
            self.tasks_ui.show_tag_sort_menu = false;
            self.tasks_ui.board_ui.project_menu_id = None;
            self.tasks_ui.board_ui.project_menu_anchor = None;
            self.tasks_ui.show_date_jump_popover = false;
            self.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
            self.tasks_ui.detail_popovers.pending_repeat_action = None;
            self.tasks_ui.color_picking_tag = None;
        } else if self.tasks_ui.renaming_tag.is_some()
            || self.tasks_ui.editing_subtask_id.is_some()
            || self.tasks_ui.nested_subtask_parent_id.is_some()
        {
            self.tasks_ui.renaming_tag = None;
            self.tasks_ui.editing_subtask_id = None;
            self.tasks_ui.nested_subtask_parent_id = None;
        } else if self.tasks_ui.is_selecting_mode {
            self.tasks_ui.is_selecting_mode = false;
            self.tasks_ui.selected_task_ids.clear();
        } else if self.tasks_ui.selected_task_id.is_some() {
            self.select_task(None, cx);
            return;
        }
        cx.notify();
    }
}

impl Focusable for NotoShell {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl NotoShell {
    pub(crate) fn is_tablet_viewport(&self) -> bool {
        self.viewport_width > 0.0 && self.viewport_width <= TABLET_BREAKPOINT_PX
    }

    pub(crate) const fn section_has_secondary_sidebar(&self) -> bool {
        matches!(
            self.active_section,
            NavSection::Tasks | NavSection::Projects
        )
    }

    pub(crate) fn is_secondary_sidebar_visible(&self) -> bool {
        if !self.section_has_secondary_sidebar() {
            return false;
        }
        if self.is_tablet_viewport() {
            self.tasks_ui.tablet_sidebar_open
        } else {
            !self.prefs.task_view_prefs.tasks_sidebar_collapsed
        }
    }

    pub(crate) fn secondary_sidebar_width(&self) -> f32 {
        if !self.is_secondary_sidebar_visible() {
            return 0.0;
        }
        if self.is_tablet_viewport() {
            return 286.0;
        }
        match self.active_section {
            NavSection::Tasks => self.prefs.lists_panel_width.clamp(348.0, 420.0),
            NavSection::Projects => self.prefs.lists_panel_width.clamp(308.0, 390.0),
            _ => 0.0,
        }
    }

    pub(crate) fn toggle_secondary_sidebar(&mut self, cx: &mut Context<Self>) {
        if !self.section_has_secondary_sidebar() {
            return;
        }
        if self.is_tablet_viewport() {
            self.tasks_ui.tablet_sidebar_open = !self.tasks_ui.tablet_sidebar_open;
            cx.notify();
        } else {
            self.prefs.task_view_prefs.tasks_sidebar_collapsed =
                !self.prefs.task_view_prefs.tasks_sidebar_collapsed;
            self.persist_task_view_prefs(cx);
        }
    }

    pub(crate) fn sync_viewport_bounds(&mut self, window: &Window) {
        let vp = window.viewport_size();
        let zoom = current_ui_zoom();
        let prev_tablet = self.is_tablet_viewport();
        self.viewport_width = f32::from(vp.width) / zoom;
        self.viewport_height = f32::from(vp.height) / zoom;
        let now_tablet = self.is_tablet_viewport();
        if !prev_tablet && now_tablet {
            self.tasks_ui.tablet_sidebar_open = false;
        } else if prev_tablet && !now_tablet {
            if matches!(self.task_tab, TaskSubTab::Tomorrow | TaskSubTab::Next7Days) {
                self.task_tab = TaskSubTab::Today;
            }
            self.tasks_ui.sidebar_cal_anchor_month = self.tasks_ui.selected_date;
        }
    }

    fn handle_global_key_down(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let k = event.keystroke.key.as_str();
        let ctrl = event.keystroke.modifiers.control;
        let shift = event.keystroke.modifiers.shift;
        let editing_text = self.is_task_input_focused(window, cx);
        if ctrl && shift && k.eq_ignore_ascii_case("s") {
            self.trigger_manual_sync(cx);
        } else if ctrl && !shift && k.eq_ignore_ascii_case("z") && !editing_text {
            self.undo_last_change(cx);
        } else if ctrl
            && ((shift && k.eq_ignore_ascii_case("z")) || k.eq_ignore_ascii_case("y"))
            && !editing_text
        {
            self.redo_last_change(cx);
        } else if ctrl && k.eq_ignore_ascii_case("b") && !editing_text {
            self.toggle_secondary_sidebar(cx);
        } else if ctrl && k == "," {
            if self.settings_modal_open {
                self.cancel_settings_modal(window, cx);
            } else {
                let tab = self.settings_tab;
                self.open_settings_modal(tab, cx);
            }
        } else if ctrl && k.eq_ignore_ascii_case("n") && !editing_text {
            self.open_quick_add_popover(window, cx);
        } else if ctrl && k.eq_ignore_ascii_case("k") {
            self.tasks_ui.search_modal_open = !self.tasks_ui.search_modal_open;
            if self.tasks_ui.search_modal_open {
                let search = self.tasks_ui.task_search_input.clone();
                search.update(cx, |state, c| state.focus(window, c));
            }
            cx.notify();
        } else if ctrl && (k == "=" || k == "+") {
            self.step_ui_zoom(10, window, cx);
        } else if ctrl && k == "-" {
            self.step_ui_zoom(-10, window, cx);
        } else if ctrl && k == "0" {
            self.set_ui_zoom_pct(100, window, cx);
        } else if k == "escape" {
            self.handle_escape_key(window, cx);
        }
    }
}

impl Render for NotoShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_viewport_bounds(window);
        self.flush_pending_detail_inputs(window, cx);
        let p = self.current_palette();

        let today_count = self.cached_view.timeline_today_count;
        let inbox_count = self.cached_view.inbox_count;
        let overdue_count = self.cached_view.overdue_count;

        let mut root = div()
            .id("tasks-app-root")
            .track_focus(&self.focus_handle)
            .size_full()
            .arke_font()
            .text_size(px(FS_SM))
            .bg(p.canvas_solid())
            .text_color(p.foreground)
            .flex()
            .flex_row()
            .relative()
            .on_key_down(cx.listener(Self::handle_global_key_down));
        root = root.child(render_fern_icon_rail(self, p, cx)).child(
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .bg(p.paper())
                .flex()
                .child(render_tasks_workspace(
                    self,
                    today_count,
                    inbox_count,
                    overdue_count,
                    p,
                    cx,
                )),
        );

        root = root.children(self.collect_overlay_elements(window, p, cx));
        root
    }
}

impl NotoShell {
    fn collect_overlay_elements(
        &self,
        window: &Window,
        p: NotoPalette,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        let mut overlays: Vec<gpui::AnyElement> = [
            render_traffic_light_tooltip(self, window.is_maximized(), p),
            render_calendar_hover_popover(self, p, cx),
            self.status_note
                .clone()
                .map(|note| render_status_banner(note, p, cx)),
            render_search_modal_overlay(self, p, cx),
            render_task_context_menu_overlay(self, p, cx),
            render_board_project_menu_overlay(self, p, cx),
            render_edit_project_modal_overlay(self, p, cx),
            render_edit_global_tag_modal_overlay(self, p, cx),
            render_move_tasks_to_project_modal_overlay(self, p, cx),
            render_rich_quick_add_modal_overlay(self, p, cx),
            render_floating_quick_add_fab(self, p, cx),
            render_task_delete_confirm_overlay(self, p, cx),
            render_global_confirm_modal_overlay(self, p, cx),
            render_repeat_edit_scope_overlay(self, p, cx),
            self.notifications_open
                .then(|| render_notifications_popover(self, p, cx)),
            render_habit_editor_modal_overlay(self, p, cx),
            render_habit_delete_confirm_overlay(self, p, cx),
            render_settings_modal_overlay(self, p, cx),
        ]
        .into_iter()
        .flatten()
        .collect();
        let _ = &mut overlays;
        overlays
    }
}

fn render_status_banner(
    banner: StatusBanner,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> gpui::AnyElement {
    let is_err = banner.tone == StatusTone::Error;
    let accent = if is_err { p.destructive } else { p.primary };
    let bg = if is_err {
        p.destructive_soft()
    } else {
        p.popover
    };
    div()
        .id("tasks-status-toast")
        .absolute()
        .bottom(px(36.))
        .right(px(16.))
        .max_w(px(420.))
        .px(px(12.))
        .py(px(8.))
        .rounded(px(10.))
        .bg(bg)
        .shadow(crate::theme::elev_dialog(p))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .child(svg_icon(
            if is_err {
                "icons/alert-circle.svg"
            } else {
                "icons/check.svg"
            },
            14.0,
            accent,
        ))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .text_size(px(FS_SM))
                .text_color(p.foreground)
                .child(banner.text),
        )
        .child(
            div()
                .id("tasks-dismiss-status")
                .size(px(20.))
                .rounded(px(4.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.clear_status();
                    inner_cx.notify();
                }))
                .child(svg_icon("icons/x.svg", 12.0, p.muted_fg)),
        )
        .into_any_element()
}
