use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_actions::shift_naive_month;
use crate::shell::tasks_state::DatePopoverSubView;
use crate::shell::ui_kit::{arke_icon_btn, arke_primary_btn, arke_standard_btn, with_tooltip};
use crate::theme::px;
use crate::theme::{FS_LG, FS_SM, FS_XS, NotoPalette};
use chrono::{Datelike as _, Days, Local, NaiveDate};
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, div,
};
use notoplus_domain::lunar::format_lunar_badge;
use notoplus_domain::models::LocaleMode;

/// Builds a Sunday-first 42-day (6 rows × 7 columns) calendar grid matching Tauri `TaskDatePickerInline`.
#[must_use]
pub(crate) fn build_sunday_first_42_days(anchor_month: NaiveDate) -> Vec<NaiveDate> {
    let first = NaiveDate::from_ymd_opt(anchor_month.year(), anchor_month.month(), 1)
        .unwrap_or(anchor_month);
    let sun_offset = u64::from(first.weekday().num_days_from_sunday());
    let start = first - Days::new(sun_offset);
    (0_u64..42).map(|i| start + Days::new(i)).collect()
}

#[must_use]
pub(crate) fn month_short_label(month: u32, locale: LocaleMode) -> &'static str {
    if locale == LocaleMode::Vi {
        match month {
            1 => "Thg 1",
            2 => "Thg 2",
            3 => "Thg 3",
            4 => "Thg 4",
            5 => "Thg 5",
            6 => "Thg 6",
            7 => "Thg 7",
            8 => "Thg 8",
            9 => "Thg 9",
            10 => "Thg 10",
            11 => "Thg 11",
            _ => "Thg 12",
        }
    } else {
        match month {
            1 => "Jan",
            2 => "Feb",
            3 => "Mar",
            4 => "Apr",
            5 => "May",
            6 => "Jun",
            7 => "Jul",
            8 => "Aug",
            9 => "Sep",
            10 => "Oct",
            11 => "Nov",
            _ => "Dec",
        }
    }
}

#[must_use]
pub(crate) fn next_month_first_day(today: NaiveDate) -> NaiveDate {
    let next = shift_naive_month(today, 1);
    NaiveDate::from_ymd_opt(next.year(), next.month(), 1).unwrap_or(next)
}

/// Top row of 4 circular `40x40` ghost icon shortcuts (`Today`, `Tomorrow`, `Next Week (+7)`, `Next Month`).
pub(crate) fn render_tauri_date_shortcuts_row(
    id_prefix: &'static str,
    locale: LocaleMode,
    p: NotoPalette,
    on_pick: impl Fn(&mut NotoShell, NaiveDate, &mut Context<NotoShell>) + Clone + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let today = Local::now().date_naive();
    let tomorrow = today + Days::new(1);
    let next_wk = today + Days::new(7);
    let next_mo = next_month_first_day(today);
    let is_vi = locale == LocaleMode::Vi;

    let items = [
        (
            "today",
            "icons/sun.svg",
            if is_vi { "Hôm nay" } else { "Today" },
            today,
        ),
        (
            "tom",
            "icons/sunrise.svg",
            if is_vi { "Ngày mai" } else { "Tomorrow" },
            tomorrow,
        ),
        (
            "wk",
            "icons/calendar-plus-7.svg",
            if is_vi { "Tuần tới" } else { "Next Week" },
            next_wk,
        ),
        (
            "mo",
            "icons/moon.svg",
            if is_vi { "Tháng tới" } else { "Next Month" },
            next_mo,
        ),
    ];

    let mut row = div()
        .w_full()
        .pb(px(10.))
        .border_b_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .justify_around();

    for (key, ico, tip, target) in items {
        let cb = on_pick.clone();
        row = row.child(with_tooltip(
            div()
                .id(SharedString::from(format!("{id_prefix}-sc-{key}")))
                .size(px(40.))
                .rounded(px(999.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .active(move |s| s.bg(p.wash_strong()))
                .on_click(cx.listener(move |this, _, _, c| cb(this, target, c)))
                .child(svg_icon(ico, 20.0, p.body_fg())),
            tip,
        ));
    }
    row.into_any_element()
}

pub(crate) struct TauriCalendarSpec {
    pub(crate) id_prefix: &'static str,
    pub(crate) anchor_month: NaiveDate,
    pub(crate) selected_start: Option<NaiveDate>,
    pub(crate) selected_end: Option<NaiveDate>,
    pub(crate) sub_view: DatePopoverSubView,
    pub(crate) show_lunar: bool,
    pub(crate) locale: LocaleMode,
}

fn render_month_grid_subview(
    spec: &TauriCalendarSpec,
    p: NotoPalette,
    on_set_anchor: impl Fn(&mut NotoShell, NaiveDate, DatePopoverSubView, &mut Context<NotoShell>)
    + Clone
    + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let yr = spec.anchor_month.year();
    let cur_m = spec.anchor_month.month();
    let on_prev = on_set_anchor.clone();
    let on_next = on_set_anchor.clone();
    let prev_yr = NaiveDate::from_ymd_opt(yr - 1, cur_m, 1).unwrap_or(spec.anchor_month);
    let next_yr = NaiveDate::from_ymd_opt(yr + 1, cur_m, 1).unwrap_or(spec.anchor_month);

    let header = div()
        .mb(px(10.))
        .flex()
        .items_center()
        .justify_between()
        .child(
            arke_icon_btn(
                SharedString::from(format!("{}-mg-prev", spec.id_prefix)),
                32.0,
                false,
                p,
            )
            .on_click(cx.listener(move |this, _, _, c| {
                on_prev(this, prev_yr, DatePopoverSubView::MonthGrid, c);
            }))
            .child(svg_icon("icons/chevron-left.svg", 16.0, p.body_fg())),
        )
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(yr.to_string()),
        )
        .child(
            arke_icon_btn(
                SharedString::from(format!("{}-mg-next", spec.id_prefix)),
                32.0,
                false,
                p,
            )
            .on_click(cx.listener(move |this, _, _, c| {
                on_next(this, next_yr, DatePopoverSubView::MonthGrid, c);
            }))
            .child(svg_icon("icons/chevron-right.svg", 16.0, p.body_fg())),
        );

    let mut grid = div().flex().flex_col().gap(px(6.));
    for row_idx in 0..4_u32 {
        let mut r = div().flex().gap(px(6.));
        for col_idx in 0..3_u32 {
            let m = row_idx * 3 + col_idx + 1;
            let active = m == cur_m;
            let target = NaiveDate::from_ymd_opt(yr, m, 1).unwrap_or(spec.anchor_month);
            let cb = on_set_anchor.clone();
            r = r.child(
                div()
                    .id(SharedString::from(format!("{}-mg-m-{m}", spec.id_prefix)))
                    .flex_1()
                    .h(px(34.))
                    .rounded(px(6.))
                    .bg(if active { p.primary } else { p.muted })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| if active { s } else { s.bg(p.wash_strong()) })
                    .on_click(cx.listener(move |this, _, _, c| {
                        cb(this, target, DatePopoverSubView::Date, c);
                    }))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active { p.primary_fg } else { p.foreground })
                            .child(month_short_label(m, spec.locale)),
                    ),
            );
        }
        grid = grid.child(r);
    }

    div()
        .flex()
        .flex_col()
        .child(header)
        .child(grid)
        .into_any_element()
}

fn render_year_grid_subview(
    spec: &TauriCalendarSpec,
    p: NotoPalette,
    on_set_anchor: impl Fn(&mut NotoShell, NaiveDate, DatePopoverSubView, &mut Context<NotoShell>)
    + Clone
    + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let cur_yr = spec.anchor_month.year();
    let cur_m = spec.anchor_month.month();
    let start_yr = (cur_yr / 12) * 12;
    let end_yr = start_yr + 11;
    let prev_base = NaiveDate::from_ymd_opt(cur_yr - 12, cur_m, 1).unwrap_or(spec.anchor_month);
    let next_base = NaiveDate::from_ymd_opt(cur_yr + 12, cur_m, 1).unwrap_or(spec.anchor_month);
    let on_prev = on_set_anchor.clone();
    let on_next = on_set_anchor.clone();

    let header = div()
        .mb(px(10.))
        .flex()
        .items_center()
        .justify_between()
        .child(
            arke_icon_btn(
                SharedString::from(format!("{}-yg-prev", spec.id_prefix)),
                32.0,
                false,
                p,
            )
            .on_click(cx.listener(move |this, _, _, c| {
                on_prev(this, prev_base, DatePopoverSubView::YearGrid, c);
            }))
            .child(svg_icon("icons/chevron-left.svg", 16.0, p.body_fg())),
        )
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(format!("{start_yr} - {end_yr}")),
        )
        .child(
            arke_icon_btn(
                SharedString::from(format!("{}-yg-next", spec.id_prefix)),
                32.0,
                false,
                p,
            )
            .on_click(cx.listener(move |this, _, _, c| {
                on_next(this, next_base, DatePopoverSubView::YearGrid, c);
            }))
            .child(svg_icon("icons/chevron-right.svg", 16.0, p.body_fg())),
        );

    let mut grid = div().flex().flex_col().gap(px(6.));
    for row_idx in 0..4_i32 {
        let mut r = div().flex().gap(px(6.));
        for col_idx in 0..3_i32 {
            let y = start_yr + row_idx * 3 + col_idx;
            let active = y == cur_yr;
            let target = NaiveDate::from_ymd_opt(y, cur_m, 1).unwrap_or(spec.anchor_month);
            let cb = on_set_anchor.clone();
            r = r.child(
                div()
                    .id(SharedString::from(format!("{}-yg-y-{y}", spec.id_prefix)))
                    .flex_1()
                    .h(px(34.))
                    .rounded(px(6.))
                    .bg(if active { p.primary } else { p.muted })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| if active { s } else { s.bg(p.wash_strong()) })
                    .on_click(cx.listener(move |this, _, _, c| {
                        cb(this, target, DatePopoverSubView::Date, c);
                    }))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active { p.primary_fg } else { p.foreground })
                            .child(y.to_string()),
                    ),
            );
        }
        grid = grid.child(r);
    }
    div()
        .flex()
        .flex_col()
        .child(header)
        .child(grid)
        .into_any_element()
}

fn render_calendar_day_cell(
    id: SharedString,
    date: NaiveDate,
    spec: &TauriCalendarSpec,
    today: NaiveDate,
    p: NotoPalette,
    on_pick_day: impl Fn(&mut NotoShell, NaiveDate, &mut Context<NotoShell>) + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_cur_month =
        date.month() == spec.anchor_month.month() && date.year() == spec.anchor_month.year();
    let is_today = date == today;
    let is_start = spec.selected_start == Some(date);
    let is_end = spec.selected_end == Some(date);
    let is_selected = is_start || is_end;
    let has_range = spec
        .selected_start
        .zip(spec.selected_end)
        .is_some_and(|(s, e)| e > s);
    let is_between = has_range
        && spec
            .selected_start
            .zip(spec.selected_end)
            .is_some_and(|(s, e)| date > s && date < e);

    let lunar_text = format_lunar_badge(date);
    let lunar_highlight = lunar_text.contains('/');

    let mut btn = div()
        .id(id)
        .size(px(40.))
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
        .on_click(cx.listener(move |this, _, _, c| on_pick_day(this, date, c)))
        .child(
            div()
                .text_size(px(FS_SM))
                .line_height(px(15.))
                .font_weight(if is_today || is_selected {
                    FontWeight::BOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if is_selected {
                    p.primary_fg
                } else if is_today {
                    p.primary
                } else if is_cur_month {
                    p.heading_fg()
                } else {
                    p.muted_fg.opacity(0.55)
                })
                .child(date.day().to_string()),
        );

    if spec.show_lunar {
        btn = btn.child(
            div()
                .text_size(px(11.5))
                .line_height(px(13.))
                .text_color(if is_selected {
                    p.primary_fg.opacity(0.88)
                } else if lunar_highlight && is_cur_month {
                    p.body_fg()
                } else {
                    p.muted_fg.opacity(if is_cur_month { 0.8 } else { 0.45 })
                })
                .child(lunar_text),
        );
    }

    let mut wrapper = div()
        .relative()
        .flex_1()
        .h(px(40.))
        .flex()
        .items_center()
        .justify_center();

    if has_range && (is_between || is_start || is_end) {
        let strip = if is_between {
            div().absolute().inset_0().bg(p.muted)
        } else if is_start {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(gpui::relative(0.5))
                .right_0()
                .bg(p.muted)
        } else {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                .right(gpui::relative(0.5))
                .bg(p.muted)
        };
        wrapper = wrapper.child(strip);
    }
    wrapper.child(btn).into_any_element()
}

fn render_calendar_nav_bar(
    spec: &TauriCalendarSpec,
    p: NotoPalette,
    on_set_anchor: impl Fn(&mut NotoShell, NaiveDate, DatePopoverSubView, &mut Context<NotoShell>)
    + Clone
    + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let prev_m = shift_naive_month(spec.anchor_month, -1);
    let next_m = shift_naive_month(spec.anchor_month, 1);
    let cur_anchor = spec.anchor_month;
    let on_prev = on_set_anchor.clone();
    let on_next = on_set_anchor.clone();
    let on_open_m = on_set_anchor.clone();
    let on_open_y = on_set_anchor;

    div()
        .mb(px(10.))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .id(SharedString::from(format!("{}-cal-prev", spec.id_prefix)))
                .size(px(34.))
                .rounded(px(8.))
                .bg(p.muted)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash_strong()))
                .on_click(cx.listener(move |this, _, _, c| {
                    on_prev(this, prev_m, DatePopoverSubView::Date, c);
                }))
                .child(svg_icon("icons/chevron-left.svg", 18.0, p.foreground)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(2.))
                .child(
                    div()
                        .id(SharedString::from(format!("{}-cal-m-btn", spec.id_prefix)))
                        .h(px(32.))
                        .px(px(8.))
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.wash()))
                        .on_click(cx.listener(move |this, _, _, c| {
                            on_open_m(this, cur_anchor, DatePopoverSubView::MonthGrid, c);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_LG))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.heading_fg())
                                .child(month_short_label(spec.anchor_month.month(), spec.locale)),
                        ),
                )
                .child(
                    div()
                        .text_size(px(FS_LG))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.muted_fg)
                        .child(","),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("{}-cal-y-btn", spec.id_prefix)))
                        .h(px(32.))
                        .px(px(8.))
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.wash()))
                        .on_click(cx.listener(move |this, _, _, c| {
                            on_open_y(this, cur_anchor, DatePopoverSubView::YearGrid, c);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_LG))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.heading_fg())
                                .child(spec.anchor_month.year().to_string()),
                        ),
                ),
        )
        .child(
            div()
                .id(SharedString::from(format!("{}-cal-next", spec.id_prefix)))
                .size(px(34.))
                .rounded(px(8.))
                .bg(p.muted)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash_strong()))
                .on_click(cx.listener(move |this, _, _, c| {
                    on_next(this, next_m, DatePopoverSubView::Date, c);
                }))
                .child(svg_icon("icons/chevron-right.svg", 18.0, p.foreground)),
        )
        .into_any_element()
}

/// Exact Tauri `TaskDatePickerInline`: Month/Year header (`3x4` sub-pickers), Sunday-first `Su..Sa`
/// header, fixed 42-cell `40x40` Solar+Lunar grid with connected multi-day range strip.
pub(crate) fn render_tauri_calendar_inline(
    spec: &TauriCalendarSpec,
    p: NotoPalette,
    on_pick_day: impl Fn(&mut NotoShell, NaiveDate, &mut Context<NotoShell>) + Clone + 'static,
    on_set_anchor: impl Fn(&mut NotoShell, NaiveDate, DatePopoverSubView, &mut Context<NotoShell>)
    + Clone
    + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    if spec.sub_view == DatePopoverSubView::MonthGrid {
        return render_month_grid_subview(spec, p, on_set_anchor, cx);
    }
    if spec.sub_view == DatePopoverSubView::YearGrid {
        return render_year_grid_subview(spec, p, on_set_anchor, cx);
    }

    let today = Local::now().date_naive();
    let nav_bar = render_calendar_nav_bar(spec, p, on_set_anchor, cx);
    let weekdays = if spec.locale == LocaleMode::Vi {
        ["CN", "T2", "T3", "T4", "T5", "T6", "T7"]
    } else {
        ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
    };
    let wk_row = div().mb(px(6.)).flex().children(weekdays.map(|lbl| {
        div()
            .flex_1()
            .text_center()
            .text_size(px(FS_XS))
            .font_weight(FontWeight::MEDIUM)
            .text_color(p.muted_fg)
            .child(lbl)
    }));

    let days = build_sunday_first_42_days(spec.anchor_month);
    let mut weeks = div().flex().flex_col().gap(px(4.));
    for (w_idx, chunk) in days.chunks(7).enumerate() {
        let mut row = div().flex();
        for (d_idx, &day) in chunk.iter().enumerate() {
            row = row.child(render_calendar_day_cell(
                SharedString::from(format!("{}-d-{w_idx}-{d_idx}", spec.id_prefix)),
                day,
                spec,
                today,
                p,
                on_pick_day.clone(),
                cx,
            ));
        }
        weeks = weeks.child(row);
    }

    div()
        .flex()
        .flex_col()
        .child(nav_bar)
        .child(wk_row)
        .child(weeks)
        .into_any_element()
}

fn render_time_am_pm_stack(
    id_prefix: &'static str,
    h24: u32,
    min: u32,
    p: NotoPalette,
    on_set_time: &std::rc::Rc<TimeSetFn>,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_pm = h24 >= 12;
    let set_morning = std::rc::Rc::clone(on_set_time);
    let set_afternoon = std::rc::Rc::clone(on_set_time);
    div()
        .ml(px(10.))
        .w(px(48.))
        .h(px(64.))
        .rounded(px(12.))
        .border_1()
        .border_color(p.border)
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-tm-am")))
                .flex_1()
                .bg(if is_pm {
                    gpui::transparent_black()
                } else {
                    p.primary_soft()
                })
                .border_b_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, c| {
                    let next_h = if h24 >= 12 { h24 - 12 } else { h24 };
                    set_morning(this, (next_h, min), false, c);
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if is_pm { p.muted_fg } else { p.primary })
                        .child("AM"),
                ),
        )
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-tm-pm")))
                .flex_1()
                .bg(if is_pm {
                    p.primary_soft()
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, c| {
                    let next_h = if h24 < 12 { h24 + 12 } else { h24 };
                    set_afternoon(this, (next_h, min), false, c);
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if is_pm { p.primary } else { p.muted_fg })
                        .child("PM"),
                ),
        )
        .into_any_element()
}

fn render_time_digital_bar(
    id_prefix: &'static str,
    state: (u32, u32, bool),
    p: NotoPalette,
    on_set_mode: &std::rc::Rc<ModeSetFn>,
    on_set_time: &std::rc::Rc<TimeSetFn>,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let (h24, min, selecting_minutes) = state;
    let h12 = match h24 % 12 {
        0 => 12,
        v => v,
    };
    let on_mode_h = std::rc::Rc::clone(on_set_mode);
    let on_mode_m = std::rc::Rc::clone(on_set_mode);

    div()
        .mb(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-tm-hh")))
                .size(px(64.))
                .rounded(px(12.))
                .bg(if selecting_minutes {
                    p.muted
                } else {
                    p.primary_soft()
                })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, c| on_mode_h(this, false, c)))
                .child(
                    div()
                        .text_size(px(28.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(if selecting_minutes {
                            p.heading_fg()
                        } else {
                            p.primary
                        })
                        .child(format!("{h12:02}")),
                ),
        )
        .child(
            div()
                .text_size(px(26.))
                .font_weight(FontWeight::BOLD)
                .text_color(p.muted_fg)
                .child(":"),
        )
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-tm-mm")))
                .size(px(64.))
                .rounded(px(12.))
                .bg(if selecting_minutes {
                    p.primary_soft()
                } else {
                    p.muted
                })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, c| on_mode_m(this, true, c)))
                .child(
                    div()
                        .text_size(px(28.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(if selecting_minutes {
                            p.primary
                        } else {
                            p.heading_fg()
                        })
                        .child(format!("{min:02}")),
                ),
        )
        .child(render_time_am_pm_stack(
            id_prefix,
            h24,
            min,
            p,
            on_set_time,
            cx,
        ))
        .into_any_element()
}

fn render_time_selector_grid(
    id_prefix: &'static str,
    h24: u32,
    min: u32,
    selecting_minutes: bool,
    p: NotoPalette,
    on_set_time: &std::rc::Rc<TimeSetFn>,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_pm = h24 >= 12;
    let h12 = match h24 % 12 {
        0 => 12,
        v => v,
    };
    let mut selector_grid = div().flex().flex_col().gap(px(6.));
    let vals: [u32; 12] = if selecting_minutes {
        [0, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55]
    } else {
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]
    };
    for (r_idx, chunk) in vals.chunks(4).enumerate() {
        let mut r = div().flex().gap(px(6.));
        for (c_idx, &v) in chunk.iter().enumerate() {
            let active = if selecting_minutes {
                min == v
            } else {
                h12 == v
            };
            let cb = std::rc::Rc::clone(on_set_time);
            let label = if selecting_minutes {
                format!("{v:02}")
            } else {
                v.to_string()
            };
            r = r.child(
                div()
                    .id(SharedString::from(format!(
                        "{id_prefix}-tm-g-{r_idx}-{c_idx}"
                    )))
                    .flex_1()
                    .h(px(36.))
                    .rounded(px(8.))
                    .bg(if active { p.primary } else { p.muted })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| if active { s } else { s.bg(p.wash_strong()) })
                    .on_click(cx.listener(move |this, _, _, c| {
                        if selecting_minutes {
                            cb(this, (h24, v), false, c);
                        } else {
                            let new_h = match (is_pm, v) {
                                (false, 12) => 0,
                                (true, 12) => 12,
                                (true, x) => x + 12,
                                (false, x) => x,
                            };
                            cb(this, (new_h, min), true, c);
                        }
                    }))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active { p.primary_fg } else { p.foreground })
                            .child(label),
                    ),
            );
        }
        selector_grid = selector_grid.child(r);
    }
    selector_grid.into_any_element()
}

/// Exact Tauri `DatePickerTimeSubView` (`Select Time` header, large `64×64` `HH : MM` boxes +
/// stacked `AM/PM` toggle, interactive 12-hour / 5-min selector grid, 48%/48% `Clear Time / Done`).
pub(crate) fn render_tauri_time_subview(
    id_prefix: &'static str,
    current: Option<(u32, u32)>,
    selecting_minutes: bool,
    locale: LocaleMode,
    p: NotoPalette,
    handlers: TimePickerCallbacks,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = locale == LocaleMode::Vi;
    let (h24, min) = current.unwrap_or((9, 0));
    let on_back = handlers.back;
    let on_clear = handlers.clear;
    let on_done = handlers.done;

    let header = div()
        .pb(px(8.))
        .mb(px(10.))
        .border_b_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            arke_icon_btn(
                SharedString::from(format!("{id_prefix}-tm-back")),
                32.0,
                false,
                p,
            )
            .rounded(px(999.))
            .on_click(cx.listener(move |this, _, _, c| on_back(this, c)))
            .child(svg_icon("icons/chevron-left.svg", 16.0, p.body_fg())),
        )
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(if is_vi { "Chọn giờ" } else { "Select Time" }),
        );

    let footer = div()
        .mt(px(14.))
        .pt(px(10.))
        .border_t_1()
        .border_color(p.border)
        .flex()
        .gap(px(8.))
        .child(
            arke_standard_btn(
                SharedString::from(format!("{id_prefix}-tm-clear")),
                false,
                p,
            )
            .flex_1()
            .on_click(cx.listener(move |this, _, _, c| on_clear(this, c)))
            .child(
                div()
                    .text_size(px(FS_SM))
                    .text_color(p.foreground)
                    .child(if is_vi { "Xoá giờ" } else { "Clear Time" }),
            ),
        )
        .child(
            arke_primary_btn(SharedString::from(format!("{id_prefix}-tm-done")), p)
                .flex_1()
                .on_click(cx.listener(move |this, _, _, c| on_done(this, c)))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.primary_fg)
                        .child(if is_vi { "Xong" } else { "Done" }),
                ),
        );

    div()
        .flex()
        .flex_col()
        .child(header)
        .child(render_time_digital_bar(
            id_prefix,
            (h24, min, selecting_minutes),
            p,
            &handlers.set_mode,
            &handlers.set_time,
            cx,
        ))
        .child(render_time_selector_grid(
            id_prefix,
            h24,
            min,
            selecting_minutes,
            p,
            &handlers.set_time,
            cx,
        ))
        .child(footer)
        .into_any_element()
}

type TimeSetFn = Box<dyn Fn(&mut NotoShell, (u32, u32), bool, &mut Context<NotoShell>)>;
type ModeSetFn = Box<dyn Fn(&mut NotoShell, bool, &mut Context<NotoShell>)>;
type ActionFn = Box<dyn Fn(&mut NotoShell, &mut Context<NotoShell>)>;

pub(crate) struct TimePickerCallbacks {
    pub(crate) back: ActionFn,
    pub(crate) set_mode: std::rc::Rc<ModeSetFn>,
    pub(crate) set_time: std::rc::Rc<TimeSetFn>,
    pub(crate) clear: ActionFn,
    pub(crate) done: ActionFn,
}
