use crate::shell::NotoShell;
use crate::shell::sidebar::{heading_text, svg_icon};
use crate::shell::tasks_state::{CalendarViewMode, CompletedVisibility, LunarDisplayMode};
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use crate::views::tasks::quick_add::render_quick_add_bar;
use crate::views::tasks::task_row::render_task_row;
use chrono::{Datelike, Local};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use notoplus_domain::filters::{WeekDayCell, build_week_strip, filter_tasks_for_view};
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::WidgetViewMode;
use notoplus_domain::tasks_analytics::build_month_grid;

fn render_day_cell(
    idx: usize,
    cell: &WeekDayCell,
    show_lunar: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let date = cell.date;
    let bg = if cell.is_selected {
        p.primary
    } else if cell.is_today {
        p.selected
    } else if cell.is_current_month {
        p.card
    } else {
        p.bg
    };
    let fg = if cell.is_selected {
        p.primary_fg
    } else if cell.is_current_month {
        p.foreground
    } else {
        p.muted_fg
    };
    let sub_fg = if cell.is_selected {
        p.primary_fg
    } else {
        p.muted_fg
    };

    let mut box_el = div()
        .id(SharedString::from(format!("cal-day-{idx}")))
        .flex_1()
        .min_w(px(44.))
        .p(px(8.))
        .rounded(px(8.))
        .bg(bg)
        .border_1()
        .border_color(if cell.is_selected {
            p.primary
        } else {
            p.border
        })
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.tasks_ui.selected_date = date;
            this.refresh_view_cache();
            inner_cx.notify();
        }))
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(sub_fg)
                .child(cell.weekday_label),
        )
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(if cell.is_current_month {
                    gpui::FontWeight::BOLD
                } else {
                    gpui::FontWeight::NORMAL
                })
                .text_color(fg)
                .child(cell.solar_day.to_string()),
        );

    if show_lunar {
        box_el = box_el.child(
            div()
                .text_size(px(FS_XS))
                .text_color(sub_fg)
                .child(cell.lunar_label.clone()),
        );
    }
    if cell.has_tasks {
        let dot_color = if cell.is_selected {
            p.primary_fg
        } else {
            p.foreground
        };
        let dot = if cell.has_virtual_recurring() {
            div()
                .w(px(7.))
                .h(px(7.))
                .rounded(px(999.))
                .border_1()
                .border_color(dot_color)
        } else {
            div().w(px(6.)).h(px(6.)).rounded(px(999.)).bg(dot_color)
        };
        box_el = box_el.child(dot);
    }
    box_el.into_any_element()
}

fn render_timeline_toggle_bar(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mode_label = if shell.tasks_ui.calendar_mode == CalendarViewMode::MonthGrid {
        strings.task_collapse_week
    } else {
        strings.task_expand_month
    };
    let lunar_on = shell.tasks_ui.lunar_mode == LunarDisplayMode::Show;
    let show_done = shell.tasks_ui.completed_visibility == CompletedVisibility::Show;

    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .id("btn-tl-cal-mode")
                .h(px(28.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| this.toggle_calendar_mode(c)))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(mode_label),
                ),
        )
        .child(
            div()
                .id("btn-tl-lunar")
                .h(px(28.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(if lunar_on { p.primary } else { p.card })
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| this.toggle_lunar_mode(c)))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(if lunar_on { p.primary_fg } else { p.foreground })
                        .child(strings.task_lunar_toggle),
                ),
        )
        .child(
            div()
                .id("btn-tl-completed")
                .h(px(28.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(if show_done { p.selected } else { p.card })
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| this.toggle_completed_visibility(c)))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(strings.task_completed_toggle),
                ),
        )
        .into_any_element()
}

fn render_timeline_toolbar(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let d = shell.tasks_ui.selected_date;
    let month_title = format!("{:02}/{:04}", d.month(), d.year());

    div()
        .w_full()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(heading_text(month_title, p))
                .child(
                    div()
                        .id("btn-tl-prev")
                        .size(px(28.))
                        .rounded(px(6.))
                        .bg(p.card)
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, c| this.shift_calendar_period(false, c)))
                        .child(svg_icon("icons/chevron-left.svg", 14.0, p.foreground)),
                )
                .child(
                    div()
                        .id("btn-tl-next")
                        .size(px(28.))
                        .rounded(px(6.))
                        .bg(p.card)
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, c| this.shift_calendar_period(true, c)))
                        .child(svg_icon("icons/chevron-right.svg", 14.0, p.foreground)),
                )
                .child(
                    div()
                        .id("btn-tl-today")
                        .h(px(28.))
                        .px(px(10.))
                        .rounded(px(6.))
                        .bg(p.card)
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.selected_date = Local::now().date_naive();
                            this.refresh_view_cache();
                            c.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.foreground)
                                .child(strings.task_today_btn),
                        ),
                ),
        )
        .child(render_timeline_toggle_bar(shell, strings, p, cx))
        .into_any_element()
}

pub(crate) fn render_timeline_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let show_lunar = shell.tasks_ui.lunar_mode == LunarDisplayMode::Show;
    let hide_done = shell.tasks_ui.completed_visibility == CompletedVisibility::Hide;

    let cells = match shell.tasks_ui.calendar_mode {
        CalendarViewMode::WeekStrip => build_week_strip(
            &shell.snapshot,
            shell.tasks_ui.selected_date,
            today,
            wstrings,
        ),
        CalendarViewMode::MonthGrid => build_month_grid(
            &shell.snapshot,
            shell.tasks_ui.selected_date,
            shell.tasks_ui.selected_date,
            today,
            wstrings,
        ),
    };

    let mut calendar_rows = div().flex().flex_col().gap(px(6.));
    for (row_idx, chunk) in cells.chunks(7).enumerate() {
        let mut row = div().flex().gap(px(6.));
        for (col_idx, cell) in chunk.iter().enumerate() {
            row = row.child(render_day_cell(
                row_idx * 7 + col_idx,
                cell,
                show_lunar,
                p,
                cx,
            ));
        }
        calendar_rows = calendar_rows.child(row);
    }

    let view = filter_tasks_for_view(
        &shell.snapshot,
        WidgetViewMode::Timeline,
        shell.tasks_ui.selected_date,
        None,
        hide_done,
        today,
        now_ms,
        wstrings,
    );

    let mut list = div().flex().flex_col().gap(px(8.));
    if view.active.is_empty() && view.completed.is_empty() {
        list = list.child(
            div()
                .p(px(18.))
                .rounded(px(10.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(strings.empty_tasks_preview),
        );
    } else {
        for (idx, row) in view.active.iter().enumerate() {
            let selected = shell.tasks_ui.selected_task_id.as_deref() == Some(&row.source_task_id);
            list = list.child(render_task_row(idx, row, selected, strings, p, cx));
        }
        for (idx, row) in view.completed.iter().enumerate() {
            let selected = shell.tasks_ui.selected_task_id.as_deref() == Some(&row.source_task_id);
            list = list.child(render_task_row(1000 + idx, row, selected, strings, p, cx));
        }
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(render_timeline_toolbar(shell, strings, p, cx))
        .child(calendar_rows)
        .child(render_quick_add_bar(shell, None, strings, p, cx))
        .child(list)
        .into_any_element()
}
