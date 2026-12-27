//! Full 340px Custom Repeat Builder Popover matching GPUI `views/tasks/detail_panel.rs` 1:1:
//! From/End date or occurrences, Every N Unit (Day/Week/Month/Year), Skip Weekends,
//! Solar/Lunar calendar toggle, Weekly 7-day pills, Monthly Each (1–31) & On-the position rows,
//! Yearly Each & On-the position rows, Missing-day strategy, live summary preview, Cancel/Save.

use crate::actions::Action;
use crate::picker_mutators::repeat_config_from_custom_draft;
use crate::state::{AppState, InputTarget};
use crate::views::count_f32;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, draw_popover_surface, icon_button, pill_button, switch_control, text_input_box,
};
use notoplus_domain::models::{LocaleMode, RepeatUnit};
use notoplus_domain::recurrence::format_repeat_summary;

pub(crate) fn render_repeat_custom_builder(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    anchor: Rect,
    viewport: Rect,
) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let rc = &state.detail_picker.repeat_custom;

    let pop_h = (viewport.h - 40.0).clamp(320.0, 490.0);
    let pop =
        Rect::new(anchor.x - 56.0, anchor.y - pop_h - 8.0, 376.0, pop_h).clamp_to(viewport, 12.0);
    draw_popover_surface(ui, pop);
    let mut inner = pop.inset(12.0, 10.0);

    // Header
    let mut hdr = inner.cut_top(28.0);
    icon_button(
        ui,
        widget_id("rc-back"),
        hdr.cut_right(26.0),
        icons::CLOSE,
        11.0,
        false,
        if is_vi { "Đóng" } else { "Close" },
        Action::RepeatCustomCancel,
    );
    ui.out.draw.text(
        hdr,
        if is_vi {
            "Tuỳ chỉnh lặp lại"
        } else {
            "Custom Repeat"
        },
        TextStyle::new(14.0, FontWeight::SemiBold, p.text),
    );
    let _ = inner.cut_top(6.0);

    // Footer: live summary + Cancel/Save
    let mut ftr = inner.cut_bottom(32.0);
    let save_r = ftr.cut_right(80.0);
    let _ = ftr.cut_right(6.0);
    let cancel_r = ftr.cut_right(74.0);
    pill_button(
        ui,
        widget_id("rc-cancel"),
        cancel_r,
        None,
        if is_vi { "Huỷ" } else { "Cancel" },
        ButtonTone::Secondary,
        Action::RepeatCustomCancel,
    );
    pill_button(
        ui,
        widget_id("rc-save"),
        save_r,
        None,
        if is_vi { "Lưu" } else { "Save" },
        ButtonTone::Primary,
        Action::RepeatCustomSave,
    );
    let _ = inner.cut_bottom(6.0);

    // Live formatted repeat summary chip
    let preview_cfg = repeat_config_from_custom_draft(rc);
    let summary = format_repeat_summary(&preview_cfg, state.prefs.locale);
    let sum_r = inner.cut_bottom(26.0);
    ui.out.draw.fill_rect(sum_r, 6.0, p.accent_soft);
    ui.out.draw.text(
        sum_r.inset(8.0, 0.0),
        summary,
        TextStyle::new(11.5, FontWeight::Medium, p.accent),
    );
    let _ = inner.cut_bottom(8.0);

    // Scrollable configuration body
    let body_h = match rc.unit {
        RepeatUnit::Month if rc.month_mode == "each" => 410.0,
        _ => 320.0,
    };
    let sy = ui.register_scroll(widget_id("rc-body-scroll"), inner, body_h);
    ui.push_clip(inner, 4.0);
    let mut y = inner.y - sy;
    let x = inner.x;
    let w = inner.w;

    y = render_rc_every_and_unit(ui, state, x, y, w, is_vi);
    y = render_rc_unit_specific(ui, state, x, y, w, is_vi);
    render_rc_bounds_and_strategy(ui, state, x, y, w, is_vi);

    ui.pop_clip();
}

fn render_rc_every_and_unit(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    x: f32,
    mut y: f32,
    w: f32,
    is_vi: bool,
) -> f32 {
    let p = ui.palette;
    let rc = &state.detail_picker.repeat_custom;

    let mut row = Rect::new(x, y, w, 30.0);
    ui.out.draw.text(
        row.cut_left(38.0),
        if is_vi { "Mỗi" } else { "Every" },
        TextStyle::new(12.5, FontWeight::Medium, p.dim),
    );
    text_input_box(
        ui,
        widget_id(("input", InputTarget::RepeatInterval)),
        row.cut_left(44.0),
        &rc.interval_buf,
        "1",
        Action::FocusInput(InputTarget::RepeatInterval),
    );
    let _ = row.cut_left(6.0);
    let units = [
        (RepeatUnit::Day, if is_vi { "Ngày" } else { "Day" }),
        (RepeatUnit::Week, if is_vi { "Tuần" } else { "Week" }),
        (RepeatUnit::Month, if is_vi { "Tháng" } else { "Mon" }),
        (RepeatUnit::Year, if is_vi { "Năm" } else { "Yr" }),
    ];
    let uw = (row.w - 9.0) / 4.0;
    for (idx, (u, lbl)) in units.into_iter().enumerate() {
        let ur = Rect::new(row.x + count_f32(idx) * (uw + 3.0), row.y, uw, row.h);
        pill_button(
            ui,
            widget_id(("rc-unit", idx)),
            ur,
            None,
            lbl,
            if rc.unit == u {
                ButtonTone::Primary
            } else {
                ButtonTone::Secondary
            },
            Action::RepeatCustomSetUnit(u),
        );
    }
    y += 38.0;

    // Solar vs Lunar toggle for Month & Year
    if matches!(rc.unit, RepeatUnit::Month | RepeatUnit::Year) {
        let mut cal_row = Rect::new(x, y, w, 28.0);
        let half = (cal_row.w - 6.0) * 0.5;
        pill_button(
            ui,
            widget_id("rc-cal-solar"),
            cal_row.cut_left(half),
            Some(icons::SUN),
            if is_vi { "Dương lịch" } else { "Solar" },
            if rc.calendar_type == "lunar" {
                ButtonTone::Secondary
            } else {
                ButtonTone::Primary
            },
            Action::RepeatCustomSetCalType("solar".to_string()),
        );
        let _ = cal_row.cut_left(6.0);
        pill_button(
            ui,
            widget_id("rc-cal-lunar"),
            cal_row,
            Some(icons::MOON),
            if is_vi { "Âm lịch" } else { "Lunar" },
            if rc.calendar_type == "lunar" {
                ButtonTone::Primary
            } else {
                ButtonTone::Secondary
            },
            Action::RepeatCustomSetCalType("lunar".to_string()),
        );
        y += 36.0;
    }
    y
}

fn render_rc_unit_specific(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    mut cur_y: f32,
    width: f32,
    is_vi: bool,
) -> f32 {
    let pal = ui.palette;
    let rc = &state.detail_picker.repeat_custom;
    match rc.unit {
        RepeatUnit::Day => {
            let mut row = Rect::new(origin_x, cur_y, width, 28.0);
            let sw = row.cut_right(40.0).center(38.0, 22.0);
            ui.out.draw.text(
                row,
                if is_vi {
                    "Bỏ qua cuối tuần (T7, CN)"
                } else {
                    "Skip weekends (Sat, Sun)"
                },
                TextStyle::new(12.5, FontWeight::Regular, pal.text),
            );
            switch_control(
                ui,
                widget_id("rc-skip-wknd"),
                sw,
                rc.skip_weekends,
                Action::RepeatCustomToggleSkipWeekends,
            );
            cur_y += 34.0;
        }
        RepeatUnit::Week => {
            let days = if is_vi {
                ["CN", "T2", "T3", "T4", "T5", "T6", "T7"]
            } else {
                ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
            };
            let cw = (width - 18.0) / 7.0;
            for (idx, lbl) in days.iter().enumerate() {
                let d_val = i32::try_from(idx).unwrap_or(0);
                let on = rc.week_days.contains(&d_val);
                let cell_r = Rect::new(origin_x + count_f32(idx) * (cw + 3.0), cur_y, cw, 30.0);
                pill_button(
                    ui,
                    widget_id(("rc-wd", idx)),
                    cell_r,
                    None,
                    lbl,
                    if on {
                        ButtonTone::Primary
                    } else {
                        ButtonTone::Secondary
                    },
                    Action::RepeatCustomToggleWeekDay(d_val),
                );
            }
            cur_y += 38.0;
        }
        RepeatUnit::Month => {
            cur_y = render_rc_month_section(ui, state, origin_x, cur_y, width, is_vi);
        }
        RepeatUnit::Year => {
            cur_y = render_rc_year_section(ui, state, origin_x, cur_y, width, is_vi);
        }
    }
    cur_y
}

fn render_rc_month_section(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    mut cur_y: f32,
    width: f32,
    is_vi: bool,
) -> f32 {
    let pal = ui.palette;
    let rc = &state.detail_picker.repeat_custom;
    let mut mrow = Rect::new(origin_x, cur_y, width, 28.0);
    let half = (width - 6.0) * 0.5;
    pill_button(
        ui,
        widget_id("rc-m-each"),
        mrow.cut_left(half),
        None,
        if is_vi { "Vào ngày" } else { "Each day" },
        if rc.month_mode == "on_the" {
            ButtonTone::Secondary
        } else {
            ButtonTone::Primary
        },
        Action::RepeatCustomSetMonthMode("each".to_string()),
    );
    let _ = mrow.cut_left(6.0);
    pill_button(
        ui,
        widget_id("rc-m-onthe"),
        mrow,
        None,
        if is_vi { "Vào thứ..." } else { "On the..." },
        if rc.month_mode == "on_the" {
            ButtonTone::Primary
        } else {
            ButtonTone::Secondary
        },
        Action::RepeatCustomSetMonthMode("on_the".to_string()),
    );
    cur_y += 34.0;
    if rc.month_mode == "on_the" {
        if let Some(row) = rc.month_on_the.first() {
            let mut pr = Rect::new(origin_x, cur_y, width, 30.0);
            pill_button(
                ui,
                widget_id("rc-mp-pos"),
                pr.cut_left((width - 6.0) * 0.48),
                None,
                pos_label(row.position, is_vi),
                ButtonTone::Secondary,
                Action::RepeatCustomCyclePosRow {
                    is_year: false,
                    field: 0,
                },
            );
            let _ = pr.cut_left(6.0);
            pill_button(
                ui,
                widget_id("rc-mp-day"),
                pr,
                None,
                day_label(row.day, is_vi),
                ButtonTone::Secondary,
                Action::RepeatCustomCyclePosRow {
                    is_year: false,
                    field: 1,
                },
            );
            cur_y += 38.0;
        }
    } else {
        let max_d = if rc.calendar_type == "lunar" { 30 } else { 31 };
        let cw = width / 7.0;
        for day_num in 1..=max_d {
            let idx = usize::try_from(day_num - 1).unwrap_or(0);
            let cell_r = Rect::new(
                origin_x + count_f32(idx % 7) * cw + 1.0,
                cur_y + count_f32(idx / 7) * 26.0 + 1.0,
                cw - 2.0,
                24.0,
            );
            let on = rc.month_days.contains(&day_num);
            let id = widget_id(("rc-md", day_num));
            if on {
                ui.out.draw.fill_rect(cell_r, 5.0, pal.accent);
            } else if ui.is_hovered(id) {
                ui.out.draw.fill_rect(cell_r, 5.0, pal.glow);
            }
            ui.out.draw.text(
                cell_r,
                format!("{day_num}"),
                TextStyle::new(
                    11.0,
                    FontWeight::Medium,
                    if on { pal.on_accent } else { pal.text },
                )
                .align(TextAlign::Center)
                .tabular(),
            );
            ui.click_spot(
                id,
                cell_r,
                Action::RepeatCustomToggleMonthDay(day_num),
                CursorKind::Hand,
                None,
            );
        }
        cur_y += 5.0 * 26.0 + 8.0;
    }
    cur_y
}

fn render_rc_year_section(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    x: f32,
    mut y: f32,
    w: f32,
    is_vi: bool,
) -> f32 {
    let rc = &state.detail_picker.repeat_custom;
    let mut yrow = Rect::new(x, y, w, 28.0);
    let half = (w - 6.0) * 0.5;
    pill_button(
        ui,
        widget_id("rc-y-each"),
        yrow.cut_left(half),
        None,
        if is_vi {
            "Mỗi năm ngày"
        } else {
            "Each date"
        },
        if rc.year_mode == "on_the" {
            ButtonTone::Secondary
        } else {
            ButtonTone::Primary
        },
        Action::RepeatCustomSetYearMode("each".to_string()),
    );
    let _ = yrow.cut_left(6.0);
    pill_button(
        ui,
        widget_id("rc-y-onthe"),
        yrow,
        None,
        if is_vi { "Vào thứ..." } else { "On the..." },
        if rc.year_mode == "on_the" {
            ButtonTone::Primary
        } else {
            ButtonTone::Secondary
        },
        Action::RepeatCustomSetYearMode("on_the".to_string()),
    );
    y += 34.0;
    if rc.year_mode == "on_the"
        && let Some(row) = rc.year_on_the.first()
    {
        let mut pr = Rect::new(x, y, w, 30.0);
        let third = (w - 8.0) / 3.0;
        let m_lbl = format!("T{}", row.month.unwrap_or(1));
        pill_button(
            ui,
            widget_id("rc-yp-mon"),
            pr.cut_left(third),
            None,
            &m_lbl,
            ButtonTone::Secondary,
            Action::RepeatCustomCyclePosRow {
                is_year: true,
                field: 2,
            },
        );
        let _ = pr.cut_left(4.0);
        pill_button(
            ui,
            widget_id("rc-yp-pos"),
            pr.cut_left(third),
            None,
            pos_label(row.position, is_vi),
            ButtonTone::Secondary,
            Action::RepeatCustomCyclePosRow {
                is_year: true,
                field: 0,
            },
        );
        let _ = pr.cut_left(4.0);
        pill_button(
            ui,
            widget_id("rc-yp-day"),
            pr,
            None,
            day_label(row.day, is_vi),
            ButtonTone::Secondary,
            Action::RepeatCustomCyclePosRow {
                is_year: true,
                field: 1,
            },
        );
        y += 38.0;
    }
    y
}

fn render_rc_bounds_and_strategy(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    mut cur_y: f32,
    width: f32,
    is_vi: bool,
) {
    let pal = ui.palette;
    let rc = &state.detail_picker.repeat_custom;

    ui.out.draw.line(
        Point::new(origin_x, cur_y),
        Point::new(origin_x + width, cur_y),
        1.0,
        pal.hairline,
    );
    cur_y += 8.0;

    let mut from_r = Rect::new(origin_x, cur_y, width, 30.0);
    ui.out.draw.text(
        from_r.cut_left(74.0),
        if is_vi { "Bắt đầu" } else { "From" },
        TextStyle::new(12.0, FontWeight::Medium, pal.dim),
    );
    text_input_box(
        ui,
        widget_id(("input", InputTarget::RepeatStartDate)),
        from_r,
        &rc.start_date_buf,
        "YYYY-MM-DD",
        Action::FocusInput(InputTarget::RepeatStartDate),
    );
    cur_y += 38.0;

    let end_r = Rect::new(origin_x, cur_y, width, 28.0);
    let third = (width - 8.0) / 3.0;
    for (idx, (key, lbl)) in [
        ("never", if is_vi { "Không dừng" } else { "Never" }),
        ("after", if is_vi { "Sau N lần" } else { "After N" }),
        ("on_date", if is_vi { "Đến ngày" } else { "On date" }),
    ]
    .into_iter()
    .enumerate()
    {
        let pill_r = Rect::new(
            end_r.x + count_f32(idx) * (third + 4.0),
            end_r.y,
            third,
            end_r.h,
        );
        pill_button(
            ui,
            widget_id(("rc-end", idx)),
            pill_r,
            None,
            lbl,
            if rc.end_mode == key {
                ButtonTone::Primary
            } else {
                ButtonTone::Secondary
            },
            Action::RepeatCustomSetEndMode(key.to_string()),
        );
    }
    cur_y += 34.0;

    if rc.end_mode == "after" {
        text_input_box(
            ui,
            widget_id(("input", InputTarget::RepeatEndOcc)),
            Rect::new(origin_x, cur_y, 110.0, 30.0),
            &rc.end_occurrences_buf,
            "10",
            Action::FocusInput(InputTarget::RepeatEndOcc),
        );
        cur_y += 36.0;
    } else if rc.end_mode == "on_date" {
        text_input_box(
            ui,
            widget_id(("input", InputTarget::RepeatEndDate)),
            Rect::new(origin_x, cur_y, width, 30.0),
            &rc.end_date_buf,
            "YYYY-MM-DD",
            Action::FocusInput(InputTarget::RepeatEndDate),
        );
        cur_y += 36.0;
    }

    if matches!(rc.unit, RepeatUnit::Month | RepeatUnit::Year) || rc.calendar_type == "lunar" {
        let mut ms = Rect::new(origin_x, cur_y, width, 28.0);
        ui.out.draw.text(
            ms.cut_left(108.0),
            if is_vi {
                "Tháng thiếu ngày"
            } else {
                "Missing day"
            },
            TextStyle::new(11.5, FontWeight::Regular, pal.muted),
        );
        let half = (ms.w - 4.0) * 0.5;
        pill_button(
            ui,
            widget_id("rc-ms-skip"),
            ms.cut_left(half),
            None,
            if is_vi { "Bỏ qua" } else { "Skip" },
            if rc.missing_strategy == "last" {
                ButtonTone::Secondary
            } else {
                ButtonTone::Primary
            },
            Action::RepeatCustomSetMissingStrategy("skip".to_string()),
        );
        let _ = ms.cut_left(4.0);
        pill_button(
            ui,
            widget_id("rc-ms-last"),
            ms,
            None,
            if is_vi { "Ngày cuối" } else { "Last day" },
            if rc.missing_strategy == "last" {
                ButtonTone::Primary
            } else {
                ButtonTone::Secondary
            },
            Action::RepeatCustomSetMissingStrategy("last".to_string()),
        );
    }
}

fn pos_label(pos: i32, is_vi: bool) -> &'static str {
    match (pos, is_vi) {
        (1, true) => "Đầu tiên",
        (2, true) => "Thứ 2",
        (3, true) => "Thứ 3",
        (4, true) => "Thứ 4",
        (-1, true) => "Cuối cùng",
        (1, false) => "1st",
        (2, false) => "2nd",
        (3, false) => "3rd",
        (4, false) => "4th",
        (-1, false) => "Last",
        _ => "1st",
    }
}

fn day_label(day: i32, is_vi: bool) -> &'static str {
    match (day.rem_euclid(7), is_vi) {
        (0, true) => "Chủ nhật",
        (1, true) => "Thứ 2",
        (2, true) => "Thứ 3",
        (3, true) => "Thứ 4",
        (4, true) => "Thứ 5",
        (5, true) => "Thứ 6",
        (6, true) => "Thứ 7",
        (0, false) => "Sunday",
        (1, false) => "Monday",
        (2, false) => "Tuesday",
        (3, false) => "Wednesday",
        (4, false) => "Thursday",
        (5, false) => "Friday",
        _ => "Saturday",
    }
}
