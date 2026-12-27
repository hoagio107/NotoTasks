use crate::shell::NotoShell;
use crate::shell::sidebar::{NavSection, svg_icon};
use crate::shell::tasks_state::{
    CalendarHoverState, ConfirmModalState, DeleteConfirmState, DetailPopoverKind,
};
use crate::shell::ui_kit::with_tooltip;
use crate::theme::px;
use crate::theme::{
    FS_15, FS_XS, NotoPalette, current_ui_zoom, elev_dialog, hsla_from_hex, priority_color,
    priority_pill_colors,
};
use crate::views::tasks::board::project_icon_path;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, Div, FontWeight, Hsla, InteractiveElement, IntoElement, MouseButton,
    MouseMoveEvent, ParentElement, SharedString, Stateful, StatefulInteractiveElement, Styled, div,
    rgb,
};
use notoplus_domain::filters::project_color_hex;
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::models::{LocaleMode, Priority, TaskRecord};
use notoplus_domain::recurrence::{has_explicit_time, local_hh_mm};
use notoplus_domain::tasks_ops::task_date_span;

const HOVER_POPOVER_WIDTH: f32 = 316.0;
const HOVER_POPOVER_HEIGHT: f32 = 212.0;

#[derive(Clone, Copy)]
pub(crate) struct TaskMetaStats {
    pub(crate) priority: Priority,
    pub(crate) is_recurring: bool,
    pub(crate) reminder_count: usize,
    pub(crate) subtask_done: usize,
    pub(crate) subtask_total: usize,
    pub(crate) tag_count: usize,
}

#[must_use]
pub(crate) fn compute_task_meta_stats(
    shell: &NotoShell,
    task: &TaskRecord,
    is_virtual: bool,
) -> TaskMetaStats {
    let mut subtask_done = 0usize;
    let mut subtask_total = 0usize;
    for child in &shell.snapshot.tasks {
        if child.parent_id.as_deref() == Some(task.id.as_str())
            && !child.is_cancelled()
            && !child.is_trashed()
        {
            subtask_total += 1;
            if child.completed {
                subtask_done += 1;
            }
        }
    }
    let reminder_count = task.reminders.as_ref().map_or(0, Vec::len);
    let tag_count = task.tags.as_ref().map_or(0, Vec::len);
    TaskMetaStats {
        priority: task.priority.unwrap_or(Priority::None),
        is_recurring: is_virtual || task.repeat_config.is_some(),
        reminder_count,
        subtask_done,
        subtask_total,
        tag_count,
    }
}

impl TaskMetaStats {
    #[must_use]
    pub(crate) const fn is_empty(self) -> bool {
        matches!(self.priority, Priority::None)
            && !self.is_recurring
            && self.reminder_count == 0
            && self.subtask_total == 0
            && self.tag_count == 0
    }
}

/// Renders compact vector metadata icons (priority flag, repeat, reminders, subtasks, tags)
/// shared across Calendar cards, multi-day spanning bars, and Gantt bars.
#[must_use]
pub(crate) fn render_task_meta_icons(
    shell: &NotoShell,
    task: &TaskRecord,
    is_virtual: bool,
    accent: Hsla,
    show_counts: bool,
    p: NotoPalette,
) -> Option<AnyElement> {
    let stats = compute_task_meta_stats(shell, task, is_virtual);
    if stats.is_empty() {
        return None;
    }
    let icon_sz = 13.0;
    let muted = p.muted_fg;
    let mut row = div().flex().items_center().gap(px(7.)).flex_shrink_0();

    if stats.priority != Priority::None {
        row = row.child(svg_icon(
            "icons/flag.svg",
            icon_sz,
            priority_color(stats.priority, p),
        ));
    }
    if stats.is_recurring {
        row = row.child(svg_icon("icons/repeat.svg", icon_sz, accent));
    }
    if stats.reminder_count > 0 {
        row = row.child(
            div()
                .flex()
                .items_center()
                .gap(px(3.))
                .child(svg_icon("icons/bell.svg", icon_sz, muted))
                .when(show_counts && stats.reminder_count > 1, |el| {
                    el.child(
                        div()
                            .text_size(px(12.))
                            .text_color(muted)
                            .child(stats.reminder_count.to_string()),
                    )
                }),
        );
    }
    if stats.subtask_total > 0 {
        row = row.child(
            div()
                .flex()
                .items_center()
                .gap(px(3.))
                .child(svg_icon("icons/list.svg", icon_sz, muted))
                .when(show_counts, |el| {
                    el.child(
                        div()
                            .text_size(px(12.))
                            .text_color(muted)
                            .child(format!("{}/{}", stats.subtask_done, stats.subtask_total)),
                    )
                }),
        );
    }
    if stats.tag_count > 0 {
        row = row.child(
            div()
                .flex()
                .items_center()
                .gap(px(3.))
                .child(svg_icon("icons/tag.svg", icon_sz, muted))
                .when(show_counts, |el| {
                    el.child(
                        div()
                            .text_size(px(12.))
                            .text_color(muted)
                            .child(stats.tag_count.to_string()),
                    )
                }),
        );
    }
    Some(row.into_any_element())
}

fn can_show_calendar_hover(shell: &NotoShell) -> bool {
    shell.active_section == NavSection::Calendar
        && !shell.settings_modal_open
        && !shell.notifications_open
        && !shell.tasks_ui.search_modal_open
        && !shell.tasks_ui.quick_add_rich.modal_open
        && shell.tasks_ui.context_menu.is_none()
        && shell.tasks_ui.board_ui.editing_project_id.is_none()
        && !shell.tasks_ui.board_ui.creating_project
        && matches!(shell.tasks_ui.confirm_modal, ConfirmModalState::None)
        && matches!(shell.tasks_ui.delete_confirm, DeleteConfirmState::None)
        && shell.tasks_ui.detail_popovers.kind == DetailPopoverKind::None
}

/// Wires cursor-anchored hover open/close coordination for any Calendar or Gantt task element.
pub(crate) fn attach_calendar_hover(
    el: Stateful<Div>,
    task_id: String,
    cx: &mut Context<NotoShell>,
) -> Stateful<Div> {
    let tid_move = task_id;
    el.on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _, c| {
        if !can_show_calendar_hover(this) {
            return;
        }
        if this
            .tasks_ui
            .calendar_hover
            .as_ref()
            .is_some_and(|h| h.hovering_popover)
        {
            return;
        }
        let already_this = this
            .tasks_ui
            .calendar_hover
            .as_ref()
            .is_some_and(|h| h.task_id == tid_move);
        this.tasks_ui.calendar_hover_seq = this.tasks_ui.calendar_hover_seq.wrapping_add(1);
        if !already_this {
            this.tasks_ui.calendar_hover = Some(CalendarHoverState {
                task_id: tid_move.clone(),
                anchor_x: f32::from(ev.position.x),
                anchor_y: f32::from(ev.position.y),
                hovering_popover: false,
            });
            c.notify();
        }
    }))
    .on_hover(cx.listener(|this, hovered: &bool, _, c| {
        if *hovered {
            this.tasks_ui.calendar_hover_seq = this.tasks_ui.calendar_hover_seq.wrapping_add(1);
        } else {
            this.schedule_calendar_hover_close(420, c);
        }
    }))
}

#[must_use]
fn priority_short_label(prio: Priority, locale: LocaleMode) -> &'static str {
    match (prio, locale) {
        (Priority::Urgent, LocaleMode::Vi) => "Khẩn cấp",
        (Priority::Urgent, LocaleMode::En) => "Urgent",
        (Priority::High, LocaleMode::Vi) => "Cao",
        (Priority::High, LocaleMode::En) => "High",
        (Priority::Medium, LocaleMode::Vi) => "Trung bình",
        (Priority::Medium, LocaleMode::En) => "Medium",
        (Priority::Low, LocaleMode::Vi) => "Thấp",
        (Priority::Low, LocaleMode::En) => "Low",
        (Priority::None, _) => "",
    }
}

#[must_use]
fn format_hh_mm_caps(total_mins: u32) -> String {
    let h = total_mins / 60;
    let m = total_mins % 60;
    format!("{h:02}H : {m:02}M")
}

#[must_use]
fn format_hover_date_label(shell: &NotoShell, task: &TaskRecord) -> String {
    let df = shell.prefs.date_format;
    if let Some((start_d, end_d)) = task_date_span(task) {
        if end_d > start_d {
            return format!(
                "{} – {}",
                df.format_short_day_month(start_d),
                df.format_short_day_month(end_d)
            );
        }
        let mut s = df.format_naive_date(start_d);
        if let Some(ms) = task.scheduled_date.or(task.due_date)
            && (task.has_time.unwrap_or(false) || has_explicit_time(ms))
        {
            let (h, m) = local_hh_mm(ms);
            s = format!("{s} • {h:02}:{m:02}");
        }
        return s;
    }
    desktop_strings_for(shell.locale).smart_inbox.to_string()
}

fn render_hover_badges_row(
    shell: &NotoShell,
    task: &TaskRecord,
    p: NotoPalette,
) -> Option<AnyElement> {
    let prio = task.priority.unwrap_or(Priority::None);
    let proj = task
        .project_id
        .as_deref()
        .and_then(|pid| shell.snapshot.projects.iter().find(|pr| pr.id == pid));
    if prio == Priority::None && proj.is_none() {
        return None;
    }
    let mut row = div().flex().flex_wrap().items_center().gap(px(6.));
    if prio != Priority::None {
        let (fg, bg) = priority_pill_colors(prio, p);
        row = row.child(
            div()
                .h(px(24.))
                .px(px(9.))
                .rounded(px(5.))
                .bg(bg)
                .flex()
                .items_center()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(fg)
                .child(priority_short_label(prio, shell.locale)),
        );
    }
    if let Some(pr) = proj {
        let col = hsla_from_hex(&project_color_hex(pr));
        row = row.child(
            div()
                .h(px(24.))
                .px(px(9.))
                .rounded(px(5.))
                .bg(col.opacity(if p.is_dark { 0.20 } else { 0.11 }))
                .flex()
                .items_center()
                .gap(px(5.))
                .child(svg_icon(project_icon_path(pr.icon.as_deref()), 13.0, col))
                .child(
                    div()
                        .max_w(px(150.))
                        .truncate()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.body_fg())
                        .child(pr.name.clone()),
                ),
        );
    }
    Some(row.into_any_element())
}

fn render_hover_pomo_capsule(
    shell: &NotoShell,
    task: &TaskRecord,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let logged_mins: u32 = shell
        .prefs
        .focus_sessions
        .iter()
        .filter(|s| s.task_id.as_deref() == Some(task.id.as_str()))
        .map(|s| s.duration_minutes)
        .sum();
    let planned_mins = task
        .duration
        .and_then(|d| u32::try_from(d).ok())
        .filter(|&m| m > 0)
        .unwrap_or(25);
    let timer_text = format!(
        "{} / {}",
        format_hh_mm_caps(logged_mins),
        format_hh_mm_caps(planned_mins)
    );
    let tid_play = task.id.clone();
    let play_bg: Hsla = rgb(0x0016_A34A).into();
    let play_hover: Hsla = rgb(0x0015_803D).into();
    let play_icon_col: Hsla = rgb(0x00FF_FFFF).into();

    div()
        .w_full()
        .px(px(12.))
        .py(px(8.))
        .rounded(px(8.))
        .bg(p.muted)
        .border_1()
        .border_color(p.hairline)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .child(
            div()
                .text_size(px(13.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(timer_text),
        )
        .child(with_tooltip(
            div()
                .id("cal-hover-start-pomo")
                .size(px(28.))
                .rounded(px(7.))
                .bg(play_bg)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(play_hover))
                .on_click(cx.listener(move |this, _, _, c| {
                    c.stop_propagation();
                    this.launch_pomodoro_for_task(&tid_play, c);
                }))
                .child(svg_icon("icons/player-play.svg", 13.0, play_icon_col)),
            strings.calendar_start_focus_tip,
        ))
        .into_any_element()
}

fn render_hover_footer(shell: &NotoShell, task: &TaskRecord, p: NotoPalette) -> AnyElement {
    let stats = compute_task_meta_stats(shell, task, false);
    let proj_col = task
        .project_id
        .as_deref()
        .and_then(|pid| shell.snapshot.projects.iter().find(|pr| pr.id == pid))
        .map_or(p.primary, |pr| hsla_from_hex(&project_color_hex(pr)));
    let date_lbl = format_hover_date_label(shell, task);

    let mut right = div().flex().items_center().gap(px(8.)).flex_shrink_0();
    if stats.subtask_total > 0 {
        right = right.child(
            div()
                .flex()
                .items_center()
                .gap(px(3.))
                .child(svg_icon("icons/list.svg", 13.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(p.muted_fg)
                        .child(format!("{}/{}", stats.subtask_done, stats.subtask_total)),
                ),
        );
    }
    if stats.reminder_count > 0 {
        right = right.child(
            div()
                .flex()
                .items_center()
                .gap(px(3.))
                .child(svg_icon("icons/bell.svg", 13.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(p.muted_fg)
                        .child(format!("{:02}", stats.reminder_count)),
                ),
        );
    }
    if stats.tag_count > 0 {
        right = right.child(
            div()
                .flex()
                .items_center()
                .gap(px(3.))
                .child(svg_icon("icons/tag.svg", 13.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(p.muted_fg)
                        .child(format!("{:02}", stats.tag_count)),
                ),
        );
    }
    if stats.is_recurring {
        right = right.child(svg_icon("icons/repeat.svg", 13.0, proj_col));
    }

    div()
        .w_full()
        .pt(px(10.))
        .border_t_1()
        .border_color(p.hairline)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .size(px(20.))
                        .flex_shrink_0()
                        .rounded(px(999.))
                        .bg(proj_col.opacity(if p.is_dark { 0.22 } else { 0.14 }))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg_icon("icons/calendar.svg", 12.0, proj_col)),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(FS_XS))
                        .text_color(p.body_fg())
                        .child(date_lbl),
                ),
        )
        .child(right)
        .into_any_element()
}

fn render_hover_title_row(
    task: &TaskRecord,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tid_chk = task.id.clone();
    let tid_open = task.id.clone();
    let prio = task.priority.unwrap_or(Priority::None);
    let prio_col = priority_color(prio, p);

    div()
        .id(SharedString::from(format!("cal-hov-head-{}", task.id)))
        .w_full()
        .flex()
        .items_start()
        .gap(px(8.))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, c| {
            this.tasks_ui.calendar_hover = None;
            this.select_task(Some(tid_open.clone()), c);
        }))
        .child(
            div()
                .id("cal-hover-checkbox")
                .mt(px(2.))
                .size(px(16.))
                .flex_shrink_0()
                .rounded(px(4.))
                .border_1()
                .border_color(if task.completed {
                    p.primary
                } else if prio != Priority::None {
                    prio_col
                } else {
                    p.line_strong()
                })
                .bg(if task.completed {
                    p.primary
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(move |this, _, _, c| {
                    c.stop_propagation();
                    this.toggle_task_done(&tid_chk, c);
                }))
                .when(task.completed, |el| {
                    el.child(svg_icon("icons/check.svg", 10.0, p.primary_fg))
                }),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(px(FS_15))
                .font_weight(FontWeight::SEMIBOLD)
                .line_height(px(21.))
                .text_color(if task.completed {
                    p.muted_fg
                } else {
                    p.heading_fg()
                })
                .when(task.completed, Styled::line_through)
                .child(task.title.clone()),
        )
        .into_any_element()
}

/// Root-level floating Quick-Pomodoro Popover rendered on hover over Calendar & Gantt tasks.
pub(crate) fn render_calendar_hover_popover(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !can_show_calendar_hover(shell) {
        return None;
    }
    let hover = shell.tasks_ui.calendar_hover.as_ref()?;
    let task = shell
        .snapshot
        .tasks
        .iter()
        .find(|t| t.id == hover.task_id)?;

    let zoom = current_ui_zoom();
    let ax = hover.anchor_x / zoom;
    let ay = hover.anchor_y / zoom;
    let vp_w = shell.viewport_width.max(360.0);
    let vp_h = shell.viewport_height.max(280.0);
    let bridge_pad = 12.0;
    let card_left = if ax + 6.0 + HOVER_POPOVER_WIDTH <= vp_w - 16.0 {
        (ax + 6.0).max(16.0)
    } else {
        (ax - HOVER_POPOVER_WIDTH - 6.0).max(16.0)
    };
    let card_top = (ay - 36.0).clamp(56.0, (vp_h - HOVER_POPOVER_HEIGHT - 16.0).max(56.0));
    let left = (card_left - bridge_pad).max(0.0);
    let top = (card_top - bridge_pad).max(0.0);

    let card = div()
        .w(px(HOVER_POPOVER_WIDTH))
        .p(px(16.))
        .rounded(px(12.))
        .bg(p.popover)
        .border_1()
        .border_color(p.border)
        .shadow(elev_dialog(p))
        .flex()
        .flex_col()
        .gap(px(11.))
        .on_mouse_down(MouseButton::Left, |_, _, c| {
            c.stop_propagation();
        })
        .child(render_hover_title_row(task, p, cx))
        .children(render_hover_badges_row(shell, task, p))
        .child(render_hover_pomo_capsule(shell, task, p, cx))
        .child(render_hover_footer(shell, task, p));

    Some(
        div()
            .id("cal-hover-pomo-popover")
            .absolute()
            .left(px(left))
            .top(px(top))
            .p(px(bridge_pad))
            .occlude()
            .on_mouse_move(cx.listener(|this, _, _, _| {
                this.tasks_ui.calendar_hover_seq = this.tasks_ui.calendar_hover_seq.wrapping_add(1);
                if let Some(h) = this.tasks_ui.calendar_hover.as_mut() {
                    h.hovering_popover = true;
                }
            }))
            .on_hover(cx.listener(|this, hovered: &bool, _, c| {
                if *hovered {
                    this.tasks_ui.calendar_hover_seq =
                        this.tasks_ui.calendar_hover_seq.wrapping_add(1);
                    if let Some(h) = this.tasks_ui.calendar_hover.as_mut() {
                        h.hovering_popover = true;
                    }
                } else {
                    if let Some(h) = this.tasks_ui.calendar_hover.as_mut() {
                        h.hovering_popover = false;
                    }
                    this.schedule_calendar_hover_close(220, c);
                }
            }))
            .child(card)
            .into_any_element(),
    )
}
