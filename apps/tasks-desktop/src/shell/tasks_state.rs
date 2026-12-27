use crate::theme::hsla_from_hex;
use chrono::{Local, NaiveDate};
use gpui::{AppContext as _, Context, Entity, Hsla, Window};
use gpui_component::input::{InputState, TextareaState};
use notoplus_domain::i18n::DesktopStrings;
use notoplus_domain::models::{
    HabitGoalType, HabitTimeOfDay, LocaleMode, Priority, ReminderRecord, RepeatConfig, RepeatUnit,
    TaskViewPrefs, TasksFileSnapshot,
};
use notoplus_domain::tasks_analytics::{
    StatisticsRange, TaskStatisticsSummary, compute_task_statistics,
};
use notoplus_storage::WorkspaceWatcher;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// Viewport width threshold (in logical pixels) at or below which the desktop app switches
/// to compact tablet sidebar mode (auto-collapsed sidebar + Today/Tomorrow/Next 7 Days list).
pub(crate) const TABLET_BREAKPOINT_PX: f32 = 1024.0;

#[derive(Default)]
pub(crate) struct TasksDerivedCache {
    pub(crate) project_progress: HashMap<String, (usize, usize)>,
    pub(crate) tag_colors: HashMap<String, Hsla>,
    pub(crate) stats: TaskStatisticsSummary,
}

impl TasksDerivedCache {
    #[must_use]
    pub(crate) fn compute(snapshot: &TasksFileSnapshot, stats_range: StatisticsRange) -> Self {
        let mut project_progress: HashMap<String, (usize, usize)> =
            HashMap::with_capacity(snapshot.projects.len());
        for t in &snapshot.tasks {
            if t.parent_id.is_none()
                && !t.is_cancelled()
                && !t.is_trashed()
                && let Some(pid) = t.project_id.as_deref()
            {
                let entry = project_progress.entry(pid.to_string()).or_insert((0, 0));
                entry.1 += 1;
                if t.completed {
                    entry.0 += 1;
                }
            }
        }
        let mut tag_colors: HashMap<String, Hsla> = HashMap::with_capacity(snapshot.tags.len());
        for tag in &snapshot.tags {
            let hex = tag.color.trim();
            if !hex.is_empty() {
                let key = tag.name.trim().trim_start_matches('#').to_lowercase();
                if !key.is_empty() {
                    tag_colors.insert(key, hsla_from_hex(hex));
                }
            }
        }
        let now = Local::now();
        let stats = compute_task_statistics(
            snapshot,
            stats_range,
            now.date_naive(),
            now.timestamp_millis(),
        );
        Self {
            project_progress,
            tag_colors,
            stats,
        }
    }

    #[must_use]
    pub(crate) fn project_progress(&self, project_id: &str) -> (usize, usize) {
        self.project_progress
            .get(project_id)
            .copied()
            .unwrap_or((0, 0))
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum InlineSectionQuickAddTarget {
    Unsectioned,
    Section(String),
}

impl InlineSectionQuickAddTarget {
    #[must_use]
    pub(crate) fn from_section(section_id: Option<&str>) -> Self {
        match section_id {
            Some(id) => Self::Section(id.to_string()),
            None => Self::Unsectioned,
        }
    }

    #[must_use]
    pub(crate) fn as_option(&self) -> Option<&str> {
        match self {
            Self::Unsectioned => None,
            Self::Section(id) => Some(id.as_str()),
        }
    }

    #[must_use]
    pub(crate) fn into_option(self) -> Option<String> {
        match self {
            Self::Unsectioned => None,
            Self::Section(id) => Some(id),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum CalendarDisplayMode {
    #[default]
    Week,
    Month,
    Gantt,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum GanttScale {
    #[default]
    Day,
    Week,
}

#[derive(Clone)]
pub(crate) struct CalendarHoverState {
    pub(crate) task_id: String,
    pub(crate) anchor_x: f32,
    pub(crate) anchor_y: f32,
    pub(crate) hovering_popover: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum FocusMode {
    #[default]
    Pomodoro,
    Stopwatch,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum FocusTab {
    #[default]
    Active,
    Archived,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum FocusSidePanel {
    #[default]
    None,
    Tasks,
    Stats,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Tracks orthogonal focus running, ticking audio, preset input, and duration picker flags"
)]
pub(crate) struct FocusTimerUiState {
    pub(crate) mode: FocusMode,
    pub(crate) tab: FocusTab,
    pub(crate) side_panel: FocusSidePanel,
    pub(crate) active_label: String,
    pub(crate) active_task_id: Option<String>,
    pub(crate) target_seconds: u32,
    pub(crate) elapsed_seconds: u32,
    pub(crate) is_running: bool,
    pub(crate) started_at_ms: Option<i64>,
    pub(crate) ticking_sound: bool,
    pub(crate) adding_preset: bool,
    pub(crate) duration_picker_open: bool,
    pub(crate) new_preset_input: Entity<InputState>,
}

impl FocusTimerUiState {
    fn new<V: 'static>(window: &mut Window, cx: &mut Context<V>, strings: &DesktopStrings) -> Self {
        Self {
            mode: FocusMode::Pomodoro,
            tab: FocusTab::Active,
            side_panel: FocusSidePanel::None,
            active_label: "Deep Work".to_string(),
            active_task_id: None,
            target_seconds: 25 * 60,
            elapsed_seconds: 0,
            is_running: false,
            started_at_ms: None,
            ticking_sound: false,
            adding_preset: false,
            duration_picker_open: false,
            new_preset_input: cx.new(|c| {
                InputState::new(window, c).placeholder(strings.focus_add_preset_placeholder)
            }),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum LunarDisplayMode {
    #[default]
    Show,
    Hide,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum CompletedVisibility {
    #[default]
    Hide,
    Show,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum BoardLayoutMode {
    #[default]
    Kanban,
    List,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum GlobalKanbanMode {
    #[default]
    ByProject,
    ByPriority,
    BySchedule,
    Eisenhower,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum StatsChartMode {
    #[default]
    Bar,
    Line,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum DetailPopoverKind {
    #[default]
    None,
    Date,
    Duration,
    Reminder,
    Priority,
    Repeat,
    Project,
    Tags,
    MoreMenu,
    RepeatEditScope,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum DatePopoverSubView {
    #[default]
    Date,
    Time,
    MonthGrid,
    YearGrid,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum DurationUnit {
    #[default]
    Min,
    Hour,
    Day,
    Week,
}

impl DurationUnit {
    #[must_use]
    pub(crate) const fn multiplier_minutes(self) -> i64 {
        match self {
            Self::Min => 1,
            Self::Hour => 60,
            Self::Day => 1440,
            Self::Week => 10_080,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ReminderSubView {
    #[default]
    Main,
    Custom,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum RepeatSubView {
    #[default]
    Presets,
    Custom,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum PickerSubView {
    #[default]
    List,
    Create,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProjectSubPicker {
    Icon,
    Color,
    StartDate,
    EndDate,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContextMenuSub {
    MoveTo,
    Tags,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToolbarSubMenu {
    ViewOptions,
    SortBy,
    FilterBy,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToolbarFilterSub {
    Priority,
    Tags,
    Project,
}

#[derive(Clone, Default)]
pub(crate) enum ConfirmModalState {
    #[default]
    None,
    DeleteTag(String),
    DeleteProject {
        project_id: String,
        name: String,
    },
    BulkDeleteTasks(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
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

#[derive(Clone)]
pub(crate) struct QuickAddSubtaskDraft {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) completed: bool,
    pub(crate) parent_id: Option<String>,
}

#[derive(Clone, Default)]
pub(crate) enum DeleteConfirmState {
    #[default]
    None,
    Pending {
        task_id: String,
        is_recurring: bool,
    },
}

#[derive(Clone)]
pub(crate) struct TaskContextMenuState {
    pub(crate) task_id: String,
    pub(crate) anchor_x: f32,
    pub(crate) anchor_y: f32,
    pub(crate) active_sub: Option<ContextMenuSub>,
    pub(crate) draft_tags: Vec<String>,
}

#[derive(Clone)]
pub(crate) enum PendingRepeatEditAction {
    UpdateDetails,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Tracks orthogonal calendar, reminder, and recurrence popover flags"
)]
pub(crate) struct DetailPopoversState {
    pub(crate) kind: DetailPopoverKind,
    pub(crate) date_sub_view: DatePopoverSubView,
    pub(crate) cal_anchor_month: NaiveDate,
    pub(crate) draft_start_date: Option<NaiveDate>,
    pub(crate) draft_due_date: Option<NaiveDate>,
    pub(crate) draft_time_hhmm: Option<(u32, u32)>,
    pub(crate) time_selecting_minutes: bool,
    pub(crate) multi_day_mode: bool,
    pub(crate) cal_show_lunar: bool,
    pub(crate) draft_duration_mins: Option<i64>,
    pub(crate) draft_duration_unit: DurationUnit,
    pub(crate) reminder_sub_view: ReminderSubView,
    pub(crate) draft_reminders: Vec<ReminderRecord>,
    pub(crate) custom_rem_unit: DurationUnit,
    pub(crate) reminder_constant: bool,
    pub(crate) reminder_is_alarm: bool,
    pub(crate) reminder_snooze_mins: i64,
    pub(crate) reminder_error: Option<String>,
    pub(crate) repeat_sub_view: RepeatSubView,
    pub(crate) repeat_to_menu_open: bool,
    pub(crate) draft_repeat: Option<RepeatConfig>,
    pub(crate) repeat_lunar: bool,
    pub(crate) project_sub_view: PickerSubView,
    pub(crate) project_create_color: String,
    pub(crate) project_create_icon: String,
    pub(crate) project_create_sub_picker: Option<ProjectSubPicker>,
    pub(crate) tags_sub_view: PickerSubView,
    pub(crate) draft_tags: Vec<String>,
    pub(crate) tag_create_color: String,
    pub(crate) tag_create_color_open: bool,
    pub(crate) duration_input: Entity<InputState>,
    pub(crate) due_date_input: Entity<InputState>,
    pub(crate) reminder_offset_input: Entity<InputState>,
    pub(crate) reminder_clock_input: Entity<InputState>,
    pub(crate) repeat_interval_input: Entity<InputState>,
    pub(crate) repeat_end_count_input: Entity<InputState>,
    pub(crate) repeat_end_date_input: Entity<InputState>,
    pub(crate) repeat_start_date_input: Entity<InputState>,
    pub(crate) project_search_input: Entity<InputState>,
    pub(crate) project_search_query: String,
    pub(crate) quick_project_input: Entity<InputState>,
    pub(crate) pending_repeat_action: Option<PendingRepeatEditAction>,
    pub(crate) repeat_edit_confirmed_for_task: Option<String>,
}

impl DetailPopoversState {
    fn new<V: 'static>(
        today: NaiveDate,
        window: &mut Window,
        cx: &mut Context<V>,
        strings: &DesktopStrings,
    ) -> Self {
        Self {
            kind: DetailPopoverKind::None,
            date_sub_view: DatePopoverSubView::Date,
            cal_anchor_month: today,
            draft_start_date: None,
            draft_due_date: None,
            draft_time_hhmm: None,
            time_selecting_minutes: false,
            multi_day_mode: false,
            cal_show_lunar: true,
            draft_duration_mins: None,
            draft_duration_unit: DurationUnit::Min,
            reminder_sub_view: ReminderSubView::Main,
            draft_reminders: Vec::new(),
            custom_rem_unit: DurationUnit::Min,
            reminder_constant: false,
            reminder_is_alarm: false,
            reminder_snooze_mins: 5,
            reminder_error: None,
            repeat_sub_view: RepeatSubView::Presets,
            repeat_to_menu_open: false,
            draft_repeat: None,
            repeat_lunar: false,
            project_sub_view: PickerSubView::List,
            project_create_color: "#3B82F6".to_string(),
            project_create_icon: "folder".to_string(),
            project_create_sub_picker: None,
            tags_sub_view: PickerSubView::List,
            draft_tags: Vec::new(),
            tag_create_color: "#3B82F6".to_string(),
            tag_create_color_open: false,
            duration_input: cx.new(|c| InputState::new(window, c).placeholder("0")),
            due_date_input: cx.new(|c| InputState::new(window, c).placeholder("YYYY-MM-DD")),
            reminder_offset_input: cx.new(|c| InputState::new(window, c).placeholder("15")),
            reminder_clock_input: cx.new(|c| InputState::new(window, c).placeholder("09:00")),
            repeat_interval_input: cx.new(|c| InputState::new(window, c).placeholder("1")),
            repeat_end_count_input: cx.new(|c| InputState::new(window, c).placeholder("10")),
            repeat_end_date_input: cx.new(|c| InputState::new(window, c).placeholder("YYYY-MM-DD")),
            repeat_start_date_input: cx
                .new(|c| InputState::new(window, c).placeholder("YYYY-MM-DD")),
            project_search_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.board_search_projects_ph)),
            project_search_query: String::new(),
            quick_project_input: cx.new(|c| {
                InputState::new(window, c).placeholder(strings.board_new_project_placeholder)
            }),
            pending_repeat_action: None,
            repeat_edit_confirmed_for_task: None,
        }
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Tracks orthogonal QuickAdd popover, calendar, reminder, and subtask UI flags"
)]
pub(crate) struct QuickAddRichState {
    pub(crate) modal_open: bool,
    pub(crate) active_sub_popover: Option<QuickAddSubPopover>,
    pub(crate) show_subtasks_area: bool,
    pub(crate) date_sub_view: DatePopoverSubView,
    pub(crate) cal_anchor_month: NaiveDate,
    pub(crate) date_val: Option<NaiveDate>,
    pub(crate) due_date_val: Option<NaiveDate>,
    pub(crate) multi_day: bool,
    pub(crate) time_hhmm: Option<(u32, u32)>,
    pub(crate) time_selecting_minutes: bool,
    pub(crate) duration_mins: Option<i64>,
    pub(crate) duration_unit: DurationUnit,
    pub(crate) reminder_offset: Option<i64>,
    pub(crate) reminder_offsets: Vec<i64>,
    pub(crate) reminder_constant: bool,
    pub(crate) reminder_is_alarm: bool,
    pub(crate) repeat_unit: Option<RepeatUnit>,
    pub(crate) repeat_config: Option<RepeatConfig>,
    pub(crate) project_id: Option<String>,
    pub(crate) project_search_query: String,
    pub(crate) tags: Vec<String>,
    pub(crate) subtasks: Vec<String>,
    pub(crate) subtask_items: Vec<QuickAddSubtaskDraft>,
    pub(crate) nested_subtask_parent: Option<String>,
    pub(crate) desc_input: Entity<InputState>,
    pub(crate) desc_textarea: Entity<TextareaState>,
    pub(crate) time_input: Entity<InputState>,
    pub(crate) duration_input: Entity<InputState>,
    pub(crate) project_search_input: Entity<InputState>,
    pub(crate) tag_input: Entity<InputState>,
    pub(crate) subtask_input: Entity<InputState>,
}

impl QuickAddRichState {
    fn new<V: 'static>(
        today: NaiveDate,
        window: &mut Window,
        cx: &mut Context<V>,
        strings: &DesktopStrings,
    ) -> Self {
        Self {
            modal_open: false,
            active_sub_popover: None,
            show_subtasks_area: false,
            date_sub_view: DatePopoverSubView::Date,
            cal_anchor_month: today,
            date_val: None,
            due_date_val: None,
            multi_day: false,
            time_hhmm: None,
            time_selecting_minutes: false,
            duration_mins: None,
            duration_unit: DurationUnit::Min,
            reminder_offset: None,
            reminder_offsets: Vec::new(),
            reminder_constant: false,
            reminder_is_alarm: false,
            repeat_unit: None,
            repeat_config: None,
            project_id: None,
            project_search_query: String::new(),
            tags: Vec::new(),
            subtasks: Vec::new(),
            subtask_items: Vec::new(),
            nested_subtask_parent: None,
            desc_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.detail_desc_placeholder)),
            desc_textarea: cx.new(|c| {
                TextareaState::new(window, c)
                    .auto_grow(1, 5)
                    .placeholder(strings.detail_desc_placeholder)
            }),
            time_input: cx.new(|c| InputState::new(window, c).placeholder("HH:MM")),
            duration_input: cx.new(|c| InputState::new(window, c).placeholder("0")),
            project_search_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.board_search_projects_ph)),
            tag_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.tags_search_placeholder)),
            subtask_input: cx.new(|c| {
                InputState::new(window, c).placeholder(strings.detail_subtask_placeholder)
            }),
        }
    }
}

pub(crate) struct BoardUiState {
    pub(crate) show_archived: bool,
    pub(crate) project_search_query: String,
    pub(crate) project_search_input: Entity<InputState>,
    pub(crate) project_menu_id: Option<String>,
    pub(crate) project_menu_anchor: Option<(f32, f32)>,
    pub(crate) creating_project: bool,
    pub(crate) editing_project_id: Option<String>,
    pub(crate) editing_project_name_input: Entity<InputState>,
    pub(crate) pending_project_edit_sync: Option<String>,
    pub(crate) editing_project_color_hex: String,
    pub(crate) editing_project_icon: Option<String>,
    pub(crate) editing_project_start_date: Option<NaiveDate>,
    pub(crate) editing_project_end_date: Option<NaiveDate>,
    pub(crate) editing_project_cal_anchor: NaiveDate,
    pub(crate) editing_project_cal_sub: DatePopoverSubView,
    pub(crate) project_modal_sub_picker: Option<ProjectSubPicker>,
}

impl BoardUiState {
    fn new<V: 'static>(window: &mut Window, cx: &mut Context<V>, strings: &DesktopStrings) -> Self {
        let today = Local::now().date_naive();
        Self {
            show_archived: false,
            project_search_query: String::new(),
            project_search_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.board_search_projects_ph)),
            project_menu_id: None,
            project_menu_anchor: None,
            creating_project: false,
            editing_project_id: None,
            editing_project_name_input: cx
                .new(|c| InputState::new(window, c).placeholder("E.g. Website Redesign")),
            pending_project_edit_sync: None,
            editing_project_color_hex: "#3B82F6".to_string(),
            editing_project_icon: Some("folder".to_string()),
            editing_project_start_date: None,
            editing_project_end_date: None,
            editing_project_cal_anchor: today,
            editing_project_cal_sub: DatePopoverSubView::Date,
            project_modal_sub_picker: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum HabitFreqKind {
    #[default]
    Daily,
    SpecificDays,
    TimesPerWeek,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Tracks orthogonal habit view filter, strip collapse, editor modal, and reminder/alarm toggles"
)]
pub(crate) struct HabitsUiState {
    pub(crate) selected_date: NaiveDate,
    pub(crate) detail_cal_month: NaiveDate,
    pub(crate) selected_habit_id: Option<String>,
    pub(crate) show_archived: bool,
    pub(crate) today_strip_collapsed: bool,
    pub(crate) editor_open: bool,
    pub(crate) editing_habit_id: Option<String>,
    pub(crate) editor_goal_type: HabitGoalType,
    pub(crate) editor_freq_kind: HabitFreqKind,
    pub(crate) editor_specific_days: Vec<u8>,
    pub(crate) editor_weekly_target: u8,
    pub(crate) editor_time_of_day: HabitTimeOfDay,
    pub(crate) editor_color: String,
    pub(crate) editor_icon: String,
    pub(crate) editor_reminder_enabled: bool,
    pub(crate) editor_reminder_is_alarm: bool,
    pub(crate) confirm_delete_habit_id: Option<String>,
    pub(crate) name_input: Entity<InputState>,
    pub(crate) desc_input: Entity<InputState>,
    pub(crate) target_input: Entity<InputState>,
    pub(crate) unit_input: Entity<InputState>,
    pub(crate) reminder_time_input: Entity<InputState>,
    pub(crate) day_note_input: Entity<InputState>,
}

impl HabitsUiState {
    fn new<V: 'static>(
        today: NaiveDate,
        window: &mut Window,
        cx: &mut Context<V>,
        strings: &DesktopStrings,
    ) -> Self {
        Self {
            selected_date: today,
            detail_cal_month: today,
            selected_habit_id: None,
            show_archived: false,
            today_strip_collapsed: false,
            editor_open: false,
            editing_habit_id: None,
            editor_goal_type: HabitGoalType::Check,
            editor_freq_kind: HabitFreqKind::Daily,
            editor_specific_days: vec![1, 2, 3, 4, 5],
            editor_weekly_target: 3,
            editor_time_of_day: HabitTimeOfDay::Anytime,
            editor_color: "#4772FA".to_string(),
            editor_icon: "flame".to_string(),
            editor_reminder_enabled: false,
            editor_reminder_is_alarm: false,
            confirm_delete_habit_id: None,
            name_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.habits_name_placeholder)),
            desc_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.habits_desc_placeholder)),
            target_input: cx.new(|c| InputState::new(window, c).placeholder("8")),
            unit_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.habits_unit_placeholder)),
            reminder_time_input: cx.new(|c| InputState::new(window, c).placeholder("09:00")),
            day_note_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.habits_note_placeholder)),
        }
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Tracks orthogonal toolbar, picker, and multi-select view toggles"
)]
pub(crate) struct TasksUiState {
    pub(crate) selected_date: NaiveDate,
    pub(crate) last_auto_spawn_date: Option<NaiveDate>,
    pub(crate) selected_task_id: Option<String>,
    pub(crate) selected_project_id: Option<String>,
    pub(crate) selected_tag_filter: Option<String>,
    pub(crate) search_modal_open: bool,
    pub(crate) tablet_sidebar_open: bool,
    pub(crate) sidebar_cal_anchor_month: NaiveDate,
    pub(crate) sidebar_cal_sub_view: DatePopoverSubView,
    pub(crate) lists_tags_collapsed: bool,
    pub(crate) adding_section_for_project: Option<String>,
    pub(crate) renaming_section_id: Option<String>,
    pub(crate) inline_section_quick_add: Option<InlineSectionQuickAddTarget>,
    pub(crate) calendar_display_mode: CalendarDisplayMode,
    pub(crate) calendar_show_quiet_hours: bool,
    pub(crate) gantt_scale: GanttScale,
    pub(crate) collapsed_gantt_projects: HashSet<String>,
    pub(crate) calendar_hover: Option<CalendarHoverState>,
    pub(crate) calendar_hover_seq: u64,
    pub(crate) collapsed_smart_groups: HashSet<String>,
    pub(crate) focus_ui: FocusTimerUiState,
    pub(crate) habits_ui: HabitsUiState,
    pub(crate) new_section_input: Entity<InputState>,
    pub(crate) rename_section_input: Entity<InputState>,
    pub(crate) inline_section_task_input: Entity<InputState>,
    pub(crate) quick_add_priority: Priority,
    pub(crate) lunar_mode: LunarDisplayMode,
    pub(crate) completed_visibility: CompletedVisibility,
    pub(crate) board_layout: BoardLayoutMode,
    pub(crate) global_kanban_mode: GlobalKanbanMode,
    pub(crate) tag_sort: notoplus_domain::tasks_analytics::TagSortOrder,
    pub(crate) stats_range: notoplus_domain::tasks_analytics::StatisticsRange,
    pub(crate) stats_chart_mode: StatsChartMode,
    pub(crate) stats_hover_bucket: Option<usize>,
    pub(crate) delete_confirm: DeleteConfirmState,
    pub(crate) confirm_modal: ConfirmModalState,
    pub(crate) tag_filter_query: String,
    pub(crate) board_filter_query: String,
    pub(crate) task_search_query: String,
    pub(crate) confirm_delete_project_id: Option<String>,
    pub(crate) confirm_delete_tag_name: Option<String>,
    pub(crate) color_picking_tag: Option<String>,
    pub(crate) renaming_tag: Option<String>,
    pub(crate) edit_tag_modal_open: bool,
    pub(crate) edit_tag_color_hex: String,
    pub(crate) edit_tag_color_picker_open: bool,
    pub(crate) pending_tag_rename_sync: Option<String>,
    pub(crate) syncing_detail_inputs: bool,
    pub(crate) pending_detail_sync: Option<DetailFormDraft>,
    pub(crate) pending_schedule_sync: Option<(String, String, String)>,
    pub(crate) detail_dirty: bool,
    pub(crate) detail_auto_save_seq: u64,
    pub(crate) editing_subtask_id: Option<String>,
    pub(crate) pending_subtask_rename_sync: Option<String>,
    pub(crate) nested_subtask_parent_id: Option<String>,
    pub(crate) expanded_task_subtasks: HashSet<String>,
    pub(crate) expanded_recurring_series: HashSet<String>,
    pub(crate) is_selecting_mode: bool,
    pub(crate) selected_task_ids: HashSet<String>,
    pub(crate) bulk_delete_confirm: bool,
    pub(crate) show_bulk_move_popover: bool,
    pub(crate) bulk_move_selected_project_id: Option<String>,
    pub(crate) bulk_move_search_query: String,
    pub(crate) bulk_move_search_input: Entity<InputState>,
    pub(crate) show_toolbar_popover: bool,
    pub(crate) toolbar_open_sub: Option<ToolbarSubMenu>,
    pub(crate) toolbar_filter_sub: Option<ToolbarFilterSub>,
    pub(crate) show_tag_sort_menu: bool,
    pub(crate) recurring_group_by_status: bool,
    pub(crate) show_date_jump_popover: bool,
    pub(crate) context_menu: Option<TaskContextMenuState>,
    pub(crate) detail_popovers: DetailPopoversState,
    pub(crate) quick_add_rich: QuickAddRichState,
    pub(crate) board_ui: BoardUiState,
    pub(crate) derived_cache: TasksDerivedCache,
    pub(crate) tasks_watcher: Option<Arc<WorkspaceWatcher>>,
    pub(crate) tasks_watcher_stop: Option<Arc<AtomicBool>>,
    pub(crate) prefs_watcher: Option<Arc<WorkspaceWatcher>>,
    pub(crate) prefs_watcher_stop: Option<Arc<AtomicBool>>,
    pub(crate) task_search_input: Entity<InputState>,
    pub(crate) quick_add_input: Entity<InputState>,
    pub(crate) new_project_input: Entity<InputState>,
    pub(crate) board_filter_input: Entity<InputState>,
    pub(crate) new_tag_input: Entity<InputState>,
    pub(crate) tag_search_input: Entity<InputState>,
    pub(crate) tag_rename_input: Entity<InputState>,
    pub(crate) detail_title_input: Entity<InputState>,
    pub(crate) detail_desc_input: Entity<TextareaState>,
    pub(crate) detail_date_input: Entity<InputState>,
    pub(crate) detail_time_input: Entity<InputState>,
    pub(crate) detail_subtask_input: Entity<InputState>,
    pub(crate) editing_subtask_input: Entity<InputState>,
    pub(crate) nested_subtask_input: Entity<InputState>,
    pub(crate) detail_tag_input: Entity<InputState>,
    pub(crate) date_jump_input: Entity<InputState>,
}

#[derive(Clone)]
pub(crate) struct DetailFormDraft {
    pub(crate) title: String,
    pub(crate) desc: String,
    pub(crate) date_ymd: String,
    pub(crate) due_ymd: String,
    pub(crate) time_hhmm: String,
}

fn input_ph<V: 'static>(
    window: &mut Window,
    cx: &mut Context<V>,
    ph: &'static str,
) -> Entity<InputState> {
    cx.new(|c| InputState::new(window, c).placeholder(ph))
}

impl TasksUiState {
    pub(crate) fn new<V: 'static>(
        window: &mut Window,
        cx: &mut Context<V>,
        strings: &DesktopStrings,
    ) -> Self {
        let today = Local::now().date_naive();
        Self {
            selected_date: today,
            last_auto_spawn_date: None,
            selected_task_id: None,
            selected_project_id: None,
            selected_tag_filter: None,
            search_modal_open: false,
            tablet_sidebar_open: false,
            sidebar_cal_anchor_month: today,
            sidebar_cal_sub_view: DatePopoverSubView::Date,
            lists_tags_collapsed: false,
            adding_section_for_project: None,
            renaming_section_id: None,
            inline_section_quick_add: None,
            calendar_display_mode: CalendarDisplayMode::Week,
            calendar_show_quiet_hours: false,
            gantt_scale: GanttScale::Day,
            collapsed_gantt_projects: HashSet::new(),
            calendar_hover: None,
            calendar_hover_seq: 0,
            collapsed_smart_groups: HashSet::new(),
            focus_ui: FocusTimerUiState::new(window, cx, strings),
            habits_ui: HabitsUiState::new(today, window, cx, strings),
            new_section_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.section_name_placeholder)),
            rename_section_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.section_name_placeholder)),
            inline_section_task_input: cx.new(|c| {
                InputState::new(window, c).placeholder(strings.task_quick_add_placeholder)
            }),
            quick_add_priority: Priority::None,
            lunar_mode: LunarDisplayMode::Show,
            completed_visibility: CompletedVisibility::Hide,
            board_layout: BoardLayoutMode::Kanban,
            global_kanban_mode: GlobalKanbanMode::ByProject,
            tag_sort: notoplus_domain::tasks_analytics::TagSortOrder::NameAsc,
            stats_range: notoplus_domain::tasks_analytics::StatisticsRange::Days7,
            stats_chart_mode: StatsChartMode::Bar,
            stats_hover_bucket: None,
            delete_confirm: DeleteConfirmState::None,
            confirm_modal: ConfirmModalState::None,
            tag_filter_query: String::new(),
            board_filter_query: String::new(),
            task_search_query: String::new(),
            confirm_delete_project_id: None,
            confirm_delete_tag_name: None,
            color_picking_tag: None,
            renaming_tag: None,
            edit_tag_modal_open: false,
            edit_tag_color_hex: "#3B82F6".to_string(),
            edit_tag_color_picker_open: false,
            pending_tag_rename_sync: None,
            syncing_detail_inputs: false,
            pending_detail_sync: None,
            pending_schedule_sync: None,
            detail_dirty: false,
            detail_auto_save_seq: 0,
            editing_subtask_id: None,
            pending_subtask_rename_sync: None,
            nested_subtask_parent_id: None,
            expanded_task_subtasks: HashSet::new(),
            expanded_recurring_series: HashSet::new(),
            is_selecting_mode: false,
            selected_task_ids: HashSet::new(),
            bulk_delete_confirm: false,
            show_bulk_move_popover: false,
            bulk_move_selected_project_id: None,
            bulk_move_search_query: String::new(),
            bulk_move_search_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.board_search_projects_ph)),
            show_toolbar_popover: false,
            toolbar_open_sub: None,
            toolbar_filter_sub: None,
            show_tag_sort_menu: false,
            recurring_group_by_status: true,
            show_date_jump_popover: false,
            context_menu: None,
            detail_popovers: DetailPopoversState::new(today, window, cx, strings),
            quick_add_rich: QuickAddRichState::new(today, window, cx, strings),
            board_ui: BoardUiState::new(window, cx, strings),
            derived_cache: TasksDerivedCache::default(),
            tasks_watcher: None,
            tasks_watcher_stop: None,
            prefs_watcher: None,
            prefs_watcher_stop: None,
            task_search_input: input_ph(window, cx, strings.task_search_placeholder),
            quick_add_input: input_ph(window, cx, strings.task_quick_add_placeholder),
            new_project_input: input_ph(window, cx, strings.board_new_project_placeholder),
            board_filter_input: input_ph(window, cx, strings.board_filter_placeholder),
            new_tag_input: input_ph(window, cx, strings.tags_add_placeholder),
            tag_search_input: input_ph(window, cx, strings.tags_search_placeholder),
            tag_rename_input: input_ph(window, cx, strings.tag_rename_placeholder),
            detail_title_input: cx.new(|c| InputState::new(window, c)),
            detail_desc_input: cx.new(|c| {
                TextareaState::new(window, c)
                    .auto_grow(2, 6)
                    .placeholder(strings.detail_desc_placeholder)
            }),
            detail_date_input: input_ph(window, cx, "YYYY-MM-DD"),
            detail_time_input: input_ph(window, cx, "HH:MM"),
            detail_subtask_input: input_ph(window, cx, strings.detail_subtask_placeholder),
            editing_subtask_input: cx.new(|c| InputState::new(window, c)),
            nested_subtask_input: input_ph(window, cx, strings.detail_subtask_placeholder),
            detail_tag_input: input_ph(window, cx, strings.tags_add_placeholder),
            date_jump_input: input_ph(window, cx, "YYYY-MM-DD"),
        }
    }

    pub(crate) fn sync_from_task_view_prefs(&mut self, vp: &TaskViewPrefs) {
        self.lunar_mode = if vp.show_lunar_calendar {
            LunarDisplayMode::Show
        } else {
            LunarDisplayMode::Hide
        };
        self.completed_visibility = if vp.show_completed {
            CompletedVisibility::Show
        } else {
            CompletedVisibility::Hide
        };
        self.board_layout = if vp.kanban_view {
            BoardLayoutMode::Kanban
        } else {
            BoardLayoutMode::List
        };
    }

    pub(crate) fn refresh_placeholders<V: 'static>(
        &self,
        strings: &DesktopStrings,
        _locale: LocaleMode,
        window: &mut Window,
        cx: &mut Context<V>,
    ) {
        self.task_search_input.update(cx, |s, c| {
            s.set_placeholder(strings.task_search_placeholder, window, c);
        });
        self.quick_add_input.update(cx, |s, c| {
            s.set_placeholder(strings.task_quick_add_placeholder, window, c);
        });
        self.quick_add_rich.desc_textarea.update(cx, |s, c| {
            s.set_placeholder(strings.detail_desc_placeholder, window, c);
        });
        self.quick_add_rich.tag_input.update(cx, |s, c| {
            s.set_placeholder(strings.tags_add_placeholder, window, c);
        });
        self.quick_add_rich.subtask_input.update(cx, |s, c| {
            s.set_placeholder(strings.detail_subtask_placeholder, window, c);
        });
        self.detail_desc_input.update(cx, |s, c| {
            s.set_placeholder(strings.detail_desc_placeholder, window, c);
        });
        self.new_project_input.update(cx, |s, c| {
            s.set_placeholder(strings.board_new_project_placeholder, window, c);
        });
        self.detail_popovers.quick_project_input.update(cx, |s, c| {
            s.set_placeholder(strings.board_new_project_placeholder, window, c);
        });
        self.board_ui.project_search_input.update(cx, |s, c| {
            s.set_placeholder(strings.board_search_projects_ph, window, c);
        });
        self.detail_popovers
            .project_search_input
            .update(cx, |s, c| {
                s.set_placeholder(strings.board_search_projects_ph, window, c);
            });
        self.new_tag_input.update(cx, |s, c| {
            s.set_placeholder(strings.tags_add_placeholder, window, c);
        });
        self.tag_search_input.update(cx, |s, c| {
            s.set_placeholder(strings.tags_search_placeholder, window, c);
        });
        self.board_filter_input.update(cx, |s, c| {
            s.set_placeholder(strings.board_filter_placeholder, window, c);
        });
        self.tag_rename_input.update(cx, |s, c| {
            s.set_placeholder(strings.tag_rename_placeholder, window, c);
        });
        self.detail_subtask_input.update(cx, |s, c| {
            s.set_placeholder(strings.detail_subtask_placeholder, window, c);
        });
        self.nested_subtask_input.update(cx, |s, c| {
            s.set_placeholder(strings.detail_subtask_placeholder, window, c);
        });
        self.detail_tag_input.update(cx, |s, c| {
            s.set_placeholder(strings.tags_add_placeholder, window, c);
        });
        self.focus_ui.new_preset_input.update(cx, |s, c| {
            s.set_placeholder(strings.focus_add_preset_placeholder, window, c);
        });
        self.habits_ui.name_input.update(cx, |s, c| {
            s.set_placeholder(strings.habits_name_placeholder, window, c);
        });
        self.habits_ui.desc_input.update(cx, |s, c| {
            s.set_placeholder(strings.habits_desc_placeholder, window, c);
        });
        self.habits_ui.unit_input.update(cx, |s, c| {
            s.set_placeholder(strings.habits_unit_placeholder, window, c);
        });
        self.habits_ui.day_note_input.update(cx, |s, c| {
            s.set_placeholder(strings.habits_note_placeholder, window, c);
        });
        self.new_section_input.update(cx, |s, c| {
            s.set_placeholder(strings.section_name_placeholder, window, c);
        });
        self.rename_section_input.update(cx, |s, c| {
            s.set_placeholder(strings.section_name_placeholder, window, c);
        });
        self.inline_section_task_input.update(cx, |s, c| {
            s.set_placeholder(strings.task_quick_add_placeholder, window, c);
        });
    }
}
