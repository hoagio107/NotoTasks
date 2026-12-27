use crate::shell::NotoShell;
use crate::shell::sidebar::{NavSection, TaskSubTab, svg_icon};
use crate::shell::tasks_actions::shift_naive_month;
use crate::shell::tasks_state::DatePopoverSubView;
use crate::shell::ui_kit::with_tooltip;
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use crate::views::tasks::calendar_picker::{build_sunday_first_42_days, month_short_label};
use chrono::{Datelike as _, Local, NaiveDate};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, div,
};
use notoplus_domain::filters::{collect_virtual_recurring_matches, task_appears_on_date};
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::lunar::format_lunar_badge;
use notoplus_domain::models::{LocaleMode, TaskRecord};
use std::collections::HashSet;

fn collect_dates_with_open_tasks(
    shell: &NotoShell,
    days: &[NaiveDate],
    today: NaiveDate,
) -> HashSet<NaiveDate> {
    let mut marked = HashSet::new();
    let (Some(&first), Some(&last)) = (days.first(), days.last()) else {
        return marked;
    };
    let active_roots: Vec<&TaskRecord> = shell
        .snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id.is_none() && !t.completed && !t.is_cancelled() && !t.is_trashed())
        .collect();
    for &day in days {
        if active_roots.iter().any(|t| task_appears_on_date(t, day)) {
            marked.insert(day);
        }
    }
    let virtual_map = collect_virtual_recurring_matches(&active_roots, first, last, today);
    for (day, ids) in virtual_map {
        if !ids.is_empty() {
            marked.insert(day);
        }
    }
    marked
}

fn select_sidebar_calendar_day(this: &mut NotoShell, date: NaiveDate, cx: &mut Context<NotoShell>) {
    this.settings_modal_open = false;
    this.active_section = NavSection::Tasks;
    this.select_task(None, cx);
    this.task_tab = TaskSubTab::Today;
    this.tasks_ui.selected_date = date;
    this.tasks_ui.sidebar_cal_anchor_month = date;
    this.tasks_ui.sidebar_cal_sub_view = DatePopoverSubView::Date;
    this.tasks_ui.show_toolbar_popover = false;
    this.tasks_ui.show_tag_sort_menu = false;
    this.tasks_ui.show_bulk_move_popover = false;
    this.tasks_ui.board_ui.project_menu_id = None;
    this.tasks_ui.show_date_jump_popover = false;
    this.refresh_view_cache();
    cx.notify();
}

fn render_mini_cal_title_buttons(
    shell: &NotoShell,
    anchor: NaiveDate,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let sub_view = shell.tasks_ui.sidebar_cal_sub_view;
    div()
        .flex()
        .items_center()
        .gap(px(2.))
        .child(
            div()
                .id("sb-cal-month-btn")
                .h(px(24.))
                .px(px(5.))
                .rounded(px(5.))
                .flex()
                .items_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.sidebar_cal_sub_view =
                        if sub_view == DatePopoverSubView::MonthGrid {
                            DatePopoverSubView::Date
                        } else {
                            DatePopoverSubView::MonthGrid
                        };
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.heading_fg())
                        .child(month_short_label(anchor.month(), shell.locale)),
                ),
        )
        .child(
            div()
                .id("sb-cal-year-btn")
                .h(px(24.))
                .px(px(5.))
                .rounded(px(5.))
                .flex()
                .items_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.sidebar_cal_sub_view = if sub_view == DatePopoverSubView::YearGrid
                    {
                        DatePopoverSubView::Date
                    } else {
                        DatePopoverSubView::YearGrid
                    };
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.muted_fg)
                        .child(anchor.year().to_string()),
                ),
        )
        .into_any_element()
}

fn render_mini_cal_nav_controls(
    shell: &NotoShell,
    anchor: NaiveDate,
    today: NaiveDate,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let show_lunar = shell.prefs.task_view_prefs.show_lunar_calendar;
    let show_today_jump = shell.task_tab != TaskSubTab::Today
        || shell.tasks_ui.selected_date != today
        || anchor.year() != today.year()
        || anchor.month() != today.month();
    let lunar_tip = if shell.locale == LocaleMode::Vi {
        "Bật / tắt ngày Âm lịch"
    } else {
        "Toggle Lunar dates"
    };
    let prev_m = shift_naive_month(anchor, -1);
    let next_m = shift_naive_month(anchor, 1);

    div()
        .flex()
        .items_center()
        .gap(px(2.))
        .when(show_today_jump, |el| {
            el.child(with_tooltip(
                div()
                    .id("sb-cal-today")
                    .h(px(22.))
                    .px(px(6.))
                    .rounded(px(5.))
                    .bg(p.primary_soft())
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.wash_strong()))
                    .on_click(cx.listener(move |this, _, _, c| {
                        select_sidebar_calendar_day(this, today, c);
                    }))
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.readable_accent)
                            .child(strings.task_today_btn),
                    ),
                strings.smart_today,
            ))
        })
        .child(with_tooltip(
            div()
                .id("sb-cal-lunar-toggle")
                .size(px(24.))
                .rounded(px(5.))
                .bg(if show_lunar {
                    p.primary_soft()
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(|this, _, _, c| {
                    this.toggle_lunar_mode(c);
                }))
                .child(svg_icon(
                    "icons/moon.svg",
                    13.0,
                    if show_lunar {
                        p.readable_accent
                    } else {
                        p.muted_fg
                    },
                )),
            lunar_tip,
        ))
        .child(
            div()
                .id("sb-cal-prev")
                .size(px(24.))
                .rounded(px(5.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.sidebar_cal_anchor_month = prev_m;
                    this.tasks_ui.sidebar_cal_sub_view = DatePopoverSubView::Date;
                    c.notify();
                }))
                .child(svg_icon("icons/chevron-left.svg", 14.0, p.body_fg())),
        )
        .child(
            div()
                .id("sb-cal-next")
                .size(px(24.))
                .rounded(px(5.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.sidebar_cal_anchor_month = next_m;
                    this.tasks_ui.sidebar_cal_sub_view = DatePopoverSubView::Date;
                    c.notify();
                }))
                .child(svg_icon("icons/chevron-right.svg", 14.0, p.body_fg())),
        )
        .into_any_element()
}

fn render_mini_cal_header(
    shell: &NotoShell,
    anchor: NaiveDate,
    today: NaiveDate,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .w_full()
        .h(px(28.))
        .px(px(2.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(4.))
        .child(render_mini_cal_title_buttons(shell, anchor, p, cx))
        .child(render_mini_cal_nav_controls(shell, anchor, today, p, cx))
        .into_any_element()
}

fn render_mini_cal_month_grid(
    anchor: NaiveDate,
    locale: LocaleMode,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let yr = anchor.year();
    let cur_m = anchor.month();
    let mut grid = div().pt(px(4.)).flex().flex_col().gap(px(4.));
    for row_idx in 0..4_u32 {
        let mut r = div().flex().gap(px(4.));
        for col_idx in 0..3_u32 {
            let m = row_idx * 3 + col_idx + 1;
            let active = m == cur_m;
            let target = NaiveDate::from_ymd_opt(yr, m, 1).unwrap_or(anchor);
            r = r.child(
                div()
                    .id(SharedString::from(format!("sb-cal-mg-{m}")))
                    .flex_1()
                    .h(px(30.))
                    .rounded(px(6.))
                    .bg(if active {
                        p.primary
                    } else {
                        p.lists_active_bg()
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| if active { s } else { s.bg(p.wash_strong()) })
                    .on_click(cx.listener(move |this, _, _, c| {
                        this.tasks_ui.sidebar_cal_anchor_month = target;
                        this.tasks_ui.sidebar_cal_sub_view = DatePopoverSubView::Date;
                        c.notify();
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active { p.primary_fg } else { p.body_fg() })
                            .child(month_short_label(m, locale)),
                    ),
            );
        }
        grid = grid.child(r);
    }
    grid.into_any_element()
}

fn render_mini_cal_year_grid(
    anchor: NaiveDate,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let cur_yr = anchor.year();
    let cur_m = anchor.month();
    let start_yr = (cur_yr / 12) * 12;
    let prev_base = NaiveDate::from_ymd_opt(cur_yr - 12, cur_m, 1).unwrap_or(anchor);
    let next_base = NaiveDate::from_ymd_opt(cur_yr + 12, cur_m, 1).unwrap_or(anchor);

    let nav = div()
        .mb(px(4.))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .id("sb-cal-yg-prev")
                .size(px(24.))
                .rounded(px(5.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.sidebar_cal_anchor_month = prev_base;
                    c.notify();
                }))
                .child(svg_icon("icons/chevron-left.svg", 14.0, p.body_fg())),
        )
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(format!("{start_yr} – {}", start_yr + 11)),
        )
        .child(
            div()
                .id("sb-cal-yg-next")
                .size(px(24.))
                .rounded(px(5.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.sidebar_cal_anchor_month = next_base;
                    c.notify();
                }))
                .child(svg_icon("icons/chevron-right.svg", 14.0, p.body_fg())),
        );

    let mut grid = div().pt(px(2.)).flex().flex_col().gap(px(4.)).child(nav);
    for row_idx in 0..4_i32 {
        let mut r = div().flex().gap(px(4.));
        for col_idx in 0..3_i32 {
            let yr = start_yr + row_idx * 3 + col_idx;
            let active = yr == cur_yr;
            let target = NaiveDate::from_ymd_opt(yr, cur_m, 1).unwrap_or(anchor);
            r = r.child(
                div()
                    .id(SharedString::from(format!("sb-cal-yg-{yr}")))
                    .flex_1()
                    .h(px(28.))
                    .rounded(px(6.))
                    .bg(if active {
                        p.primary
                    } else {
                        p.lists_active_bg()
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| if active { s } else { s.bg(p.wash_strong()) })
                    .on_click(cx.listener(move |this, _, _, c| {
                        this.tasks_ui.sidebar_cal_anchor_month = target;
                        this.tasks_ui.sidebar_cal_sub_view = DatePopoverSubView::Date;
                        c.notify();
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active { p.primary_fg } else { p.body_fg() })
                            .child(yr.to_string()),
                    ),
            );
        }
        grid = grid.child(r);
    }
    grid.into_any_element()
}

struct MiniDayCellSpec {
    idx: usize,
    date: NaiveDate,
    anchor: NaiveDate,
    today: NaiveDate,
    selected_day: Option<NaiveDate>,
    has_task: bool,
    show_lunar: bool,
}

fn render_mini_cal_day_cell(
    spec: &MiniDayCellSpec,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let date = spec.date;
    let is_cur_month = date.month() == spec.anchor.month() && date.year() == spec.anchor.year();
    let is_today = date == spec.today;
    let is_selected = spec.selected_day == Some(date);
    let lunar_badge = if spec.show_lunar {
        Some(format_lunar_badge(date))
    } else {
        None
    };
    let lunar_special = lunar_badge
        .as_deref()
        .is_some_and(|s| s.contains('/') || s == "15");
    let cell_h = if spec.show_lunar { 38.0 } else { 30.0 };

    div()
        .id(("sb-cal-d", spec.idx))
        .relative()
        .flex_1()
        .min_w(px(0.))
        .h(px(cell_h))
        .rounded(px(6.))
        .bg(if is_selected {
            p.primary
        } else if is_today {
            p.primary_soft()
        } else {
            gpui::transparent_black()
        })
        .border_1()
        .border_color(if is_today && !is_selected {
            p.primary_ring()
        } else {
            gpui::transparent_black()
        })
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| if is_selected { s } else { s.bg(p.wash()) })
        .on_click(cx.listener(move |this, _, _, c| {
            select_sidebar_calendar_day(this, date, c);
        }))
        .child(
            div()
                .text_size(px(13.))
                .line_height(px(15.))
                .font_weight(if is_today || is_selected {
                    FontWeight::BOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if is_selected {
                    p.primary_fg
                } else if is_today {
                    p.readable_accent
                } else if is_cur_month {
                    p.heading_fg()
                } else {
                    p.muted_fg.opacity(0.42)
                })
                .child(date.day().to_string()),
        )
        .when_some(lunar_badge, |el, ltext| {
            el.child(
                div()
                    .text_size(px(10.5))
                    .line_height(px(12.))
                    .text_color(if is_selected {
                        p.primary_fg.opacity(0.86)
                    } else if lunar_special && is_cur_month {
                        p.readable_accent.opacity(0.92)
                    } else if is_cur_month {
                        p.muted_fg.opacity(0.85)
                    } else {
                        p.muted_fg.opacity(0.35)
                    })
                    .child(ltext),
            )
        })
        .when(spec.has_task, |el| {
            el.child(
                div()
                    .absolute()
                    .top(px(3.))
                    .right(px(3.))
                    .size(px(4.))
                    .rounded(px(999.))
                    .bg(if is_selected {
                        p.primary_fg
                    } else if is_cur_month {
                        p.primary
                    } else {
                        p.muted_fg.opacity(0.45)
                    }),
            )
        })
        .into_any_element()
}

fn render_mini_cal_date_grid(
    shell: &NotoShell,
    anchor: NaiveDate,
    today: NaiveDate,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let show_lunar = shell.prefs.task_view_prefs.show_lunar_calendar;
    let selected_day = (!shell.settings_modal_open && shell.task_tab == TaskSubTab::Today)
        .then_some(shell.tasks_ui.selected_date);
    let days = build_sunday_first_42_days(anchor);
    let marked = collect_dates_with_open_tasks(shell, &days, today);

    let weekdays = if shell.locale == LocaleMode::Vi {
        ["CN", "T2", "T3", "T4", "T5", "T6", "T7"]
    } else {
        ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
    };

    let mut wk_row = div().w_full().pb(px(2.)).flex().items_center().gap(px(2.));
    for (idx, wd) in weekdays.into_iter().enumerate() {
        wk_row = wk_row.child(
            div()
                .flex_1()
                .text_center()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if idx == 0 {
                    p.destructive.opacity(0.75)
                } else {
                    p.muted_fg
                })
                .child(wd),
        );
    }

    let mut grid = div().w_full().flex().flex_col().gap(px(2.)).child(wk_row);
    for (row_idx, week) in days.as_chunks::<7>().0.iter().enumerate() {
        let mut r = div().w_full().flex().items_center().gap(px(2.));
        for (col_idx, &date) in week.iter().enumerate() {
            let spec = MiniDayCellSpec {
                idx: row_idx * 7 + col_idx,
                date,
                anchor,
                today,
                selected_day,
                has_task: marked.contains(&date),
                show_lunar,
            };
            r = r.child(render_mini_cal_day_cell(&spec, p, cx));
        }
        grid = grid.child(r);
    }
    grid.into_any_element()
}

/// Embedded Solar + Lunar Mini Month Calendar shown at the top of the Desktop Tasks Sidebar
/// (replaces Today / Tomorrow / Next 7 Days on viewports wider than the tablet breakpoint).
pub(crate) fn render_sidebar_mini_calendar(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let today = Local::now().date_naive();
    let anchor = shell.tasks_ui.sidebar_cal_anchor_month;
    let body = match shell.tasks_ui.sidebar_cal_sub_view {
        DatePopoverSubView::MonthGrid => render_mini_cal_month_grid(anchor, shell.locale, p, cx),
        DatePopoverSubView::YearGrid => render_mini_cal_year_grid(anchor, p, cx),
        DatePopoverSubView::Date | DatePopoverSubView::Time => {
            render_mini_cal_date_grid(shell, anchor, today, p, cx)
        }
    };

    div()
        .id("tasks-sidebar-mini-calendar")
        .w_full()
        .px(px(2.))
        .pt(px(2.))
        .pb(px(4.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(render_mini_cal_header(shell, anchor, today, p, cx))
        .child(body)
        .into_any_element()
}
