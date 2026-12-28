//! Full-Bleed Solar+Lunar Calendar View matching GPUI `views/tasks/calendar.rs` 1:1:
//! Unified 52px header (`+ | Show Completed | Lunar | (Gantt Day/Week) | Week/Month/Gantt | < Today >`),
//! Monday-first Week hourly grid (`80px/hr`, All-Day/Multi-day strip, Quiet Hours, overlap-packed timed blocks,
//! live Now line), Monday-first scrollable Month grid (virtual recurring occurrences + continuous spanning bars +
//! rich cards), embedded Full-Bleed Gantt, and 316px Quick-Pomodoro Hover Preview Popover.

use crate::actions::Action;
use crate::copy::copy_for;
use crate::modal_state::{CalendarHoverState, GanttScale};
use crate::state::{AppState, CalendarMode};
use crate::views::matrix_gantt::render_gantt_grid;
use crate::views::sidebar_calendar::month_short_label;
use crate::views::tasks_list::{FERN_HEADER_HEIGHT, priority_ring_color, render_fern_header};
use crate::views::{count_f32, i64_f32, u32_f32};
use chrono::{Datelike, Days, Local, NaiveDate, Timelike};
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, HitSpot, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, checkbox_square, draw_popover_surface, icon_button, pill_button, segmented_control,
};
use notoplus_domain::i18n::strings_for;
use notoplus_domain::lunar::{format_lunar_badge, solar_to_lunar};
use notoplus_domain::models::{LocaleMode, Priority, TaskRecord};
use notoplus_domain::recurrence::{
    get_occurrences_between, has_explicit_time, local_hh_mm, parse_virtual_task_id,
    to_local_date_key,
};
use notoplus_domain::tasks_ops::task_date_span;

#[derive(Clone)]
struct CalOcc<'a> {
    id: String,
    task: &'a TaskRecord,
    start_day: NaiveDate,
    end_day: NaiveDate,
    is_virtual: bool,
    has_time: bool,
    start_min: u32,
    dur_min: u32,
}

fn monday_of(d: NaiveDate) -> NaiveDate {
    let off = u64::from(d.weekday().num_days_from_monday());
    d.checked_sub_days(Days::new(off)).unwrap_or(d)
}

fn build_monday_first_month_weeks(anchor_month: NaiveDate) -> Vec<Vec<NaiveDate>> {
    let first = NaiveDate::from_ymd_opt(anchor_month.year(), anchor_month.month(), 1)
        .unwrap_or(anchor_month);
    let grid_start = monday_of(first);
    let next_m = if anchor_month.month() == 12 {
        NaiveDate::from_ymd_opt(anchor_month.year() + 1, 1, 1).unwrap_or(first)
    } else {
        NaiveDate::from_ymd_opt(anchor_month.year(), anchor_month.month() + 1, 1).unwrap_or(first)
    };
    let last = next_m.checked_sub_days(Days::new(1)).unwrap_or(first);
    let total_days = (last - grid_start).num_days() + 1;
    let num_weeks = ((total_days + 6) / 7).clamp(5, 6);
    (0..num_weeks)
        .map(|w| {
            let ws = grid_start + Days::new(u64::try_from(w * 7).unwrap_or(0));
            (0..7_u64).map(|d| ws + Days::new(d)).collect()
        })
        .collect()
}

fn collect_occurrences_in_range(
    state: &AppState,
    range_start: NaiveDate,
    range_end: NaiveDate,
) -> Vec<CalOcc<'_>> {
    let show_done = state.prefs.task_view_prefs.show_completed;
    let mut out = Vec::new();
    let mut concrete_keys: std::collections::HashSet<(String, NaiveDate)> =
        std::collections::HashSet::new();

    for t in &state.snapshot.tasks {
        if t.parent_id.is_some()
            || t.is_trashed()
            || t.is_cancelled()
            || (!show_done && t.completed)
        {
            continue;
        }
        let Some((s, e)) = task_date_span(t) else {
            continue;
        };
        let series = t.series_id.as_deref().unwrap_or(&t.id).to_string();
        concrete_keys.insert((series, s));
        if e >= range_start && s <= range_end {
            let ms = t.scheduled_date.or(t.due_date).unwrap_or(0);
            let ht = t.has_time.unwrap_or(false) || has_explicit_time(ms);
            let (h, m) = if ht { local_hh_mm(ms) } else { (0, 0) };
            let dur = t
                .duration
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or(60)
                .clamp(15, 720);
            out.push(CalOcc {
                id: t.id.clone(),
                task: t,
                start_day: s,
                end_day: e,
                is_virtual: false,
                has_time: ht,
                start_min: h * 60 + m,
                dur_min: dur,
            });
        }
    }

    // Expand virtual recurring occurrences across the visible calendar window
    for t in &state.snapshot.tasks {
        if t.parent_id.is_some() || t.is_trashed() || t.is_cancelled() || t.completed {
            continue;
        }
        let Some(cfg) = &t.repeat_config else {
            continue;
        };
        let Some(anchor_ms) = t.scheduled_date.or(t.due_date) else {
            continue;
        };
        let span_days = task_date_span(t).map_or(0, |(s, e)| (e - s).num_days().max(0));
        let series = t.series_id.as_deref().unwrap_or(&t.id).to_string();
        let ht = t.has_time.unwrap_or(false) || has_explicit_time(anchor_ms);
        let (h, m) = if ht { local_hh_mm(anchor_ms) } else { (0, 0) };
        let dur = t
            .duration
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(60)
            .clamp(15, 720);
        for day in get_occurrences_between(cfg, anchor_ms, range_start, range_end) {
            if concrete_keys.contains(&(series.clone(), day)) {
                continue;
            }
            let vid = format!("virtual:{}:{}", t.id, to_local_date_key(day));
            out.push(CalOcc {
                id: vid,
                task: t,
                start_day: day,
                end_day: day + Days::new(u64::try_from(span_days).unwrap_or(0)),
                is_virtual: true,
                has_time: ht,
                start_min: h * 60 + m,
                dur_min: dur,
            });
        }
    }
    out
}

fn task_accent_color(state: &AppState, t: &TaskRecord) -> Color {
    let p = state.palette();
    t.project_id
        .as_deref()
        .and_then(|pid| state.snapshot.projects.iter().find(|pr| pr.id == pid))
        .and_then(|pr| pr.color.as_deref())
        .and_then(Color::from_hex)
        .map_or_else(
            || {
                let pr = t.priority.unwrap_or(Priority::None);
                if pr == Priority::None {
                    p.accent
                } else {
                    priority_ring_color(&p, pr)
                }
            },
            |c| p.badge_tint(c),
        )
}

pub(crate) fn render_calendar_view(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    rect: Rect,
    viewport_w: f32,
) {
    let title = calendar_header_title(state);
    let mut area = rect;
    render_calendar_toolbar(
        ui,
        state,
        area.cut_top(FERN_HEADER_HEIGHT),
        &title,
        viewport_w,
    );

    match state.calendar_mode {
        CalendarMode::Week => render_week_view(ui, state, area),
        CalendarMode::Month => render_month_view(ui, state, area),
        CalendarMode::Gantt => render_gantt_grid(ui, state, area),
    }

    if let Some(hover) = &state.calendar_hover {
        render_calendar_hover_popover(ui, state, hover);
    }
}

fn calendar_header_title(state: &AppState) -> String {
    match state.calendar_mode {
        CalendarMode::Month => format!(
            "{} {}",
            month_short_label(state.calendar_month.month(), state.prefs.locale),
            state.calendar_month.year()
        ),
        CalendarMode::Week => {
            let mon = monday_of(state.selected_date);
            let sun = mon + Days::new(6);
            format!(
                "{} – {}, {}",
                state.prefs.date_format.format_short_day_month(mon),
                state.prefs.date_format.format_short_day_month(sun),
                sun.year()
            )
        }
        CalendarMode::Gantt => {
            let span = match state.gantt_scale {
                GanttScale::Day => 13,
                GanttScale::Week => 27,
            };
            let end = state.gantt_start_date + Days::new(span);
            format!(
                "{} – {}",
                state
                    .prefs
                    .date_format
                    .format_short_day_month(state.gantt_start_date),
                state.prefs.date_format.format_short_day_month(end)
            )
        }
    }
}

/// Unified 52px Calendar Header: `[+] [Show Completed] [Lunar] [(Gantt Day|Week)] [Week|Month|Gantt] [< | Today | >]`.
fn render_calendar_toolbar(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    hdr_rect: Rect,
    title: &str,
    viewport_w: f32,
) {
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let is_gantt = state.calendar_mode == CalendarMode::Gantt;
    let right_w = if is_gantt { 620.0 } else { 516.0 };
    let mut tb = render_fern_header(ui, state, hdr_rect, title, None, right_w, viewport_w);

    // Right: `< | Today | >`
    icon_button(
        ui,
        widget_id("cal-next"),
        tb.cut_right(28.0).center(28.0, 28.0),
        icons::CHEVRON_RIGHT,
        13.0,
        false,
        ">",
        Action::CalendarShift(1),
    );
    let _ = tb.cut_right(4.0);
    pill_button(
        ui,
        widget_id("cal-today"),
        tb.cut_right(88.0).center(88.0, 28.0),
        None,
        copy.nav_today,
        ButtonTone::Secondary,
        Action::CalendarGoToday,
    );
    let _ = tb.cut_right(4.0);
    icon_button(
        ui,
        widget_id("cal-prev"),
        tb.cut_right(28.0).center(28.0, 28.0),
        icons::CHEVRON_LEFT,
        13.0,
        false,
        "<",
        Action::CalendarShift(-1),
    );
    let _ = tb.cut_right(8.0);

    // 3-mode switcher: Week | Month | Gantt
    let sel_m = match state.calendar_mode {
        CalendarMode::Week => 0,
        CalendarMode::Month => 1,
        CalendarMode::Gantt => 2,
    };
    segmented_control(
        ui,
        widget_id("cal-mode"),
        tb.cut_right(216.0).center(216.0, 30.0),
        &[
            (copy.view_week, Action::SetCalendarMode(CalendarMode::Week)),
            (
                copy.view_month,
                Action::SetCalendarMode(CalendarMode::Month),
            ),
            ("Gantt", Action::SetCalendarMode(CalendarMode::Gantt)),
        ],
        sel_m,
    );
    let _ = tb.cut_right(8.0);

    // Gantt Day|Week scale toggle
    if is_gantt {
        segmented_control(
            ui,
            widget_id("cal-gantt-scale"),
            tb.cut_right(96.0).center(96.0, 28.0),
            &[
                (
                    if is_vi { "Ngày" } else { "Day" },
                    Action::SetGanttScale(GanttScale::Day),
                ),
                (
                    if is_vi { "Tuần" } else { "Week" },
                    Action::SetGanttScale(GanttScale::Week),
                ),
            ],
            usize::from(state.gantt_scale == GanttScale::Week),
        );
        let _ = tb.cut_right(8.0);
    }

    // Lunar toggle, Show Completed toggle, and Quick Add `+`
    icon_button(
        ui,
        widget_id("cal-lunar"),
        tb.cut_right(28.0).center(28.0, 28.0),
        icons::MOON,
        13.0,
        state.prefs.task_view_prefs.show_lunar_calendar,
        if is_vi { "Âm lịch" } else { "Lunar" },
        Action::ToggleLunarMode,
    );
    let _ = tb.cut_right(4.0);
    icon_button(
        ui,
        widget_id("cal-show-done"),
        tb.cut_right(28.0).center(28.0, 28.0),
        icons::CHECK_CIRCLE,
        13.0,
        state.prefs.task_view_prefs.show_completed,
        copy.show_completed,
        Action::ToggleShowCompleted,
    );
    let _ = tb.cut_right(4.0);
    icon_button(
        ui,
        widget_id("cal-add-btn"),
        tb.cut_right(28.0).center(28.0, 28.0),
        icons::ADD,
        13.5,
        false,
        copy.add_btn,
        Action::ToggleQuickAddModal,
    );
}

// ============================================================================
// Week View (Monday-first, 60px sticky header, All-day/Spanning strip, Quiet Hours, 80px/hr grid)
// ============================================================================

fn assign_span_lanes<'a>(
    items: &[&'a CalOcc<'a>],
    max_lanes: usize,
) -> Vec<(usize, &'a CalOcc<'a>)> {
    let mut lane_ends: Vec<NaiveDate> = Vec::new();
    let mut placed = Vec::new();
    for &occ in items {
        let mut chosen = None;
        for (li, end_d) in lane_ends.iter_mut().enumerate() {
            if occ.start_day > *end_d {
                *end_d = occ.end_day;
                chosen = Some(li);
                break;
            }
        }
        if chosen.is_none() && lane_ends.len() < max_lanes {
            chosen = Some(lane_ends.len());
            lane_ends.push(occ.end_day);
        }
        if let Some(li) = chosen {
            placed.push((li, occ));
        }
    }
    placed
}

fn assign_timed_columns<'a>(items: &[&'a CalOcc<'a>]) -> Vec<(usize, usize, &'a CalOcc<'a>)> {
    let mut sorted: Vec<&CalOcc<'_>> = items.to_vec();
    sorted.sort_by_key(|o| (o.start_min, std::cmp::Reverse(o.dur_min)));
    let mut col_ends: Vec<u32> = Vec::new();
    let mut assigned: Vec<(usize, &CalOcc<'_>)> = Vec::new();
    for occ in sorted {
        let mut chosen = None;
        for (ci, end_m) in col_ends.iter_mut().enumerate() {
            if occ.start_min >= *end_m {
                *end_m = occ.start_min + occ.dur_min;
                chosen = Some(ci);
                break;
            }
        }
        let ci = chosen.unwrap_or_else(|| {
            col_ends.push(occ.start_min + occ.dur_min);
            col_ends.len() - 1
        });
        assigned.push((ci, occ));
    }
    let total_cols = col_ends.len().max(1);
    assigned
        .into_iter()
        .map(|(ci, o)| (ci, total_cols, o))
        .collect()
}

fn render_week_view(ui: &mut Ui<'_, Action>, state: &AppState, mut area: Rect) {
    let pal = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let today = Local::now().date_naive();
    let mon = monday_of(state.selected_date);
    let sun = mon + Days::new(6);
    let days: Vec<NaiveDate> = (0..7_u64).map(|d| mon + Days::new(d)).collect();
    let occs = collect_occurrences_in_range(state, mon, sun);
    let gutter_w = 56.0_f32;
    let col_w = ((area.w - gutter_w) / 7.0).max(48.0);

    render_week_header_strip(ui, state, area.cut_top(60.0), &days, gutter_w, col_w, today);
    render_week_all_day_strip(ui, state, &mut area, &occs, (mon, sun), gutter_w, col_w);

    let quiet_cnt = occs
        .iter()
        .filter(|o| o.has_time && o.end_day == o.start_day && o.start_min < 360)
        .count();
    let qbar = area.cut_top(26.0);
    let qid = widget_id("cal-wk-quiet");
    if ui.is_hovered(qid) {
        ui.out.draw.fill_rect(qbar, 0.0, pal.glow);
    }
    ui.out.draw.line(
        Point::new(qbar.x, qbar.bottom()),
        Point::new(qbar.right(), qbar.bottom()),
        1.0,
        pal.hairline,
    );
    let q_lbl = if state.calendar_quiet_hours_expanded {
        if is_vi {
            "▾ Ẩn giờ yên tĩnh (00:00 – 05:59)"
        } else {
            "▾ Hide quiet hours (00:00 – 05:59)"
        }
        .to_string()
    } else if quiet_cnt > 0 {
        if is_vi {
            format!("▸ Giờ yên tĩnh 00:00 – 05:59 ({quiet_cnt} việc)")
        } else {
            format!("▸ Quiet hours 00:00 – 05:59 ({quiet_cnt} tasks)")
        }
    } else if is_vi {
        "▸ Giờ yên tĩnh 00:00 – 05:59".to_string()
    } else {
        "▸ Quiet hours 00:00 – 05:59".to_string()
    };
    ui.out.draw.text(
        qbar.inset(14.0, 0.0),
        q_lbl,
        TextStyle::new(11.0, FontWeight::Medium, pal.muted),
    );
    ui.click_spot(
        qid,
        qbar,
        Action::ToggleCalendarQuietHours,
        CursorKind::Hand,
        None,
    );

    render_week_hourly_grid(ui, state, area, &days, &occs, gutter_w, col_w, today);
}

fn render_week_header_strip(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    hdr: Rect,
    days: &[NaiveDate],
    gutter_w: f32,
    col_w: f32,
    today: NaiveDate,
) {
    let pal = ui.palette;
    let ws = strings_for(state.prefs.locale);
    let show_lunar = state.prefs.task_view_prefs.show_lunar_calendar;
    ui.out.draw.fill_rect(hdr, 0.0, pal.well);
    ui.out.draw.line(
        Point::new(hdr.x, hdr.bottom()),
        Point::new(hdr.right(), hdr.bottom()),
        1.0,
        pal.hairline,
    );
    let wds = [
        ws.weekday_mon,
        ws.weekday_tue,
        ws.weekday_wed,
        ws.weekday_thu,
        ws.weekday_fri,
        ws.weekday_sat,
        ws.weekday_sun,
    ];
    for (i, &day) in days.iter().enumerate() {
        let cell = Rect::new(hdr.x + gutter_w + count_f32(i) * col_w, hdr.y, col_w, hdr.h);
        let is_today = day == today;
        let is_sel = day == state.selected_date;
        if is_sel && !is_today {
            ui.out.draw.fill_rect(cell, 0.0, pal.accent_soft);
        }
        let mut ci = cell.inset(4.0, 4.0);
        ui.out.draw.text(
            ci.cut_top(16.0),
            wds[i],
            TextStyle::new(
                10.5,
                FontWeight::SemiBold,
                if i == 6 { pal.danger } else { pal.muted },
            )
            .align(TextAlign::Center),
        );
        let num_r = ci.cut_top(22.0).center(22.0, 22.0);
        if is_today {
            ui.out.draw.circle(
                Point::new(num_r.cx(), num_r.cy()),
                11.0,
                Some(pal.accent),
                None,
            );
        }
        ui.out.draw.text(
            num_r,
            day.day().to_string(),
            TextStyle::new(
                12.5,
                FontWeight::Bold,
                if is_today { pal.on_accent } else { pal.text },
            )
            .align(TextAlign::Center)
            .tabular(),
        );
        if show_lunar {
            ui.out.draw.text(
                ci,
                format_lunar_badge(day),
                TextStyle::new(9.0, FontWeight::Regular, pal.muted)
                    .align(TextAlign::Center)
                    .tabular(),
            );
        }
        ui.click_spot(
            widget_id(("cal-wk-hdr", i)),
            cell,
            Action::CalendarSelectDay(day),
            CursorKind::Hand,
            None,
        );
    }
}

fn render_week_all_day_strip(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    area: &mut Rect,
    occs: &[CalOcc<'_>],
    bounds: (NaiveDate, NaiveDate),
    gutter_w: f32,
    col_w: f32,
) {
    let (mon, sun) = bounds;
    let pal = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let all_day: Vec<&CalOcc<'_>> = occs
        .iter()
        .filter(|o| !o.has_time || o.end_day > o.start_day)
        .collect();
    let placed_all = assign_span_lanes(&all_day, 4);
    let lane_cnt = placed_all.iter().map(|(l, _)| l + 1).max().unwrap_or(0);
    if lane_cnt == 0 {
        return;
    }
    let strip_h = count_f32(lane_cnt) * 24.0 + 10.0;
    let strip = area.cut_top(strip_h);
    ui.out.draw.fill_rect(strip, 0.0, pal.well);
    ui.out.draw.line(
        Point::new(strip.x, strip.bottom()),
        Point::new(strip.right(), strip.bottom()),
        1.0,
        pal.hairline,
    );
    ui.out.draw.text(
        Rect::new(strip.x + 4.0, strip.y + 4.0, gutter_w - 8.0, 20.0),
        if is_vi { "Cả ngày" } else { "All-day" },
        TextStyle::new(9.5, FontWeight::Medium, pal.muted).align(TextAlign::Right),
    );
    for (lane, occ) in placed_all {
        let s_idx = (occ.start_day.max(mon) - mon).num_days();
        let e_idx = (occ.end_day.min(sun) - mon).num_days();
        let bx = strip.x + gutter_w + i64_f32(s_idx) * col_w + 3.0;
        let bw = (i64_f32(e_idx - s_idx + 1) * col_w - 6.0).max(20.0);
        let bar = Rect::new(bx, strip.y + 4.0 + count_f32(lane) * 24.0, bw, 20.0);
        let col = task_accent_color(state, occ.task);
        ui.out.draw.fill_rect(bar, 5.0, col.alpha(0.26));
        ui.out.draw.stroke_rect(bar, 5.0, 1.0, col.alpha(0.55));
        ui.out.draw.text(
            bar.inset(6.0, 0.0),
            &occ.task.title,
            TextStyle::new(11.0, FontWeight::Medium, pal.text).strike(occ.task.completed),
        );
        ui.add_spot(HitSpot {
            id: widget_id(("cal-wk-all", occ.id.as_str())),
            rect: bar,
            layer: 0,
            action: Some(Action::SelectTask(occ.id.clone())),
            alt_action: Some(Action::OpenTaskContextMenu(occ.id.clone())),
            hover_action: Some(Action::SetCalendarHover(Some(CalendarHoverState {
                task_id: occ.id.clone(),
                anchor: Point::new(bar.cx(), bar.bottom()),
                is_virtual: occ.is_virtual,
            }))),
            cursor: CursorKind::Hand,
            tooltip: None,
            is_text_input: false,
            drag_source: None,
            drop_target: None,
        });
    }
}

fn render_week_hourly_grid(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    area: Rect,
    days: &[NaiveDate],
    occs: &[CalOcc<'_>],
    gutter_w: f32,
    col_w: f32,
    today: NaiveDate,
) {
    let pal = ui.palette;
    let start_hr: u32 = if state.calendar_quiet_hours_expanded {
        0
    } else {
        6
    };
    let hr_h = 80.0_f32;
    let top_pad = 10.0_f32;
    let total_h = top_pad + u32_f32(24 - start_hr) * hr_h + 24.0;
    let sy = ui.register_scroll(widget_id("cal-wk-hours-scroll"), area, total_h);
    ui.push_clip(area, 0.0);
    let base_y = area.y + top_pad - sy;

    for hr in start_hr..24 {
        let y = base_y + u32_f32(hr - start_hr) * hr_h;
        ui.out.draw.text(
            Rect::new(area.x + 4.0, y - 7.0, gutter_w - 10.0, 16.0),
            format!("{hr:02}:00"),
            TextStyle::new(10.5, FontWeight::Regular, pal.muted)
                .align(TextAlign::Right)
                .tabular(),
        );
        ui.out.draw.line(
            Point::new(area.x + gutter_w, y),
            Point::new(area.right(), y),
            1.0,
            pal.hairline,
        );
    }

    for (di, &day) in days.iter().enumerate() {
        let cx = area.x + gutter_w + count_f32(di) * col_w;
        ui.out.draw.line(
            Point::new(cx, base_y),
            Point::new(cx, base_y + total_h),
            1.0,
            pal.hairline,
        );
        let timed: Vec<&CalOcc<'_>> = occs
            .iter()
            .filter(|o| {
                o.has_time
                    && o.end_day == o.start_day
                    && o.start_day == day
                    && o.start_min >= start_hr * 60
            })
            .collect();
        for (ci, total_c, occ) in assign_timed_columns(&timed) {
            let sub_w = (col_w - 6.0) / count_f32(total_c);
            let bx = cx + 3.0 + count_f32(ci) * sub_w;
            let by = base_y + (u32_f32(occ.start_min - start_hr * 60) / 60.0) * hr_h;
            let bh = ((u32_f32(occ.dur_min) / 60.0) * hr_h).max(26.0);
            let br = Rect::new(bx, by, (sub_w - 2.0).max(24.0), bh);
            render_week_timed_block(ui, state, occ, br);
        }
    }

    if let Some(ti) = days.iter().position(|&d| d == today) {
        let now = Local::now();
        let now_min = now.hour() * 60 + now.minute();
        if now_min >= start_hr * 60 {
            let ny = base_y + (u32_f32(now_min - start_hr * 60) / 60.0) * hr_h;
            let nx = area.x + gutter_w + count_f32(ti) * col_w;
            ui.out
                .draw
                .circle(Point::new(nx + 4.0, ny), 4.0, Some(pal.danger), None);
            ui.out.draw.line(
                Point::new(nx + 4.0, ny),
                Point::new(nx + col_w, ny),
                1.5,
                pal.danger,
            );
        }
    }
    ui.pop_clip();
}

fn render_week_timed_block(ui: &mut Ui<'_, Action>, state: &AppState, occ: &CalOcc<'_>, br: Rect) {
    let pal = ui.palette;
    let col = task_accent_color(state, occ.task);
    let bid = widget_id(("cal-wk-ev", occ.id.as_str()));
    ui.out.draw.fill_rect(
        br,
        7.0,
        col.alpha(if ui.is_hovered(bid) { 0.36 } else { 0.24 }),
    );
    ui.out
        .draw
        .fill_rect(Rect::new(br.x, br.y, 3.0, br.h), 1.5, col);
    let mut bi = br.inset(7.0, 3.0);
    let mut top = bi.cut_top(16.0);
    checkbox_square(
        ui,
        widget_id(("cal-wk-chk", occ.id.as_str())),
        top.cut_left(16.0),
        occ.task.completed,
        col,
        Action::ToggleTaskComplete(occ.id.clone()),
    );
    ui.out.draw.text(
        top.inset(3.0, 0.0),
        &occ.task.title,
        TextStyle::new(11.5, FontWeight::SemiBold, pal.text).strike(occ.task.completed),
    );
    if br.h >= 38.0 {
        let hh = occ.start_min / 60;
        let mm = occ.start_min % 60;
        ui.out.draw.text(
            bi,
            format!("{hh:02}:{mm:02}"),
            TextStyle::new(10.0, FontWeight::Regular, pal.dim).tabular(),
        );
    }
    ui.add_spot(HitSpot {
        id: bid,
        rect: Rect::new(br.x + 22.0, br.y, (br.w - 22.0).max(12.0), br.h),
        layer: 0,
        action: Some(Action::SelectTask(occ.id.clone())),
        alt_action: Some(Action::OpenTaskContextMenu(occ.id.clone())),
        hover_action: Some(Action::SetCalendarHover(Some(CalendarHoverState {
            task_id: occ.id.clone(),
            anchor: Point::new(br.cx(), br.bottom()),
            is_virtual: occ.is_virtual,
        }))),
        cursor: CursorKind::Hand,
        tooltip: None,
        is_text_input: false,
        drag_source: None,
        drop_target: None,
    });
}

// ============================================================================
// Month View (Full-Bleed Monday-first, scrollable 5-6 weeks, spanning bars + rich single-day cards)
// ============================================================================

fn render_month_view(ui: &mut Ui<'_, Action>, state: &AppState, mut area: Rect) {
    let p = ui.palette;
    let ws = strings_for(state.prefs.locale);
    let today = Local::now().date_naive();
    let weeks = build_monday_first_month_weeks(state.calendar_month);
    let range_start = weeks
        .first()
        .and_then(|w| w.first().copied())
        .unwrap_or(today);
    let range_end = weeks
        .last()
        .and_then(|w| w.last().copied())
        .unwrap_or(today);
    let occs = collect_occurrences_in_range(state, range_start, range_end);

    let wd_row = area.cut_top(26.0);
    let col_w = wd_row.w / 7.0;
    let wds = [
        ws.weekday_mon,
        ws.weekday_tue,
        ws.weekday_wed,
        ws.weekday_thu,
        ws.weekday_fri,
        ws.weekday_sat,
        ws.weekday_sun,
    ];
    ui.out.draw.line(
        Point::new(wd_row.x, wd_row.bottom()),
        Point::new(wd_row.right(), wd_row.bottom()),
        1.0,
        p.hairline,
    );
    for (i, wd) in wds.iter().enumerate() {
        ui.out.draw.text(
            Rect::new(wd_row.x + count_f32(i) * col_w, wd_row.y, col_w, wd_row.h),
            *wd,
            TextStyle::new(
                11.0,
                FontWeight::SemiBold,
                if i == 6 { p.danger } else { p.muted },
            )
            .align(TextAlign::Center),
        );
    }

    let row_h = (area.h / count_f32(weeks.len())).max(156.0);
    let total_h = count_f32(weeks.len()) * row_h;
    let sy = ui.register_scroll(widget_id("cal-month-scroll"), area, total_h);
    ui.push_clip(area, 0.0);
    for (wi, week) in weeks.iter().enumerate() {
        let wr = Rect::new(area.x, area.y - sy + count_f32(wi) * row_h, area.w, row_h);
        if wr.bottom() < area.y - 20.0 || wr.y > area.bottom() + 20.0 {
            continue;
        }
        render_month_week_row(ui, state, wi, week, &occs, wr, col_w, today);
    }
    ui.pop_clip();
}

fn floor_slots_usize(avail: f32, slot_h: f32) -> usize {
    if !avail.is_finite() || avail < slot_h {
        return 0;
    }
    let mut slots = 0_usize;
    while count_f32(slots + 1) * slot_h <= avail && slots < 64 {
        slots += 1;
    }
    slots
}

fn render_month_week_row(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    wi: usize,
    week: &[NaiveDate],
    occs: &[CalOcc<'_>],
    wr: Rect,
    col_w: f32,
    today: NaiveDate,
) {
    render_month_week_day_cells(ui, state, wi, week, wr, col_w, today);
    let span_lanes = render_month_week_spanning_bars(ui, state, wi, week, occs, wr, col_w);
    let cards_top = wr.y + 28.0 + count_f32(span_lanes) * 20.0;
    for (di, &day) in week.iter().enumerate() {
        render_month_day_cards(ui, state, (wi, di), day, occs, wr, cards_top, col_w);
    }
}

fn render_month_week_day_cells(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    wi: usize,
    week: &[NaiveDate],
    wr: Rect,
    col_w: f32,
    today: NaiveDate,
) {
    let pal = ui.palette;
    let show_lunar = state.prefs.task_view_prefs.show_lunar_calendar;
    for (di, &day) in week.iter().enumerate() {
        let cell = Rect::new(wr.x + count_f32(di) * col_w, wr.y, col_w, wr.h);
        let cid = widget_id(("cal-m-cell", wi, di));
        let is_today = day == today;
        let is_sel = day == state.selected_date;
        let in_month = day.month() == state.calendar_month.month();
        if is_sel {
            ui.out.draw.fill_rect(cell, 0.0, pal.accent_soft);
        } else if ui.is_hovered(cid) {
            ui.out.draw.fill_rect(cell, 0.0, pal.glow);
        }
        ui.out.draw.line(
            Point::new(cell.x, cell.bottom()),
            Point::new(cell.right(), cell.bottom()),
            1.0,
            pal.hairline,
        );
        ui.out.draw.line(
            Point::new(cell.right(), cell.y),
            Point::new(cell.right(), cell.bottom()),
            1.0,
            pal.hairline,
        );
        let mut hdr = Rect::new(cell.x + 6.0, cell.y + 4.0, col_w - 12.0, 20.0);
        let dr = hdr.cut_left(22.0);
        if is_today {
            ui.out
                .draw
                .circle(Point::new(dr.cx(), dr.cy()), 10.0, Some(pal.accent), None);
        }
        ui.out.draw.text(
            dr,
            day.day().to_string(),
            TextStyle::new(
                11.5,
                if is_today || is_sel {
                    FontWeight::Bold
                } else {
                    FontWeight::Medium
                },
                if is_today {
                    pal.on_accent
                } else if !in_month {
                    pal.muted.alpha(0.45)
                } else if di == 6 {
                    pal.danger
                } else {
                    pal.text
                },
            )
            .align(TextAlign::Center)
            .tabular(),
        );
        if show_lunar {
            let lun = solar_to_lunar(day);
            let special = lun.day == 1 || lun.day == 15;
            ui.out.draw.text(
                hdr,
                format_lunar_badge(day),
                TextStyle::new(
                    9.5,
                    if special {
                        FontWeight::SemiBold
                    } else {
                        FontWeight::Regular
                    },
                    if special && in_month {
                        pal.accent
                    } else {
                        pal.muted
                    },
                )
                .align(TextAlign::Right)
                .tabular(),
            );
        }
        ui.click_spot(
            cid,
            cell,
            Action::CalendarSelectDay(day),
            CursorKind::Hand,
            None,
        );
    }
}

fn render_month_week_spanning_bars(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    wi: usize,
    week: &[NaiveDate],
    occs: &[CalOcc<'_>],
    wr: Rect,
    col_w: f32,
) -> usize {
    let pal = ui.palette;
    let w_start = week[0];
    let w_end = week[6];
    let spanning: Vec<&CalOcc<'_>> = occs
        .iter()
        .filter(|o| o.end_day > o.start_day && o.end_day >= w_start && o.start_day <= w_end)
        .collect();
    let placed_spans = assign_span_lanes(&spanning, 3);
    let span_lanes = placed_spans.iter().map(|(l, _)| l + 1).max().unwrap_or(0);
    for (lane, occ) in placed_spans {
        let s_idx = (occ.start_day.max(w_start) - w_start).num_days();
        let e_idx = (occ.end_day.min(w_end) - w_start).num_days();
        let bx = wr.x + i64_f32(s_idx) * col_w + 3.0;
        let bw = (i64_f32(e_idx - s_idx + 1) * col_w - 6.0).max(20.0);
        let bar = Rect::new(bx, wr.y + 26.0 + count_f32(lane) * 20.0, bw, 18.0);
        let col = task_accent_color(state, occ.task);
        ui.out.draw.fill_rect(bar, 4.0, col.alpha(0.26));
        let pre = if occ.start_day < w_start { "‹ " } else { "" };
        let suf = if occ.end_day > w_end { " ›" } else { "" };
        ui.out.draw.text(
            bar.inset(5.0, 0.0),
            format!("{pre}{}{suf}", occ.task.title),
            TextStyle::new(10.5, FontWeight::Medium, pal.text).strike(occ.task.completed),
        );
        ui.add_spot(HitSpot {
            id: widget_id(("cal-m-span", wi, occ.id.as_str())),
            rect: bar,
            layer: 0,
            action: Some(Action::SelectTask(occ.id.clone())),
            alt_action: Some(Action::OpenTaskContextMenu(occ.id.clone())),
            hover_action: Some(Action::SetCalendarHover(Some(CalendarHoverState {
                task_id: occ.id.clone(),
                anchor: Point::new(bar.cx(), bar.bottom()),
                is_virtual: occ.is_virtual,
            }))),
            cursor: CursorKind::Hand,
            tooltip: None,
            is_text_input: false,
            drag_source: None,
            drop_target: None,
        });
    }
    span_lanes
}

fn render_month_day_cards(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    cell_idx: (usize, usize),
    day: NaiveDate,
    occs: &[CalOcc<'_>],
    wr: Rect,
    cards_top: f32,
    col_w: f32,
) {
    let (wi, di) = cell_idx;
    let pal = ui.palette;
    let day_cards: Vec<&CalOcc<'_>> = occs
        .iter()
        .filter(|o| o.start_day == day && o.end_day == day)
        .collect();
    let avail_h = (wr.bottom() - cards_top - 4.0).max(0.0);
    let max_cards = floor_slots_usize(avail_h, 24.0);
    let cx = wr.x + count_f32(di) * col_w + 4.0;
    let cw = (col_w - 8.0).max(20.0);
    let shown = if day_cards.len() > max_cards && max_cards > 1 {
        max_cards - 1
    } else {
        max_cards.min(day_cards.len())
    };
    for (ci, occ) in day_cards.iter().take(shown).enumerate() {
        let cr = Rect::new(cx, cards_top + count_f32(ci) * 24.0, cw, 22.0);
        let col = task_accent_color(state, occ.task);
        let is_sel = state
            .detail_draft
            .as_ref()
            .is_some_and(|d| d.task_id == occ.task.id);
        ui.out.draw.fill_rect(cr, 5.0, col.alpha(0.18));
        ui.out
            .draw
            .fill_rect(Rect::new(cr.x, cr.y, 2.5, cr.h), 1.5, col);
        if is_sel {
            ui.out.draw.stroke_rect(cr, 5.0, 1.2, pal.accent);
        }
        let mut inner = cr.inset(5.0, 0.0);
        checkbox_square(
            ui,
            widget_id(("cal-m-chk", wi, di, occ.id.as_str())),
            inner.cut_left(16.0),
            occ.task.completed,
            col,
            Action::ToggleTaskComplete(occ.id.clone()),
        );
        let lbl = if occ.has_time {
            format!(
                "{:02}:{:02} {}",
                occ.start_min / 60,
                occ.start_min % 60,
                occ.task.title
            )
        } else {
            occ.task.title.clone()
        };
        ui.out.draw.text(
            inner.inset(3.0, 0.0),
            lbl,
            TextStyle::new(
                10.5,
                FontWeight::Medium,
                if occ.task.completed {
                    pal.muted
                } else {
                    pal.text
                },
            )
            .strike(occ.task.completed),
        );
        ui.add_spot(HitSpot {
            id: widget_id(("cal-m-card", wi, di, occ.id.as_str())),
            rect: Rect::new(cr.x + 20.0, cr.y, (cr.w - 20.0).max(10.0), cr.h),
            layer: 0,
            action: Some(Action::SelectTask(occ.id.clone())),
            alt_action: Some(Action::OpenTaskContextMenu(occ.id.clone())),
            hover_action: Some(Action::SetCalendarHover(Some(CalendarHoverState {
                task_id: occ.id.clone(),
                anchor: Point::new(cr.cx(), cr.bottom()),
                is_virtual: occ.is_virtual,
            }))),
            cursor: CursorKind::Hand,
            tooltip: None,
            is_text_input: false,
            drag_source: None,
            drop_target: None,
        });
    }
    if day_cards.len() > shown {
        let extra = day_cards.len() - shown;
        let er = Rect::new(cx, cards_top + count_f32(shown) * 24.0, cw, 16.0);
        ui.out.draw.text(
            er,
            format!("+{extra}"),
            TextStyle::new(10.0, FontWeight::SemiBold, pal.accent).tabular(),
        );
    }
}

// ============================================================================
// 316px Quick-Pomodoro Hover Preview Popover (1:1 GPUI `calendar.rs`)
// ============================================================================

fn render_calendar_hover_popover(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    hover: &CalendarHoverState,
) {
    let real_id =
        parse_virtual_task_id(&hover.task_id).map_or(hover.task_id.as_str(), |(src, _)| src);
    let Some(task) = state.snapshot.tasks.iter().find(|t| t.id == real_id) else {
        return;
    };
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;

    let logged_m: u32 = state
        .snapshot
        .focus_sessions
        .iter()
        .filter(|s| s.task_id.as_deref() == Some(real_id))
        .map(|s| s.duration_minutes)
        .sum();
    let planned_m: u32 = task
        .duration
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(25);

    ui.set_layer(2);
    let pop = Rect::new(hover.anchor.x - 158.0, hover.anchor.y + 8.0, 316.0, 164.0)
        .clamp_to(ui.viewport, 12.0);
    draw_popover_surface(ui, pop);
    // Keep popover alive while hovering inside it!
    ui.add_spot(HitSpot {
        id: widget_id("cal-hover-keep"),
        rect: pop,
        layer: 2,
        action: None,
        alt_action: None,
        hover_action: Some(Action::KeepCalendarHover),
        cursor: CursorKind::Arrow,
        tooltip: None,
        is_text_input: false,
        drag_source: None,
        drop_target: None,
    });

    let mut inner = pop.inset(14.0, 12.0);
    // Row 1: Checkbox + clickable Title
    let mut r1 = inner.cut_top(26.0);
    checkbox_square(
        ui,
        widget_id("cal-hov-chk"),
        r1.cut_left(22.0),
        task.completed,
        priority_ring_color(&p, task.priority.unwrap_or(Priority::None)),
        Action::ToggleTaskComplete(hover.task_id.clone()),
    );
    ui.out.draw.text(
        r1.inset(6.0, 0.0),
        &task.title,
        TextStyle::new(13.5, FontWeight::SemiBold, p.text).strike(task.completed),
    );
    ui.click_spot(
        widget_id("cal-hov-title"),
        r1,
        Action::SelectTask(hover.task_id.clone()),
        CursorKind::Hand,
        None,
    );
    let _ = inner.cut_top(6.0);

    render_calendar_hover_meta_and_pomo(ui, state, task, real_id, &mut inner, logged_m, planned_m);

    // Row 4: Footer date / subtask / reminder / repeat / tag summary
    let mut badges = Vec::new();
    if let Some((s, e)) = task_date_span(task) {
        if s == e {
            badges.push(state.prefs.date_format.format_short_day_month(s));
        } else {
            badges.push(format!(
                "{} – {}",
                state.prefs.date_format.format_short_day_month(s),
                state.prefs.date_format.format_short_day_month(e)
            ));
        }
    }
    if task.repeat_config.is_some() {
        badges.push(if is_vi { "Lặp lại" } else { "Repeating" }.to_string());
    }
    if let Some(rems) = task.reminders.as_deref()
        && !rems.is_empty()
    {
        badges.push(format!("{} {}", rems.len(), copy.detail_reminder));
    }
    if let Some(ts) = task.tags.as_deref()
        && !ts.is_empty()
    {
        badges.push(format!("{} {}", ts.len(), copy.nav_tags));
    }
    if hover.is_virtual {
        badges.push(
            if is_vi {
                "Bản dự kiến"
            } else {
                "Projected"
            }
            .to_string(),
        );
    }
    ui.out.draw.text(
        inner,
        badges.join(" · "),
        TextStyle::new(11.0, FontWeight::Regular, p.muted).tabular(),
    );
    ui.set_layer(0);
}

fn render_calendar_hover_meta_and_pomo(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    task: &TaskRecord,
    real_id: &str,
    inner: &mut Rect,
    logged_m: u32,
    planned_m: u32,
) {
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;

    let r2 = inner.cut_top(22.0);
    let mut rx = r2.x;
    let prio = task.priority.unwrap_or(Priority::None);
    if prio != Priority::None {
        let pcol = priority_ring_color(&pal, prio);
        let plbl = match prio {
            Priority::Urgent => copy.prio_urgent,
            Priority::High => copy.prio_high,
            Priority::Medium => copy.prio_medium,
            Priority::Low => copy.prio_low,
            Priority::None => copy.prio_none,
        };
        let pw = (ui.measure(plbl, 10.5, FontWeight::SemiBold, false) + 16.0).min(110.0);
        let pr = Rect::new(rx, r2.y, pw, 20.0);
        ui.out.draw.fill_rect(pr, 10.0, pcol.alpha(0.18));
        ui.out.draw.text(
            pr,
            plbl,
            TextStyle::new(10.5, FontWeight::SemiBold, pcol).align(TextAlign::Center),
        );
        rx += pw + 6.0;
    }
    if let Some(pid) = task.project_id.as_deref()
        && let Some(proj) = state.snapshot.projects.iter().find(|pr| pr.id == pid)
    {
        let pw = (ui.measure(&proj.name, 10.5, FontWeight::Medium, false) + 18.0).min(150.0);
        let pr = Rect::new(rx, r2.y, pw, 20.0);
        let pcol = proj
            .color
            .as_deref()
            .and_then(Color::from_hex)
            .map_or(pal.accent, |c| pal.badge_tint(c));
        ui.out.draw.fill_rect(pr, 10.0, pcol.alpha(0.16));
        ui.out.draw.text(
            pr.inset(6.0, 0.0),
            &proj.name,
            TextStyle::new(10.5, FontWeight::Medium, pcol),
        );
    }
    let _ = inner.cut_top(10.0);

    let cap = inner.cut_top(38.0);
    ui.out.draw.fill_rect(cap, 10.0, pal.well);
    ui.out.draw.stroke_rect(cap, 10.0, 1.0, pal.hairline);
    let mut ci = cap.inset(10.0, 4.0);
    let play_r = ci.cut_right(30.0).center(28.0, 28.0);
    ui.out.draw.circle(
        Point::new(play_r.cx(), play_r.cy()),
        14.0,
        Some(pal.success),
        None,
    );
    ui.out.draw.icon(play_r, icons::PLAY, 11.5, Color::WHITE);
    ui.click_spot(
        widget_id("cal-hov-pomo"),
        play_r,
        Action::PomodoroStartForTask(real_id.to_string()),
        CursorKind::Hand,
        Some(copy.pomo_start_on_task.to_string()),
    );
    ui.out
        .draw
        .icon(ci.cut_left(18.0), icons::TARGET, 13.0, pal.accent);
    let _ = ci.cut_left(6.0);
    ui.out.draw.text(
        ci,
        if is_vi {
            format!("Tập trung: {logged_m}m / {planned_m}m")
        } else {
            format!("Focus: {logged_m}m / {planned_m}m")
        },
        TextStyle::new(12.0, FontWeight::Medium, pal.text).tabular(),
    );
    let _ = inner.cut_top(8.0);
}
