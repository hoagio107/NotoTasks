use chrono::{Local, NaiveDate};
use gpui::{AppContext as _, Context, Entity, Window};
use gpui_component::input::InputState;
use notoplus_domain::i18n::DesktopStrings;
use notoplus_domain::models::Priority;
use notoplus_domain::tasks_analytics::{BoardSortOrder, StatisticsRange, TagSortOrder};
use notoplus_storage::WorkspaceWatcher;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum CalendarViewMode {
    #[default]
    WeekStrip,
    MonthGrid,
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
pub(crate) enum QuickAddSchedule {
    #[default]
    SelectedDay,
    Today,
    Tomorrow,
    Unplanned,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum CommandPaletteState {
    #[default]
    Closed,
    Open,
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

pub(crate) struct TasksUiState {
    pub(crate) selected_date: NaiveDate,
    pub(crate) selected_task_id: Option<String>,
    pub(crate) selected_project_id: Option<String>,
    pub(crate) quick_add_schedule: QuickAddSchedule,
    pub(crate) quick_add_priority: Priority,
    pub(crate) calendar_mode: CalendarViewMode,
    pub(crate) lunar_mode: LunarDisplayMode,
    pub(crate) completed_visibility: CompletedVisibility,
    pub(crate) board_layout: BoardLayoutMode,
    pub(crate) board_sort: BoardSortOrder,
    pub(crate) tag_sort: TagSortOrder,
    pub(crate) stats_range: StatisticsRange,
    pub(crate) command_palette: CommandPaletteState,
    pub(crate) delete_confirm: DeleteConfirmState,
    pub(crate) tag_filter_query: String,
    pub(crate) board_filter_query: String,
    pub(crate) command_query: String,
    pub(crate) command_selected_idx: usize,
    pub(crate) renaming_tag: Option<String>,
    pub(crate) pending_tag_rename_sync: Option<String>,
    pub(crate) show_detail_calendar_popover: bool,
    pub(crate) sidebar_width_px: f32,
    pub(crate) pending_detail_sync: Option<DetailFormDraft>,
    pub(crate) pending_schedule_sync: Option<(String, String)>,
    pub(crate) tasks_watcher: Option<Arc<WorkspaceWatcher>>,
    pub(crate) quick_add_input: Entity<InputState>,
    pub(crate) new_project_input: Entity<InputState>,
    pub(crate) board_filter_input: Entity<InputState>,
    pub(crate) new_tag_input: Entity<InputState>,
    pub(crate) tag_search_input: Entity<InputState>,
    pub(crate) tag_rename_input: Entity<InputState>,
    pub(crate) command_palette_input: Entity<InputState>,
    pub(crate) detail_title_input: Entity<InputState>,
    pub(crate) detail_desc_input: Entity<InputState>,
    pub(crate) detail_date_input: Entity<InputState>,
    pub(crate) detail_time_input: Entity<InputState>,
    pub(crate) detail_subtask_input: Entity<InputState>,
    pub(crate) detail_tag_input: Entity<InputState>,
}

#[derive(Clone)]
pub(crate) struct DetailFormDraft {
    pub(crate) title: String,
    pub(crate) desc: String,
    pub(crate) date_ymd: String,
    pub(crate) time_hhmm: String,
}

impl TasksUiState {
    pub(crate) fn new<V: 'static>(
        window: &mut Window,
        cx: &mut Context<V>,
        strings: &DesktopStrings,
    ) -> Self {
        Self {
            selected_date: Local::now().date_naive(),
            selected_task_id: None,
            selected_project_id: None,
            quick_add_schedule: QuickAddSchedule::SelectedDay,
            quick_add_priority: Priority::None,
            calendar_mode: CalendarViewMode::WeekStrip,
            lunar_mode: LunarDisplayMode::Show,
            completed_visibility: CompletedVisibility::Hide,
            board_layout: BoardLayoutMode::Kanban,
            board_sort: BoardSortOrder::PriorityDesc,
            tag_sort: TagSortOrder::NameAsc,
            stats_range: StatisticsRange::Days7,
            command_palette: CommandPaletteState::Closed,
            delete_confirm: DeleteConfirmState::None,
            tag_filter_query: String::new(),
            board_filter_query: String::new(),
            command_query: String::new(),
            command_selected_idx: 0,
            renaming_tag: None,
            pending_tag_rename_sync: None,
            show_detail_calendar_popover: false,
            sidebar_width_px: 252.0,
            pending_detail_sync: None,
            pending_schedule_sync: None,
            tasks_watcher: None,
            quick_add_input: cx.new(|c| {
                InputState::new(window, c).placeholder(strings.task_quick_add_placeholder)
            }),
            new_project_input: cx.new(|c| {
                InputState::new(window, c).placeholder(strings.board_new_project_placeholder)
            }),
            board_filter_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.board_filter_placeholder)),
            new_tag_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.tags_add_placeholder)),
            tag_search_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.tags_search_placeholder)),
            tag_rename_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.tag_rename_placeholder)),
            command_palette_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.cmd_palette_placeholder)),
            detail_title_input: cx.new(|c| InputState::new(window, c)),
            detail_desc_input: cx.new(|c| InputState::new(window, c)),
            detail_date_input: cx.new(|c| InputState::new(window, c).placeholder("YYYY-MM-DD")),
            detail_time_input: cx.new(|c| InputState::new(window, c).placeholder("HH:MM")),
            detail_subtask_input: cx.new(|c| {
                InputState::new(window, c).placeholder(strings.detail_subtask_placeholder)
            }),
            detail_tag_input: cx
                .new(|c| InputState::new(window, c).placeholder(strings.tags_add_placeholder)),
        }
    }

    pub(crate) fn refresh_placeholders<V: 'static>(
        &self,
        strings: &DesktopStrings,
        window: &mut Window,
        cx: &mut Context<V>,
    ) {
        self.quick_add_input.update(cx, |s, c| {
            s.set_placeholder(strings.task_quick_add_placeholder, window, c);
        });
        self.new_project_input.update(cx, |s, c| {
            s.set_placeholder(strings.board_new_project_placeholder, window, c);
        });
        self.new_tag_input.update(cx, |s, c| {
            s.set_placeholder(strings.tags_add_placeholder, window, c);
        });
        self.tag_search_input.update(cx, |s, c| {
            s.set_placeholder(strings.tags_search_placeholder, window, c);
        });
        self.command_palette_input.update(cx, |s, c| {
            s.set_placeholder(strings.cmd_palette_placeholder, window, c);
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
        self.detail_tag_input.update(cx, |s, c| {
            s.set_placeholder(strings.tags_add_placeholder, window, c);
        });
    }
}
