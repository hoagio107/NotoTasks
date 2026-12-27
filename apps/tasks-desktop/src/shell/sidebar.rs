pub(crate) use crate::shell::ui_kit::{heading_text, pill_chip};
pub(crate) use notoplus_ui::ui_kit::svg_icon;

/// Top-level sections pinned along the Fern left Icon Rail.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum NavSection {
    Tasks,
    Projects,
    Recurring,
    Calendar,
    Habits,
    Focus,
    Kanban,
    Statistics,
}

/// Smart Lists, Tags, and bottom archive views inside the collapsible Tasks Sidebar.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TaskSubTab {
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
