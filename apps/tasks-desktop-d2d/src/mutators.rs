//! Pure snapshot & UI state mutation handlers for `nototasks-d2d` (1:1 GPUI Fern parity).

use crate::actions::Action;
use crate::modal_state::{
    ConfirmModalState, FocusSidePanel, GanttScale, HabitEditorState, ProjectEditorState,
    QuickAddSubtaskDraft, TagEditorState,
};
use crate::picker_mutators::{
    apply_picker_and_context_actions, build_reminders_from_offsets,
    hydrate_detail_picker_for_popover,
};
use crate::state::{
    AppState, DeleteConfirmState, DetailDraft, InputTarget, NavSection, QuickAddRichState,
    SidebarCalSubView, TaskSubTab,
};
use chrono::{Datelike, Days, Local, NaiveDate};
use notoplus_domain::filters::{active_projects, is_task_overdue};
use notoplus_domain::habits_ops::{
    HabitUpsertInput, create_habit_in_snapshot, delete_habit_in_snapshot,
    increment_habit_log_in_snapshot, toggle_archive_habit_in_snapshot,
    toggle_habit_checkin_in_snapshot, toggle_habit_skip_in_snapshot, update_habit_in_snapshot,
    update_habit_log_note_in_snapshot,
};
use notoplus_domain::models::{
    FocusPresetRecord, FocusSessionRecord, HabitFrequency, HabitGoalType, HabitReminderConfig,
    HabitTimeOfDay, Priority, format_date_ymd, habit_log_id,
};
use notoplus_domain::nlp_parser::{KnownProjectRef, parse_natural_task_command};
use notoplus_domain::recurrence::{
    naive_date_to_local_midnight_ms, parse_virtual_task_id, split_recurring_task,
    toggle_task_completion,
};
use notoplus_domain::tasks_ops::{
    NewTaskInput, add_subtask_in_snapshot, apply_matrix_drop_in_snapshot,
    create_project_in_snapshot, create_section_in_snapshot, create_task_in_snapshot,
    delete_project_in_snapshot, delete_section_in_snapshot, delete_tag_in_snapshot,
    duplicate_task_in_snapshot, empty_trash_in_snapshot, move_task_to_section_in_snapshot,
    parse_task_description_display, purge_task_permanently_in_snapshot, rename_section_in_snapshot,
    rename_subtask_in_snapshot, rename_tag_in_snapshot, reschedule_task_to_date,
    restore_task_from_trash_in_snapshot, set_project_dates_in_snapshot,
    soft_delete_task_in_snapshot, toggle_archive_project_in_snapshot, update_project_in_snapshot,
    update_tag_color_in_snapshot,
};

const MAX_UNDO_DEPTH: usize = 40;

pub(crate) fn push_undo(state: &mut AppState) {
    state.undo_stack.push(state.snapshot.clone());
    if state.undo_stack.len() > MAX_UNDO_DEPTH {
        state.undo_stack.remove(0);
    }
    state.redo_stack.clear();
}

pub(crate) fn select_task(state: &mut AppState, task_id: &str) {
    let real_id = parse_virtual_task_id(task_id).map_or(task_id, |(src, _)| src);
    if let Some(task) = state.snapshot.tasks.iter().find(|t| t.id == real_id) {
        let mut title = notoplus_d2d::text_edit::TextBuffer::from_text(&task.title, false);
        title.move_end(false);
        let desc_clean = task
            .description
            .as_deref()
            .map_or_default(parse_task_description_display);
        let desc = notoplus_d2d::text_edit::TextBuffer::from_text(desc_clean, true);
        state.detail_draft = Some(DetailDraft {
            task_id: task.id.clone(),
            title,
            description: desc,
            subtask_input: notoplus_d2d::text_edit::TextBuffer::new(false),
            renaming_subtask: None,
            adding_child_for: None,
        });
        state.detail_popover = None;
        state.detail_dirty_since_ms = None;
    }
}

#[must_use]
pub(crate) fn shift_naive_month(anchor: NaiveDate, delta_months: i32) -> NaiveDate {
    let total = anchor.year() * 12 + (anchor.month().cast_signed() - 1) + delta_months;
    let year = total.div_euclid(12);
    let month = u32::try_from(total.rem_euclid(12) + 1).unwrap_or(1);
    NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(anchor)
}

pub(crate) fn record_pomodoro_session(state: &mut AppState, minutes: u32) -> bool {
    let now_ms = Local::now().timestamp_millis();
    let label = state
        .pomodoro
        .linked_task_id
        .as_deref()
        .and_then(|tid| state.snapshot.tasks.iter().find(|t| t.id == tid))
        .map_or_else(|| "Focus Session".to_string(), |t| t.title.clone());
    let rec = FocusSessionRecord {
        id: uuid::Uuid::new_v4().to_string(),
        task_id: state.pomodoro.linked_task_id.clone(),
        label,
        started_at_ms: state
            .pomodoro
            .started_at_ms
            .unwrap_or_else(|| now_ms - i64::from(minutes) * 60_000),
        ended_at_ms: now_ms,
        duration_minutes: minutes.max(1),
        is_stopwatch: state.pomodoro.is_stopwatch,
    };
    state.snapshot.focus_sessions.insert(0, rec.clone());
    state.prefs.focus_sessions.insert(0, rec);
    state.pomodoro.started_at_ms = None;
    true
}

/// Applies a pure in-memory action. Returns `(snapshot_dirty, prefs_dirty)`.
pub(crate) fn apply_local_action(state: &mut AppState, action: &Action) -> (bool, bool) {
    match action {
        Action::SelectSection(sec) => {
            state.active_section = *sec;
            state.search_modal_open = false;
            state.show_toolbar_popover = false;
            state.detail_popover = None;
            state.context_menu = None;
            if *sec == NavSection::Projects && state.selected_project_id.is_none() {
                state.selected_project_id = active_projects(&state.snapshot)
                    .first()
                    .map(|p| p.id.clone());
            }
            (false, false)
        }
        Action::SelectTaskTab(tab) => {
            state.active_section = NavSection::Tasks;
            state.task_tab = *tab;
            state.detail_draft = None;
            state.detail_popover = None;
            state.show_toolbar_popover = false;
            state.is_selecting_mode = false;
            state.selected_task_ids.clear();
            let today = Local::now().date_naive();
            if *tab == TaskSubTab::Today {
                state.selected_date = today;
                state.sidebar_cal_anchor =
                    NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
            } else if *tab == TaskSubTab::Tomorrow {
                let tmrw = today + Days::new(1);
                state.selected_date = tmrw;
                state.sidebar_cal_anchor =
                    NaiveDate::from_ymd_opt(tmrw.year(), tmrw.month(), 1).unwrap_or(tmrw);
            }
            (false, false)
        }
        Action::SelectTagFilter(tag) => {
            state.active_section = NavSection::Tasks;
            state.task_tab = TaskSubTab::TagFilter;
            state.selected_tag_filter.clone_from(tag);
            state.detail_draft = None;
            state.show_toolbar_popover = false;
            (false, false)
        }
        Action::ToggleListsTagsCollapsed => {
            state.lists_tags_collapsed = !state.lists_tags_collapsed;
            (false, false)
        }
        Action::SelectProject(pid) => {
            state.active_section = NavSection::Projects;
            state.selected_project_id = Some(pid.clone());
            state.detail_draft = None;
            state.show_toolbar_popover = false;
            state.search_modal_open = false;
            (false, false)
        }
        Action::SetShowArchivedProjects(arch) => {
            state.show_archived_projects = *arch;
            // Auto-select first project in the newly chosen tab (1:1 GPUI)
            state.selected_project_id = state
                .snapshot
                .projects
                .iter()
                .find(|pr| (pr.status.as_deref() == Some("archived")) == *arch)
                .map(|pr| pr.id.clone());
            state.detail_draft = None;
            (false, false)
        }
        Action::ToggleSecondarySidebar => {
            if state.was_tablet_viewport {
                state.tablet_sidebar_open = !state.tablet_sidebar_open;
                (false, false)
            } else {
                state.sidebar_collapsed = !state.sidebar_collapsed;
                state.prefs.task_view_prefs.tasks_sidebar_collapsed = state.sidebar_collapsed;
                state.prefs.sidebar_collapsed = state.sidebar_collapsed;
                (false, true)
            }
        }
        Action::SetProjectViewMode(m) => {
            state.project_view_mode = *m;
            state.prefs.task_view_prefs.kanban_view = *m == crate::state::ProjectViewMode::Kanban;
            (false, true)
        }
        Action::SetGlobalKanbanMode(m) => {
            state.global_kanban_mode = *m;
            (false, false)
        }
        Action::SidebarCalSelectDay(_)
        | Action::SidebarCalShiftMonth(_)
        | Action::SidebarCalShiftYearPage(_)
        | Action::SidebarCalSetSubView(_)
        | Action::SidebarCalSelectMonth(_)
        | Action::SidebarCalSelectYear(_)
        | Action::ToggleLunarMode
        | Action::SetCalendarMode(_)
        | Action::CalendarShift(_)
        | Action::CalendarGoToday
        | Action::CalendarSelectDay(_)
        | Action::CalendarJumpToDate(_)
        | Action::SetGanttScale(_)
        | Action::ToggleGanttProjectCollapsed(_)
        | Action::ToggleCalendarQuietHours
        | Action::SetCalendarHover(_)
        | Action::KeepCalendarHover
        | Action::SetStatsRange(_)
        | Action::SetStatsChartMode(_)
        | Action::SetStatsHoverBucket(_)
        | Action::ToggleRecurringExpanded(_)
        | Action::ToggleRecurringGroupByStatus
        | Action::ToggleTagSortPopover
        | Action::SetTagSortOrder(_)
        | Action::OpenEditTagModal(_)
        | Action::TagEditorToggleColorPicker
        | Action::TagEditorSetColor(_)
        | Action::TagEditorSubmit
        | Action::RequestDeleteTag(_)
        | Action::SetSettingsSyncSubTab(_)
        | Action::FocusInput(_) => apply_calendar_nav_actions(state, action),
        _ => apply_task_and_module_actions(state, action),
    }
}

fn apply_sidebar_cal_actions(state: &mut AppState, action: &Action) {
    match action {
        Action::SidebarCalSelectDay(d) => {
            state.active_section = NavSection::Tasks;
            state.task_tab = TaskSubTab::Today;
            state.selected_date = *d;
            state.sidebar_cal_anchor =
                NaiveDate::from_ymd_opt(d.year(), d.month(), 1).unwrap_or(*d);
            state.sidebar_cal_sub_view = SidebarCalSubView::Date;
            state.detail_draft = None;
            state.show_toolbar_popover = false;
            state.settings_open = false;
            state.notifications_open = false;
        }
        Action::SidebarCalShiftMonth(delta) => {
            state.sidebar_cal_anchor = shift_naive_month(state.sidebar_cal_anchor, *delta);
            state.sidebar_cal_sub_view = SidebarCalSubView::Date;
        }
        Action::SidebarCalShiftYearPage(delta_years) => {
            let y = (state.sidebar_cal_anchor.year() + *delta_years).clamp(1970, 2100);
            let m = state.sidebar_cal_anchor.month();
            state.sidebar_cal_anchor =
                NaiveDate::from_ymd_opt(y, m, 1).unwrap_or(state.sidebar_cal_anchor);
        }
        Action::SidebarCalSetSubView(sv) => {
            state.sidebar_cal_sub_view = if state.sidebar_cal_sub_view == *sv {
                SidebarCalSubView::Date
            } else {
                *sv
            };
        }
        Action::SidebarCalSelectMonth(month) => {
            let y = state.sidebar_cal_anchor.year();
            state.sidebar_cal_anchor =
                NaiveDate::from_ymd_opt(y, *month, 1).unwrap_or(state.sidebar_cal_anchor);
            state.sidebar_cal_sub_view = SidebarCalSubView::Date;
        }
        Action::SidebarCalSelectYear(year) => {
            let m = state.sidebar_cal_anchor.month();
            state.sidebar_cal_anchor =
                NaiveDate::from_ymd_opt(*year, m, 1).unwrap_or(state.sidebar_cal_anchor);
            state.sidebar_cal_sub_view = SidebarCalSubView::Date;
        }
        _ => {}
    }
}

fn apply_calendar_nav_actions(state: &mut AppState, action: &Action) -> (bool, bool) {
    match action {
        Action::SidebarCalSelectDay(_)
        | Action::SidebarCalShiftMonth(_)
        | Action::SidebarCalShiftYearPage(_)
        | Action::SidebarCalSetSubView(_)
        | Action::SidebarCalSelectMonth(_)
        | Action::SidebarCalSelectYear(_) => {
            apply_sidebar_cal_actions(state, action);
            (false, false)
        }
        Action::ToggleLunarMode => {
            state.prefs.task_view_prefs.show_lunar_calendar =
                !state.prefs.task_view_prefs.show_lunar_calendar;
            (false, true)
        }
        Action::SetCalendarMode(m) => {
            state.calendar_mode = *m;
            state.calendar_hover = None;
            (false, false)
        }
        Action::CalendarShift(delta) => {
            state.calendar_hover = None;
            match state.calendar_mode {
                crate::state::CalendarMode::Month => {
                    state.calendar_month = shift_naive_month(state.calendar_month, *delta);
                }
                crate::state::CalendarMode::Week => {
                    let step = u64::from(delta.unsigned_abs()) * 7;
                    state.selected_date = if *delta >= 0 {
                        state.selected_date + Days::new(step)
                    } else {
                        state
                            .selected_date
                            .checked_sub_days(Days::new(step))
                            .unwrap_or(state.selected_date)
                    };
                    state.calendar_month = NaiveDate::from_ymd_opt(
                        state.selected_date.year(),
                        state.selected_date.month(),
                        1,
                    )
                    .unwrap_or(state.selected_date);
                }
                crate::state::CalendarMode::Gantt => {
                    let step_days = match state.gantt_scale {
                        GanttScale::Day => 7_u64,
                        GanttScale::Week => 14_u64,
                    } * u64::from(delta.unsigned_abs());
                    state.gantt_start_date = if *delta >= 0 {
                        state.gantt_start_date + Days::new(step_days)
                    } else {
                        state
                            .gantt_start_date
                            .checked_sub_days(Days::new(step_days))
                            .unwrap_or(state.gantt_start_date)
                    };
                }
            }
            (false, false)
        }
        Action::CalendarGoToday => {
            let today = Local::now().date_naive();
            state.selected_date = today;
            state.calendar_month =
                NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
            let mon = u64::from(today.weekday().num_days_from_monday());
            state.gantt_start_date = today.checked_sub_days(Days::new(mon)).unwrap_or(today);
            state.calendar_hover = None;
            (false, false)
        }
        Action::CalendarSelectDay(d) => {
            state.selected_date = *d;
            (false, false)
        }
        Action::CalendarJumpToDate(d) => {
            let mon = u64::from(d.weekday().num_days_from_monday());
            state.gantt_start_date = d.checked_sub_days(Days::new(mon)).unwrap_or(*d);
            state.selected_date = *d;
            state.calendar_month = NaiveDate::from_ymd_opt(d.year(), d.month(), 1).unwrap_or(*d);
            state.calendar_hover = None;
            (false, false)
        }
        Action::SetGanttScale(scale) => {
            state.gantt_scale = *scale;
            (false, false)
        }
        Action::ToggleGanttProjectCollapsed(key) => {
            if !state.gantt_collapsed_projects.remove(key) {
                state.gantt_collapsed_projects.insert(key.clone());
            }
            (false, false)
        }
        Action::ToggleCalendarQuietHours => {
            state.calendar_quiet_hours_expanded = !state.calendar_quiet_hours_expanded;
            (false, false)
        }
        Action::SetCalendarHover(h) => {
            state.calendar_hover.clone_from(h);
            (false, false)
        }
        Action::KeepCalendarHover => (false, false),
        other => apply_organize_nav_actions(state, other),
    }
}

fn apply_organize_nav_actions(state: &mut AppState, action: &Action) -> (bool, bool) {
    match action {
        Action::SetStatsRange(r) => {
            state.stats_range = *r;
            state.stats_hover_bucket = None;
            (false, false)
        }
        Action::SetStatsChartMode(m) => {
            state.stats_chart_mode = *m;
            (false, false)
        }
        Action::SetStatsHoverBucket(b) => {
            state.stats_hover_bucket = *b;
            (false, false)
        }
        Action::ToggleRecurringExpanded(sid) => {
            if !state.expanded_recurring_series.remove(sid) {
                state.expanded_recurring_series.insert(sid.clone());
            }
            (false, false)
        }
        Action::ToggleRecurringGroupByStatus => {
            state.recurring_group_by_status = !state.recurring_group_by_status;
            (false, false)
        }
        Action::ToggleTagSortPopover => {
            state.show_tag_sort_popover = !state.show_tag_sort_popover;
            (false, false)
        }
        Action::SetTagSortOrder(ord) => {
            state.tag_sort_order = *ord;
            state.show_tag_sort_popover = false;
            (false, false)
        }
        Action::OpenEditTagModal(name) => {
            let color = state
                .snapshot
                .tags
                .iter()
                .find(|t| t.name.eq_ignore_ascii_case(name))
                .map(|t| t.color.clone())
                .filter(|c| !c.is_empty());
            state.tag_editor = Some(TagEditorState {
                original_name: Some(name.clone()),
                name_buf: notoplus_d2d::text_edit::TextBuffer::from_text(name, false),
                color,
                show_color_picker: false,
            });
            state.active_input = Some(InputTarget::TagEditorName);
            (false, false)
        }
        Action::TagEditorToggleColorPicker => {
            if let Some(te) = state.tag_editor.as_mut() {
                te.show_color_picker = !te.show_color_picker;
            }
            (false, false)
        }
        Action::TagEditorSetColor(c) => {
            if let Some(te) = state.tag_editor.as_mut() {
                te.color.clone_from(c);
            }
            (false, false)
        }
        Action::TagEditorSubmit => apply_tag_editor_submit(state),
        Action::RequestDeleteTag(name) => {
            state.confirm_modal = Some(ConfirmModalState::DeleteTag {
                tag_name: name.clone(),
            });
            (false, false)
        }
        Action::SetSettingsSyncSubTab(tab) => {
            state.settings_sync_sub_tab = *tab;
            (false, false)
        }
        Action::FocusInput(target) => {
            state.active_input = Some(*target);
            (false, false)
        }
        _ => (false, false),
    }
}

fn apply_task_and_module_actions(state: &mut AppState, action: &Action) -> (bool, bool) {
    if let Some(res) = apply_picker_and_context_actions(state, action) {
        return res;
    }
    match action {
        Action::ToggleQuickAddModal
        | Action::QuickAddToggleSubPopover(_)
        | Action::QuickAddClearDate
        | Action::QuickAddClearTime
        | Action::QuickAddSetPriority(_)
        | Action::QuickAddInsertHint(_)
        | Action::ToggleNlpQuickAdd
        | Action::QuickAddToggleSubtasksArea
        | Action::QuickAddAddSubtask
        | Action::QuickAddToggleSubtask(_)
        | Action::QuickAddRemoveSubtask(_)
        | Action::QuickAddStartNestedSub(_)
        | Action::QuickAddAddNestedSub(_)
        | Action::QuickAddToggleNestedSub(_, _)
        | Action::QuickAddRemoveNestedSub(_, _)
        | Action::QuickAddClear
        | Action::SubmitQuickAdd => apply_quick_add_actions(state, action),

        Action::ToggleToolbarPopover
        | Action::SetToolbarLevel2(_)
        | Action::SetToolbarFilterLevel3(_)
        | Action::ToggleShowCompleted
        | Action::ToggleShowSubtasks
        | Action::ToggleShowTags
        | Action::ToggleShowDescriptions
        | Action::ToggleShowProjects
        | Action::ToggleGroupByTimeBlock
        | Action::ToggleFilterOverdue
        | Action::ToggleFilterPriority(_)
        | Action::ToggleFilterTag(_)
        | Action::ToggleFilterProject(_)
        | Action::ClearAllTaskFilters
        | Action::SetTaskSort(_)
        | Action::ToggleGroupCollapsed(_)
        | Action::ToggleTaskSubtasksExpanded(_)
        | Action::ToggleTodayHabitsCollapsed
        | Action::MoveOverdueToToday
        | Action::ToggleSelectMode
        | Action::ToggleTaskSelected(_)
        | Action::BulkSelectAll
        | Action::OpenBulkMoveModal
        | Action::BulkMoveSelectedToProject(_)
        | Action::RequestBulkDeleteSelected
        | Action::ConfirmBulkDeleteSelected
        | Action::ReorderSiblingTask { .. } => apply_toolbar_and_group_actions(state, action),

        Action::SelectTask(_)
        | Action::CloseDetailDrawer
        | Action::ToggleDetailPopover(_)
        | Action::ToggleTaskComplete(_)
        | Action::ToggleTaskCancel(_)
        | Action::DuplicateTask(_)
        | Action::RequestDeleteTask(_)
        | Action::ConfirmDeleteTask { .. }
        | Action::SaveDetailDraft
        | Action::SetDetailPriority(_)
        | Action::RemoveDetailTag(_)
        | Action::AddSubtaskToSelected
        | Action::StartRenameSubtask(_)
        | Action::CommitRenameSubtask
        | Action::CancelRenameSubtask
        | Action::StartAddNestedSubtask(_)
        | Action::CommitAddNestedSubtask
        | Action::ToggleSubtask(_)
        | Action::DeleteSubtask(_)
        | Action::SplitRecurringOccurrence(_)
        | Action::Undo
        | Action::Redo => apply_task_crud_actions(state, action),

        _ => apply_secondary_module_actions(state, action),
    }
}

fn prepopulate_quick_add_context(state: &mut AppState) {
    let today = Local::now().date_naive();
    let is_fresh = state.quick_add.title.text().trim().is_empty()
        && state.quick_add.date_val.is_none()
        && state.quick_add.project_id.is_none()
        && state.quick_add.tags.is_empty();
    if !is_fresh {
        return;
    }
    match state.active_section {
        NavSection::Projects => {
            state
                .quick_add
                .project_id
                .clone_from(&state.selected_project_id);
        }
        NavSection::Calendar => {
            state.quick_add.date_val = Some(state.selected_date);
        }
        NavSection::Tasks => match state.task_tab {
            TaskSubTab::Today | TaskSubTab::Next7Days => {
                state.quick_add.date_val = Some(state.selected_date);
            }
            TaskSubTab::Tomorrow => {
                state.quick_add.date_val = Some(today + Days::new(1));
            }
            TaskSubTab::TagFilter => {
                if let Some(tag) = &state.selected_tag_filter {
                    state.quick_add.tags = vec![tag.clone()];
                }
            }
            _ => {}
        },
        _ => {}
    }
    let anchor = state.quick_add.date_val.unwrap_or(today);
    state.quick_add.cal_month =
        NaiveDate::from_ymd_opt(anchor.year(), anchor.month(), 1).unwrap_or(today);
}

fn apply_quick_add_actions(state: &mut AppState, action: &Action) -> (bool, bool) {
    match action {
        Action::ToggleQuickAddModal => {
            state.quick_add.modal_open = !state.quick_add.modal_open;
            state.quick_add.active_sub_popover = None;
            if state.quick_add.modal_open {
                prepopulate_quick_add_context(state);
                state.active_input = Some(InputTarget::QuickAddTitle);
                state.ui_state.focused_id = Some(notoplus_d2d::ui::widget_id((
                    "input",
                    InputTarget::QuickAddTitle,
                )));
            }
            (false, false)
        }
        Action::QuickAddToggleSubPopover(sub) => {
            state.quick_add.active_sub_popover = if state.quick_add.active_sub_popover == Some(*sub)
            {
                None
            } else {
                state.quick_add.search_buf.clear();
                state.quick_add.reminder_custom_open = false;
                if matches!(
                    sub,
                    crate::state::QuickAddSubPopover::Tags
                        | crate::state::QuickAddSubPopover::Project
                ) {
                    state.active_input = Some(InputTarget::QuickAddSearch);
                }
                Some(*sub)
            };
            (false, false)
        }
        Action::QuickAddClearDate => {
            state.quick_add.date_val = None;
            state.quick_add.end_date_val = None;
            state.quick_add.multi_day = false;
            state.quick_add.time_hm = None;
            (false, false)
        }
        Action::QuickAddClearTime => {
            state.quick_add.time_hm = None;
            (false, false)
        }
        Action::QuickAddSetPriority(pr) => {
            state.quick_add.priority = *pr;
            state.quick_add.active_sub_popover = None;
            (false, false)
        }
        Action::QuickAddInsertHint(token) => {
            let cur = state.quick_add.title.text().to_string();
            let replaced = replace_trailing_trigger(&cur, token);
            state.quick_add.title = notoplus_d2d::text_edit::TextBuffer::from_text(replaced, false);
            state.quick_add.title.move_end(false);
            state.active_input = Some(InputTarget::QuickAddTitle);
            (false, false)
        }
        Action::ToggleNlpQuickAdd => {
            state.prefs.nlp_quick_add_enabled = !state.prefs.nlp_quick_add_enabled;
            (false, true)
        }
        _ => apply_quick_add_subtask_and_submit(state, action),
    }
}

fn replace_trailing_trigger(cur: &str, replacement: &str) -> String {
    if let Some(idx) = cur.rfind(|c: char| c.is_whitespace()) {
        format!("{} {replacement} ", &cur[..idx])
    } else {
        format!("{replacement} ")
    }
}

fn apply_quick_add_subtask_and_submit(state: &mut AppState, action: &Action) -> (bool, bool) {
    match action {
        Action::QuickAddToggleSubtasksArea => {
            let has_text = !state.quick_add.subtask_input.text().trim().is_empty();
            if state.quick_add.show_subtasks_area && !has_text {
                state.quick_add.show_subtasks_area = false;
            } else {
                state.quick_add.show_subtasks_area = true;
                state.active_input = Some(InputTarget::QuickAddSubtask);
                state.ui_state.focused_id = Some(notoplus_d2d::ui::widget_id((
                    "input",
                    InputTarget::QuickAddSubtask,
                )));
            }
            (false, false)
        }
        Action::QuickAddAddSubtask => {
            let txt = state.quick_add.subtask_input.text().trim().to_string();
            if !txt.is_empty() {
                state.quick_add.subtasks.push(QuickAddSubtaskDraft {
                    title: txt,
                    completed: false,
                    children: Vec::new(),
                });
                state.quick_add.subtask_input.clear();
            }
            (false, false)
        }
        Action::QuickAddToggleSubtask(idx) => {
            if let Some(item) = state.quick_add.subtasks.get_mut(*idx) {
                item.completed = !item.completed;
            }
            (false, false)
        }
        Action::QuickAddRemoveSubtask(idx) => {
            if *idx < state.quick_add.subtasks.len() {
                state.quick_add.subtasks.remove(*idx);
                if state.quick_add.adding_child_for == Some(*idx) {
                    state.quick_add.adding_child_for = None;
                }
            }
            (false, false)
        }
        Action::QuickAddStartNestedSub(idx) => {
            state.quick_add.adding_child_for = Some(*idx);
            state.quick_add.nested_sub_input.clear();
            state.active_input = Some(InputTarget::QuickAddNestedSub);
            state.ui_state.focused_id = Some(notoplus_d2d::ui::widget_id((
                "input",
                InputTarget::QuickAddNestedSub,
            )));
            (false, false)
        }
        Action::QuickAddAddNestedSub(idx) => {
            let txt = state.quick_add.nested_sub_input.text().trim().to_string();
            if !txt.is_empty()
                && let Some(parent) = state.quick_add.subtasks.get_mut(*idx)
            {
                parent.children.push((txt, false));
                state.quick_add.nested_sub_input.clear();
            }
            state.quick_add.adding_child_for = None;
            (false, false)
        }
        Action::QuickAddToggleNestedSub(p_idx, c_idx) => {
            if let Some(parent) = state.quick_add.subtasks.get_mut(*p_idx)
                && let Some(child) = parent.children.get_mut(*c_idx)
            {
                child.1 = !child.1;
            }
            (false, false)
        }
        Action::QuickAddRemoveNestedSub(p_idx, c_idx) => {
            if let Some(parent) = state.quick_add.subtasks.get_mut(*p_idx)
                && *c_idx < parent.children.len()
            {
                parent.children.remove(*c_idx);
            }
            (false, false)
        }
        Action::QuickAddClear => {
            let was_open = state.quick_add.modal_open;
            state.quick_add = QuickAddRichState {
                modal_open: was_open,
                ..QuickAddRichState::default()
            };
            (false, false)
        }
        Action::SubmitQuickAdd => (submit_quick_add(state), false),
        _ => (false, false),
    }
}

fn submit_quick_add(state: &mut AppState) -> bool {
    let raw = state.quick_add.title.text().trim().to_string();
    if raw.is_empty() {
        return false;
    }
    let pending_sub = state.quick_add.subtask_input.text().trim().to_string();
    if !pending_sub.is_empty() {
        state.quick_add.subtasks.push(QuickAddSubtaskDraft {
            title: pending_sub,
            completed: false,
            children: Vec::new(),
        });
        state.quick_add.subtask_input.clear();
    }
    let now_ms = Local::now().timestamp_millis();
    let known: Vec<KnownProjectRef> = active_projects(&state.snapshot)
        .into_iter()
        .map(|p| KnownProjectRef {
            id: p.id,
            name: p.name,
        })
        .collect();
    let parsed = state
        .prefs
        .nlp_quick_add_enabled
        .then(|| parse_natural_task_command(&raw, now_ms, &known));

    let title = parsed
        .as_ref()
        .map(|p| p.title.trim())
        .filter(|t| !t.is_empty())
        .map_or(raw, str::to_string);
    let explicit_start = state.quick_add.date_val.map(|d| {
        let base = naive_date_to_local_midnight_ms(d);
        if let Some((h, m)) = state.quick_add.time_hm {
            base + i64::from(h) * 3_600_000 + i64::from(m) * 60_000
        } else {
            base
        }
    });
    let explicit_end = state
        .quick_add
        .end_date_val
        .map(naive_date_to_local_midnight_ms);
    // Explicit picker wins over NLP (1:1 GPUI precedence!)
    let scheduled_ms = explicit_start.or_else(|| parsed.as_ref().and_then(|p| p.scheduled_date));
    let due_ms = explicit_end.or(explicit_start).or_else(|| {
        parsed
            .as_ref()
            .and_then(|p| p.due_date.or(p.scheduled_date))
    });
    let has_time = if explicit_start.is_some() {
        state.quick_add.time_hm.is_some()
    } else {
        parsed.as_ref().is_some_and(|p| p.has_time)
    };
    let priority = if state.quick_add.priority == Priority::None {
        parsed.as_ref().map_or(Priority::None, |p| p.priority)
    } else {
        state.quick_add.priority
    };
    push_undo(state);
    let mut project_id = state.quick_add.project_id.clone();
    if project_id.is_none()
        && let Some(p) = &parsed
    {
        if p.project_id.is_some() {
            project_id.clone_from(&p.project_id);
        } else if p.is_new_project
            && let Some(name) = p.project_name.as_deref()
            && let Ok(new_pid) =
                create_project_in_snapshot(&mut state.snapshot, name, "#4772FA", now_ms)
        {
            project_id = Some(new_pid);
        }
    }
    let mut tags = state.quick_add.tags.clone();
    if let Some(p) = &parsed {
        for t in &p.tags {
            if !tags.iter().any(|x| x.eq_ignore_ascii_case(t)) {
                tags.push(t.clone());
            }
        }
    }
    let desc = state.quick_add.desc.text().trim().to_string();
    let rems = if state.quick_add.reminder_offsets.is_empty() {
        parsed.as_ref().map_or_default(|p| p.reminders.clone())
    } else {
        build_reminders_from_offsets(
            &state.quick_add.reminder_offsets,
            scheduled_ms,
            has_time,
            state.quick_add.is_alarm,
            state.quick_add.reminder_constant,
        )
    };
    let repeat_config = state
        .quick_add
        .repeat_config
        .clone()
        .or_else(|| parsed.as_ref().and_then(|p| p.repeat_config.clone()));
    let draft_atts = std::mem::take(&mut state.quick_add.attachments);
    let input = NewTaskInput {
        title,
        description: (!desc.is_empty()).then_some(desc),
        scheduled_date: scheduled_ms,
        due_date: due_ms,
        has_time,
        duration: state.quick_add.duration_mins.map(i64::from),
        priority,
        project_id,
        tags,
        repeat_config,
        reminders: (!rems.is_empty()).then_some(rems),
        attachments: (!draft_atts.is_empty()).then_some(draft_atts),
        ..Default::default()
    };
    if let Ok(new_id) = create_task_in_snapshot(&mut state.snapshot, input, now_ms) {
        create_quick_add_subtasks(state, &new_id, now_ms);
        state.quick_add = QuickAddRichState::default();
        return true;
    }
    false
}

fn create_quick_add_subtasks(state: &mut AppState, new_id: &str, now_ms: i64) {
    let subs = std::mem::take(&mut state.quick_add.subtasks);
    for sub in subs {
        if let Ok(sid) = add_subtask_in_snapshot(&mut state.snapshot, new_id, &sub.title, now_ms) {
            if sub.completed {
                let _ = toggle_task_completion(&mut state.snapshot, &sid, now_ms);
            }
            for (ctitle, cdone) in sub.children {
                if let Ok(cid) = add_subtask_in_snapshot(&mut state.snapshot, &sid, &ctitle, now_ms)
                    && cdone
                {
                    let _ = toggle_task_completion(&mut state.snapshot, &cid, now_ms);
                }
            }
        }
    }
}

fn apply_toolbar_and_group_actions(state: &mut AppState, action: &Action) -> (bool, bool) {
    let now_ms = Local::now().timestamp_millis();
    match action {
        Action::ToggleToolbarPopover => {
            state.show_toolbar_popover = !state.show_toolbar_popover;
            if !state.show_toolbar_popover {
                state.toolbar_level2 = None;
                state.toolbar_filter_level3 = None;
            }
            (false, false)
        }
        Action::SetToolbarLevel2(l2) => {
            state.toolbar_level2 = *l2;
            state.toolbar_filter_level3 = None;
            (false, false)
        }
        Action::SetToolbarFilterLevel3(l3) => {
            state.toolbar_filter_level3 = *l3;
            (false, false)
        }
        Action::ToggleShowCompleted => {
            state.prefs.task_view_prefs.show_completed =
                !state.prefs.task_view_prefs.show_completed;
            (false, true)
        }
        Action::ToggleShowSubtasks => {
            state.prefs.task_view_prefs.show_subtasks = !state.prefs.task_view_prefs.show_subtasks;
            (false, true)
        }
        Action::ToggleShowTags => {
            state.prefs.task_view_prefs.show_tags = !state.prefs.task_view_prefs.show_tags;
            (false, true)
        }
        Action::ToggleShowDescriptions => {
            state.prefs.task_view_prefs.show_descriptions =
                !state.prefs.task_view_prefs.show_descriptions;
            (false, true)
        }
        Action::ToggleShowProjects => {
            state.prefs.task_view_prefs.show_projects = !state.prefs.task_view_prefs.show_projects;
            (false, true)
        }
        Action::ToggleGroupByTimeBlock => {
            state.prefs.task_view_prefs.group_by_time_block =
                !state.prefs.task_view_prefs.group_by_time_block;
            (false, true)
        }
        Action::ToggleFilterOverdue => {
            state.prefs.task_view_prefs.filter_overdue =
                !state.prefs.task_view_prefs.filter_overdue;
            (false, true)
        }
        Action::ToggleFilterPriority(pr) => {
            let v = &mut state.prefs.task_view_prefs.filter_priorities;
            if let Some(pos) = v.iter().position(|x| x == pr) {
                v.remove(pos);
            } else {
                v.push(*pr);
            }
            (false, true)
        }
        Action::ToggleFilterTag(tag) => {
            let v = &mut state.prefs.task_view_prefs.filter_tags;
            if let Some(pos) = v.iter().position(|x| x.eq_ignore_ascii_case(tag)) {
                v.remove(pos);
            } else {
                v.push(tag.clone());
            }
            (false, true)
        }
        Action::ToggleFilterProject(pid) => {
            let v = &mut state.prefs.task_view_prefs.filter_project_ids;
            if let Some(pos) = v.iter().position(|x| x == pid) {
                v.remove(pos);
            } else {
                v.push(pid.clone());
            }
            (false, true)
        }
        Action::ClearAllTaskFilters => {
            let vp = &mut state.prefs.task_view_prefs;
            vp.filter_overdue = false;
            vp.filter_priorities.clear();
            vp.filter_tags.clear();
            vp.filter_project_ids.clear();
            (false, true)
        }
        Action::SetTaskSort(opt) => {
            state.prefs.task_view_prefs.sort_by = *opt;
            state.show_toolbar_popover = false;
            state.toolbar_level2 = None;
            state.toolbar_filter_level3 = None;
            (false, true)
        }
        Action::ToggleGroupCollapsed(key) => {
            if !state.collapsed_groups.remove(key) {
                state.collapsed_groups.insert(key.clone());
            }
            (false, false)
        }
        Action::ToggleTaskSubtasksExpanded(tid) => {
            if !state.expanded_subtasks.remove(tid) {
                state.expanded_subtasks.insert(tid.clone());
            }
            (false, false)
        }
        Action::ToggleTodayHabitsCollapsed => {
            state.today_habits_collapsed = !state.today_habits_collapsed;
            (false, false)
        }
        _ => apply_bulk_and_reorder_actions(state, action, now_ms),
    }
}

fn apply_bulk_and_reorder_actions(
    state: &mut AppState,
    action: &Action,
    now_ms: i64,
) -> (bool, bool) {
    match action {
        Action::MoveOverdueToToday => {
            let today = Local::now().date_naive();
            let today_ms = naive_date_to_local_midnight_ms(today);
            let ids: Vec<String> = state
                .snapshot
                .tasks
                .iter()
                .filter(|t| {
                    t.parent_id.is_none()
                        && !t.completed
                        && !t.is_cancelled()
                        && !t.is_trashed()
                        && is_task_overdue(t, today, now_ms)
                })
                .map(|t| t.id.clone())
                .collect();
            if ids.is_empty() {
                return (false, false);
            }
            push_undo(state);
            for t in &mut state.snapshot.tasks {
                if ids.contains(&t.id) {
                    t.scheduled_date = Some(today_ms);
                    t.due_date = Some(today_ms);
                    t.has_time = Some(false);
                    t.updated_at = now_ms;
                }
            }
            state.snapshot.updated_at = now_ms;
            (true, false)
        }
        Action::ToggleSelectMode => {
            state.is_selecting_mode = !state.is_selecting_mode;
            state.selected_task_ids.clear();
            state.show_toolbar_popover = false;
            state.toolbar_level2 = None;
            state.toolbar_filter_level3 = None;
            (false, false)
        }
        Action::ToggleTaskSelected(tid) => {
            if !state.selected_task_ids.remove(tid) {
                state.selected_task_ids.insert(tid.clone());
            }
            (false, false)
        }
        Action::BulkSelectAll => {
            let ids: Vec<String> = state
                .snapshot
                .tasks
                .iter()
                .filter(|t| {
                    t.parent_id.is_none() && !t.completed && !t.is_cancelled() && !t.is_trashed()
                })
                .map(|t| t.id.clone())
                .collect();
            if state.selected_task_ids.len() == ids.len() {
                state.selected_task_ids.clear();
            } else {
                state.selected_task_ids = ids.into_iter().collect();
            }
            (false, false)
        }
        Action::OpenBulkMoveModal => {
            if !state.selected_task_ids.is_empty() {
                state.move_tasks_modal_open = true;
                state.move_tasks_search_buf.clear();
            }
            (false, false)
        }
        Action::BulkMoveSelectedToProject(project_id) => {
            let ids: Vec<String> = state.selected_task_ids.drain().collect();
            state.move_tasks_modal_open = false;
            if ids.is_empty() {
                return (false, false);
            }
            push_undo(state);
            for t in &mut state.snapshot.tasks {
                if ids.contains(&t.id) {
                    t.project_id.clone_from(project_id);
                    t.section_id = None;
                    t.updated_at = now_ms;
                }
            }
            state.snapshot.updated_at = now_ms;
            state.is_selecting_mode = false;
            (true, false)
        }
        Action::RequestBulkDeleteSelected => {
            let count = state.selected_task_ids.len();
            if count > 0 {
                state.confirm_modal = Some(ConfirmModalState::BulkDeleteTasks { count });
            }
            (false, false)
        }
        Action::ConfirmBulkDeleteSelected => {
            let ids: Vec<String> = state.selected_task_ids.drain().collect();
            state.confirm_modal = None;
            if ids.is_empty() {
                return (false, false);
            }
            push_undo(state);
            for tid in ids {
                let _ = soft_delete_task_in_snapshot(&mut state.snapshot, &tid, false, now_ms);
            }
            state.is_selecting_mode = false;
            (true, false)
        }
        Action::ReorderSiblingTask {
            dragged_id,
            target_id,
        } => (
            reorder_sibling_task(state, dragged_id, target_id, now_ms),
            false,
        ),
        _ => (false, false),
    }
}

fn reorder_sibling_task(
    state: &mut AppState,
    dragged_id: &str,
    target_id: &str,
    now_ms: i64,
) -> bool {
    if dragged_id == target_id {
        return false;
    }
    let Some(parent_id) = state
        .snapshot
        .tasks
        .iter()
        .find(|t| t.id == dragged_id)
        .map(|t| t.parent_id.clone())
    else {
        return false;
    };
    let mut siblings: Vec<(String, f64, i64)> = state
        .snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id == parent_id && !t.is_trashed() && !t.is_cancelled())
        .map(|t| (t.id.clone(), t.order.unwrap_or(f64::MAX), t.created_at))
        .collect();
    siblings.sort_by(|a, b| {
        a.1.partial_cmp(&b.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.2.cmp(&b.2))
    });
    let mut ordered: Vec<String> = siblings.into_iter().map(|s| s.0).collect();
    let Some(from_idx) = ordered.iter().position(|id| id == dragged_id) else {
        return false;
    };
    let Some(to_idx) = ordered.iter().position(|id| id == target_id) else {
        return false;
    };
    push_undo(state);
    let moved = ordered.remove(from_idx);
    ordered.insert(to_idx, moved);
    notoplus_domain::tasks_ops::reorder_tasks_by_ids(&mut state.snapshot, &ordered, now_ms);
    true
}

fn apply_task_crud_actions(state: &mut AppState, action: &Action) -> (bool, bool) {
    let now_ms = Local::now().timestamp_millis();
    match action {
        Action::SelectTask(tid) => {
            if state.search_modal_open && !state.detail_panel_allowed() {
                state.active_section = NavSection::Tasks;
                state.task_tab = TaskSubTab::All;
            }
            select_task(state, tid);
            state.search_modal_open = false;
            state.context_menu = None;
            state.context_submenu = None;
            (false, false)
        }
        Action::CloseDetailDrawer => {
            state.detail_draft = None;
            state.detail_popover = None;
            (false, false)
        }
        Action::ToggleDetailPopover(kind) => {
            if state.detail_popover == Some(*kind) {
                state.detail_popover = None;
            } else {
                hydrate_detail_picker_for_popover(state, *kind);
                state.detail_popover = Some(*kind);
            }
            (false, false)
        }
        Action::ToggleTaskComplete(tid) => {
            push_undo(state);
            let ok = toggle_task_completion(&mut state.snapshot, tid, now_ms).is_ok();
            (ok, false)
        }
        Action::ToggleTaskCancel(tid) => {
            let real_id = parse_virtual_task_id(tid)
                .map_or(tid.as_str(), |(src, _)| src)
                .to_string();
            state.context_menu = None;
            state.context_submenu = None;
            state.detail_popover = None;
            let ok = mutate_selected_task(state, &real_id, now_ms, |t| {
                t.cancelled = Some(!t.is_cancelled());
            });
            (ok, false)
        }
        Action::DuplicateTask(tid) => {
            let real_id = parse_virtual_task_id(tid)
                .map_or(tid.as_str(), |(src, _)| src)
                .to_string();
            push_undo(state);
            let ok = duplicate_task_in_snapshot(&mut state.snapshot, &real_id, now_ms).is_ok();
            state.context_menu = None;
            state.context_submenu = None;
            state.detail_popover = None;
            (ok, false)
        }
        Action::RequestDeleteTask(tid) => {
            let real_id = parse_virtual_task_id(tid)
                .map_or(tid.as_str(), |(src, _)| src)
                .to_string();
            state.context_menu = None;
            state.context_submenu = None;
            state.detail_popover = None;
            if let Some(t) = state.snapshot.tasks.iter().find(|t| t.id == real_id) {
                state.delete_confirm = Some(DeleteConfirmState {
                    task_id: t.id.clone(),
                    title: t.title.clone(),
                    is_recurring: t.repeat_config.is_some(),
                });
            }
            (false, false)
        }
        Action::ConfirmDeleteTask {
            task_id,
            delete_series,
        } => {
            state.delete_confirm = None;
            push_undo(state);
            let ok =
                soft_delete_task_in_snapshot(&mut state.snapshot, task_id, *delete_series, now_ms)
                    .is_ok();
            if state
                .detail_draft
                .as_ref()
                .is_some_and(|d| d.task_id == *task_id)
            {
                state.detail_draft = None;
            }
            (ok, false)
        }
        Action::SplitRecurringOccurrence(tid) => {
            push_undo(state);
            let ok = split_recurring_task(&mut state.snapshot, tid, now_ms).is_ok();
            state.context_menu = None;
            (ok, false)
        }
        Action::Undo => {
            if let Some(prev) = state.undo_stack.pop() {
                state.redo_stack.push(state.snapshot.clone());
                state.snapshot = prev;
                return (true, false);
            }
            (false, false)
        }
        Action::Redo => {
            if let Some(next) = state.redo_stack.pop() {
                state.undo_stack.push(state.snapshot.clone());
                state.snapshot = next;
                return (true, false);
            }
            (false, false)
        }
        _ => (apply_detail_mutations(state, action, now_ms), false),
    }
}

fn apply_detail_mutations(state: &mut AppState, action: &Action, now_ms: i64) -> bool {
    let Some(tid) = state.detail_draft.as_ref().map(|d| d.task_id.clone()) else {
        return false;
    };
    match action {
        Action::SaveDetailDraft => {
            let (title, desc) = state.detail_draft.as_ref().map_or_else(
                || (String::new(), String::new()),
                |d| {
                    (
                        d.title.text().trim().to_string(),
                        d.description.text().to_string(),
                    )
                },
            );
            if title.is_empty() {
                return false;
            }
            mutate_selected_task(state, &tid, now_ms, |t| {
                t.title = title;
                t.description = (!desc.trim().is_empty()).then_some(desc);
            })
        }
        Action::SetDetailPriority(pr) => {
            state.detail_popover = None;
            mutate_selected_task(state, &tid, now_ms, |t| t.priority = Some(*pr))
        }
        Action::RemoveDetailTag(_)
        | Action::AddSubtaskToSelected
        | Action::StartRenameSubtask(_)
        | Action::CommitRenameSubtask
        | Action::CancelRenameSubtask
        | Action::StartAddNestedSubtask(_)
        | Action::CommitAddNestedSubtask
        | Action::ToggleSubtask(_)
        | Action::DeleteSubtask(_) => {
            apply_detail_tag_subtask_mutations(state, &tid, action, now_ms)
        }
        _ => false,
    }
}

fn apply_detail_tag_subtask_mutations(
    state: &mut AppState,
    tid: &str,
    action: &Action,
    now_ms: i64,
) -> bool {
    match action {
        Action::RemoveDetailTag(tag) => mutate_selected_task(state, tid, now_ms, |t| {
            if let Some(tags) = t.tags.as_mut() {
                tags.retain(|x| !x.eq_ignore_ascii_case(tag));
            }
            if t.tags.as_ref().is_some_and(Vec::is_empty) {
                t.tags = None;
            }
        }),
        Action::AddSubtaskToSelected => {
            let sub_title = state
                .detail_draft
                .as_ref()
                .map_or_else(String::new, |d| d.subtask_input.text().trim().to_string());
            if sub_title.is_empty() {
                return false;
            }
            push_undo(state);
            let ok = add_subtask_in_snapshot(&mut state.snapshot, tid, &sub_title, now_ms).is_ok();
            if let Some(d) = state.detail_draft.as_mut() {
                d.subtask_input.clear();
            }
            ok
        }
        Action::StartRenameSubtask(sid) => {
            let cur = state
                .snapshot
                .tasks
                .iter()
                .find(|t| t.id == *sid)
                .map_or_default(|t| t.title.clone());
            if let Some(d) = state.detail_draft.as_mut() {
                let mut buf = notoplus_d2d::text_edit::TextBuffer::from_text(cur, false);
                buf.move_end(false);
                d.renaming_subtask = Some((sid.clone(), buf));
                state.active_input = Some(InputTarget::DetailSubtaskRename);
            }
            false
        }
        Action::CommitRenameSubtask => {
            let pair = state
                .detail_draft
                .as_mut()
                .and_then(|d| d.renaming_subtask.take());
            let Some((sid, buf)) = pair else {
                return false;
            };
            let next = buf.text().trim().to_string();
            if next.is_empty() {
                return false;
            }
            push_undo(state);
            rename_subtask_in_snapshot(&mut state.snapshot, &sid, &next, now_ms).is_ok()
        }
        Action::CancelRenameSubtask => {
            if let Some(d) = state.detail_draft.as_mut() {
                d.renaming_subtask = None;
            }
            false
        }
        Action::StartAddNestedSubtask(parent_sid) => {
            if let Some(d) = state.detail_draft.as_mut() {
                d.adding_child_for = Some((
                    parent_sid.clone(),
                    notoplus_d2d::text_edit::TextBuffer::new(false),
                ));
                state.active_input = Some(InputTarget::DetailNestedSub);
            }
            false
        }
        Action::CommitAddNestedSubtask => {
            let pair = state
                .detail_draft
                .as_mut()
                .and_then(|d| d.adding_child_for.take());
            let Some((parent_sid, buf)) = pair else {
                return false;
            };
            let title = buf.text().trim().to_string();
            if title.is_empty() {
                return false;
            }
            push_undo(state);
            add_subtask_in_snapshot(&mut state.snapshot, &parent_sid, &title, now_ms).is_ok()
        }
        Action::ToggleSubtask(sid) => {
            push_undo(state);
            toggle_task_completion(&mut state.snapshot, sid, now_ms).is_ok()
        }
        Action::DeleteSubtask(sid) => {
            push_undo(state);
            // Cascade soft-delete children of the deleted subtask too (1:1 GPUI)
            let child_ids: Vec<String> = state
                .snapshot
                .tasks
                .iter()
                .filter(|t| t.parent_id.as_deref() == Some(sid.as_str()) && !t.is_trashed())
                .map(|t| t.id.clone())
                .collect();
            for cid in child_ids {
                let _ = soft_delete_task_in_snapshot(&mut state.snapshot, &cid, false, now_ms);
            }
            soft_delete_task_in_snapshot(&mut state.snapshot, sid, false, now_ms).is_ok()
        }
        _ => false,
    }
}

fn mutate_selected_task(
    state: &mut AppState,
    tid: &str,
    now_ms: i64,
    f: impl FnOnce(&mut notoplus_domain::models::TaskRecord),
) -> bool {
    push_undo(state);
    if let Some(t) = state.snapshot.tasks.iter_mut().find(|t| t.id == tid) {
        f(t);
        t.updated_at = now_ms;
        state.snapshot.updated_at = now_ms;
        return true;
    }
    false
}

fn apply_secondary_module_actions(state: &mut AppState, action: &Action) -> (bool, bool) {
    let now_ms = Local::now().timestamp_millis();
    let today = Local::now().date_naive();
    match action {
        Action::OpenNewProjectModal => {
            state.project_editor = Some(ProjectEditorState::new_create());
            state.new_project_modal_open = false;
            state.project_context_menu = None;
            state.active_input = Some(InputTarget::ProjectEditorName);
            (false, false)
        }
        Action::OpenEditProjectModal(pid) => {
            state.project_context_menu = None;
            if let Some(pr) = state.snapshot.projects.iter().find(|p| p.id == *pid) {
                state.project_editor = Some(ProjectEditorState::from_project(pr));
                state.active_input = Some(InputTarget::ProjectEditorName);
            }
            (false, false)
        }
        Action::ProjectEditorSetColor(_)
        | Action::ProjectEditorSetIcon(_)
        | Action::ProjectEditorToggleColorPicker
        | Action::ProjectEditorToggleIconPicker
        | Action::ProjectEditorPickDate(_)
        | Action::ProjectEditorCalShift(_)
        | Action::ProjectEditorSelectDate(_)
        | Action::ProjectEditorClearDate(_)
        | Action::ProjectEditorSubmit => apply_project_editor_actions(state, action, now_ms),
        Action::ToggleArchiveProject(pid) => {
            state.project_context_menu = None;
            push_undo(state);
            let ok = toggle_archive_project_in_snapshot(&mut state.snapshot, pid, now_ms).is_ok();
            if ok && state.selected_project_id.as_deref() == Some(pid.as_str()) {
                state.selected_project_id = state
                    .snapshot
                    .projects
                    .iter()
                    .find(|pr| {
                        (pr.status.as_deref() == Some("archived")) == state.show_archived_projects
                    })
                    .map(|pr| pr.id.clone());
            }
            (ok, false)
        }
        Action::RequestDeleteProject(pid) => {
            state.project_context_menu = None;
            if let Some(pr) = state.snapshot.projects.iter().find(|p| p.id == *pid) {
                state.confirm_modal = Some(ConfirmModalState::DeleteProject {
                    project_id: pr.id.clone(),
                    name: pr.name.clone(),
                });
            }
            (false, false)
        }
        Action::CreateProjectSubmit => {
            let name = state.project_name_buf.text().trim().to_string();
            if name.is_empty() {
                return (false, false);
            }
            push_undo(state);
            if let Ok(pid) =
                create_project_in_snapshot(&mut state.snapshot, &name, "#4772FA", now_ms)
            {
                state.new_project_modal_open = false;
                state.project_name_buf.clear();
                state.selected_project_id = Some(pid);
                state.active_section = NavSection::Projects;
                return (true, false);
            }
            (false, false)
        }
        Action::DeleteProject(pid) => {
            state.confirm_modal = None;
            push_undo(state);
            let ok = delete_project_in_snapshot(&mut state.snapshot, pid, now_ms).is_ok();
            if state.selected_project_id.as_deref() == Some(pid.as_str()) {
                state.selected_project_id = active_projects(&state.snapshot)
                    .first()
                    .map(|p| p.id.clone());
            }
            (ok, false)
        }
        Action::ToggleInlineNewSection
        | Action::CreateSectionSubmit(_)
        | Action::StartInlineSectionRename(_)
        | Action::CommitInlineSectionRename
        | Action::CancelInlineSectionRename
        | Action::DeleteSection(_)
        | Action::StartInlineSectionAddTask(_)
        | Action::CommitInlineSectionAddTask
        | Action::CancelInlineSectionAddTask => apply_inline_section_actions(state, action, now_ms),
        Action::MoveTaskToSection { .. }
        | Action::MoveTaskToPriority { .. }
        | Action::MoveTaskToProject { .. }
        | Action::MoveTaskToSchedule { .. }
        | Action::MoveTaskToQuadrant { .. } => {
            apply_task_move_actions(state, action, today, now_ms)
        }
        Action::DeleteTag(_)
        | Action::RestoreTrashedTask(_)
        | Action::PurgeTrashedTask(_)
        | Action::EmptyTrash => apply_tag_and_trash_actions(state, action, now_ms),
        _ => apply_habit_and_pomodoro_actions(state, action, now_ms),
    }
}

fn apply_task_move_actions(
    state: &mut AppState,
    action: &Action,
    today: NaiveDate,
    now_ms: i64,
) -> (bool, bool) {
    let ok = match action {
        Action::MoveTaskToSection {
            task_id,
            section_id,
        } => {
            push_undo(state);
            move_task_to_section_in_snapshot(
                &mut state.snapshot,
                task_id,
                section_id.as_deref(),
                now_ms,
            )
            .is_ok()
        }
        Action::MoveTaskToPriority { task_id, priority } => {
            mutate_selected_task(state, task_id, now_ms, |t| t.priority = Some(*priority))
        }
        Action::MoveTaskToProject {
            task_id,
            project_id,
        } => mutate_selected_task(state, task_id, now_ms, |t| {
            t.project_id.clone_from(project_id);
            t.section_id = None;
        }),
        Action::MoveTaskToSchedule { task_id, date } => {
            push_undo(state);
            reschedule_task_to_date(&mut state.snapshot, task_id, *date, now_ms).is_ok()
        }
        Action::MoveTaskToQuadrant { task_id, quadrant } => {
            push_undo(state);
            apply_matrix_drop_in_snapshot(&mut state.snapshot, task_id, *quadrant, today, now_ms)
                .is_ok()
        }
        _ => false,
    };
    (ok, false)
}

fn apply_tag_and_trash_actions(state: &mut AppState, action: &Action, now_ms: i64) -> (bool, bool) {
    match action {
        Action::DeleteTag(name) => {
            state.confirm_modal = None;
            push_undo(state);
            delete_tag_in_snapshot(&mut state.snapshot, name, now_ms);
            (true, false)
        }
        Action::RestoreTrashedTask(tid) => {
            push_undo(state);
            (
                restore_task_from_trash_in_snapshot(&mut state.snapshot, tid, now_ms).is_ok(),
                false,
            )
        }
        Action::PurgeTrashedTask(tid) => {
            push_undo(state);
            (
                purge_task_permanently_in_snapshot(&mut state.snapshot, tid, now_ms).is_ok(),
                false,
            )
        }
        Action::EmptyTrash => {
            push_undo(state);
            (
                empty_trash_in_snapshot(&mut state.snapshot, now_ms) > 0,
                false,
            )
        }
        _ => (false, false),
    }
}

fn hydrate_habit_note(state: &mut AppState) {
    let Some(hid) = state.selected_habit_id.as_deref() else {
        state.habit_note_buf.clear();
        return;
    };
    let lid = habit_log_id(hid, &format_date_ymd(state.habit_date));
    let note = state
        .snapshot
        .habit_logs
        .iter()
        .find(|l| l.id == lid)
        .and_then(|l| l.note.as_deref())
        .unwrap_or("");
    state.habit_note_buf = notoplus_d2d::text_edit::TextBuffer::from_text(note, false);
}

fn apply_tag_editor_submit(state: &mut AppState) -> (bool, bool) {
    let Some(te) = state.tag_editor.clone() else {
        return (false, false);
    };
    let next = te
        .name_buf
        .text()
        .trim()
        .trim_start_matches('#')
        .to_string();
    if next.is_empty() {
        return (false, false);
    }
    let now_ms = Local::now().timestamp_millis();
    push_undo(state);
    if let Some(orig) = &te.original_name
        && !orig.eq_ignore_ascii_case(&next)
    {
        let _ = rename_tag_in_snapshot(&mut state.snapshot, orig, &next, now_ms);
    }
    if let Some(col) = te.color.as_deref() {
        let _ = update_tag_color_in_snapshot(&mut state.snapshot, &next, col, now_ms);
    }
    state.tag_editor = None;
    (true, false)
}

fn apply_habit_and_pomodoro_actions(
    state: &mut AppState,
    action: &Action,
    now_ms: i64,
) -> (bool, bool) {
    match action {
        Action::HabitSelectDate(d) => {
            state.habit_date = *d;
            state.habit_cal_month = NaiveDate::from_ymd_opt(d.year(), d.month(), 1).unwrap_or(*d);
            hydrate_habit_note(state);
            (false, false)
        }
        Action::HabitShiftWeek(delta_days) => {
            let d = if *delta_days >= 0 {
                state.habit_date + Days::new(delta_days.unsigned_abs())
            } else {
                state
                    .habit_date
                    .checked_sub_days(Days::new(delta_days.unsigned_abs()))
                    .unwrap_or(state.habit_date)
            };
            state.habit_date = d;
            state.habit_cal_month = NaiveDate::from_ymd_opt(d.year(), d.month(), 1).unwrap_or(d);
            hydrate_habit_note(state);
            (false, false)
        }
        Action::HabitShiftCalMonth(delta) => {
            state.habit_cal_month = shift_naive_month(state.habit_cal_month, *delta);
            (false, false)
        }
        Action::ToggleHabitCheckin { habit_id, date } => {
            push_undo(state);
            state.habit_date = *date;
            state.habit_cal_month =
                NaiveDate::from_ymd_opt(date.year(), date.month(), 1).unwrap_or(*date);
            let ok = toggle_habit_checkin_in_snapshot(&mut state.snapshot, habit_id, *date, now_ms)
                .is_ok();
            hydrate_habit_note(state);
            (ok, false)
        }
        Action::IncrementHabit { habit_id, delta } => {
            push_undo(state);
            (
                increment_habit_log_in_snapshot(
                    &mut state.snapshot,
                    habit_id,
                    state.habit_date,
                    *delta,
                    now_ms,
                )
                .is_ok(),
                false,
            )
        }
        Action::ToggleHabitSkip(hid) => {
            push_undo(state);
            (
                toggle_habit_skip_in_snapshot(
                    &mut state.snapshot,
                    hid,
                    state.habit_date,
                    None,
                    now_ms,
                )
                .is_ok(),
                false,
            )
        }
        Action::SelectHabit(hid) => {
            state.selected_habit_id = Some(hid.clone());
            hydrate_habit_note(state);
            (false, false)
        }
        Action::CloseHabitDetail => {
            state.selected_habit_id = None;
            (false, false)
        }
        Action::ToggleShowArchivedHabits => {
            state.show_archived_habits = !state.show_archived_habits;
            (false, false)
        }
        Action::SaveHabitNote => {
            if let Some(hid) = state.selected_habit_id.clone() {
                let note = state.habit_note_buf.text().trim().to_string();
                let ok = update_habit_log_note_in_snapshot(
                    &mut state.snapshot,
                    &hid,
                    state.habit_date,
                    &note,
                    now_ms,
                )
                .is_ok();
                return (ok, false);
            }
            (false, false)
        }
        Action::PomodoroStartPause
        | Action::PomodoroReset
        | Action::PomodoroSetStopwatch(_)
        | Action::PomodoroSetMinutes(_)
        | Action::PomodoroSelectPreset(_)
        | Action::PomodoroAttachTask(_)
        | Action::PomodoroStartForTask(_)
        | Action::PomodoroLogNow
        | Action::FocusSetSidePanel(_)
        | Action::FocusToggleTickingSound
        | Action::FocusTogglePresetsPicker
        | Action::FocusSetPresetTab(_)
        | Action::FocusCreatePresetSubmit
        | Action::FocusToggleArchivePreset(_) => apply_pomodoro_actions(state, action, now_ms),
        _ => apply_habit_crud_actions(state, action, now_ms),
    }
}

fn apply_pomodoro_actions(state: &mut AppState, action: &Action, now_ms: i64) -> (bool, bool) {
    match action {
        Action::PomodoroStartPause => {
            state.pomodoro.running = !state.pomodoro.running;
            if state.pomodoro.running && state.pomodoro.started_at_ms.is_none() {
                state.pomodoro.started_at_ms = Some(now_ms);
            }
            (false, false)
        }
        Action::PomodoroReset => {
            state.pomodoro.running = false;
            state.pomodoro.remaining_secs = state.pomodoro.total_secs;
            state.pomodoro.elapsed_secs = 0;
            state.pomodoro.started_at_ms = None;
            (false, false)
        }
        Action::PomodoroSetStopwatch(sw) => {
            state.pomodoro.is_stopwatch = *sw;
            state.pomodoro.running = false;
            state.pomodoro.elapsed_secs = 0;
            state.pomodoro.remaining_secs = state.pomodoro.total_secs;
            (false, false)
        }
        Action::PomodoroSetMinutes(mins) => {
            let secs = (*mins).clamp(5, 180) * 60;
            state.pomodoro.total_secs = secs;
            state.pomodoro.remaining_secs = secs;
            state.pomodoro.elapsed_secs = 0;
            state.pomodoro.running = false;
            state.focus_presets_picker_open = false;
            (false, false)
        }
        Action::PomodoroSelectPreset(pid) => {
            if let Some(pr) = state.prefs.focus_presets.iter().find(|p| p.id == *pid) {
                let secs = pr.duration_minutes.max(1) * 60;
                state.pomodoro.active_preset_id = pr.id.clone();
                state.pomodoro.total_secs = secs;
                state.pomodoro.remaining_secs = secs;
                state.pomodoro.elapsed_secs = 0;
                state.pomodoro.running = false;
                state.pomodoro.linked_task_id = None;
            }
            (false, false)
        }
        Action::PomodoroAttachTask(opt) => {
            state.pomodoro.linked_task_id.clone_from(opt);
            (false, false)
        }
        Action::PomodoroStartForTask(tid) => {
            state.pomodoro.linked_task_id = Some(tid.clone());
            state.pomodoro.running = true;
            state.pomodoro.started_at_ms = Some(now_ms);
            state.active_section = NavSection::Focus;
            state.context_menu = None;
            state.detail_popover = None;
            state.calendar_hover = None;
            (false, false)
        }
        Action::PomodoroLogNow => {
            // Log actual elapsed minutes (`>= 1m`, never inflating to full target!)
            let spent_secs = if state.pomodoro.is_stopwatch {
                state.pomodoro.elapsed_secs
            } else {
                state
                    .pomodoro
                    .total_secs
                    .saturating_sub(state.pomodoro.remaining_secs)
            };
            let mins = (spent_secs / 60).max(1);
            state.pomodoro.running = false;
            state.pomodoro.remaining_secs = state.pomodoro.total_secs;
            state.pomodoro.elapsed_secs = 0;
            let ok = record_pomodoro_session(state, mins);
            (ok, ok)
        }
        Action::FocusSetSidePanel(panel) => {
            state.focus_side_panel = if state.focus_side_panel == *panel {
                FocusSidePanel::None
            } else {
                *panel
            };
            state.pomodoro.side_panel_open = state.focus_side_panel != FocusSidePanel::None;
            (false, false)
        }
        Action::FocusToggleTickingSound => {
            state.focus_ticking_sound = !state.focus_ticking_sound;
            (false, false)
        }
        Action::FocusTogglePresetsPicker => {
            state.focus_presets_picker_open = !state.focus_presets_picker_open;
            (false, false)
        }
        Action::FocusSetPresetTab(tab) => {
            state.focus_preset_tab = *tab;
            (false, false)
        }
        Action::FocusCreatePresetSubmit => {
            let name = state.focus_preset_input.text().trim().to_string();
            if name.is_empty() {
                return (false, false);
            }
            let mins = (state.pomodoro.total_secs / 60).clamp(5, 180);
            let rec = FocusPresetRecord {
                id: format!("preset-{}", uuid::Uuid::new_v4().simple()),
                name,
                duration_minutes: mins,
                color_hex: "#4772FA".to_string(),
                archived: false,
            };
            state.prefs.focus_presets.push(rec);
            state.focus_preset_input.clear();
            (false, true)
        }
        Action::FocusToggleArchivePreset(pid) => {
            if let Some(pr) = state.prefs.focus_presets.iter_mut().find(|p| p.id == *pid) {
                pr.archived = !pr.archived;
                return (false, true);
            }
            (false, false)
        }
        _ => (false, false),
    }
}

fn apply_habit_crud_actions(state: &mut AppState, action: &Action, now_ms: i64) -> (bool, bool) {
    match action {
        Action::OpenNewHabitModal => {
            state.habit_editor = Some(HabitEditorState::new_create());
            state.new_habit_modal_open = false;
            state.active_input = Some(InputTarget::HabitEditorName);
            (false, false)
        }
        Action::OpenEditHabitModal(hid) => {
            if let Some(h) = state.snapshot.habits.iter().find(|x| x.id == *hid) {
                state.habit_editor = Some(HabitEditorState::from_habit(h));
                state.active_input = Some(InputTarget::HabitEditorName);
            }
            (false, false)
        }
        Action::HabitEditorSubmit => apply_habit_editor_submit(state, now_ms),
        Action::ToggleArchiveHabit(hid) => {
            push_undo(state);
            let ok = toggle_archive_habit_in_snapshot(&mut state.snapshot, hid, now_ms).is_ok();
            (ok, false)
        }
        Action::RequestDeleteHabit(hid) => {
            if let Some(h) = state.snapshot.habits.iter().find(|x| x.id == *hid) {
                state.confirm_modal = Some(ConfirmModalState::DeleteHabit {
                    habit_id: h.id.clone(),
                    name: h.name.clone(),
                });
            }
            (false, false)
        }
        Action::CreateHabitSubmit => {
            let name = state.habit_name_buf.text().trim().to_string();
            if name.is_empty() {
                return (false, false);
            }
            push_undo(state);
            if let Ok(hid) = create_habit_in_snapshot(
                &mut state.snapshot,
                HabitUpsertInput {
                    name,
                    description: None,
                    icon: "flame".to_string(),
                    color: "#4772FA".to_string(),
                    goal_type: HabitGoalType::Check,
                    target_value: 1,
                    step_value: 1,
                    unit: String::new(),
                    frequency: HabitFrequency::Daily,
                    time_of_day: HabitTimeOfDay::Anytime,
                    reminder: None,
                },
                now_ms,
            ) {
                state.new_habit_modal_open = false;
                state.habit_name_buf.clear();
                state.selected_habit_id = Some(hid);
                return (true, false);
            }
            (false, false)
        }
        Action::DeleteHabit(hid) => {
            state.confirm_modal = None;
            push_undo(state);
            let ok = delete_habit_in_snapshot(&mut state.snapshot, hid, now_ms).is_ok();
            if state.selected_habit_id.as_deref() == Some(hid.as_str()) {
                state.selected_habit_id = state.snapshot.habits.first().map(|h| h.id.clone());
            }
            (ok, false)
        }
        _ => {
            apply_habit_editor_field_action(state, action);
            (false, false)
        }
    }
}

fn apply_habit_editor_field_action(state: &mut AppState, action: &Action) {
    let Some(ed) = state.habit_editor.as_mut() else {
        return;
    };
    match action {
        Action::HabitEditorSetColor(c) => ed.color.clone_from(c),
        Action::HabitEditorSetIcon(ic) => ed.icon.clone_from(ic),
        Action::HabitEditorSetGoalType(gt) => ed.goal_type = *gt,
        Action::HabitEditorSetFreqMode(mode) => {
            ed.frequency = match mode {
                1 => HabitFrequency::SpecificDays {
                    days: ed.weekdays.clone(),
                },
                2 => HabitFrequency::TimesPerWeek {
                    target_per_week: u8::try_from(ed.times_per_week.clamp(1, 7)).unwrap_or(3),
                },
                _ => HabitFrequency::Daily,
            };
        }
        Action::HabitEditorToggleWeekday(d) => {
            if let Some(pos) = ed.weekdays.iter().position(|x| x == d) {
                if ed.weekdays.len() > 1 {
                    ed.weekdays.remove(pos);
                }
            } else {
                ed.weekdays.push(*d);
                ed.weekdays.sort_unstable();
            }
            ed.frequency = HabitFrequency::SpecificDays {
                days: ed.weekdays.clone(),
            };
        }
        Action::HabitEditorStepTimesPerWeek(delta) => {
            let cur = i32::try_from(ed.times_per_week).unwrap_or(3);
            let next = (cur + *delta).clamp(1, 7);
            ed.times_per_week = u32::try_from(next).unwrap_or(3);
            ed.frequency = HabitFrequency::TimesPerWeek {
                target_per_week: u8::try_from(ed.times_per_week).unwrap_or(3),
            };
        }
        Action::HabitEditorSetTimeOfDay(tod) => ed.time_of_day = *tod,
        Action::HabitEditorToggleReminder => ed.reminder_enabled = !ed.reminder_enabled,
        Action::HabitEditorSetReminderAlarm(on) => ed.reminder_is_alarm = *on,
        _ => {}
    }
}

fn apply_habit_editor_submit(state: &mut AppState, now_ms: i64) -> (bool, bool) {
    let Some(ed) = state.habit_editor.clone() else {
        return (false, false);
    };
    let name = ed.name_buf.text().trim().to_string();
    if name.is_empty() {
        return (false, false);
    }
    let desc = ed.desc_buf.text().trim().to_string();
    let target = ed
        .target_buf
        .text()
        .trim()
        .parse::<u32>()
        .unwrap_or(1)
        .clamp(1, 999);
    let rem_time = ed.reminder_time_buf.text().trim().to_string();
    let reminder = ed.reminder_enabled.then(|| HabitReminderConfig {
        enabled: true,
        time_hhmm: if rem_time.is_empty() {
            "08:00".to_string()
        } else {
            rem_time
        },
        is_alarm: ed.reminder_is_alarm,
    });
    let input = HabitUpsertInput {
        name,
        description: (!desc.is_empty()).then_some(desc),
        icon: ed.icon,
        color: ed.color,
        goal_type: ed.goal_type,
        target_value: if ed.goal_type == HabitGoalType::Count {
            target
        } else {
            1
        },
        step_value: 1,
        unit: ed.unit_buf.text().trim().to_string(),
        frequency: ed.frequency,
        time_of_day: ed.time_of_day,
        reminder,
    };
    push_undo(state);
    let ok = if let Some(eid) = ed.editing_id {
        update_habit_in_snapshot(&mut state.snapshot, &eid, input, now_ms).is_ok()
    } else if let Ok(hid) = create_habit_in_snapshot(&mut state.snapshot, input, now_ms) {
        state.selected_habit_id = Some(hid);
        true
    } else {
        false
    };
    if ok {
        state.habit_editor = None;
        hydrate_habit_note(state);
    }
    (ok, false)
}

fn apply_project_editor_actions(
    state: &mut AppState,
    action: &Action,
    now_ms: i64,
) -> (bool, bool) {
    match action {
        Action::ProjectEditorSetColor(c) => {
            if let Some(ed) = state.project_editor.as_mut() {
                ed.color.clone_from(c);
            }
            (false, false)
        }
        Action::ProjectEditorSetIcon(ic) => {
            if let Some(ed) = state.project_editor.as_mut() {
                ed.icon.clone_from(ic);
            }
            (false, false)
        }
        Action::ProjectEditorToggleColorPicker => {
            if let Some(ed) = state.project_editor.as_mut() {
                ed.show_color_picker = !ed.show_color_picker;
                ed.show_icon_picker = false;
                ed.picking_date = None;
            }
            (false, false)
        }
        Action::ProjectEditorToggleIconPicker => {
            if let Some(ed) = state.project_editor.as_mut() {
                ed.show_icon_picker = !ed.show_icon_picker;
                ed.show_color_picker = false;
                ed.picking_date = None;
            }
            (false, false)
        }
        Action::ProjectEditorPickDate(which) => {
            if let Some(ed) = state.project_editor.as_mut() {
                ed.picking_date = if ed.picking_date == *which {
                    None
                } else {
                    *which
                };
                ed.show_color_picker = false;
                ed.show_icon_picker = false;
            }
            (false, false)
        }
        Action::ProjectEditorCalShift(delta) => {
            if let Some(ed) = state.project_editor.as_mut() {
                ed.cal_month = shift_naive_month(ed.cal_month, *delta);
            }
            (false, false)
        }
        Action::ProjectEditorSelectDate(day) => {
            if let Some(ed) = state.project_editor.as_mut() {
                match ed.picking_date {
                    Some(true) => {
                        ed.start_date = Some(*day);
                        if ed.end_date.is_some_and(|e| e < *day) {
                            ed.end_date = Some(*day);
                        }
                    }
                    Some(false) => {
                        ed.end_date = Some(*day);
                        if ed.start_date.is_some_and(|s| s > *day) {
                            ed.start_date = Some(*day);
                        }
                    }
                    None => {}
                }
                ed.picking_date = None;
            }
            (false, false)
        }
        Action::ProjectEditorClearDate(is_start) => {
            if let Some(ed) = state.project_editor.as_mut() {
                if *is_start {
                    ed.start_date = None;
                } else {
                    ed.end_date = None;
                }
            }
            (false, false)
        }
        Action::ProjectEditorSubmit => submit_project_editor(state, now_ms),
        _ => (false, false),
    }
}

fn submit_project_editor(state: &mut AppState, now_ms: i64) -> (bool, bool) {
    let Some(ed) = state.project_editor.clone() else {
        return (false, false);
    };
    let name = ed.name_buf.text().trim().to_string();
    if name.is_empty() {
        return (false, false);
    }
    let col = ed.color.as_deref().unwrap_or("#4772FA");
    let start_ms = ed.start_date.map(naive_date_to_local_midnight_ms);
    let end_ms = ed.end_date.map(naive_date_to_local_midnight_ms);
    push_undo(state);
    let target_id = if let Some(eid) = ed.editing_id {
        let _ = update_project_in_snapshot(
            &mut state.snapshot,
            &eid,
            &name,
            col,
            ed.icon.as_deref(),
            now_ms,
        );
        let _ = set_project_dates_in_snapshot(&mut state.snapshot, &eid, start_ms, end_ms, now_ms);
        Some(eid)
    } else if let Ok(new_id) = create_project_in_snapshot(&mut state.snapshot, &name, col, now_ms) {
        let _ = update_project_in_snapshot(
            &mut state.snapshot,
            &new_id,
            &name,
            col,
            ed.icon.as_deref(),
            now_ms,
        );
        let _ =
            set_project_dates_in_snapshot(&mut state.snapshot, &new_id, start_ms, end_ms, now_ms);
        state.selected_project_id = Some(new_id.clone());
        Some(new_id)
    } else {
        None
    };
    if target_id.is_some() {
        state.project_editor = None;
        return (true, false);
    }
    (false, false)
}

fn apply_inline_section_actions(
    state: &mut AppState,
    action: &Action,
    now_ms: i64,
) -> (bool, bool) {
    match action {
        Action::ToggleInlineNewSection => {
            state.inline_new_section_open = !state.inline_new_section_open;
            if state.inline_new_section_open {
                state.section_name_buf.clear();
                state.active_input = Some(InputTarget::SectionName);
            }
            (false, false)
        }
        Action::CreateSectionSubmit(pid) => {
            let name = state.section_name_buf.text().trim().to_string();
            if name.is_empty() {
                return (false, false);
            }
            push_undo(state);
            let ok = create_section_in_snapshot(&mut state.snapshot, pid, &name, now_ms).is_ok();
            state.section_name_buf.clear();
            state.inline_new_section_open = false;
            (ok, false)
        }
        Action::StartInlineSectionRename(sid) => {
            let cur = state
                .snapshot
                .sections
                .iter()
                .find(|s| s.id == *sid)
                .map_or_default(|s| s.name.clone());
            let mut buf = notoplus_d2d::text_edit::TextBuffer::from_text(cur, false);
            buf.move_end(false);
            state.inline_section_rename = Some((sid.clone(), buf));
            state.active_input = Some(InputTarget::InlineSectionRename);
            (false, false)
        }
        Action::CommitInlineSectionRename => {
            let Some((sid, buf)) = state.inline_section_rename.take() else {
                return (false, false);
            };
            let name = buf.text().trim().to_string();
            if name.is_empty() {
                return (false, false);
            }
            push_undo(state);
            let ok = rename_section_in_snapshot(&mut state.snapshot, &sid, &name, now_ms).is_ok();
            (ok, false)
        }
        Action::CancelInlineSectionRename => {
            state.inline_section_rename = None;
            (false, false)
        }
        Action::DeleteSection(sid) => {
            push_undo(state);
            let ok = delete_section_in_snapshot(&mut state.snapshot, sid, now_ms).is_ok();
            (ok, false)
        }
        Action::StartInlineSectionAddTask(sec_id) => {
            state.inline_section_add_task = Some((
                sec_id.clone(),
                notoplus_d2d::text_edit::TextBuffer::new(false),
            ));
            state.active_input = Some(InputTarget::InlineSectionAddTask);
            (false, false)
        }
        Action::CommitInlineSectionAddTask => {
            let Some((sec_id, buf)) = state.inline_section_add_task.take() else {
                return (false, false);
            };
            let title = buf.text().trim().to_string();
            let Some(pid) = state.selected_project_id.clone() else {
                return (false, false);
            };
            if title.is_empty() {
                return (false, false);
            }
            push_undo(state);
            let ok = create_task_in_snapshot(
                &mut state.snapshot,
                NewTaskInput {
                    title,
                    project_id: Some(pid),
                    section_id: sec_id,
                    ..Default::default()
                },
                now_ms,
            )
            .is_ok();
            (ok, false)
        }
        Action::CancelInlineSectionAddTask => {
            state.inline_section_add_task = None;
            (false, false)
        }
        _ => (false, false),
    }
}
