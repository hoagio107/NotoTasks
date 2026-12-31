//! Central application state mirroring GPUI `apps/tasks-desktop` Fern 4-column architecture 1:1.

use crate::actions::Action;
use crate::modal_state::{
    CalendarHoverState, CloudOnboardingPrompt, ConfirmModalState, ContextSubmenuState,
    DetailPickerState, FocusPresetTab, FocusSidePanel, GanttScale, HabitEditorState,
    ProjectEditorState, SettingsSyncSubTab, StatsChartMode, TagEditorState, ToolbarFilterLevel3,
    ToolbarLevel2,
};
use crate::runtime_io::SerializedTasksWriter;
use chrono::{Datelike, Days, Local, NaiveDate};
use notoplus_auth::{GoogleOAuthClientConfig, PCloudAccountMeta, PublicGoogleAccount};
use notoplus_d2d::color::{Color, GlassPalette, accent_for_preset, extract_wallpaper_accent};
use notoplus_d2d::geom::Point;
use notoplus_d2d::text_edit::TextBuffer;
use notoplus_d2d::ui::{FrameOutput, UiState};
use notoplus_domain::models::{
    AttachmentRecord, CloudSyncProvider, DesktopPrefs, FocusSessionRecord, GlassMode,
    HabitFrequency, HabitGoalType, HabitRecord, HabitTimeOfDay, LocaleMode, NotificationKind,
    Priority, ProjectRecord, RepeatConfig, RepeatUnit, StoredNotification, TasksFileSnapshot,
    ThemeMode,
};
use notoplus_domain::recurrence::naive_date_to_local_midnight_ms;
use notoplus_domain::tasks_analytics::{StatisticsRange, TagSortOrder};
use notoplus_storage::{VaultProfileKey, WorkspaceWatcher};
use notoplus_sync::{
    AutoSyncRuntimeState, DirtyTracker, GoogleTasksSyncConfig, ReleaseInfo, SyncRemoteCache,
    SyncReport, SyncSingleFlight,
};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// Top-level sections pinned along the 62px Fern Left Icon Rail (1:1 GPUI `NavSection`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum NavSection {
    #[default]
    Tasks,
    Projects,
    Recurring,
    Calendar,
    Habits,
    Focus,
    Kanban,
    Statistics,
}

/// Smart Lists, Tags, and Archive views inside the collapsible Tasks Sidebar (1:1 GPUI `TaskSubTab`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum TaskSubTab {
    #[default]
    Today,
    Tomorrow,
    Next7Days,
    Inbox,
    All,
    Overdue,
    TagFilter,
    Completed,
    WontDo,
    Trash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ProjectViewMode {
    #[default]
    List,
    Kanban,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum GlobalKanbanMode {
    #[default]
    ByProject,
    ByPriority,
    BySchedule,
    Eisenhower,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum SidebarCalSubView {
    #[default]
    Date,
    MonthGrid,
    YearGrid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum CalendarMode {
    #[default]
    Week,
    Month,
    Gantt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum SettingsCategory {
    #[default]
    General,
    Appearance,
    Sync,
    Notifications,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum NotificationsFilterTab {
    #[default]
    All,
    Unread,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum QuickAddSubPopover {
    Schedule,
    Time,
    Duration,
    Priority,
    Reminder,
    Tags,
    Repeat,
    Project,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum DetailPopoverKind {
    Date,
    Time,
    Duration,
    Reminder,
    Priority,
    Repeat,
    Tags,
    Project,
    MoreMenu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum InputTarget {
    Search,
    ProjectSearch,
    MoveTasksSearch,
    TagSearch,
    FocusPresetName,
    UpdateRepo,
    PCloudClientId,
    PCloudRedirectUrl,
    QuickAddTitle,
    QuickAddDesc,
    QuickAddSubtask,
    QuickAddNestedSub,
    QuickAddSearch,
    QuickAddCustomDur,
    QuickAddRemCustomVal,
    QuickAddRemCustomTime,
    QuickAddTimeHh,
    QuickAddTimeMm,
    DetailTitle,
    DetailDesc,
    SubtaskAdd,
    DetailSubtaskRename,
    DetailNestedSub,
    DetailPickerSearch,
    DetailCustomDur,
    DetailRemCustomVal,
    DetailRemCustomTime,
    DetailTimeHh,
    DetailTimeMm,
    RepeatInterval,
    RepeatStartDate,
    RepeatEndOcc,
    RepeatEndDate,
    ContextSubmenuSearch,
    HabitName,
    HabitNote,
    HabitEditorName,
    HabitEditorDesc,
    HabitEditorTarget,
    HabitEditorUnit,
    HabitEditorRemTime,
    ProjectName,
    ProjectEditorName,
    SectionName,
    InlineSectionRename,
    InlineSectionAddTask,
    TagEditorName,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Rich Quick Add state holds orthogonal date/time/reminder/subtask toggles"
)]
#[derive(Debug, Clone)]
pub(crate) struct QuickAddRichState {
    pub modal_open: bool,
    pub title: TextBuffer,
    pub desc: TextBuffer,
    pub subtask_input: TextBuffer,
    pub subtasks: Vec<crate::modal_state::QuickAddSubtaskDraft>,
    pub show_subtasks_area: bool,
    pub adding_child_for: Option<usize>,
    pub nested_sub_input: TextBuffer,
    pub date_val: Option<NaiveDate>,
    pub end_date_val: Option<NaiveDate>,
    pub multi_day: bool,
    pub cal_month: NaiveDate,
    pub cal_sub_view: SidebarCalSubView,
    pub time_hm: Option<(u32, u32)>,
    pub time_picking_minutes: bool,
    pub time_keyboard_mode: bool,
    pub time_hh_buf: TextBuffer,
    pub time_mm_buf: TextBuffer,
    pub duration_mins: Option<u32>,
    pub dur_custom_buf: TextBuffer,
    pub dur_unit: crate::modal_state::DurationUnit,
    pub priority: Priority,
    pub reminder_offsets: Vec<i64>,
    pub is_alarm: bool,
    pub reminder_constant: bool,
    pub reminder_custom_open: bool,
    pub reminder_custom_val: TextBuffer,
    pub reminder_custom_unit: crate::modal_state::DurationUnit,
    pub reminder_custom_time: TextBuffer,
    pub repeat_config: Option<RepeatConfig>,
    pub tags: Vec<String>,
    pub attachments: Vec<AttachmentRecord>,
    pub project_id: Option<String>,
    pub search_buf: TextBuffer,
    pub active_sub_popover: Option<QuickAddSubPopover>,
}

impl Default for QuickAddRichState {
    fn default() -> Self {
        let today = Local::now().date_naive();
        let cal_month = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
        Self {
            modal_open: false,
            title: TextBuffer::new(false),
            desc: TextBuffer::new(true),
            subtask_input: TextBuffer::new(false),
            subtasks: Vec::new(),
            show_subtasks_area: false,
            adding_child_for: None,
            nested_sub_input: TextBuffer::new(false),
            date_val: None,
            end_date_val: None,
            multi_day: false,
            cal_month,
            cal_sub_view: SidebarCalSubView::Date,
            time_hm: None,
            time_picking_minutes: false,
            time_keyboard_mode: false,
            time_hh_buf: TextBuffer::from_text("09", false),
            time_mm_buf: TextBuffer::from_text("00", false),
            duration_mins: None,
            dur_custom_buf: TextBuffer::new(false),
            dur_unit: crate::modal_state::DurationUnit::Minutes,
            priority: Priority::None,
            reminder_offsets: Vec::new(),
            is_alarm: false,
            reminder_constant: false,
            reminder_custom_open: false,
            reminder_custom_val: TextBuffer::from_text("15", false),
            reminder_custom_unit: crate::modal_state::DurationUnit::Minutes,
            reminder_custom_time: TextBuffer::from_text("09:00", false),
            repeat_config: None,
            tags: Vec::new(),
            attachments: Vec::new(),
            project_id: None,
            search_buf: TextBuffer::new(false),
            active_sub_popover: None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct DetailDraft {
    pub task_id: String,
    pub title: TextBuffer,
    pub description: TextBuffer,
    pub subtask_input: TextBuffer,
    pub renaming_subtask: Option<(String, TextBuffer)>,
    pub adding_child_for: Option<(String, TextBuffer)>,
}

#[derive(Debug, Clone)]
pub(crate) struct PomodoroState {
    pub is_stopwatch: bool,
    pub running: bool,
    pub total_secs: u32,
    pub remaining_secs: u32,
    pub elapsed_secs: u32,
    pub active_preset_id: String,
    pub linked_task_id: Option<String>,
    pub started_at_ms: Option<i64>,
    pub side_panel_open: bool,
}

impl Default for PomodoroState {
    fn default() -> Self {
        Self {
            is_stopwatch: false,
            running: false,
            total_secs: 25 * 60,
            remaining_secs: 25 * 60,
            elapsed_secs: 0,
            active_preset_id: "preset-deep-work".to_string(),
            linked_task_id: None,
            started_at_ms: None,
            side_panel_open: true,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct StatusToast {
    pub text: String,
    pub is_error: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct ContextMenuState {
    pub task_id: String,
    pub anchor: Point,
}

#[derive(Debug, Clone)]
pub(crate) struct DeleteConfirmState {
    pub task_id: String,
    pub title: String,
    pub is_recurring: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ActiveAlarmAlert {
    pub(crate) task_id: String,
    pub(crate) reminder_id: String,
    pub(crate) title: String,
    pub(crate) time_label: String,
    pub(crate) snooze_minutes: u32,
    pub(crate) constant: bool,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct UpdaterUiState {
    pub checking: bool,
    pub downloading: bool,
    pub restarting: bool,
    pub status_message: String,
    pub latest_version: Option<String>,
    pub release_url: Option<String>,
    pub release_notes: Option<String>,
    pub available_release: Option<Box<ReleaseInfo>>,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Top-level Fern shell state tracks orthogonal section, modal, sidebar, and sync flags"
)]
pub(crate) struct AppState {
    pub data_dir: PathBuf,
    pub vault_dir: PathBuf,
    pub active_profile_key: VaultProfileKey,
    pub vault_generation: u64,
    pub prefs_path: PathBuf,
    pub hlc_node_id: String,
    pub snapshot: TasksFileSnapshot,
    pub prefs: DesktopPrefs,
    pub known_disk_prefs: DesktopPrefs,
    pub undo_stack: Vec<TasksFileSnapshot>,
    pub redo_stack: Vec<TasksFileSnapshot>,

    // Fern 4-column navigation state
    pub active_section: NavSection,
    pub task_tab: TaskSubTab,
    pub selected_tag_filter: Option<String>,
    pub selected_project_id: Option<String>,
    pub show_archived_projects: bool,
    pub project_view_mode: ProjectViewMode,
    pub global_kanban_mode: GlobalKanbanMode,

    // Sidebar mini calendar & lists state
    pub sidebar_collapsed: bool,
    pub sidebar_cal_anchor: NaiveDate,
    pub sidebar_cal_sub_view: SidebarCalSubView,
    pub lists_tags_collapsed: bool,

    // Task view state
    pub collapsed_groups: HashSet<String>,
    pub expanded_subtasks: HashSet<String>,
    pub is_selecting_mode: bool,
    pub selected_task_ids: HashSet<String>,
    pub show_toolbar_popover: bool,

    // Secondary views state
    pub calendar_mode: CalendarMode,
    pub calendar_month: NaiveDate,
    pub selected_date: NaiveDate,
    pub gantt_start_date: NaiveDate,
    pub stats_range: StatisticsRange,
    pub habit_date: NaiveDate,
    pub habit_cal_month: NaiveDate,
    pub selected_habit_id: Option<String>,

    // Modals & Popovers
    pub search_modal_open: bool,
    pub settings_open: bool,
    pub settings_category: SettingsCategory,
    pub account_popover_open: bool,
    pub cloud_onboarding: Option<CloudOnboardingPrompt>,
    pub pending_wipe_confirm: Option<CloudSyncProvider>,
    pub notifications_open: bool,
    pub notifications_tab: NotificationsFilterTab,
    pub notifications: Vec<StoredNotification>,
    pub new_project_modal_open: bool,
    pub new_habit_modal_open: bool,
    pub delete_confirm: Option<DeleteConfirmState>,
    pub context_menu: Option<ContextMenuState>,
    pub detail_popover: Option<DetailPopoverKind>,
    pub toast: Option<StatusToast>,

    // Text Buffers
    pub search_buf: TextBuffer,
    pub project_search_buf: TextBuffer,
    pub quick_add: QuickAddRichState,
    pub detail_draft: Option<DetailDraft>,
    pub habit_name_buf: TextBuffer,
    pub habit_note_buf: TextBuffer,
    pub project_name_buf: TextBuffer,
    pub section_name_buf: TextBuffer,
    pub active_input: Option<InputTarget>,

    // Pomodoro, Theme, Sync, Platform
    pub pomodoro: PomodoroState,
    pub system_dark: bool,
    pub system_animations: bool,
    pub system_transparency: bool,
    pub wallpaper_accent: Option<Color>,
    pub active_google: Option<PublicGoogleAccount>,
    pub client_config: Option<GoogleOAuthClientConfig>,
    pub pcloud_meta: Option<PCloudAccountMeta>,
    pub google_tasks_config: GoogleTasksSyncConfig,
    pub syncing: bool,
    pub connecting_auth: bool,
    pub startup_enabled: bool,
    pub startup_minimized: bool,
    pub widget_startup_enabled: bool,
    pub reminder_daemon_startup_enabled: bool,
    pub last_sync_report: Option<SyncReport>,
    pub updater: UpdaterUiState,
    pub dirty_tracker: DirtyTracker,
    pub single_flight: SyncSingleFlight,
    pub fired_due_keys: HashSet<String>,
    pub active_alarms: Vec<ActiveAlarmAlert>,

    // Data safety, serialized persistence & sync runtime
    pub corrupt_tasks_load_error: Option<String>,
    pub tasks_writer: SerializedTasksWriter,
    pub prefs_watcher: Option<Arc<WorkspaceWatcher>>,
    pub sync_remote_cache: SyncRemoteCache,
    pub auto_sync: AutoSyncRuntimeState,
    pub detail_dirty_since_ms: Option<i64>,
    pub settings_draft_snapshot: Option<DesktopPrefs>,
    pub gtasks_scope_required: bool,
    pub oauth_cancel_flag: Option<Arc<AtomicBool>>,
    pub last_auto_spawn_date: Option<NaiveDate>,
    pub last_daily_digest_date: Option<NaiveDate>,
    pub tablet_sidebar_open: bool,
    pub was_tablet_viewport: bool,
    pub window_is_maximized: bool,
    pub window_active: bool,

    // Phase 3-6 rich parity view & modal state
    pub gantt_scale: GanttScale,
    pub gantt_collapsed_projects: HashSet<String>,
    pub calendar_quiet_hours_expanded: bool,
    pub calendar_hover: Option<CalendarHoverState>,
    pub expanded_recurring_series: HashSet<String>,
    pub recurring_group_by_status: bool,
    pub today_habits_collapsed: bool,
    pub show_archived_habits: bool,
    pub stats_chart_mode: StatsChartMode,
    pub stats_hover_bucket: Option<usize>,
    pub tag_sort_order: TagSortOrder,
    pub tag_search_buf: TextBuffer,
    pub show_tag_sort_popover: bool,
    pub toolbar_level2: Option<ToolbarLevel2>,
    pub toolbar_filter_level3: Option<ToolbarFilterLevel3>,
    pub context_submenu: Option<ContextSubmenuState>,
    pub project_context_menu: Option<(String, Point)>,
    pub project_editor: Option<ProjectEditorState>,
    pub habit_editor: Option<HabitEditorState>,
    pub tag_editor: Option<TagEditorState>,
    pub confirm_modal: Option<ConfirmModalState>,
    pub move_tasks_modal_open: bool,
    pub move_tasks_search_buf: TextBuffer,
    pub inline_section_rename: Option<(String, TextBuffer)>,
    pub inline_section_add_task: Option<(Option<String>, TextBuffer)>,
    pub inline_new_section_open: bool,
    pub detail_picker: DetailPickerState,
    pub focus_side_panel: FocusSidePanel,
    pub focus_preset_tab: FocusPresetTab,
    pub focus_preset_input: TextBuffer,
    pub focus_ticking_sound: bool,
    pub focus_presets_picker_open: bool,
    pub settings_sync_sub_tab: SettingsSyncSubTab,
    pub update_repo_buf: TextBuffer,
    pub pcloud_client_id_buf: TextBuffer,
    pub pcloud_redirect_buf: TextBuffer,
    pub live_task_search_query: String,

    pub ui_state: UiState,
    pub last_frame: FrameOutput<Action>,
    pub is_demo: bool,
    pub force_quit: bool,
}

impl AppState {
    /// Removes active in-app alarm alerts whose task has been completed, cancelled, trashed,
    /// or whose reminder has been dismissed/snoozed into the future (locally or via cloud sync),
    /// returning the resolved `(task_id, reminder_id)` pairs so live Windows alarm toasts can be silenced.
    pub(crate) fn prune_resolved_active_alarms(&mut self) -> Vec<(String, String)> {
        let now_ms = Local::now().timestamp_millis();
        let mut resolved = Vec::new();
        self.active_alarms.retain(|alarm| {
            let keep = self
                .snapshot
                .tasks
                .iter()
                .find(|t| t.id == alarm.task_id)
                .is_some_and(|task| {
                    if task.completed || task.is_cancelled() || task.is_trashed() {
                        return false;
                    }
                    let Some(rem) = task
                        .reminders
                        .as_ref()
                        .and_then(|list| list.iter().find(|r| r.id == alarm.reminder_id))
                    else {
                        return false;
                    };
                    if rem.status.as_deref() == Some("dismissed") {
                        return false;
                    }
                    if rem.status.as_deref() == Some("snoozed")
                        && rem.snoozed_until.is_some_and(|until| until > now_ms)
                    {
                        return false;
                    }
                    true
                });
            if !keep {
                resolved.push((alarm.task_id.clone(), alarm.reminder_id.clone()));
            }
            keep
        });
        resolved
    }

    /// Finds `(task_id, reminder_id)` pairs for alarm reminders that transitioned from active to
    /// completed/cancelled/trashed/dismissed between `prev` and `next` snapshots (for silencing
    /// OS alarm toasts even if they were originally fired before a restart or by `reminder-daemon`).
    pub(crate) fn collect_newly_resolved_alarm_reminders(
        prev: &TasksFileSnapshot,
        next: &TasksFileSnapshot,
    ) -> Vec<(String, String)> {
        let mut resolved = Vec::new();
        for old_task in &prev.tasks {
            if old_task.completed || old_task.is_cancelled() || old_task.is_trashed() {
                continue;
            }
            let Some(old_rems) = old_task.reminders.as_ref() else {
                continue;
            };
            let new_task = next.tasks.iter().find(|t| t.id == old_task.id);
            let task_done =
                new_task.is_none_or(|t| t.completed || t.is_cancelled() || t.is_trashed());
            for old_rem in old_rems {
                let is_alarm =
                    old_rem.is_alarm.unwrap_or(false) || old_rem.constant.unwrap_or(false);
                if !is_alarm || old_rem.status.as_deref() == Some("dismissed") {
                    continue;
                }
                let rem_dismissed = new_task
                    .and_then(|t| t.reminders.as_ref())
                    .and_then(|rems| rems.iter().find(|r| r.id == old_rem.id))
                    .is_none_or(|r| {
                        r.status.as_deref() == Some("dismissed")
                            || r.status.as_deref() == Some("snoozed")
                    });
                if task_done || rem_dismissed {
                    resolved.push((old_task.id.clone(), old_rem.id.clone()));
                }
            }
        }
        resolved
    }

    #[must_use]
    pub(crate) fn is_dark(&self) -> bool {
        match self.prefs.theme_mode {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => self.system_dark,
        }
    }

    #[must_use]
    pub(crate) fn resolved_accent(&self) -> Color {
        if self.prefs.accent_from_wallpaper
            && let Some(wp) = self.wallpaper_accent
        {
            return wp;
        }
        accent_for_preset(self.prefs.accent_color)
    }

    #[must_use]
    pub(crate) fn palette(&self) -> GlassPalette {
        GlassPalette::build_with_mode(
            self.is_dark(),
            self.resolved_accent(),
            self.prefs.normalized_glass_tint(),
            self.prefs.dark_shade,
            self.effective_glass_mode(),
            self.uses_wallpaper_backdrop(),
        )
    }

    #[must_use]
    pub(crate) fn effective_glass_mode(&self) -> GlassMode {
        if self.prefs.glass_mode == GlassMode::Live && !self.system_transparency {
            GlassMode::Wallpaper
        } else {
            self.prefs.glass_mode
        }
    }

    /// Returns `true` whenever the GPU-blurred desktop wallpaper should paint behind the UI:
    /// always in `GlassMode::Wallpaper`, and as a smooth frosted fallback in `GlassMode::Live`
    /// when OS transparency is disabled or the window is unfocused (avoiding DWM's flat gray slab).
    #[must_use]
    pub(crate) fn uses_wallpaper_backdrop(&self) -> bool {
        self.effective_glass_mode()
            .uses_wallpaper_backdrop(self.window_active)
    }

    pub(crate) fn refresh_wallpaper_accent(&mut self) {
        if let Some(sample) = notoplus_platform::read_wallpaper_sample(96) {
            self.wallpaper_accent = extract_wallpaper_accent(&sample.rgba);
        }
    }

    pub(crate) fn refresh_startup_states(&mut self) {
        if self.is_demo {
            return;
        }
        self.startup_enabled = notoplus_platform::is_tasks_startup_enabled();
        self.startup_minimized = notoplus_platform::is_tasks_startup_minimized();
        self.widget_startup_enabled = notoplus_platform::is_widget_startup_enabled();
        self.reminder_daemon_startup_enabled =
            notoplus_platform::is_reminder_daemon_startup_enabled();
    }

    pub(crate) fn push_toast(&mut self, text: impl Into<String>, is_error: bool) {
        self.toast = Some(StatusToast {
            text: text.into(),
            is_error,
        });
    }

    #[must_use]
    pub(crate) const fn section_has_secondary_sidebar(&self) -> bool {
        matches!(
            self.active_section,
            NavSection::Tasks | NavSection::Projects
        )
    }

    #[must_use]
    pub(crate) fn is_secondary_sidebar_visible(&self, viewport_w: f32) -> bool {
        if !self.section_has_secondary_sidebar() {
            return false;
        }
        if viewport_w <= 1024.0 {
            self.tablet_sidebar_open
        } else {
            !self.sidebar_collapsed
        }
    }

    #[must_use]
    pub(crate) fn secondary_sidebar_width(&self, viewport_w: f32) -> f32 {
        match self.active_section {
            NavSection::Projects => {
                if viewport_w <= 1024.0 {
                    286.0
                } else {
                    self.prefs.lists_panel_width.clamp(308.0, 390.0)
                }
            }
            NavSection::Tasks => {
                if viewport_w <= 1024.0 {
                    286.0
                } else {
                    self.prefs.lists_panel_width.clamp(348.0, 420.0)
                }
            }
            _ => 0.0,
        }
    }

    #[must_use]
    pub(crate) fn has_active_task_filters(&self) -> bool {
        let vp = &self.prefs.task_view_prefs;
        vp.filter_overdue
            || !vp.filter_priorities.is_empty()
            || !vp.filter_tags.is_empty()
            || !vp.filter_project_ids.is_empty()
    }

    #[must_use]
    pub(crate) const fn detail_panel_allowed(&self) -> bool {
        matches!(
            self.active_section,
            NavSection::Tasks
                | NavSection::Projects
                | NavSection::Recurring
                | NavSection::Calendar
                | NavSection::Kanban
        )
    }

    pub(crate) fn active_buffer_mut(&mut self) -> Option<&mut TextBuffer> {
        let target = self.active_input?;
        match target {
            InputTarget::Search => Some(&mut self.search_buf),
            InputTarget::ProjectSearch => Some(&mut self.project_search_buf),
            InputTarget::MoveTasksSearch => Some(&mut self.move_tasks_search_buf),
            InputTarget::TagSearch => Some(&mut self.tag_search_buf),
            InputTarget::FocusPresetName => Some(&mut self.focus_preset_input),
            InputTarget::UpdateRepo => Some(&mut self.update_repo_buf),
            InputTarget::PCloudClientId => Some(&mut self.pcloud_client_id_buf),
            InputTarget::PCloudRedirectUrl => Some(&mut self.pcloud_redirect_buf),
            InputTarget::QuickAddTitle => Some(&mut self.quick_add.title),
            InputTarget::QuickAddDesc => Some(&mut self.quick_add.desc),
            InputTarget::QuickAddSubtask => Some(&mut self.quick_add.subtask_input),
            InputTarget::QuickAddNestedSub => Some(&mut self.quick_add.nested_sub_input),
            InputTarget::QuickAddSearch => Some(&mut self.quick_add.search_buf),
            InputTarget::QuickAddCustomDur => Some(&mut self.quick_add.dur_custom_buf),
            InputTarget::QuickAddRemCustomVal => Some(&mut self.quick_add.reminder_custom_val),
            InputTarget::QuickAddRemCustomTime => Some(&mut self.quick_add.reminder_custom_time),
            InputTarget::QuickAddTimeHh => Some(&mut self.quick_add.time_hh_buf),
            InputTarget::QuickAddTimeMm => Some(&mut self.quick_add.time_mm_buf),
            InputTarget::DetailTitle => self.detail_draft.as_mut().map(|d| &mut d.title),
            InputTarget::DetailDesc => self.detail_draft.as_mut().map(|d| &mut d.description),
            InputTarget::SubtaskAdd => self.detail_draft.as_mut().map(|d| &mut d.subtask_input),
            InputTarget::DetailSubtaskRename => self
                .detail_draft
                .as_mut()
                .and_then(|d| d.renaming_subtask.as_mut().map(|(_, b)| b)),
            InputTarget::DetailNestedSub => self
                .detail_draft
                .as_mut()
                .and_then(|d| d.adding_child_for.as_mut().map(|(_, b)| b)),
            InputTarget::DetailPickerSearch => Some(&mut self.detail_picker.search_buf),
            InputTarget::DetailCustomDur => Some(&mut self.detail_picker.dur_custom_buf),
            InputTarget::DetailRemCustomVal => Some(&mut self.detail_picker.reminder_custom_val),
            InputTarget::DetailRemCustomTime => Some(&mut self.detail_picker.reminder_custom_time),
            InputTarget::DetailTimeHh => Some(&mut self.detail_picker.time_hh_buf),
            InputTarget::DetailTimeMm => Some(&mut self.detail_picker.time_mm_buf),
            InputTarget::RepeatInterval => Some(&mut self.detail_picker.repeat_custom.interval_buf),
            InputTarget::RepeatStartDate => {
                Some(&mut self.detail_picker.repeat_custom.start_date_buf)
            }
            InputTarget::RepeatEndOcc => {
                Some(&mut self.detail_picker.repeat_custom.end_occurrences_buf)
            }
            InputTarget::RepeatEndDate => Some(&mut self.detail_picker.repeat_custom.end_date_buf),
            InputTarget::ContextSubmenuSearch => {
                self.context_submenu.as_mut().map(|c| &mut c.search_buf)
            }
            InputTarget::HabitName => Some(&mut self.habit_name_buf),
            InputTarget::HabitNote => Some(&mut self.habit_note_buf),
            InputTarget::HabitEditorName => self.habit_editor.as_mut().map(|e| &mut e.name_buf),
            InputTarget::HabitEditorDesc => self.habit_editor.as_mut().map(|e| &mut e.desc_buf),
            InputTarget::HabitEditorTarget => self.habit_editor.as_mut().map(|e| &mut e.target_buf),
            InputTarget::HabitEditorUnit => self.habit_editor.as_mut().map(|e| &mut e.unit_buf),
            InputTarget::HabitEditorRemTime => {
                self.habit_editor.as_mut().map(|e| &mut e.reminder_time_buf)
            }
            InputTarget::ProjectName => Some(&mut self.project_name_buf),
            InputTarget::ProjectEditorName => self.project_editor.as_mut().map(|e| &mut e.name_buf),
            InputTarget::SectionName => Some(&mut self.section_name_buf),
            InputTarget::InlineSectionRename => self.inline_section_rename.as_mut().map(|(_, b)| b),
            InputTarget::InlineSectionAddTask => {
                self.inline_section_add_task.as_mut().map(|(_, b)| b)
            }
            InputTarget::TagEditorName => self.tag_editor.as_mut().map(|e| &mut e.name_buf),
        }
    }

    #[must_use]
    pub(crate) fn sync_provider_connected(&self) -> bool {
        let primary_ok = match self.prefs.cloud_sync_provider {
            notoplus_domain::models::CloudSyncProvider::GoogleDrive => {
                self.active_google.is_some() && self.client_config.is_some()
            }
            notoplus_domain::models::CloudSyncProvider::PCloud => self.pcloud_meta.is_some(),
        };
        let gtasks_ok = self.google_tasks_config.is_enabled
            && self.active_google.is_some()
            && self.client_config.is_some();
        primary_ok || gtasks_ok
    }

    /// Creates a clean, empty production `AppState` (zero demo tasks or demo notifications).
    #[expect(
        clippy::too_many_lines,
        reason = "Central production AppState initializer initializes all workspace fields explicitly in one place"
    )]
    #[must_use]
    pub(crate) fn new_production_base(
        data_dir: PathBuf,
        vault_dir: PathBuf,
        prefs_path: PathBuf,
        hlc_node_id: String,
        snapshot: TasksFileSnapshot,
        prefs: DesktopPrefs,
        system_dark: bool,
    ) -> Self {
        let today = Local::now().date_naive();
        let cal_month = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
        let monday_offset = u64::from(today.weekday().num_days_from_monday());
        let gantt_start = today
            .checked_sub_days(Days::new(monday_offset))
            .unwrap_or(today);
        let notifs = prefs.notification_history.clone();
        let fired_keys: HashSet<String> = prefs.fired_due_keys.keys().cloned().collect();
        let sidebar_collapsed = prefs.task_view_prefs.tasks_sidebar_collapsed;
        let project_view_mode = if prefs.task_view_prefs.kanban_view {
            ProjectViewMode::Kanban
        } else {
            ProjectViewMode::List
        };
        let repo_text = if prefs.update_repo.trim().is_empty() {
            notoplus_sync::DEFAULT_UPDATE_REPO.to_string()
        } else {
            prefs.update_repo.clone()
        };
        let selected_project_id = notoplus_domain::filters::active_projects(&snapshot)
            .first()
            .map(|p| p.id.clone());
        Self {
            data_dir,
            vault_dir,
            active_profile_key: VaultProfileKey::Local,
            vault_generation: 0,
            prefs_path,
            hlc_node_id,
            snapshot,
            known_disk_prefs: prefs.clone(),
            prefs,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            active_section: NavSection::Tasks,
            task_tab: TaskSubTab::Today,
            selected_tag_filter: None,
            selected_project_id,
            show_archived_projects: false,
            project_view_mode,
            global_kanban_mode: GlobalKanbanMode::ByProject,
            sidebar_collapsed,
            sidebar_cal_anchor: cal_month,
            sidebar_cal_sub_view: SidebarCalSubView::Date,
            lists_tags_collapsed: false,
            collapsed_groups: HashSet::new(),
            expanded_subtasks: HashSet::new(),
            is_selecting_mode: false,
            selected_task_ids: HashSet::new(),
            show_toolbar_popover: false,
            calendar_mode: CalendarMode::Week,
            calendar_month: cal_month,
            selected_date: today,
            gantt_start_date: gantt_start,
            stats_range: StatisticsRange::Days7,
            habit_date: today,
            habit_cal_month: cal_month,
            selected_habit_id: None,
            search_modal_open: false,
            settings_open: false,
            settings_category: SettingsCategory::General,
            account_popover_open: false,
            cloud_onboarding: None,
            pending_wipe_confirm: None,
            notifications_open: false,
            notifications_tab: NotificationsFilterTab::All,
            notifications: notifs,
            new_project_modal_open: false,
            new_habit_modal_open: false,
            delete_confirm: None,
            context_menu: None,
            detail_popover: None,
            toast: None,
            search_buf: TextBuffer::new(false),
            project_search_buf: TextBuffer::new(false),
            quick_add: QuickAddRichState::default(),
            detail_draft: None,
            habit_name_buf: TextBuffer::new(false),
            habit_note_buf: TextBuffer::new(false),
            project_name_buf: TextBuffer::new(false),
            section_name_buf: TextBuffer::new(false),
            active_input: None,
            pomodoro: PomodoroState::default(),
            system_dark,
            system_animations: true,
            system_transparency: notoplus_platform::system_transparency_enabled(),
            wallpaper_accent: None,
            active_google: None,
            client_config: None,
            pcloud_meta: None,
            google_tasks_config: GoogleTasksSyncConfig::default(),
            syncing: false,
            connecting_auth: false,
            startup_enabled: false,
            startup_minimized: false,
            widget_startup_enabled: false,
            reminder_daemon_startup_enabled: false,
            last_sync_report: None,
            updater: UpdaterUiState::default(),
            dirty_tracker: DirtyTracker::new(),
            single_flight: SyncSingleFlight::new(),
            fired_due_keys: fired_keys,
            active_alarms: Vec::new(),
            corrupt_tasks_load_error: None,
            tasks_writer: SerializedTasksWriter::default(),
            prefs_watcher: None,
            sync_remote_cache: SyncRemoteCache::new(),
            auto_sync: AutoSyncRuntimeState::default(),
            detail_dirty_since_ms: None,
            settings_draft_snapshot: None,
            gtasks_scope_required: false,
            oauth_cancel_flag: None,
            last_auto_spawn_date: Some(today),
            last_daily_digest_date: None,
            tablet_sidebar_open: false,
            was_tablet_viewport: false,
            window_is_maximized: false,
            window_active: true,
            gantt_scale: GanttScale::Day,
            gantt_collapsed_projects: HashSet::new(),
            calendar_quiet_hours_expanded: false,
            calendar_hover: None,
            expanded_recurring_series: HashSet::new(),
            recurring_group_by_status: true,
            today_habits_collapsed: false,
            show_archived_habits: false,
            stats_chart_mode: StatsChartMode::Bar,
            stats_hover_bucket: None,
            tag_sort_order: TagSortOrder::NameAsc,
            tag_search_buf: TextBuffer::new(false),
            show_tag_sort_popover: false,
            toolbar_level2: None,
            toolbar_filter_level3: None,
            context_submenu: None,
            project_context_menu: None,
            project_editor: None,
            habit_editor: None,
            tag_editor: None,
            confirm_modal: None,
            move_tasks_modal_open: false,
            move_tasks_search_buf: TextBuffer::new(false),
            inline_section_rename: None,
            inline_section_add_task: None,
            inline_new_section_open: false,
            detail_picker: DetailPickerState::default(),
            focus_side_panel: FocusSidePanel::None,
            focus_preset_tab: FocusPresetTab::Active,
            focus_preset_input: TextBuffer::new(false),
            focus_ticking_sound: true,
            focus_presets_picker_open: false,
            settings_sync_sub_tab: SettingsSyncSubTab::CloudAndGTasks,
            update_repo_buf: TextBuffer::from_text(repo_text, false),
            pcloud_client_id_buf: TextBuffer::new(false),
            pcloud_redirect_buf: TextBuffer::new(false),
            live_task_search_query: String::new(),
            ui_state: UiState::default(),
            last_frame: FrameOutput::default(),
            is_demo: false,
            force_quit: false,
        }
    }

    /// Creates a self-contained in-memory seeded state for `--render-smoke` and unit tests
    /// (never reads or writes real user `%LOCALAPPDATA%`).
    #[must_use]
    pub(crate) fn new_demo(is_dark: bool, locale: LocaleMode) -> Self {
        let today = Local::now().date_naive();
        let now_ms = Local::now().timestamp_millis();
        let snap = build_demo_snapshot(today, now_ms);
        let mut prefs = DesktopPrefs {
            theme_mode: if is_dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            locale,
            glass_mode: GlassMode::Live,
            accent_from_wallpaper: false,
            ..DesktopPrefs::default()
        };
        prefs.focus_sessions.clone_from(&snap.focus_sessions);
        let mut state = Self::new_production_base(
            PathBuf::from("demo"),
            PathBuf::from("demo/vault"),
            PathBuf::from("demo/tasks_desktop_prefs.json"),
            "demo-node".to_string(),
            snap,
            prefs,
            is_dark,
        );
        state.is_demo = true;
        state.system_transparency = true;
        state.selected_habit_id = Some("habit-read".to_string());
        state.notifications = vec![StoredNotification {
            id: "notif-demo-1".to_string(),
            task_id: None,
            title: if locale == LocaleMode::Vi {
                "Nhắc việc: Họp nhóm đồng bộ".to_string()
            } else {
                "Reminder: Team sync meeting".to_string()
            },
            detail: "14:00".to_string(),
            kind: NotificationKind::TaskReminder,
            created_at_ms: now_ms - 180_000,
            unread: true,
        }];
        state
    }
}

fn demo_daily_repeat() -> RepeatConfig {
    RepeatConfig {
        repeat_unit: RepeatUnit::Day,
        repeat_interval: 1,
        start_date: None,
        selected_week_days: None,
        selected_month_days: None,
        skip_weekends: None,
        calendar_type: None,
        end_mode: None,
        end_date: None,
        end_occurrences: None,
        month_repeat_mode: None,
        month_on_the_rows: None,
        year_repeat_mode: None,
        year_each_rows: None,
        year_on_the_rows: None,
        missing_day_strategy: None,
        excluded_dates: None,
        extra: std::collections::BTreeMap::new(),
    }
}

fn build_demo_snapshot(today: NaiveDate, now_ms: i64) -> TasksFileSnapshot {
    let today_ms = naive_date_to_local_midnight_ms(today);
    let tmrw_ms = naive_date_to_local_midnight_ms(today + Days::new(1));
    let yest_ms =
        naive_date_to_local_midnight_ms(today.checked_sub_days(Days::new(1)).unwrap_or(today));
    let mut snap = TasksFileSnapshot {
        schema_version: 2,
        updated_at: now_ms,
        projects: vec![
            ProjectRecord {
                id: "proj-work".to_string(),
                name: "Công việc".to_string(),
                color: Some("#4772FA".to_string()),
                created_at: Some(now_ms - 86_400_000),
                updated_at: Some(now_ms),
                ..ProjectRecord::default()
            },
            ProjectRecord {
                id: "proj-personal".to_string(),
                name: "Cá nhân".to_string(),
                color: Some("#10B981".to_string()),
                created_at: Some(now_ms - 86_400_000),
                updated_at: Some(now_ms),
                ..ProjectRecord::default()
            },
        ],
        ..TasksFileSnapshot::default()
    };
    seed_demo_tasks(&mut snap, today_ms, tmrw_ms, yest_ms, now_ms);
    seed_demo_habits_and_focus(&mut snap, today, now_ms);
    snap
}

fn seed_demo_tasks(
    snap: &mut TasksFileSnapshot,
    today_ms: i64,
    tmrw_ms: i64,
    yest_ms: i64,
    now_ms: i64,
) {
    use notoplus_domain::tasks_ops::{NewTaskInput, create_task_in_snapshot};
    let entries = [
        NewTaskInput {
            title: "Rà soát giao diện Direct2D Fern + kính mờ Smooth".to_string(),
            description: Some(
                "Kiểm tra đủ 4 cột giống hệt GPUI và độ tương phản WCAG AA".to_string(),
            ),
            scheduled_date: Some(today_ms + 9 * 3_600_000),
            due_date: Some(today_ms + 11 * 3_600_000),
            has_time: true,
            duration: Some(60),
            priority: Priority::Urgent,
            project_id: Some("proj-work".to_string()),
            tags: vec!["ui".to_string(), "rust".to_string()],
            repeat_config: Some(demo_daily_repeat()),
            ..Default::default()
        },
        NewTaskInput {
            title: "Họp nhóm đồng bộ Google Drive & pCloud".to_string(),
            scheduled_date: Some(today_ms + 14 * 3_600_000),
            due_date: Some(today_ms + 15 * 3_600_000),
            has_time: true,
            duration: Some(45),
            priority: Priority::High,
            project_id: Some("proj-work".to_string()),
            tags: vec!["sync".to_string()],
            ..Default::default()
        },
        NewTaskInput {
            title: "Đọc sách 20 trang buổi tối".to_string(),
            scheduled_date: Some(today_ms + 20 * 3_600_000),
            due_date: Some(today_ms + 20 * 3_600_000),
            has_time: true,
            priority: Priority::Low,
            project_id: Some("proj-personal".to_string()),
            ..Default::default()
        },
        NewTaskInput {
            title: "Chuẩn bị kế hoạch tuần mới".to_string(),
            scheduled_date: Some(tmrw_ms + 10 * 3_600_000),
            due_date: Some(tmrw_ms + 3 * 86_400_000),
            has_time: true,
            priority: Priority::Medium,
            project_id: Some("proj-work".to_string()),
            ..Default::default()
        },
        NewTaskInput {
            title: "Kiểm tra hoá đơn điện nước".to_string(),
            scheduled_date: Some(yest_ms),
            due_date: Some(yest_ms),
            has_time: false,
            priority: Priority::High,
            project_id: Some("proj-personal".to_string()),
            ..Default::default()
        },
        NewTaskInput {
            title: "Ghi chú nhanh vào Hộp thư đến".to_string(),
            priority: Priority::None,
            ..Default::default()
        },
    ];
    let mut first_id: Option<String> = None;
    for input in entries {
        if let Ok(id) = create_task_in_snapshot(snap, input, now_ms)
            && first_id.is_none()
        {
            first_id = Some(id);
        }
    }
    if let Some(pid) = first_id {
        for (idx, sub_title) in [
            "Kiểm tra lịch Âm ở cột sidebar",
            "Kiểm tra đồng hồ Focus cam-vàng",
        ]
        .iter()
        .enumerate()
        {
            if let Ok(sid) =
                notoplus_domain::tasks_ops::add_subtask_in_snapshot(snap, &pid, sub_title, now_ms)
                && idx == 0
                && let Some(t) = snap.tasks.iter_mut().find(|t| t.id == sid)
            {
                t.completed = true;
                t.completed_at = Some(now_ms);
            }
        }
    }
    for (days_ago, title, prio) in [
        (0_i64, "Hoàn thiện bộ lọc WCAG AA", Priority::High),
        (1_i64, "Kiểm thử đồng bộ pCloud", Priority::Medium),
        (2_i64, "Dựng renderer DirectWrite", Priority::Urgent),
    ] {
        let ts = today_ms - days_ago * 86_400_000 + 10 * 3_600_000;
        if let Ok(id) = create_task_in_snapshot(
            snap,
            NewTaskInput {
                title: title.to_string(),
                scheduled_date: Some(ts),
                due_date: Some(ts),
                priority: prio,
                project_id: Some("proj-work".to_string()),
                ..Default::default()
            },
            ts,
        ) && let Some(t) = snap.tasks.iter_mut().find(|t| t.id == id)
        {
            t.completed = true;
            t.completed_at = Some(ts + 3_600_000);
            t.updated_at = ts + 3_600_000;
        }
    }
}

fn seed_demo_habits_and_focus(snap: &mut TasksFileSnapshot, today: NaiveDate, now_ms: i64) {
    snap.habits.push(HabitRecord {
        id: "habit-read".to_string(),
        name: "Đọc sách 20 phút".to_string(),
        color: "#4772FA".to_string(),
        goal_type: HabitGoalType::Check,
        target_value: 1,
        step_value: 1,
        frequency: HabitFrequency::Daily,
        time_of_day: HabitTimeOfDay::Evening,
        created_at: now_ms - 86_400_000 * 7,
        updated_at: now_ms,
        ..HabitRecord::default()
    });
    snap.habits.push(HabitRecord {
        id: "habit-water".to_string(),
        name: "Uống đủ nước".to_string(),
        color: "#10B981".to_string(),
        goal_type: HabitGoalType::Count,
        target_value: 8,
        step_value: 1,
        unit: "ly".to_string(),
        frequency: HabitFrequency::Daily,
        time_of_day: HabitTimeOfDay::Anytime,
        created_at: now_ms - 86_400_000 * 14,
        updated_at: now_ms,
        ..HabitRecord::default()
    });
    let _ = notoplus_domain::habits_ops::toggle_habit_checkin_in_snapshot(
        snap,
        "habit-read",
        today,
        now_ms,
    );
    let _ = notoplus_domain::habits_ops::increment_habit_log_in_snapshot(
        snap,
        "habit-water",
        today,
        5,
        now_ms,
    );
    snap.focus_sessions.push(FocusSessionRecord {
        id: "fs-demo-1".to_string(),
        task_id: snap.tasks.first().map(|t| t.id.clone()),
        label: "Deep Work — Direct2D Engine".to_string(),
        started_at_ms: now_ms - 1_800_000,
        ended_at_ms: now_ms - 300_000,
        duration_minutes: 25,
        is_stopwatch: false,
    });
}

pub(crate) type UpdateCheckPayload = (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<Box<ReleaseInfo>>,
    String,
);

/// Shared background worker message sent back to wake the Direct2D UI thread.
pub(crate) enum WorkerEvent {
    ExternalTasksReloaded {
        generation: u64,
        snapshot: Box<TasksFileSnapshot>,
    },
    ExternalPrefsReloaded(Box<DesktopPrefs>),
    SyncFinished {
        generation: u64,
        start_rev: u64,
        result: Result<(Option<Box<TasksFileSnapshot>>, SyncReport), String>,
        is_auto: bool,
    },
    GoogleConnected(Result<PublicGoogleAccount, String>),
    PCloudConnected(Result<PCloudAccountMeta, String>),
    GoogleListsRefreshed {
        generation: u64,
        result: Result<GoogleTasksSyncConfig, String>,
    },
    UpdateChecked(Result<UpdateCheckPayload, String>),
    UpdateInstalled(Result<String, String>),
    AttachmentDownloaded(Result<PathBuf, String>),
    TrayToggleShowHide,
    TrayQuickAddTask,
    TrayLaunchWidgetQuickAdd,
    TraySync,
    TrayToggleStartup,
    TrayQuit,
}

pub(crate) type WorkerQueue = Arc<parking_lot::Mutex<Vec<WorkerEvent>>>;
