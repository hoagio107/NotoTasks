//! Embedded 42-day Sunday-first Solar+Lunar Mini Calendar inside Column 2 (1:1 GPUI `sidebar_calendar.rs`).

use crate::actions::Action;
use crate::state::{AppState, SidebarCalSubView, TaskSubTab};
use crate::views::{i32_f32, u32_f32};
use chrono::{Datelike, Days, Local, NaiveDate};
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_domain::filters::{collect_virtual_recurring_matches, task_appears_on_date};
use notoplus_domain::i18n::{desktop_strings_for, strings_for};
use notoplus_domain::lunar::format_lunar_badge;
use notoplus_domain::models::{LocaleMode, TaskRecord};
use std::collections::HashSet;

#[must_use]
pub(crate) fn month_short_label(month: u32, locale: LocaleMode) -> &'static str {
    const VI: [&str; 12] = [
        "Thg 1", "Thg 2", "Thg 3", "Thg 4", "Thg 5", "Thg 6", "Thg 7", "Thg 8", "Thg 9", "Thg 10",
        "Thg 11", "Thg 12",
    ];
    const EN: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let idx = usize::try_from(month.saturating_sub(1))
        .unwrap_or(0)
        .min(11);
    match locale {
        LocaleMode::Vi => VI[idx],
        LocaleMode::En => EN[idx],
    }
}

#[must_use]
pub(crate) fn build_sunday_first_42_days(anchor: NaiveDate) -> Vec<NaiveDate> {
    let first = NaiveDate::from_ymd_opt(anchor.year(), anchor.month(), 1).unwrap_or(anchor);
    let lead = u64::from(first.weekday().num_days_from_sunday());
    let start = first.checked_sub_days(Days::new(lead)).unwrap_or(first);
    (0..42_u64).map(|d| start + Days::new(d)).collect()
}

fn collect_dates_with_open_tasks(
    state: &AppState,
    days: &[NaiveDate],
    today: NaiveDate,
) -> HashSet<NaiveDate> {
    let mut marked = HashSet::new();
    let (Some(&first), Some(&last)) = (days.first(), days.last()) else {
        return marked;
    };
    let active_roots: Vec<&TaskRecord> = state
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
    for (day, ids) in collect_virtual_recurring_matches(&active_roots, first, last, today) {
        if !ids.is_empty() {
            marked.insert(day);
        }
    }
    marked
}

#[must_use]
pub(crate) fn sidebar_calendar_height(state: &AppState) -> f32 {
    match state.sidebar_cal_sub_view {
        SidebarCalSubView::MonthGrid => 28.0 + 12.0 + 4.0 * 34.0,
        SidebarCalSubView::YearGrid => 28.0 + 28.0 + 10.0 + 4.0 * 32.0,
        SidebarCalSubView::Date => {
            let cell_h = if state.prefs.task_view_prefs.show_lunar_calendar {
                38.0
            } else {
                30.0
            };
            28.0 + 20.0 + 6.0 * (cell_h + 2.0) + 4.0
        }
    }
}

pub(crate) fn render_sidebar_mini_calendar(ui: &mut Ui<'_, Action>, state: &AppState, rect: Rect) {
    let p = ui.palette;
    let today = Local::now().date_naive();
    let anchor = state.sidebar_cal_anchor;
    let strings = desktop_strings_for(state.prefs.locale);
    let show_lunar = state.prefs.task_view_prefs.show_lunar_calendar;

    let mut area = rect;
    let mut hdr = area.cut_top(28.0);

    // Left: clickable Month & Year buttons
    let m_lbl = month_short_label(anchor.month(), state.prefs.locale);
    let m_w = (ui.measure(m_lbl, 13.0, FontWeight::SemiBold, false) + 12.0).max(46.0);
    let m_r = hdr.cut_left(m_w);
    let m_id = widget_id("sb-cal-month-btn");
    if ui.is_hovered(m_id) || state.sidebar_cal_sub_view == SidebarCalSubView::MonthGrid {
        ui.out.draw.fill_rect(m_r, 5.0, p.glow);
    }
    ui.out.draw.text(
        m_r,
        m_lbl,
        TextStyle::new(13.0, FontWeight::SemiBold, p.text).align(TextAlign::Center),
    );
    ui.click_spot(
        m_id,
        m_r,
        Action::SidebarCalSetSubView(SidebarCalSubView::MonthGrid),
        CursorKind::Hand,
        None,
    );

    let y_str = anchor.year().to_string();
    let y_r = hdr.cut_left(44.0);
    let y_id = widget_id("sb-cal-year-btn");
    if ui.is_hovered(y_id) || state.sidebar_cal_sub_view == SidebarCalSubView::YearGrid {
        ui.out.draw.fill_rect(y_r, 5.0, p.glow);
    }
    ui.out.draw.text(
        y_r,
        y_str,
        TextStyle::new(13.0, FontWeight::SemiBold, p.dim)
            .align(TextAlign::Center)
            .tabular(),
    );
    ui.click_spot(
        y_id,
        y_r,
        Action::SidebarCalSetSubView(SidebarCalSubView::YearGrid),
        CursorKind::Hand,
        None,
    );

    // Right: Next, Prev, Moon lunar toggle, conditional Today jump pill
    let next_r = hdr.cut_right(24.0).center(24.0, 24.0);
    nav_mini_btn(
        ui,
        widget_id("sb-cal-next"),
        next_r,
        icons::CHEVRON_RIGHT,
        false,
        Action::SidebarCalShiftMonth(1),
    );
    let _ = hdr.cut_right(2.0);
    let prev_r = hdr.cut_right(24.0).center(24.0, 24.0);
    nav_mini_btn(
        ui,
        widget_id("sb-cal-prev"),
        prev_r,
        icons::CHEVRON_LEFT,
        false,
        Action::SidebarCalShiftMonth(-1),
    );
    let _ = hdr.cut_right(2.0);
    let moon_r = hdr.cut_right(24.0).center(24.0, 24.0);
    nav_mini_btn(
        ui,
        widget_id("sb-cal-lunar"),
        moon_r,
        icons::MOON,
        show_lunar,
        Action::ToggleLunarMode,
    );

    let show_today_jump = state.task_tab != TaskSubTab::Today
        || state.selected_date != today
        || anchor.year() != today.year()
        || anchor.month() != today.month();
    if show_today_jump {
        let _ = hdr.cut_right(4.0);
        let tw = (ui.measure(strings.task_today_btn, 11.0, FontWeight::SemiBold, false) + 12.0)
            .min(hdr.w.max(0.0));
        if tw >= 32.0 {
            let t_r = hdr.cut_right(tw).center(tw, 22.0);
            let t_id = widget_id("sb-cal-today");
            ui.out.draw.fill_rect(
                t_r,
                5.0,
                if ui.is_hovered(t_id) {
                    p.accent.alpha(0.26)
                } else {
                    p.accent_soft
                },
            );
            ui.out.draw.text(
                t_r,
                strings.task_today_btn,
                TextStyle::new(11.0, FontWeight::SemiBold, p.accent).align(TextAlign::Center),
            );
            ui.click_spot(
                t_id,
                t_r,
                Action::SidebarCalSelectDay(today),
                CursorKind::Hand,
                None,
            );
        }
    }

    match state.sidebar_cal_sub_view {
        SidebarCalSubView::MonthGrid => render_month_grid(ui, state, area),
        SidebarCalSubView::YearGrid => render_year_grid(ui, state, area),
        SidebarCalSubView::Date => render_42_day_grid(ui, state, today, area),
    }
}

fn nav_mini_btn(
    ui: &mut Ui<'_, Action>,
    id: u64,
    rect: Rect,
    glyph: &str,
    active: bool,
    action: Action,
) {
    let p = ui.palette;
    let bg = if active {
        p.accent_soft
    } else if ui.is_hovered(id) {
        p.glow
    } else {
        Color::TRANSPARENT
    };
    let fg = if active { p.accent } else { p.dim };
    ui.out.draw.fill_rect(rect, 5.0, bg);
    ui.out.draw.icon(rect, glyph, 12.0, fg);
    ui.click_spot(id, rect, action, CursorKind::Hand, None);
}

fn render_month_grid(ui: &mut Ui<'_, Action>, state: &AppState, area: Rect) {
    let p = ui.palette;
    let cur_m = state.sidebar_cal_anchor.month();
    let grid = area.inset(0.0, 6.0);
    let col_w = grid.w / 3.0;
    let row_h = 30.0;
    for idx in 0..12_u32 {
        let m = idx + 1;
        let r = idx / 3;
        let c = idx % 3;
        let cell = Rect::new(
            grid.x + u32_f32(c) * col_w + 3.0,
            grid.y + u32_f32(r) * (row_h + 4.0),
            col_w - 6.0,
            row_h,
        );
        let id = widget_id(("sb-cal-m", m));
        let sel = m == cur_m;
        let bg = if sel {
            p.accent
        } else if ui.is_hovered(id) {
            p.glow
        } else {
            p.card
        };
        ui.out.draw.fill_rect(cell, 7.0, bg);
        ui.out.draw.text(
            cell,
            month_short_label(m, state.prefs.locale),
            TextStyle::new(
                12.0,
                if sel {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                if sel { p.on_accent } else { p.text },
            )
            .align(TextAlign::Center),
        );
        ui.click_spot(
            id,
            cell,
            Action::SidebarCalSelectMonth(m),
            CursorKind::Hand,
            None,
        );
    }
}

fn render_year_grid(ui: &mut Ui<'_, Action>, state: &AppState, mut area: Rect) {
    let p = ui.palette;
    let cur_y = state.sidebar_cal_anchor.year();
    let start_y = (cur_y / 12) * 12;
    let end_y = start_y + 11;

    let mut nav = area.cut_top(26.0);
    let prev_r = nav.cut_left(24.0).center(22.0, 22.0);
    nav_mini_btn(
        ui,
        widget_id("sb-cal-yr-prev"),
        prev_r,
        icons::CHEVRON_LEFT,
        false,
        Action::SidebarCalShiftYearPage(-12),
    );
    let next_r = nav.cut_right(24.0).center(22.0, 22.0);
    nav_mini_btn(
        ui,
        widget_id("sb-cal-yr-next"),
        next_r,
        icons::CHEVRON_RIGHT,
        false,
        Action::SidebarCalShiftYearPage(12),
    );
    ui.out.draw.text(
        nav,
        format!("{start_y} – {end_y}"),
        TextStyle::new(11.5, FontWeight::SemiBold, p.dim)
            .align(TextAlign::Center)
            .tabular(),
    );

    let grid = area.inset(0.0, 4.0);
    let col_w = grid.w / 3.0;
    let row_h = 28.0;
    for idx in 0..12_i32 {
        let y = start_y + idx;
        let r = idx / 3;
        let c = idx % 3;
        let cell = Rect::new(
            grid.x + i32_f32(c) * col_w + 3.0,
            grid.y + i32_f32(r) * (row_h + 4.0),
            col_w - 6.0,
            row_h,
        );
        let id = widget_id(("sb-cal-y", y));
        let sel = y == cur_y;
        let bg = if sel {
            p.accent
        } else if ui.is_hovered(id) {
            p.glow
        } else {
            p.card
        };
        ui.out.draw.fill_rect(cell, 7.0, bg);
        ui.out.draw.text(
            cell,
            y.to_string(),
            TextStyle::new(
                12.0,
                if sel {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                if sel { p.on_accent } else { p.text },
            )
            .align(TextAlign::Center)
            .tabular(),
        );
        ui.click_spot(
            id,
            cell,
            Action::SidebarCalSelectYear(y),
            CursorKind::Hand,
            None,
        );
    }
}

fn render_42_day_grid(ui: &mut Ui<'_, Action>, state: &AppState, today: NaiveDate, mut area: Rect) {
    let p = ui.palette;
    let ws = strings_for(state.prefs.locale);
    let show_lunar = state.prefs.task_view_prefs.show_lunar_calendar;
    let wds = [
        ws.weekday_sun,
        ws.weekday_mon,
        ws.weekday_tue,
        ws.weekday_wed,
        ws.weekday_thu,
        ws.weekday_fri,
        ws.weekday_sat,
    ];
    let wd_row = area.cut_top(20.0);
    let col_w = wd_row.w / 7.0;
    for (idx, wd) in wds.iter().enumerate() {
        let idx_f = f32::from(u8::try_from(idx).unwrap_or(0));
        let cell = Rect::new(wd_row.x + idx_f * col_w, wd_row.y, col_w, wd_row.h);
        let col = if idx == 0 {
            p.danger.alpha(0.75)
        } else {
            p.muted
        };
        ui.out.draw.text(
            cell,
            *wd,
            TextStyle::new(10.5, FontWeight::SemiBold, col).align(TextAlign::Center),
        );
    }

    let days = build_sunday_first_42_days(state.sidebar_cal_anchor);
    let marked = collect_dates_with_open_tasks(state, &days, today);
    let cell_h = if show_lunar { 38.0 } else { 30.0 };
    let anchor_m = state.sidebar_cal_anchor.month();
    for (idx, &day) in days.iter().enumerate() {
        let row_f = f32::from(u8::try_from(idx / 7).unwrap_or(0));
        let col_f = f32::from(u8::try_from(idx % 7).unwrap_or(0));
        let cell = Rect::new(
            area.x + col_f * col_w + 1.5,
            area.y + row_f * (cell_h + 2.0),
            col_w - 3.0,
            cell_h,
        );
        render_mini_cal_day_cell(
            ui,
            state,
            cell,
            idx,
            day,
            today,
            anchor_m,
            show_lunar,
            marked.contains(&day),
        );
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Mini calendar day cell receives cell bounds, index, solar/anchor dates, lunar toggle, and task dot flag"
)]
fn render_mini_cal_day_cell(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    cell: Rect,
    idx: usize,
    day: NaiveDate,
    today: NaiveDate,
    anchor_m: u32,
    show_lunar: bool,
    has_tasks: bool,
) {
    let p = ui.palette;
    let id = widget_id(("sb-cal-day", idx));
    let is_sel =
        !state.settings_open && state.task_tab == TaskSubTab::Today && day == state.selected_date;
    let is_today = day == today;
    let in_month = day.month() == anchor_m && day.year() == state.sidebar_cal_anchor.year();

    if is_sel {
        ui.out.draw.fill_rect(cell, 7.0, p.accent);
    } else if is_today {
        ui.out.draw.fill_rect(cell, 7.0, p.accent_soft);
        ui.out.draw.stroke_rect(cell, 7.0, 1.0, p.accent.alpha(0.5));
    } else if ui.is_hovered(id) {
        ui.out.draw.fill_rect(cell, 7.0, p.glow);
    }

    let solar_fg = if is_sel {
        p.on_accent
    } else if is_today {
        p.accent
    } else if in_month {
        p.text
    } else {
        p.muted.alpha(0.55)
    };
    let solar_r = if show_lunar {
        Rect::new(cell.x, cell.y + 2.0, cell.w, 17.0)
    } else {
        Rect::new(cell.x, cell.y + 2.0, cell.w, cell.h - 6.0)
    };
    ui.out.draw.text(
        solar_r,
        day.day().to_string(),
        TextStyle::new(
            13.0,
            if is_sel || is_today {
                FontWeight::SemiBold
            } else {
                FontWeight::Regular
            },
            solar_fg,
        )
        .align(TextAlign::Center)
        .tabular(),
    );

    if show_lunar {
        let badge = format_lunar_badge(day);
        let special = badge.contains('/') || badge == "15";
        let lunar_fg = if is_sel {
            p.on_accent.alpha(0.86)
        } else if special && in_month {
            p.accent
        } else if in_month {
            p.muted
        } else {
            p.muted.alpha(0.42)
        };
        ui.out.draw.text(
            Rect::new(cell.x, cell.y + 19.0, cell.w, 14.0),
            badge,
            TextStyle::new(
                10.5,
                if special {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                lunar_fg,
            )
            .align(TextAlign::Center)
            .tabular(),
        );
    }

    if has_tasks {
        let dot_col = if is_sel {
            p.on_accent
        } else if in_month {
            p.accent
        } else {
            p.accent.alpha(0.42)
        };
        ui.out.draw.circle(
            Point::new(cell.right() - 5.0, cell.y + 5.0),
            2.0,
            Some(dot_col),
            None,
        );
    }
    ui.click_spot(
        id,
        cell,
        Action::SidebarCalSelectDay(day),
        CursorKind::Hand,
        None,
    );
}
