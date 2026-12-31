//! Additional customizable Desktop Widget layouts & surface styles matching Mobile Widget Gallery:
//! `Compact`, `TodaySchedule`, `NextTask`, `MonthSplit`, `MonthGrid`, and `CompletedChart`,
//! plus `Ruled`, `PaperGrid`, and `ColorBands` surface/row styling.

use crate::actions::WidgetAction;
use crate::delegate::WidgetApp;
use crate::views::{parse_hex_color, priority_color};
use chrono::{Datelike, Days, Local, NaiveDate};
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_d2d::widgets::{ButtonTone, badge_chip, checkbox_square, icon_button, pill_button};
use notoplus_domain::filters::{ProjectedTaskRow, active_projects, filter_tasks_for_view};
use notoplus_domain::i18n::strings_for;
use notoplus_domain::lunar::format_lunar_badge;
use notoplus_domain::models::{LocaleMode, WidgetCardStyle};
use notoplus_domain::recurrence::local_ms_to_naive_date;
use notoplus_domain::tasks_analytics::build_month_grid;
use std::collections::BTreeMap;

/// Draws subtle Layer-0 texture overlays (`PaperGrid` / `Ruled` margin line) on the widget canvas.
pub(crate) fn render_card_style_overlay(
    ui: &mut Ui<'_, WidgetAction>,
    vp: Rect,
    style: WidgetCardStyle,
) {
    let p = ui.palette;
    match style {
        WidgetCardStyle::PaperGrid => {
            let line_col = if p.is_dark {
                Color::WHITE.alpha(0.045)
            } else {
                Color::BLACK.alpha(0.05)
            };
            let step = 18.0;
            let mut x = vp.x + step;
            while x < vp.right() {
                ui.out.draw.line(
                    Point::new(x, vp.y + 6.0),
                    Point::new(x, vp.bottom() - 6.0),
                    1.0,
                    line_col,
                );
                x += step;
            }
            let mut y = vp.y + step;
            while y < vp.bottom() {
                ui.out.draw.line(
                    Point::new(vp.x + 6.0, y),
                    Point::new(vp.right() - 6.0, y),
                    1.0,
                    line_col,
                );
                y += step;
            }
        }
        WidgetCardStyle::Ruled => {
            let margin_col = p.accent.alpha(if p.is_dark { 0.24 } else { 0.28 });
            ui.out.draw.line(
                Point::new(vp.x + 14.0, vp.y + 52.0),
                Point::new(vp.x + 14.0, vp.bottom() - 12.0),
                1.2,
                margin_col,
            );
        }
        WidgetCardStyle::Default | WidgetCardStyle::ColorBands => {}
    }
}

/// Decorates an individual task row according to the chosen `WidgetCardStyle`.
pub(crate) fn draw_row_card_style(
    ui: &mut Ui<'_, WidgetAction>,
    card: Rect,
    row: &ProjectedTaskRow,
    style: WidgetCardStyle,
    hovered: bool,
) {
    let p = ui.palette;
    match style {
        WidgetCardStyle::ColorBands => {
            let proj_col = (!row.project_color.is_empty()).then_some(row.project_color.as_str());
            let tint = parse_hex_color(proj_col, priority_color(row.priority, &p));
            let base_alpha = if hovered {
                0.24
            } else if p.is_dark {
                0.16
            } else {
                0.14
            };
            ui.out.draw.fill_rect(card, 9.0, tint.alpha(base_alpha));
            ui.out.draw.fill_rect(
                Rect::new(card.x, card.y + 4.0, 3.0, (card.h - 8.0).max(8.0)),
                1.5,
                tint.alpha(0.85),
            );
        }
        WidgetCardStyle::Ruled => {
            if hovered {
                ui.out.draw.fill_rect(card, 6.0, p.glow);
            }
            ui.out.draw.line(
                Point::new(card.x + 6.0, card.bottom()),
                Point::new(card.right() - 4.0, card.bottom()),
                1.0,
                p.hairline,
            );
        }
        WidgetCardStyle::Default | WidgetCardStyle::PaperGrid => {
            if hovered {
                ui.out.draw.fill_rect(card, 9.0, p.glow);
            }
        }
    }
}

fn filtered_active_and_done(
    app: &WidgetApp,
    date: NaiveDate,
) -> (Vec<ProjectedTaskRow>, Vec<ProjectedTaskRow>) {
    let strings = strings_for(app.state.config.locale);
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let view = filter_tasks_for_view(
        &app.state.snapshot,
        app.state.config.view_mode,
        date,
        app.state.config.selected_project_id.as_deref(),
        app.state.config.hide_completed,
        today,
        now_ms,
        strings,
    );
    (view.active, view.completed)
}

fn weekday_label_vi_en(date: NaiveDate, locale: LocaleMode) -> &'static str {
    let strings = strings_for(locale);
    match date.weekday() {
        chrono::Weekday::Mon => strings.weekday_mon,
        chrono::Weekday::Tue => strings.weekday_tue,
        chrono::Weekday::Wed => strings.weekday_wed,
        chrono::Weekday::Thu => strings.weekday_thu,
        chrono::Weekday::Fri => strings.weekday_fri,
        chrono::Weekday::Sat => strings.weekday_sat,
        chrono::Weekday::Sun => strings.weekday_sun,
    }
}

fn month_heading(date: NaiveDate, locale: LocaleMode) -> String {
    match locale {
        LocaleMode::Vi => format!("Tháng {}, {}", date.month(), date.year()),
        LocaleMode::En => date.format("%B %Y").to_string(),
    }
}

fn render_empty_hint(ui: &mut Ui<'_, WidgetAction>, area: Rect, locale: LocaleMode) {
    let strings = strings_for(locale);
    let p = ui.palette;
    ui.out.draw.text(
        Rect::new(
            area.x + 8.0,
            area.cy() - 12.0,
            (area.w - 16.0).max(40.0),
            22.0,
        ),
        strings.no_tasks_title,
        TextStyle::new(12.5, FontWeight::Medium, p.muted).align(TextAlign::Center),
    );
}

/// 1. `Compact` ("Gọn"): Ultra-dense 1-line task list with quick check + time.
pub(crate) fn render_compact_layout(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, area: Rect) {
    let p = ui.palette;
    let (active, _) = filtered_active_and_done(app, app.state.selected_date);
    if active.is_empty() {
        render_empty_hint(ui, area, app.state.config.locale);
        return;
    }
    let row_h = 32.0;
    let total_h = f32::from(u16::try_from(active.len()).unwrap_or(0)) * row_h + 52.0;
    let scroll_y = ui.register_scroll(widget_id("w-compact-scroll"), area, total_h);
    ui.push_clip(area, 0.0);
    let mut y = area.y - scroll_y;
    let card_style = app.state.config.card_style;

    for (idx, row) in active.iter().enumerate() {
        let r = Rect::new(area.x, y, area.w, row_h);
        if r.bottom() >= area.y - row_h && r.y <= area.bottom() + row_h {
            let card = r.inset(0.0, 1.5);
            let rid = widget_id(("w-compact-row", idx, &row.id));
            draw_row_card_style(ui, card, row, card_style, ui.is_hovered(rid));
            let mut inner = card.inset(6.0, 0.0);
            let chk_r = inner.cut_left(22.0).center(20.0, 20.0);
            let ring_col = if row.is_overdue() && !row.completed {
                p.danger
            } else {
                priority_color(row.priority, &p)
            };
            checkbox_square(
                ui,
                widget_id(("w-compact-chk", idx, &row.id)),
                chk_r,
                row.completed,
                ring_col,
                WidgetAction::ToggleTask(row.source_task_id.clone()),
            );
            let _ = inner.cut_left(6.0);
            if !row.time_label.is_empty() {
                let tw =
                    (ui.measure(&row.time_label, 11.0, FontWeight::Medium, true) + 6.0).min(54.0);
                let tr = inner.cut_right(tw);
                let tc = if row.is_overdue() && !row.completed {
                    p.danger
                } else {
                    p.dim
                };
                ui.out.draw.text(
                    tr,
                    &row.time_label,
                    TextStyle::new(11.0, FontWeight::Medium, tc)
                        .align(TextAlign::Right)
                        .tabular(),
                );
                let _ = inner.cut_right(4.0);
            }
            ui.out.draw.text(
                inner,
                &row.title,
                TextStyle::new(12.5, FontWeight::Medium, p.text),
            );
            ui.click_spot(
                rid,
                inner,
                WidgetAction::OpenDetail(row.source_task_id.clone()),
                CursorKind::Hand,
                None,
            );
        }
        y += row_h;
    }
    ui.pop_clip();
}

/// 2. `TodaySchedule` ("Lịch trình hôm nay"): 2-column split (big date card on left + checklist on right).
pub(crate) fn render_today_schedule_layout(
    ui: &mut Ui<'_, WidgetAction>,
    app: &WidgetApp,
    mut area: Rect,
) {
    let p = ui.palette;
    let date = app.state.selected_date;
    let locale = app.state.config.locale;
    let is_vi = locale == LocaleMode::Vi;
    let (active, completed) = filtered_active_and_done(app, date);

    let left_w = (area.w * 0.34).clamp(92.0, 126.0);
    let left = area.cut_left(left_w);
    let _ = area.cut_left(8.0);

    // Left hero date column
    ui.out
        .draw
        .fill_rect(left.inset(0.0, 2.0), 12.0, p.card.alpha(0.72));
    ui.out
        .draw
        .stroke_rect(left.inset(0.0, 2.0), 12.0, 1.0, p.hairline);
    let mut lc = left.inset(8.0, 10.0);
    ui.out.draw.text(
        lc.cut_top(16.0),
        if is_vi { "Hôm nay" } else { "Today" },
        TextStyle::new(11.0, FontWeight::SemiBold, p.accent).align(TextAlign::Center),
    );
    ui.out.draw.text(
        lc.cut_top(42.0),
        format!("{:02}", date.day()),
        TextStyle::new(34.0, FontWeight::Bold, p.text)
            .align(TextAlign::Center)
            .tabular(),
    );
    let wd_month = if is_vi {
        format!(
            "{}, Thg {}",
            weekday_label_vi_en(date, locale),
            date.month()
        )
    } else {
        format!(
            "{}, {}",
            weekday_label_vi_en(date, locale),
            date.format("%b")
        )
    };
    ui.out.draw.text(
        lc.cut_top(16.0),
        &wd_month,
        TextStyle::new(11.0, FontWeight::Medium, p.muted).align(TextAlign::Center),
    );
    if app.state.config.show_lunar {
        let lunar = format_lunar_badge(date);
        ui.out.draw.text(
            lc.cut_top(15.0),
            format!("ÂL {lunar}"),
            TextStyle::new(10.0, FontWeight::Medium, p.accent).align(TextAlign::Center),
        );
    }
    let _ = lc.cut_top(6.0);
    let stat_txt = if is_vi {
        format!("{} việc · {} xong", active.len(), completed.len())
    } else {
        format!("{} left · {} done", active.len(), completed.len())
    };
    ui.out.draw.text(
        lc.cut_top(16.0),
        &stat_txt,
        TextStyle::new(10.0, FontWeight::Medium, p.dim)
            .align(TextAlign::Center)
            .tabular(),
    );

    let add_r = lc.cut_bottom(34.0).center(34.0, 34.0);
    ui.out.draw.circle(
        Point::new(add_r.cx(), add_r.cy()),
        16.0,
        Some(p.accent),
        None,
    );
    ui.out.draw.icon(add_r, icons::ADD, 14.0, p.on_accent);
    ui.click_spot(
        widget_id("w-sched-add"),
        add_r,
        WidgetAction::QaToggleOpen,
        CursorKind::Hand,
        Some(strings_for(locale).add_btn.to_string()),
    );

    // Right checklist column
    render_compact_layout(ui, app, area);
}

/// 3. `NextTask` ("Việc tiếp theo"): Focused single upcoming task card with `<` `>` nav & quick complete.
pub(crate) fn render_next_task_layout(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, area: Rect) {
    let p = ui.palette;
    let locale = app.state.config.locale;
    let is_vi = locale == LocaleMode::Vi;
    let (active, _) = filtered_active_and_done(app, app.state.selected_date);

    let card = area.inset(4.0, 8.0);
    ui.out.draw.fill_rect(card, 14.0, p.card.alpha(0.78));
    ui.out.draw.stroke_rect(card, 14.0, 1.0, p.hairline);
    let mut inner = card.inset(14.0, 12.0);

    let mut top = inner.cut_top(26.0);
    let count_lbl = if active.is_empty() {
        "0 / 0".to_string()
    } else {
        let idx = app.state.next_task_index % active.len();
        format!("{} / {}", idx + 1, active.len())
    };
    ui.out.draw.text(
        top.cut_right(48.0),
        &count_lbl,
        TextStyle::new(11.0, FontWeight::SemiBold, p.dim)
            .align(TextAlign::Right)
            .tabular(),
    );
    ui.out.draw.text(
        top,
        if is_vi {
            "Việc tiếp theo"
        } else {
            "Up Next"
        },
        TextStyle::new(12.0, FontWeight::SemiBold, p.accent),
    );

    let Some(task) =
        (!active.is_empty()).then(|| &active[app.state.next_task_index % active.len()])
    else {
        render_empty_hint(ui, inner, locale);
        return;
    };

    let foot = inner.cut_bottom(38.0);
    let _ = inner.cut_bottom(8.0);

    // Middle navigation + task hero
    let mut mid = inner;
    let prev_r = mid.cut_left(28.0).center(26.0, 26.0);
    let next_r = mid.cut_right(28.0).center(26.0, 26.0);
    icon_button(
        ui,
        widget_id("w-next-prev"),
        prev_r,
        icons::CHEVRON_LEFT,
        12.0,
        false,
        if is_vi {
            "Việc trước"
        } else {
            "Previous task"
        },
        WidgetAction::StepNextTask(-1),
    );
    icon_button(
        ui,
        widget_id("w-next-next"),
        next_r,
        icons::CHEVRON_RIGHT,
        12.0,
        false,
        if is_vi {
            "Việc kế tiếp"
        } else {
            "Next task"
        },
        WidgetAction::StepNextTask(1),
    );

    let center = mid.inset(6.0, 4.0);
    let title_r = Rect::new(center.x, center.cy() - 28.0, center.w, 28.0);
    ui.out.draw.text(
        title_r,
        &task.title,
        TextStyle::new(16.0, FontWeight::Bold, p.text).align(TextAlign::Center),
    );
    let mut sub_parts = Vec::new();
    if !task.time_label.is_empty() {
        sub_parts.push(task.time_label.clone());
    }
    if !task.project_name.is_empty() {
        sub_parts.push(task.project_name.clone());
    }
    let sub = if sub_parts.is_empty() {
        strings_for(locale).today.to_string()
    } else {
        sub_parts.join(" · ")
    };
    ui.out.draw.text(
        Rect::new(center.x, center.cy() + 4.0, center.w, 20.0),
        &sub,
        TextStyle::new(12.0, FontWeight::Medium, p.muted).align(TextAlign::Center),
    );

    // Bottom actions: Detail / Complete
    let gap = 8.0;
    let half_w = ((foot.w - gap) * 0.5).max(80.0);
    let left_btn = Rect::new(foot.x, foot.y + 3.0, half_w, 32.0);
    let right_btn = Rect::new(foot.x + half_w + gap, foot.y + 3.0, half_w, 32.0);
    pill_button(
        ui,
        widget_id("w-next-open"),
        left_btn,
        Some(icons::CLOCK),
        if is_vi { "Chi tiết" } else { "Details" },
        ButtonTone::Secondary,
        WidgetAction::OpenDetail(task.source_task_id.clone()),
    );
    pill_button(
        ui,
        widget_id("w-next-done"),
        right_btn,
        Some(icons::CHECK),
        if is_vi { "Hoàn thành" } else { "Complete" },
        ButtonTone::Primary,
        WidgetAction::ToggleTask(task.source_task_id.clone()),
    );
}

/// 4. `MonthSplit` ("Lịch tháng + Việc"): Compact month calendar + selected day tasks.
pub(crate) fn render_month_split_layout(
    ui: &mut Ui<'_, WidgetAction>,
    app: &WidgetApp,
    mut area: Rect,
) {
    let side_by_side = area.w >= 390.0;
    if side_by_side {
        let cal_w = (area.w * 0.50).clamp(180.0, 236.0);
        let cal_r = area.cut_left(cal_w);
        let _ = area.cut_left(8.0);
        render_compact_month_calendar(ui, app, cal_r);
        render_compact_layout(ui, app, area);
    } else {
        let cal_h = (area.h * 0.48).clamp(180.0, 230.0);
        let cal_r = area.cut_top(cal_h);
        let _ = area.cut_top(6.0);
        render_compact_month_calendar(ui, app, cal_r);
        render_compact_layout(ui, app, area);
    }
}

fn render_compact_month_calendar(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, mut r: Rect) {
    let p = ui.palette;
    let locale = app.state.config.locale;
    let strings = strings_for(locale);
    let today = Local::now().date_naive();

    let mut hdr = r.cut_top(26.0);
    icon_button(
        ui,
        widget_id("w-ms-prev"),
        hdr.cut_left(24.0),
        icons::CHEVRON_LEFT,
        10.5,
        false,
        "<",
        WidgetAction::ShiftMonth(-1),
    );
    icon_button(
        ui,
        widget_id("w-ms-next"),
        hdr.cut_right(24.0),
        icons::CHEVRON_RIGHT,
        10.5,
        false,
        ">",
        WidgetAction::ShiftMonth(1),
    );
    ui.out.draw.text(
        hdr,
        month_heading(app.state.selected_date, locale),
        TextStyle::new(12.0, FontWeight::SemiBold, p.text).align(TextAlign::Center),
    );

    let dow_r = r.cut_top(16.0);
    let col_w = (r.w / 7.0).max(18.0);
    let dows = [
        strings.weekday_mon,
        strings.weekday_tue,
        strings.weekday_wed,
        strings.weekday_thu,
        strings.weekday_fri,
        strings.weekday_sat,
        strings.weekday_sun,
    ];
    for (i, label) in dows.iter().enumerate() {
        let x = dow_r.x + f32::from(u16::try_from(i).unwrap_or(0)) * col_w;
        ui.out.draw.text(
            Rect::new(x, dow_r.y, col_w, 16.0),
            *label,
            TextStyle::new(9.5, FontWeight::Medium, p.dim).align(TextAlign::Center),
        );
    }

    let cells = build_month_grid(
        &app.state.snapshot,
        app.state.selected_date,
        app.state.selected_date,
        today,
        strings,
    );
    let row_h = (r.h / 6.0).clamp(22.0, 34.0);
    let sel_month = app.state.selected_date.month();
    for (idx, cell) in cells.iter().take(42).enumerate() {
        let col = f32::from(u16::try_from(idx % 7).unwrap_or(0));
        let row_i = f32::from(u16::try_from(idx / 7).unwrap_or(0));
        let cr = Rect::new(r.x + col * col_w, r.y + row_i * row_h, col_w, row_h).inset(1.0, 1.0);
        let cid = widget_id(("w-ms-day", idx));
        let in_month = cell.date.month() == sel_month;
        if cell.is_selected {
            ui.out.draw.fill_rect(cr, 7.0, p.accent);
        } else if cell.is_today {
            ui.out.draw.fill_rect(cr, 7.0, p.accent_soft);
            ui.out.draw.stroke_rect(cr, 7.0, 1.0, p.accent);
        } else if ui.is_hovered(cid) {
            ui.out.draw.fill_rect(cr, 7.0, p.glow);
        }
        let fg = if cell.is_selected {
            p.on_accent
        } else if cell.is_today {
            p.accent
        } else if in_month {
            p.text
        } else {
            p.dim.alpha(0.55)
        };
        ui.out.draw.text(
            Rect::new(cr.x, cr.y + 1.0, cr.w, (cr.h - 6.0).max(12.0)),
            cell.solar_day.to_string(),
            TextStyle::new(11.0, FontWeight::SemiBold, fg)
                .align(TextAlign::Center)
                .tabular(),
        );
        if cell.has_tasks {
            ui.out.draw.circle(
                Point::new(cr.cx(), cr.bottom() - 3.5),
                1.8,
                Some(if cell.is_selected {
                    p.on_accent
                } else {
                    p.accent
                }),
                None,
            );
        }
        ui.click_spot(
            cid,
            cr,
            WidgetAction::SelectDate(cell.date),
            CursorKind::Hand,
            None,
        );
    }
}

fn index_tasks_by_date<'a>(
    app: &'a WidgetApp,
    p: &notoplus_d2d::color::GlassPalette,
) -> BTreeMap<NaiveDate, Vec<(&'a str, Color, bool)>> {
    let proj_colors: BTreeMap<&str, Color> = app
        .state
        .snapshot
        .projects
        .iter()
        .filter(|pr| pr.status.as_deref() != Some("archived"))
        .map(|pr| {
            (
                pr.id.as_str(),
                parse_hex_color(pr.color.as_deref(), p.accent),
            )
        })
        .collect();
    let mut by_date: BTreeMap<NaiveDate, Vec<(&'a str, Color, bool)>> = BTreeMap::new();
    for t in &app.state.snapshot.tasks {
        if t.deleted_at.is_some() || (app.state.config.hide_completed && t.completed) {
            continue;
        }
        if let Some(ms) = t.scheduled_date.or(t.due_date) {
            let d = local_ms_to_naive_date(ms);
            let col = t
                .project_id
                .as_deref()
                .and_then(|pid| proj_colors.get(pid).copied())
                .unwrap_or_else(|| priority_color(t.priority.unwrap_or_default(), p));
            by_date
                .entry(d)
                .or_default()
                .push((t.title.as_str(), col, t.completed));
        }
    }
    by_date
}

fn render_month_header_and_dow(
    ui: &mut Ui<'_, WidgetAction>,
    date: NaiveDate,
    locale: LocaleMode,
    area: &mut Rect,
    prefix: &str,
) -> f32 {
    let p = ui.palette;
    let strings = strings_for(locale);
    let mut hdr = area.cut_top(28.0);
    icon_button(
        ui,
        widget_id((prefix, "prev")),
        hdr.cut_left(26.0),
        icons::CHEVRON_LEFT,
        11.0,
        false,
        "<",
        WidgetAction::ShiftMonth(-1),
    );
    icon_button(
        ui,
        widget_id((prefix, "next")),
        hdr.cut_right(26.0),
        icons::CHEVRON_RIGHT,
        11.0,
        false,
        ">",
        WidgetAction::ShiftMonth(1),
    );
    ui.out.draw.text(
        hdr,
        month_heading(date, locale),
        TextStyle::new(13.0, FontWeight::SemiBold, p.text).align(TextAlign::Center),
    );
    let dow_r = area.cut_top(18.0);
    let col_w = (area.w / 7.0).max(28.0);
    for (i, label) in [
        strings.weekday_mon,
        strings.weekday_tue,
        strings.weekday_wed,
        strings.weekday_thu,
        strings.weekday_fri,
        strings.weekday_sat,
        strings.weekday_sun,
    ]
    .iter()
    .enumerate()
    {
        let x = dow_r.x + f32::from(u16::try_from(i).unwrap_or(0)) * col_w;
        ui.out.draw.text(
            Rect::new(x, dow_r.y, col_w, 18.0),
            *label,
            TextStyle::new(10.0, FontWeight::SemiBold, p.muted).align(TextAlign::Center),
        );
    }
    col_w
}

/// 5. `MonthGrid` ("Tổng quan tháng"): Full 6×7 calendar showing colored task title chips inside cells.
pub(crate) fn render_month_grid_layout(
    ui: &mut Ui<'_, WidgetAction>,
    app: &WidgetApp,
    mut area: Rect,
) {
    let p = ui.palette;
    let locale = app.state.config.locale;
    let strings = strings_for(locale);
    let today = Local::now().date_naive();
    let col_w = render_month_header_and_dow(ui, app.state.selected_date, locale, &mut area, "w-mg");
    let by_date = index_tasks_by_date(app, &p);

    let cells = build_month_grid(
        &app.state.snapshot,
        app.state.selected_date,
        app.state.selected_date,
        today,
        strings,
    );
    let row_h = ((area.h - 4.0) / 6.0).max(40.0);
    let sel_month = app.state.selected_date.month();
    for (idx, cell) in cells.iter().take(42).enumerate() {
        let col = f32::from(u16::try_from(idx % 7).unwrap_or(0));
        let row_i = f32::from(u16::try_from(idx / 7).unwrap_or(0));
        let cr = Rect::new(area.x + col * col_w, area.y + row_i * row_h, col_w, row_h);
        let cid = widget_id(("w-mg-cell", idx));
        ui.out
            .draw
            .stroke_rect(cr, 0.0, 0.6, p.hairline.alpha(0.65));
        if cell.is_selected {
            ui.out
                .draw
                .fill_rect(cr.inset(1.0, 1.0), 6.0, p.accent_soft);
        } else if ui.is_hovered(cid) {
            ui.out.draw.fill_rect(cr.inset(1.0, 1.0), 6.0, p.glow);
        }
        let in_month = cell.date.month() == sel_month;
        let num_fg = if cell.is_today {
            p.accent
        } else if in_month {
            p.text
        } else {
            p.dim.alpha(0.5)
        };
        ui.out.draw.text(
            Rect::new(cr.x + 3.0, cr.y + 2.0, 22.0, 13.0),
            cell.solar_day.to_string(),
            TextStyle::new(10.5, FontWeight::SemiBold, num_fg).tabular(),
        );
        if app.state.config.show_lunar && cr.w >= 46.0 {
            ui.out.draw.text(
                Rect::new(cr.right() - 28.0, cr.y + 2.5, 25.0, 12.0),
                &cell.lunar_label,
                TextStyle::new(8.5, FontWeight::Regular, p.dim).align(TextAlign::Right),
            );
        }
        if let Some(items) = by_date.get(&cell.date) {
            let max_chips = if row_h >= 64.0 {
                3
            } else if row_h >= 48.0 {
                2
            } else {
                1
            };
            let mut cy = cr.y + 16.0;
            for (title, chip_col, done) in items.iter().take(max_chips) {
                let chip_r = Rect::new(cr.x + 2.0, cy, (cr.w - 4.0).max(12.0), 13.0);
                ui.out
                    .draw
                    .fill_rect(chip_r, 3.5, chip_col.alpha(if *done { 0.14 } else { 0.28 }));
                ui.out.draw.text(
                    chip_r.inset(3.0, 0.0),
                    *title,
                    TextStyle::new(9.0, FontWeight::Medium, if *done { p.dim } else { p.text }),
                );
                cy += 14.5;
            }
        }
        ui.click_spot(
            cid,
            cr,
            WidgetAction::SelectDate(cell.date),
            CursorKind::Hand,
            None,
        );
    }
}

type ProjectCountMap = BTreeMap<String, (String, Color, u32)>;

fn render_completed_legend(ui: &mut Ui<'_, WidgetAction>, lr: Rect, proj_counts: ProjectCountMap) {
    let p = ui.palette;
    let mut sorted: Vec<(String, Color, u32)> = proj_counts.into_values().collect();
    sorted.sort_by_key(|a| std::cmp::Reverse(a.2));
    let mut ly = lr.y;
    for (name, col, cnt) in sorted.into_iter().take(4) {
        let mut row_r = Rect::new(lr.x + 4.0, ly, lr.w - 8.0, 18.0);
        let dot_r = row_r.cut_left(14.0);
        ui.out
            .draw
            .circle(Point::new(dot_r.cx(), dot_r.cy()), 4.0, Some(col), None);
        ui.out.draw.text(
            row_r.cut_right(32.0),
            cnt.to_string(),
            TextStyle::new(11.0, FontWeight::SemiBold, p.muted)
                .align(TextAlign::Right)
                .tabular(),
        );
        ui.out.draw.text(
            row_r,
            &name,
            TextStyle::new(11.5, FontWeight::Medium, p.text),
        );
        ly += 19.0;
    }
}

fn collect_completed_7d(
    app: &WidgetApp,
    days: &[NaiveDate],
    accent: Color,
    is_vi: bool,
) -> (Vec<u32>, ProjectCountMap) {
    let mut day_counts = vec![0_u32; days.len()];
    let mut proj_counts: BTreeMap<String, (String, Color, u32)> = BTreeMap::new();
    let projects = active_projects(&app.state.snapshot);
    for t in &app.state.snapshot.tasks {
        if t.deleted_at.is_some() || !t.completed {
            continue;
        }
        let stamp_ms = t
            .completed_at
            .or_else(|| (t.updated_at > 0).then_some(t.updated_at))
            .or(t.scheduled_date)
            .or(t.due_date);
        let Some(ms) = stamp_ms else { continue };
        let d = local_ms_to_naive_date(ms);
        if let Some(pos) = days.iter().position(|x| *x == d) {
            day_counts[pos] += 1;
            let key = t.project_id.clone().unwrap_or_default();
            let entry = proj_counts.entry(key.clone()).or_insert_with(|| {
                if let Some(pr) = projects.iter().find(|pr| pr.id == key) {
                    (
                        pr.name.clone(),
                        parse_hex_color(pr.color.as_deref(), accent),
                        0,
                    )
                } else {
                    (
                        if is_vi {
                            "Không danh mục"
                        } else {
                            "No project"
                        }
                        .to_string(),
                        accent,
                        0,
                    )
                }
            });
            entry.2 += 1;
        }
    }
    (day_counts, proj_counts)
}

/// 6. `CompletedChart` ("Tiến độ 7 ngày"): 7-day completed bar chart + project breakdown legend.
pub(crate) fn render_completed_chart_layout(
    ui: &mut Ui<'_, WidgetAction>,
    app: &WidgetApp,
    mut area: Rect,
) {
    let p = ui.palette;
    let locale = app.state.config.locale;
    let is_vi = locale == LocaleMode::Vi;
    let today = Local::now().date_naive();

    let days: Vec<NaiveDate> = (0_u64..7)
        .rev()
        .filter_map(|offset| today.checked_sub_days(Days::new(offset)))
        .collect();
    let (day_counts, proj_counts) = collect_completed_7d(app, &days, p.accent, is_vi);

    let total_7d: u32 = day_counts.iter().sum();
    let max_day = day_counts.iter().copied().max().unwrap_or(1).max(1);

    let mut head = area.cut_top(28.0);
    badge_chip(
        ui,
        head.cut_right(76.0).center(74.0, 22.0),
        &format!("{total_7d} {}", if is_vi { "xong" } else { "done" }),
        p.accent,
    );
    ui.out.draw.text(
        head,
        if is_vi {
            "Công việc đã hoàn thành (7 ngày)"
        } else {
            "Completed Tasks (7 Days)"
        },
        TextStyle::new(12.5, FontWeight::SemiBold, p.text),
    );
    let _ = area.cut_top(8.0);

    let legend_h = if proj_counts.is_empty() { 0.0 } else { 78.0 };
    let legend_r = if legend_h > 0.0 && area.h > 170.0 {
        let lr = area.cut_bottom(legend_h);
        let _ = area.cut_bottom(8.0);
        Some(lr)
    } else {
        None
    };

    // Bar chart surface
    ui.out.draw.fill_rect(area, 12.0, p.card.alpha(0.68));
    ui.out.draw.stroke_rect(area, 12.0, 1.0, p.hairline);
    let chart = area.inset(12.0, 10.0);
    let col_w = (chart.w / 7.0).max(20.0);
    let bars_h = (chart.h - 32.0).max(32.0);
    for (idx, d) in days.iter().enumerate() {
        let cnt = day_counts[idx];
        let x = chart.x + f32::from(u16::try_from(idx).unwrap_or(0)) * col_w;
        let bar_w = (col_w * 0.46).clamp(10.0, 22.0);
        let bar_x = x + (col_w - bar_w) * 0.5;
        let ratio = f32::from(u16::try_from(cnt).unwrap_or(0))
            / f32::from(u16::try_from(max_day).unwrap_or(1));
        let h = (bars_h * ratio).max(if cnt > 0 { 8.0 } else { 4.0 });
        let bar_y = chart.y + 14.0 + (bars_h - h);
        let bar_col = if cnt == 0 {
            p.track
        } else if *d == today {
            p.accent
        } else {
            p.accent.alpha(0.65)
        };
        ui.out
            .draw
            .fill_rect(Rect::new(bar_x, bar_y, bar_w, h), 5.0, bar_col);
        if cnt > 0 {
            ui.out.draw.text(
                Rect::new(x, bar_y - 14.0, col_w, 13.0),
                cnt.to_string(),
                TextStyle::new(9.5, FontWeight::SemiBold, p.muted)
                    .align(TextAlign::Center)
                    .tabular(),
            );
        }
        ui.out.draw.text(
            Rect::new(x, chart.bottom() - 16.0, col_w, 15.0),
            format!("{}", d.day()),
            TextStyle::new(
                10.0,
                if *d == today {
                    FontWeight::Bold
                } else {
                    FontWeight::Medium
                },
                if *d == today { p.accent } else { p.dim },
            )
            .align(TextAlign::Center)
            .tabular(),
        );
    }

    if let Some(lr) = legend_r {
        render_completed_legend(ui, lr, proj_counts);
    }
}
