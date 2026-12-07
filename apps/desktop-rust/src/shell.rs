use crate::editor::BlockEditorState;
use crate::shell::auth_view::{AuthViewProps, build_auth_onboarding_gate};
use crate::shell::notes_actions::{LoadedVaultContent, load_vault_content_blocking};
use crate::shell::notes_state::{DiaryUiState, NotesUiState};
use crate::shell::sidebar::{
    NavSection, SidebarConfig, TaskSubTab, build_sidebar, pill_chip, svg_icon,
};
use crate::shell::tasks_state::{CommandPaletteState, CompletedVisibility, TasksUiState};
use crate::shell::views::{WorkspaceViewSummary, build_main_content};
use crate::theme::{FS_SM, FS_XS, apply_notoplus_theme, palette};
use crate::views::command_palette::{
    collect_palette_entries, execute_palette_target, render_command_palette_overlay,
};
use crate::views::tasks::render_tasks_workspace;
use chrono::{Local, NaiveDate};
use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, FocusHandle, Focusable, InteractiveElement,
    IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Subscription, Window,
    div, px,
};
use gpui_component::TitleBar;
use gpui_component::input::{Input, InputEvent, InputState};
use notoplus_auth::{
    AuthSessionManager, GoogleOAuthClientConfig, PublicGoogleAccount, load_client_config,
    run_google_pkce_sign_in_async,
};
use notoplus_domain::filters::{FilteredTasksView, active_projects, filter_tasks_for_view};
use notoplus_domain::i18n::{desktop_strings_for, strings_for};
use notoplus_domain::models::{
    LocaleMode, SearchHit, TasksFileSnapshot, ThemeMode, VaultSummary, WidgetViewMode,
};
use notoplus_domain::tasks_ops::mark_due_reminders_triggered;
use notoplus_platform::{
    TaskToastPayload, launch_widget_app, pick_vault_folder, send_local_task_toast,
};
use notoplus_storage::{
    VaultSearchIndex, ensure_vault_structure, load_tasks_snapshot, save_tasks_snapshot,
    summarize_vault,
};
use notoplus_sync::{
    DirtyTracker, GoogleTaskListMapping, GoogleTaskTargetType, GoogleTasksSyncConfig, SyncReport,
    SyncSingleFlight, load_google_tasks_sync_config,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) mod auth_view;
pub(crate) mod notes_actions;
pub(crate) mod notes_state;
pub(crate) mod sidebar;
pub(crate) mod sync_actions;
pub(crate) mod sync_view;
pub(crate) mod tasks_actions;
pub(crate) mod tasks_state;
pub(crate) mod views;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SandboxMode {
    Production,
    IsolatedDemo,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DemoSyncMode {
    Normal,
    PreviewDirtyAndReport,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SyncRunState {
    Idle,
    Syncing,
}

#[derive(Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Launch CLI flags specify orthogonal theme and screenshot preview modes"
)]
pub(crate) struct ShellLaunchOptions {
    pub(crate) is_dark: bool,
    pub(crate) locale: LocaleMode,
    pub(crate) initial_section: NavSection,
    pub(crate) initial_tab: TaskSubTab,
    pub(crate) initial_palette: CommandPaletteState,
    pub(crate) select_first_task: bool,
    pub(crate) initial_slash_menu: bool,
    pub(crate) initial_diary_locked: bool,
    pub(crate) initial_move_menu: bool,
    pub(crate) initial_confirm_delete: bool,
    pub(crate) initial_note_tag: Option<String>,
    pub(crate) demo_sync_mode: DemoSyncMode,
    pub(crate) sandbox_mode: SandboxMode,
}

struct LoadedWorkspacePayload {
    account: Option<PublicGoogleAccount>,
    client_config: Option<GoogleOAuthClientConfig>,
    vault_dir: PathBuf,
    snapshot: TasksFileSnapshot,
    vault_summary: VaultSummary,
    gtasks_config: GoogleTasksSyncConfig,
    vault_content: LoadedVaultContent,
}

fn title_tab_button(
    spec: (&'static str, &'static str, &'static str, NavSection),
    is_active: bool,
    p: crate::theme::NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let (id, icon, label, section) = spec;
    div()
        .id(id)
        .h(px(28.))
        .px(px(10.))
        .rounded_t(px(8.))
        .bg(if is_active { p.bg } else { p.title_bar })
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.active_section = section;
            inner_cx.notify();
        }))
        .child(svg_icon(icon, 14.0, p.muted_fg))
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(if is_active { p.foreground } else { p.muted_fg })
                .child(label),
        )
        .into_any_element()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DeletePreviewMode {
    Normal,
    ConfirmDeleteOnLoad,
}

pub(crate) struct NotoShell {
    pub(crate) is_dark: bool,
    pub(crate) locale: LocaleMode,
    pub(crate) active_section: NavSection,
    pub(crate) task_tab: TaskSubTab,
    auth_manager: Arc<AuthSessionManager>,
    pub(crate) active_account: Option<PublicGoogleAccount>,
    client_config: Option<GoogleOAuthClientConfig>,
    pending_vault_dir: PathBuf,
    pending_vault_override: Option<PathBuf>,
    oauth_cancel_flag: Option<Arc<AtomicBool>>,
    pub(crate) snapshot: TasksFileSnapshot,
    cached_view: FilteredTasksView,
    project_names: Vec<String>,
    project_links: Vec<(String, String)>,
    vault_summary: VaultSummary,
    pub(crate) search_query: String,
    search_seq: u64,
    pub(crate) search_hits: Vec<SearchHit>,
    pub(crate) status_note: Option<String>,
    dirty_tracker: DirtyTracker,
    single_flight: SyncSingleFlight,
    pub(crate) sync_state: SyncRunState,
    google_tasks_config: GoogleTasksSyncConfig,
    last_sync_report: Option<SyncReport>,
    demo_sync_mode: DemoSyncMode,
    pub(crate) sandbox_mode: SandboxMode,
    select_first_task_on_load: bool,
    pub(crate) delete_preview_mode: DeletePreviewMode,
    focus_handle: FocusHandle,
    search_input: Entity<InputState>,
    pub(crate) tasks_ui: TasksUiState,
    pub(crate) notes_ui: NotesUiState,
    pub(crate) diary_ui: DiaryUiState,
    pub(crate) notes_editor: BlockEditorState,
    pub(crate) diary_editor: BlockEditorState,
    pub(crate) auto_save_seq: u64,
    pub(crate) notes_save_in_flight: usize,
    pub(crate) diary_save_in_flight: usize,
    _subscriptions: Vec<Subscription>,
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
        TaskSubTab::Unplanned => WidgetViewMode::Inbox,
        TaskSubTab::Overdue => WidgetViewMode::Overdue,
        TaskSubTab::Timeline
        | TaskSubTab::Board
        | TaskSubTab::Recurring
        | TaskSubTab::Tags
        | TaskSubTab::Statistics => WidgetViewMode::Timeline,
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

pub(crate) fn compute_project_names(snapshot: &TasksFileSnapshot) -> Vec<String> {
    active_projects(snapshot)
        .into_iter()
        .map(|proj| proj.name)
        .collect()
}

pub(crate) fn compute_project_links(snapshot: &TasksFileSnapshot) -> Vec<(String, String)> {
    active_projects(snapshot)
        .into_iter()
        .map(|proj| (proj.id, proj.name))
        .collect()
}

fn build_sandbox_demo_sync_preview() -> (GoogleTasksSyncConfig, Option<SyncReport>) {
    let ts = 1_764_000_050_000_i64;
    let cfg = GoogleTasksSyncConfig {
        is_enabled: true,
        last_synced_at: Some(ts),
        mappings: vec![
            GoogleTaskListMapping {
                google_task_list_id: "demo-inbox".to_string(),
                google_task_list_title: "My Tasks".to_string(),
                is_enabled: true,
                target_type: GoogleTaskTargetType::Inbox,
                project_id: None,
                last_synced_at: Some(ts),
            },
            GoogleTaskListMapping {
                google_task_list_id: "demo-work".to_string(),
                google_task_list_title: "Product Roadmap".to_string(),
                is_enabled: true,
                target_type: GoogleTaskTargetType::Project,
                project_id: Some("demo-proj-1".to_string()),
                last_synced_at: Some(ts),
            },
        ],
        links: HashMap::new(),
    };
    let report = SyncReport {
        pulled_tasks: 4,
        pushed_tasks: 2,
        deduplicated_count: 1,
        google_tasks_pulled: 3,
        google_tasks_pushed: 2,
        google_tasks_deleted: 1,
        vault_files_synced: 12,
        synced_at_ms: ts,
        warnings: Vec::new(),
    };
    (cfg, Some(report))
}

fn read_vault_blocking(vault_dir: &std::path::Path) -> (TasksFileSnapshot, VaultSummary) {
    let _ = ensure_vault_structure(vault_dir);
    let tasks_path = vault_dir.join("task").join("tasks.json");
    let snapshot = match load_tasks_snapshot(&tasks_path) {
        Ok(snap) => snap,
        Err(err) => {
            log::warn!(
                "Failed to load tasks snapshot at {}: {err}",
                tasks_path.display()
            );
            TasksFileSnapshot::default()
        }
    };
    let vault_summary = summarize_vault(vault_dir).unwrap_or_else(|_| VaultSummary {
        vault_dir: vault_dir.to_string_lossy().to_string(),
        ..VaultSummary::default()
    });
    if let Ok(mut idx) = VaultSearchIndex::open_for_vault(vault_dir)
        && let Err(err) = idx.sync_vault(vault_dir)
    {
        log::warn!("Vault FTS5 sync failed at {}: {err}", vault_dir.display());
    }
    (snapshot, vault_summary)
}

impl NotoShell {
    pub(crate) fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        opts: ShellLaunchOptions,
        auth_manager: Arc<AuthSessionManager>,
        demo_account: Option<PublicGoogleAccount>,
    ) -> Self {
        let strings = desktop_strings_for(opts.locale);
        let focus_handle = cx.focus_handle();
        let search_input = cx.new(|input_cx| {
            InputState::new(window, input_cx).placeholder(strings.vault_search_placeholder)
        });

        let tasks_ui_init = TasksUiState::new(window, cx, strings);
        let mut notes_ui_init = NotesUiState::new(window, cx, strings);
        notes_ui_init.preserve_slash_once = opts.initial_slash_menu;
        notes_ui_init.show_move_menu = opts.initial_move_menu;
        notes_ui_init.selected_tag = opts.initial_note_tag;
        let diary_ui_init = DiaryUiState::new(window, cx, strings, opts.initial_diary_locked);
        let mut notes_editor = BlockEditorState::new(window, cx);
        notes_editor.slash_open = opts.initial_slash_menu;
        let diary_editor = BlockEditorState::new(window, cx);
        let subs = Self::subscribe_shell_inputs(
            window,
            cx,
            &search_input,
            &tasks_ui_init,
            &notes_ui_init,
            &diary_ui_init,
            &notes_editor,
            &diary_editor,
        );

        let pending_vault_dir = demo_account.as_ref().map_or_else(
            || auth_manager.default_vault_dir(),
            |a| PathBuf::from(&a.vault_dir),
        );
        let task_tab = opts.initial_tab;
        let snapshot = TasksFileSnapshot::default();
        let cached_view = compute_view(
            &snapshot,
            task_tab,
            tasks_ui_init.selected_date,
            tasks_ui_init.completed_visibility == CompletedVisibility::Hide,
            opts.locale,
        );
        let dirty_tracker = DirtyTracker::new();
        let (google_tasks_config, last_sync_report) =
            if opts.demo_sync_mode == DemoSyncMode::PreviewDirtyAndReport {
                let _ = dirty_tracker.mark_dirty();
                let _ = dirty_tracker.mark_dirty();
                build_sandbox_demo_sync_preview()
            } else {
                (GoogleTasksSyncConfig::default(), None)
            };
        let mut tasks_ui = tasks_ui_init;
        tasks_ui.command_palette = opts.initial_palette;

        let shell = Self {
            is_dark: opts.is_dark,
            locale: opts.locale,
            active_section: opts.initial_section,
            task_tab,
            auth_manager,
            active_account: demo_account,
            client_config: None,
            pending_vault_dir,
            pending_vault_override: None,
            oauth_cancel_flag: None,
            snapshot,
            cached_view,
            project_names: Vec::new(),
            project_links: Vec::new(),
            vault_summary: VaultSummary::default(),
            search_query: String::new(),
            search_seq: 0,
            search_hits: Vec::new(),
            status_note: None,
            dirty_tracker,
            single_flight: SyncSingleFlight::new(),
            sync_state: SyncRunState::Idle,
            google_tasks_config,
            last_sync_report,
            demo_sync_mode: opts.demo_sync_mode,
            sandbox_mode: opts.sandbox_mode,
            select_first_task_on_load: opts.select_first_task,
            delete_preview_mode: if opts.initial_confirm_delete {
                DeletePreviewMode::ConfirmDeleteOnLoad
            } else {
                DeletePreviewMode::Normal
            },
            focus_handle,
            search_input,
            tasks_ui,
            notes_ui: notes_ui_init,
            diary_ui: diary_ui_init,
            notes_editor,
            diary_editor,
            auto_save_seq: 0,
            notes_save_in_flight: 0,
            diary_save_in_flight: 0,
            _subscriptions: subs,
        };
        let weak_shell = cx.weak_entity();
        window.on_window_should_close(cx, move |_window, app| {
            let _ = weak_shell.update(app, |s, inner_cx| {
                s.flush_dirty_editors_blocking(inner_cx);
            });
            true
        });
        shell.bootstrap_workspace_async(cx);
        Self::start_local_reminder_scheduler(cx);
        shell
    }

    fn subscribe_editor_inputs(
        window: &mut Window,
        cx: &mut Context<Self>,
        notes_ui: &NotesUiState,
        diary_ui: &DiaryUiState,
        notes_editor: &BlockEditorState,
        diary_editor: &BlockEditorState,
    ) -> Vec<Subscription> {
        let sub_notes_ed = cx.subscribe_in(
            &notes_editor.active_input,
            window,
            |this, state, event, w, inner_cx| match event {
                InputEvent::Change => {
                    let text = state.read(inner_cx).value().to_string();
                    if this.notes_editor.apply_live_input(&text) {
                        this.flush_editor_inputs(w, inner_cx);
                        this.schedule_local_auto_save(inner_cx);
                        inner_cx.notify();
                    }
                }
                InputEvent::PressEnter { .. } if this.notes_editor.handle_enter() => {
                    this.flush_editor_inputs(w, inner_cx);
                    this.schedule_local_auto_save(inner_cx);
                    inner_cx.notify();
                }
                _ => {}
            },
        );
        let sub_diary_ed = cx.subscribe_in(
            &diary_editor.active_input,
            window,
            |this, state, event, w, inner_cx| match event {
                InputEvent::Change => {
                    let text = state.read(inner_cx).value().to_string();
                    if this.diary_editor.apply_live_input(&text) {
                        this.flush_editor_inputs(w, inner_cx);
                        this.schedule_local_auto_save(inner_cx);
                        inner_cx.notify();
                    }
                }
                InputEvent::PressEnter { .. } if this.diary_editor.handle_enter() => {
                    this.flush_editor_inputs(w, inner_cx);
                    this.schedule_local_auto_save(inner_cx);
                    inner_cx.notify();
                }
                _ => {}
            },
        );
        let sub_diary_pin = cx.subscribe_in(
            &diary_ui.pin_input,
            window,
            |this, _, event, w, inner_cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    if !this.diary_ui.is_unlocked {
                        this.unlock_diary_with_pin(w, inner_cx);
                    } else if this.diary_ui.show_set_pin_form {
                        this.apply_diary_pin_change(w, inner_cx);
                    }
                }
            },
        );
        let sub_note_title = cx.subscribe_in(
            &notes_ui.note_title_input,
            window,
            |this, state, event, _, inner_cx| {
                if matches!(event, InputEvent::Change)
                    && let Some(active) = this.notes_ui.active_note()
                    && state.read(inner_cx).value().as_str() != active.meta.title
                {
                    this.notes_editor.is_dirty = true;
                    this.schedule_local_auto_save(inner_cx);
                    inner_cx.notify();
                }
            },
        );
        let sub_diary_title = cx.subscribe_in(
            &diary_ui.title_input,
            window,
            |this, state, event, _, inner_cx| {
                if matches!(event, InputEvent::Change)
                    && let Some(active) = this.diary_ui.active_entry()
                    && state.read(inner_cx).value().as_str() != active.title
                {
                    this.diary_editor.is_dirty = true;
                    this.schedule_local_auto_save(inner_cx);
                    inner_cx.notify();
                }
            },
        );
        let sub_diary_loc = cx.subscribe_in(
            &diary_ui.location_input,
            window,
            |this, state, event, _, inner_cx| {
                if matches!(event, InputEvent::Change)
                    && let Some(active) = this.diary_ui.active_entry()
                {
                    let cur = active
                        .location
                        .as_ref()
                        .and_then(|v| v.get("name").and_then(|n| n.as_str()))
                        .unwrap_or("");
                    if state.read(inner_cx).value().as_str() != cur {
                        this.diary_editor.is_dirty = true;
                        this.schedule_local_auto_save(inner_cx);
                        inner_cx.notify();
                    }
                }
            },
        );
        let sub_new_folder = cx.subscribe_in(
            &notes_ui.new_folder_input,
            window,
            |this, _, event, w, inner_cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.create_folder_from_input(w, inner_cx);
                }
            },
        );
        vec![
            sub_notes_ed,
            sub_diary_ed,
            sub_diary_pin,
            sub_note_title,
            sub_diary_title,
            sub_diary_loc,
            sub_new_folder,
        ]
    }

    fn subscribe_task_action_inputs(
        window: &mut Window,
        cx: &mut Context<Self>,
        tasks_ui: &TasksUiState,
    ) -> Vec<Subscription> {
        let sub_quick_add = cx.subscribe_in(
            &tasks_ui.quick_add_input,
            window,
            |this, _, event, w, inner_cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.submit_quick_add_task(None, w, inner_cx);
                }
            },
        );
        let sub_proj_enter = cx.subscribe_in(
            &tasks_ui.new_project_input,
            window,
            |this, _, event, w, inner_cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.create_project_from_input(w, inner_cx);
                }
            },
        );
        let sub_tag_enter = cx.subscribe_in(
            &tasks_ui.new_tag_input,
            window,
            |this, _, event, w, inner_cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.create_tag_from_input(w, inner_cx);
                }
            },
        );
        let sub_subtask_enter = cx.subscribe_in(
            &tasks_ui.detail_subtask_input,
            window,
            |this, _, event, w, inner_cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add_subtask_to_selected(w, inner_cx);
                }
            },
        );
        let sub_detail_tag_enter = cx.subscribe_in(
            &tasks_ui.detail_tag_input,
            window,
            |this, _, event, w, inner_cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add_tag_to_selected(w, inner_cx);
                }
            },
        );
        vec![
            sub_quick_add,
            sub_proj_enter,
            sub_tag_enter,
            sub_subtask_enter,
            sub_detail_tag_enter,
        ]
    }

    fn handle_global_keystroke(
        &mut self,
        ks: &gpui::Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let has_mod = ks.modifiers.control || ks.modifiers.platform;
        let in_editor_section =
            matches!(self.active_section, NavSection::AllDocs | NavSection::Diary);
        if has_mod && ks.modifiers.shift && ks.key.eq_ignore_ascii_case("s") {
            self.trigger_manual_sync(cx);
        } else if has_mod && ks.key.eq_ignore_ascii_case("s") && in_editor_section {
            if self.active_section == NavSection::Diary {
                self.save_active_diary_entry(cx);
            } else {
                self.save_active_note(cx);
            }
        } else if has_mod
            && ((ks.modifiers.shift && ks.key.eq_ignore_ascii_case("z"))
                || ks.key.eq_ignore_ascii_case("y"))
            && in_editor_section
            && !self.is_auxiliary_input_focused(window, cx)
        {
            self.editor_redo(window, cx);
        } else if has_mod
            && ks.key.eq_ignore_ascii_case("z")
            && in_editor_section
            && !self.is_auxiliary_input_focused(window, cx)
        {
            self.editor_undo(window, cx);
        } else if has_mod && ks.key.eq_ignore_ascii_case("k") {
            self.toggle_command_palette(cx);
            if self.tasks_ui.command_palette == CommandPaletteState::Open {
                self.tasks_ui.command_selected_idx = 0;
                self.tasks_ui
                    .command_palette_input
                    .update(cx, |s, c| s.focus(window, c));
            }
        } else if self.tasks_ui.command_palette == CommandPaletteState::Open {
            self.handle_palette_nav_key(&ks.key, cx);
        } else if in_editor_section && self.active_editor().slash_open {
            self.handle_slash_nav_key(&ks.key, cx);
        } else if in_editor_section
            && self.is_active_block_input_focused(window, cx)
            && !has_mod
            && !ks.modifiers.alt
        {
            self.handle_editor_block_keystroke(ks, window, cx);
        } else if has_mod
            && ks.key.eq_ignore_ascii_case("n")
            && self.active_section == NavSection::Tasks
        {
            self.tasks_ui
                .quick_add_input
                .update(cx, |s, c| s.focus(window, c));
        } else if ks.key.eq_ignore_ascii_case("escape") && self.tasks_ui.selected_task_id.is_some()
        {
            self.select_task(None, cx);
        }
    }

    fn is_active_block_input_focused(&self, window: &Window, cx: &Context<Self>) -> bool {
        self.active_editor()
            .active_input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
    }

    fn is_auxiliary_input_focused(&self, window: &Window, cx: &Context<Self>) -> bool {
        self.search_input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
            || self
                .notes_ui
                .note_title_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .notes_ui
                .new_folder_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .diary_ui
                .title_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .diary_ui
                .location_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .diary_ui
                .pin_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
    }

    fn handle_editor_block_keystroke(
        &mut self,
        ks: &gpui::Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if ks.key.eq_ignore_ascii_case("backspace")
            && self
                .active_editor()
                .active_input
                .read(cx)
                .value()
                .is_empty()
        {
            let _ = self.editor_merge_with_previous(window, cx);
        } else if ks.key.eq_ignore_ascii_case("tab") {
            let delta = if ks.modifiers.shift { -1 } else { 1 };
            let _ = self.editor_adjust_indent(delta, cx);
        } else if ks.key.eq_ignore_ascii_case("up") {
            let _ = self.editor_move_focus_vertical(-1, window, cx);
        } else if ks.key.eq_ignore_ascii_case("down") {
            let _ = self.editor_move_focus_vertical(1, window, cx);
        }
    }

    fn handle_slash_nav_key(&mut self, key: &str, cx: &mut Context<Self>) {
        if key.eq_ignore_ascii_case("down") {
            if self.active_editor_mut().navigate_slash_menu(1) {
                cx.notify();
            }
        } else if key.eq_ignore_ascii_case("up") {
            if self.active_editor_mut().navigate_slash_menu(-1) {
                cx.notify();
            }
        } else if key.eq_ignore_ascii_case("escape") {
            let ed = self.active_editor_mut();
            ed.slash_open = false;
            ed.slash_filter.clear();
            cx.notify();
        }
    }

    fn handle_palette_nav_key(&mut self, key: &str, cx: &mut Context<Self>) {
        let count = collect_palette_entries(self).len();
        if key.eq_ignore_ascii_case("down") && count > 0 {
            self.tasks_ui.command_selected_idx = (self.tasks_ui.command_selected_idx + 1) % count;
            cx.notify();
        } else if key.eq_ignore_ascii_case("up") && count > 0 {
            self.tasks_ui.command_selected_idx = self
                .tasks_ui
                .command_selected_idx
                .checked_sub(1)
                .unwrap_or(count - 1);
            cx.notify();
        } else if key.eq_ignore_ascii_case("escape") {
            self.tasks_ui.command_palette = CommandPaletteState::Closed;
            cx.notify();
        }
    }

    fn subscribe_shell_inputs(
        window: &mut Window,
        cx: &mut Context<Self>,
        search_input: &Entity<InputState>,
        tasks_ui: &TasksUiState,
        notes_ui: &NotesUiState,
        diary_ui: &DiaryUiState,
        notes_editor: &BlockEditorState,
        diary_editor: &BlockEditorState,
    ) -> Vec<Subscription> {
        let sub_search =
            cx.subscribe_in(search_input, window, |this, state, event, _, inner_cx| {
                if matches!(event, InputEvent::Change) {
                    let query = state.read(inner_cx).value().to_string();
                    this.search_query.clone_from(&query);
                    if !query.trim().is_empty() && this.active_section != NavSection::AllDocs {
                        this.active_section = NavSection::AllDocs;
                    }
                    this.run_fts_search_async(query, inner_cx);
                }
            });
        let sub_tag_search = cx.subscribe_in(
            &tasks_ui.tag_search_input,
            window,
            |this, state, event, _, inner_cx| {
                if matches!(event, InputEvent::Change) {
                    this.tasks_ui.tag_filter_query = state.read(inner_cx).value().to_string();
                    inner_cx.notify();
                }
            },
        );
        let sub_board_filter = cx.subscribe_in(
            &tasks_ui.board_filter_input,
            window,
            |this, state, event, _, inner_cx| {
                if matches!(event, InputEvent::Change) {
                    this.tasks_ui.board_filter_query = state.read(inner_cx).value().to_string();
                    inner_cx.notify();
                }
            },
        );
        let sub_tag_rename = cx.subscribe_in(
            &tasks_ui.tag_rename_input,
            window,
            |this, _, event, _, inner_cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.commit_inline_tag_rename(inner_cx);
                }
            },
        );
        let sub_cmd_search = cx.subscribe_in(
            &tasks_ui.command_palette_input,
            window,
            |this, state, event, _, inner_cx| {
                if matches!(event, InputEvent::Change) {
                    let query = state.read(inner_cx).value().to_string();
                    this.tasks_ui.command_query.clone_from(&query);
                    this.tasks_ui.command_selected_idx = 0;
                    this.run_fts_search_async(query, inner_cx);
                } else if matches!(event, InputEvent::PressEnter { .. }) {
                    let entries = collect_palette_entries(this);
                    let idx = this
                        .tasks_ui
                        .command_selected_idx
                        .min(entries.len().saturating_sub(1));
                    if let Some(entry) = entries.into_iter().nth(idx) {
                        execute_palette_target(this, entry.target, inner_cx);
                    }
                }
            },
        );
        let sub_keys = cx.observe_keystrokes(|this, event, window, inner_cx| {
            this.handle_global_keystroke(&event.keystroke, window, inner_cx);
        });
        let mut all = vec![
            sub_search,
            sub_tag_search,
            sub_board_filter,
            sub_tag_rename,
            sub_cmd_search,
            sub_keys,
        ];
        all.extend(Self::subscribe_task_action_inputs(window, cx, tasks_ui));
        all.extend(Self::subscribe_editor_inputs(
            window,
            cx,
            notes_ui,
            diary_ui,
            notes_editor,
            diary_editor,
        ));
        all
    }

    fn bootstrap_workspace_async(&self, cx: &mut Context<Self>) {
        let manager = Arc::clone(&self.auth_manager);
        let fallback_vault = self.pending_vault_dir.clone();
        let preseeded_account = self.active_account.clone();
        cx.spawn(async move |this, async_cx| {
            let loaded = async_cx
                .background_executor()
                .spawn(async move {
                    let account = preseeded_account
                        .or_else(|| manager.load_offline_active_session().ok().flatten());
                    let client_config =
                        load_client_config(manager.data_dir(), manager.credential_store())
                            .ok()
                            .flatten();
                    let vault_dir = account
                        .as_ref()
                        .map_or(fallback_vault, |acc| PathBuf::from(&acc.vault_dir));
                    let (snapshot, vault_summary, gtasks_config, vault_content) = if account
                        .is_some()
                    {
                        let (snap, summary) = read_vault_blocking(&vault_dir);
                        let gtasks = load_google_tasks_sync_config(&vault_dir).unwrap_or_default();
                        let content = load_vault_content_blocking(&vault_dir);
                        (snap, summary, gtasks, content)
                    } else {
                        (
                            TasksFileSnapshot::default(),
                            VaultSummary::default(),
                            GoogleTasksSyncConfig::default(),
                            load_vault_content_blocking(&vault_dir),
                        )
                    };
                    LoadedWorkspacePayload {
                        account,
                        client_config,
                        vault_dir,
                        snapshot,
                        vault_summary,
                        gtasks_config,
                        vault_content,
                    }
                })
                .await;

            let _ = this.update(async_cx, |shell, inner_cx| {
                let has_acc = loaded.account.is_some();
                let vdir = loaded.vault_dir.clone();
                shell.active_account = loaded.account;
                shell.client_config = loaded.client_config;
                shell.pending_vault_dir = loaded.vault_dir;
                shell.snapshot = loaded.snapshot;
                shell.vault_summary = loaded.vault_summary;
                if shell.demo_sync_mode == DemoSyncMode::Normal {
                    shell.google_tasks_config = loaded.gtasks_config;
                }
                shell.project_names = compute_project_names(&shell.snapshot);
                shell.project_links = compute_project_links(&shell.snapshot);
                shell.refresh_view_cache();
                shell.apply_loaded_vault_content(loaded.vault_content, inner_cx);
                if shell.select_first_task_on_load {
                    let first_id = shell
                        .snapshot
                        .tasks
                        .iter()
                        .find(|t| t.parent_id.is_none())
                        .map(|t| t.id.clone());
                    shell.select_task(first_id, inner_cx);
                    shell.select_first_task_on_load = false;
                }
                if has_acc {
                    shell.start_tasks_file_watcher(&vdir, inner_cx);
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    fn reload_vault_async(vault_dir: PathBuf, cx: &mut Context<Self>) {
        cx.spawn(async move |this, async_cx| {
            let vdir = vault_dir.clone();
            let (snapshot, vault_summary, gtasks_config, vault_content) = async_cx
                .background_executor()
                .spawn(async move {
                    let (snap, summary) = read_vault_blocking(&vault_dir);
                    let gtasks = load_google_tasks_sync_config(&vault_dir).unwrap_or_default();
                    let content = load_vault_content_blocking(&vault_dir);
                    (snap, summary, gtasks, content)
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.snapshot = snapshot;
                shell.vault_summary = vault_summary;
                shell.google_tasks_config = gtasks_config;
                shell.last_sync_report = None;
                shell.tasks_ui.selected_task_id = None;
                shell.tasks_ui.selected_project_id = None;
                shell.project_names = compute_project_names(&shell.snapshot);
                shell.project_links = compute_project_links(&shell.snapshot);
                shell.refresh_view_cache();
                shell.apply_loaded_vault_content(vault_content, inner_cx);
                shell.start_tasks_file_watcher(&vdir, inner_cx);
                inner_cx.notify();
            });
        })
        .detach();
    }

    fn run_fts_search_async(&mut self, query: String, cx: &mut Context<Self>) {
        self.search_seq = self.search_seq.wrapping_add(1);
        let seq = self.search_seq;
        if query.trim().is_empty() {
            self.search_hits.clear();
            cx.notify();
            return;
        }
        let vault_dir = self.active_vault_path();
        cx.spawn(async move |this, async_cx| {
            let hits = async_cx
                .background_executor()
                .spawn(async move {
                    VaultSearchIndex::open_for_vault(&vault_dir)
                        .and_then(|db| db.search(&query, 20))
                        .unwrap_or_default()
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                if shell.search_seq == seq {
                    shell.search_hits = hits;
                    inner_cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn active_vault_path(&self) -> PathBuf {
        self.active_account.as_ref().map_or_else(
            || self.pending_vault_dir.clone(),
            |acc| PathBuf::from(&acc.vault_dir),
        )
    }

    pub(crate) fn start_google_sign_in(&mut self, cx: &mut Context<Self>) {
        if self.oauth_cancel_flag.is_some() {
            return;
        }
        let strings = desktop_strings_for(self.locale);
        let Some(cfg) = self.client_config.clone() else {
            self.status_note = Some(strings.auth_missing_client_id.to_string());
            cx.notify();
            return;
        };

        let cancel_flag = Arc::new(AtomicBool::new(false));
        self.oauth_cancel_flag = Some(Arc::clone(&cancel_flag));
        self.status_note = None;
        cx.notify();

        let manager = Arc::clone(&self.auth_manager);
        let preferred_vault = self.pending_vault_override.clone();
        let locale = self.locale;
        let theme = if self.is_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };

        cx.spawn(async move |this, async_cx| {
            let outcome = async_cx
                .background_executor()
                .spawn(async move {
                    let rt = crate::runtime::shared_tokio_runtime().map_err(|err| {
                        notoplus_platform::PlatformError::Operation {
                            operation: "tokio_runtime",
                            detail: err,
                        }
                    })?;
                    rt.block_on(run_google_pkce_sign_in_async(
                        &manager,
                        &cfg,
                        preferred_vault.as_deref(),
                        locale,
                        theme,
                        cancel_flag,
                    ))
                })
                .await;

            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.oauth_cancel_flag = None;
                match outcome {
                    Ok(account) => {
                        let vault_path = PathBuf::from(&account.vault_dir);
                        shell.active_account = Some(account);
                        shell.pending_vault_dir.clone_from(&vault_path);
                        shell.pending_vault_override = None;
                        shell.active_section = NavSection::AllDocs;
                        shell.status_note = None;
                        Self::reload_vault_async(vault_path, inner_cx);
                    }
                    Err(err) => {
                        shell.status_note = Some(err.to_string());
                    }
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn cancel_google_sign_in(&mut self, cx: &mut Context<Self>) {
        if let Some(flag) = self.oauth_cancel_flag.as_ref() {
            flag.store(true, Ordering::Relaxed);
        }
        self.oauth_cancel_flag = None;
        cx.notify();
    }

    pub(crate) fn pick_vault_directory_async(&mut self, cx: &mut Context<Self>) {
        self.flush_dirty_editors_blocking(cx);
        let strings = desktop_strings_for(self.locale);
        let title = strings.auth_choose_vault;
        let initial = self.active_vault_path();
        let manager = Arc::clone(&self.auth_manager);
        let has_account = self.active_account.is_some();
        let theme = if self.is_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        let locale = self.locale;

        cx.spawn(async move |this, async_cx| {
            let picked: notoplus_platform::PlatformResult<
                Option<(PathBuf, Option<PublicGoogleAccount>)>,
            > = async_cx
                .background_executor()
                .spawn(async move {
                    let selected = pick_vault_folder(title, Some(&initial))?;
                    if let Some(dir) = selected.as_ref() {
                        let _ = ensure_vault_structure(dir);
                        if has_account {
                            let updated = manager
                                .set_active_vault_dir(dir, theme, locale)
                                .map_err(|e| notoplus_platform::PlatformError::Operation {
                                    operation: "set_active_vault_dir",
                                    detail: e.to_string(),
                                })?;
                            return Ok(Some((dir.clone(), Some(updated))));
                        }
                    }
                    Ok(selected.map(|dir| (dir, None)))
                })
                .await;

            let _ = this.update(async_cx, |shell, inner_cx| {
                match picked {
                    Ok(Some((dir, maybe_acc))) => {
                        if let Some(acc) = maybe_acc {
                            shell.active_account = Some(acc);
                            shell.pending_vault_override = None;
                        } else {
                            shell.pending_vault_override = Some(dir.clone());
                        }
                        shell.pending_vault_dir.clone_from(&dir);
                        shell.status_note = None;
                        if shell.active_account.is_some() {
                            Self::reload_vault_async(dir, inner_cx);
                        }
                    }
                    Ok(None) => {}
                    Err(err) => {
                        shell.status_note = Some(err.to_string());
                    }
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn sign_out_google(&mut self, cx: &mut Context<Self>) {
        self.flush_dirty_editors_blocking(cx);
        let manager = Arc::clone(&self.auth_manager);
        cx.spawn(async move |this, async_cx| {
            let res = async_cx
                .background_executor()
                .spawn(async move { manager.sign_out_active() })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                match res {
                    Ok(()) => {
                        shell.active_account = None;
                        shell.snapshot = TasksFileSnapshot::default();
                        shell.vault_summary = VaultSummary::default();
                        shell.project_names.clear();
                        shell.project_links.clear();
                        shell.google_tasks_config = GoogleTasksSyncConfig::default();
                        shell.last_sync_report = None;
                        shell.tasks_ui.tasks_watcher = None;
                        shell.tasks_ui.selected_task_id = None;
                        shell.tasks_ui.selected_project_id = None;
                        shell.refresh_view_cache();
                        shell.status_note = None;
                    }
                    Err(err) => {
                        shell.status_note = Some(err.to_string());
                    }
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn refresh_view_cache(&mut self) {
        self.project_links = compute_project_links(&self.snapshot);
        self.cached_view = compute_view(
            &self.snapshot,
            self.task_tab,
            self.tasks_ui.selected_date,
            self.tasks_ui.completed_visibility == CompletedVisibility::Hide,
            self.locale,
        );
    }

    fn start_local_reminder_scheduler(cx: &mut Context<Self>) {
        cx.spawn(async move |this, async_cx| {
            loop {
                async_cx
                    .background_executor()
                    .timer(std::time::Duration::from_secs(30))
                    .await;
                let maybe_work = this.update(async_cx, |shell, inner_cx| {
                    let _ = shell.active_account.as_ref()?;
                    let now_ms = Local::now().timestamp_millis();
                    let alerts = mark_due_reminders_triggered(&mut shell.snapshot, now_ms);
                    if alerts.is_empty() {
                        return None;
                    }
                    let _ = shell.dirty_tracker.mark_dirty();
                    if let Some(first) = alerts.first() {
                        shell.status_note =
                            Some(format!("Reminder ({}): {}", first.time_label, first.title));
                    }
                    inner_cx.notify();
                    Some((
                        shell.active_vault_path().join("task").join("tasks.json"),
                        shell.snapshot.clone(),
                        alerts,
                    ))
                });
                let Ok(work_opt) = maybe_work else {
                    break;
                };
                if let Some((tasks_path, snap, alerts)) = work_opt {
                    async_cx
                        .background_executor()
                        .spawn(async move {
                            let _ = save_tasks_snapshot(&tasks_path, &snap);
                            for alert in alerts {
                                let _ = send_local_task_toast(&TaskToastPayload {
                                    title: alert.title,
                                    body: format!("{} • {}", alert.project_label, alert.time_label),
                                    attribution: "NotoPlus".to_string(),
                                });
                            }
                        })
                        .await;
                }
            }
        })
        .detach();
    }

    fn render_title_tabs(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = palette(self.is_dark);
        let strings = desktop_strings_for(self.locale);
        if self.active_account.is_none() {
            return div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(svg_icon("icons/logo.svg", 16.0, p.foreground))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(p.foreground)
                        .child(strings.app_name),
                )
                .into_any_element();
        }
        let docs_active = self.active_section == NavSection::AllDocs;
        let tasks_active = self.active_section == NavSection::Tasks;

        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(svg_icon("icons/logo.svg", 16.0, p.foreground))
            .child(title_tab_button(
                (
                    "title-tab-docs",
                    "icons/file-text.svg",
                    strings.nav_all_docs,
                    NavSection::AllDocs,
                ),
                docs_active,
                p,
                cx,
            ))
            .child(title_tab_button(
                (
                    "title-tab-tasks",
                    "icons/timeline.svg",
                    strings.nav_tasks,
                    NavSection::Tasks,
                ),
                tasks_active,
                p,
                cx,
            ))
            .into_any_element()
    }

    fn render_title_actions(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = palette(self.is_dark);
        let strings = desktop_strings_for(self.locale);
        let theme_icon = if self.is_dark {
            "icons/sun.svg"
        } else {
            "icons/moon.svg"
        };
        let locale_label = if self.locale == LocaleMode::Vi {
            "VI"
        } else {
            "EN"
        };

        let mut row = div().flex().items_center().gap(px(6.));
        if let Some(account) = self.active_account.as_ref() {
            let pending_dirty = self.dirty_tracker.pending_changes();
            let sync_label = if self.sync_state == SyncRunState::Syncing {
                strings.action_syncing.to_string()
            } else if pending_dirty > 0 {
                format!("{} ({pending_dirty})", strings.action_sync_now)
            } else {
                strings.action_sync_now.to_string()
            };
            row = row.child(pill_chip(account.email.clone(), p)).child(
                div()
                    .id("btn-manual-sync")
                    .h(px(24.))
                    .px(px(8.))
                    .rounded(px(6.))
                    .bg(if pending_dirty > 0 { p.primary } else { p.card })
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, inner_cx| {
                        this.trigger_manual_sync(inner_cx);
                    }))
                    .child(svg_icon(
                        "icons/refresh.svg",
                        13.0,
                        if pending_dirty > 0 {
                            p.primary_fg
                        } else {
                            p.muted_fg
                        },
                    ))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(if pending_dirty > 0 {
                                p.primary_fg
                            } else {
                                p.foreground
                            })
                            .child(sync_label),
                    ),
            );
        }

        row.child(
            div()
                .id("btn-locale-toggle")
                .h(px(24.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, window, inner_cx| {
                    this.locale = match this.locale {
                        LocaleMode::Vi => LocaleMode::En,
                        LocaleMode::En => LocaleMode::Vi,
                    };
                    let new_strings = desktop_strings_for(this.locale);
                    this.search_input.update(inner_cx, |state, c| {
                        state.set_placeholder(new_strings.vault_search_placeholder, window, c);
                    });
                    this.tasks_ui
                        .refresh_placeholders(new_strings, window, inner_cx);
                    this.notes_ui
                        .refresh_placeholders(new_strings, window, inner_cx);
                    this.diary_ui
                        .refresh_placeholders(new_strings, window, inner_cx);
                    this.refresh_view_cache();
                    inner_cx.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(locale_label),
                ),
        )
        .child(
            div()
                .id("btn-theme-toggle")
                .size(px(24.))
                .rounded(px(6.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, window, inner_cx| {
                    this.is_dark = !this.is_dark;
                    apply_notoplus_theme(this.is_dark, Some(window), inner_cx);
                    inner_cx.notify();
                }))
                .child(svg_icon(theme_icon, 14.0, p.foreground)),
        )
        .into_any_element()
    }

    fn render_title_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        TitleBar::new()
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pr(px(8.))
                    .child(self.render_title_tabs(cx))
                    .child(self.render_title_actions(cx)),
            )
            .into_any_element()
    }

    fn render_top_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = palette(self.is_dark);
        let strings = desktop_strings_for(self.locale);
        let breadcrumb = match self.active_section {
            NavSection::AllDocs => strings.nav_all_docs,
            NavSection::Tasks => strings.nav_tasks,
            NavSection::Diary => strings.nav_diary,
            NavSection::Templates => strings.nav_templates,
            NavSection::Trash => strings.nav_trash,
            NavSection::UserGuide => strings.nav_user_guide,
            NavSection::GoogleAuth => strings.nav_google_account,
        };

        div()
            .h(px(48.))
            .px(px(16.))
            .bg(p.muted)
            .border_b_1()
            .border_color(p.border)
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(svg_icon("icons/folder.svg", 15.0, p.muted_fg))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(p.foreground)
                            .child(breadcrumb),
                    ),
            )
            .child(
                div().w(px(340.)).child(
                    Input::new(&self.search_input)
                        .prefix(svg_icon("icons/search.svg", 14.0, p.muted_fg))
                        .cleanable(true),
                ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .id("cmd-palette-trigger")
                            .h(px(26.))
                            .px(px(8.))
                            .rounded(px(6.))
                            .bg(p.card)
                            .border_1()
                            .border_color(p.border)
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, window, inner_cx| {
                                this.toggle_command_palette(inner_cx);
                                if this.tasks_ui.command_palette == CommandPaletteState::Open {
                                    this.tasks_ui
                                        .command_palette_input
                                        .update(inner_cx, |s, c| s.focus(window, c));
                                }
                            }))
                            .child(svg_icon("icons/command.svg", 13.0, p.muted_fg))
                            .child(
                                div()
                                    .text_size(px(FS_XS))
                                    .text_color(p.muted_fg)
                                    .child("Ctrl+K"),
                            ),
                    )
                    .child(pill_chip(strings.manual_sync_badge, p)),
            )
            .into_any_element()
    }
}

impl Render for NotoShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.flush_pending_detail_inputs(window, cx);
        self.flush_editor_inputs(window, cx);
        let p = palette(self.is_dark);
        let strings = desktop_strings_for(self.locale);
        let title_bar = self.render_title_bar(cx);
        let vault_display = self.active_vault_path().to_string_lossy().to_string();
        let auth_props = AuthViewProps {
            strings,
            p,
            vault_dir_display: &vault_display,
            active_account: self.active_account.as_ref(),
            is_signing_in: self.oauth_cancel_flag.is_some(),
            has_client_id: self.client_config.is_some(),
            status_note: self.status_note.as_deref(),
            gtasks_config: &self.google_tasks_config,
            last_sync_report: self.last_sync_report.as_ref(),
            pending_dirty: self.dirty_tracker.pending_changes(),
            projects: &self.snapshot.projects,
        };

        if self.active_account.is_none() {
            return div()
                .id("noto-shell-unauthed-root")
                .size_full()
                .flex()
                .flex_col()
                .bg(p.bg)
                .text_color(p.foreground)
                .child(title_bar)
                .child(build_auth_onboarding_gate(&auth_props, cx))
                .into_any_element();
        }

        self.render_authenticated_workspace(title_bar, &auth_props, cx)
    }
}

impl NotoShell {
    fn render_status_note_banner(
        &self,
        p: crate::theme::NotoPalette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let note_msg = self
            .status_note
            .as_deref()
            .filter(|s| !s.is_empty() && self.active_section != NavSection::GoogleAuth)?;
        Some(
            div()
                .w_full()
                .px(px(16.))
                .py(px(6.))
                .bg(p.muted)
                .border_b_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(note_msg.to_string()),
                )
                .child(
                    div()
                        .id("btn-dismiss-status-note")
                        .size(px(20.))
                        .rounded(px(4.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.hover))
                        .on_click(cx.listener(|this, _, _, inner_cx| {
                            this.status_note = None;
                            inner_cx.notify();
                        }))
                        .child(svg_icon("icons/x.svg", 12.0, p.muted_fg)),
                )
                .into_any_element(),
        )
    }

    fn render_authenticated_workspace(
        &self,
        title_bar: AnyElement,
        auth_props: &AuthViewProps<'_>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = auth_props.p;
        let strings = auth_props.strings;
        let top_bar = self.render_top_bar(cx);
        let summary = WorkspaceViewSummary {
            section: self.active_section,
            timeline_today_count: self.cached_view.timeline_today_count,
            inbox_count: self.cached_view.inbox_count,
            vault_summary: &self.vault_summary,
            search_query: &self.search_query,
            search_hits: &self.search_hits,
            status_note: self.status_note.as_deref(),
        };
        let entity_for_auth = cx.entity().downgrade();
        let main_content = if self.active_section == NavSection::Tasks {
            render_tasks_workspace(
                self,
                self.cached_view.timeline_today_count,
                self.cached_view.inbox_count,
                self.cached_view.overdue_count,
                p,
                cx,
            )
        } else {
            build_main_content(
                self,
                &summary,
                auth_props,
                move |_w, app| {
                    let _ = entity_for_auth.update(app, |this, inner_cx| {
                        this.active_section = NavSection::GoogleAuth;
                        inner_cx.notify();
                    });
                },
                cx,
            )
        };
        let sidebar_cfg = SidebarConfig {
            strings,
            active: self.active_section,
            p,
            width_px: self.tasks_ui.sidebar_width_px,
            projects: &self.project_links,
        };
        let sidebar = build_sidebar(
            &sidebar_cfg,
            move |sec, _w, inner_cx| {
                inner_cx.entity().update(inner_cx, |this: &mut Self, c| {
                    this.active_section = sec;
                    c.notify();
                });
            },
            move |project_id, inner_cx| {
                inner_cx.entity().update(inner_cx, |this: &mut Self, c| {
                    this.jump_to_project_board(project_id, c);
                });
            },
            |_w, inner_cx| {
                inner_cx
                    .spawn(async move |this, async_cx| {
                        let result = async_cx
                            .background_executor()
                            .spawn(async move { launch_widget_app() })
                            .await;
                        if let Err(err) = result {
                            let _ = this.update(async_cx, |shell, c| {
                                shell.status_note = Some(err.to_string());
                                c.notify();
                            });
                        }
                    })
                    .detach();
            },
            cx,
        );

        let mut content_col = div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(top_bar);
        if let Some(banner) = self.render_status_note_banner(p, cx) {
            content_col = content_col.child(banner);
        }
        content_col = content_col.child(
            div()
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .flex()
                .child(main_content),
        );

        let mut root = div()
            .id("noto-shell-root")
            .track_focus(&self.focus_handle)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.bg)
            .text_color(p.foreground)
            .child(title_bar)
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .flex()
                    .overflow_hidden()
                    .child(sidebar)
                    .child(render_sidebar_resize_handle(p, cx))
                    .child(content_col),
            );
        if self.tasks_ui.command_palette == CommandPaletteState::Open {
            root = root.child(render_command_palette_overlay(self, p, cx));
        }
        root.into_any_element()
    }
}

fn render_sidebar_resize_handle(
    p: crate::theme::NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .id("sidebar-resize-handle")
        .w(px(5.))
        .h_full()
        .flex_shrink_0()
        .cursor_col_resize()
        .hover(move |s| s.bg(p.ring))
        .on_click(cx.listener(|this, _, _, inner_cx| {
            this.tasks_ui.sidebar_width_px = if this.tasks_ui.sidebar_width_px < 235.0 {
                252.0
            } else if this.tasks_ui.sidebar_width_px < 280.0 {
                296.0
            } else {
                216.0
            };
            inner_cx.notify();
        }))
        .into_any_element()
}

pub(crate) fn init_component_system(cx: &mut App) {
    gpui_component::init(cx);
}
