pub(crate) mod account_popover;
pub(crate) mod calendar;
pub(crate) mod detail_drawer;
pub(crate) mod habits;
pub(crate) mod kanban;
pub(crate) mod lists_sidebar;
pub(crate) mod matrix_gantt;
pub(crate) mod organize;
pub(crate) mod overlays;
pub(crate) mod pickers;
pub(crate) mod pomodoro;
pub(crate) mod projects;
pub(crate) mod quick_add_modal;
pub(crate) mod rail;
pub(crate) mod repeat_builder;
pub(crate) mod settings;
pub(crate) mod sidebar_calendar;
pub(crate) mod tasks_list;
pub(crate) mod titlebar;
pub(crate) mod toolbar_popover;

/// Lossless bounded conversion from UI counts/indices (`<= 65_535`) to `f32`.
#[must_use]
pub(crate) fn count_f32(n: usize) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(u16::MAX))
}

#[must_use]
pub(crate) fn u32_f32(n: u32) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(u16::MAX))
}

#[must_use]
pub(crate) fn u64_f32(n: u64) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(u16::MAX))
}

#[must_use]
pub(crate) fn i32_f32(n: i32) -> f32 {
    f32::from(i16::try_from(n).unwrap_or(0))
}

#[must_use]
pub(crate) fn i64_f32(n: i64) -> f32 {
    f32::from(i16::try_from(n).unwrap_or(0))
}
