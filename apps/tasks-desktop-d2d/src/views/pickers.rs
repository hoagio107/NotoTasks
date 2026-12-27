//! Shared anchored floating pickers reused 1:1 by both Quick Add and Right Detail Panel:
//! Solar+Lunar Calendar (with multi-day range + Month/Year grids), 64x64 Time Sub-view,
//! Duration + Custom M/H/D/W, Multi-Reminder + Alarm/Constant/Custom, Priority w/ colored flags,
//! Anchor-aware Repeat, Searchable Tags + Inline Create, Searchable Project + Inline Create,
//! plus canonical 40-Color Swatch Grid & 16-Icon Grid shared with Project/Tag Editors.

use crate::actions::Action;
use crate::copy::copy_for;
use crate::modal_state::{DurationUnit, PALETTE_40, PROJECT_ICONS_16, PickerOwner};
use crate::state::{AppState, InputTarget, SidebarCalSubView};
use crate::views::count_f32;
use crate::views::repeat_builder::render_repeat_custom_builder;
use crate::views::tasks_list::{priority_ring_color, resolve_tag_color};
use chrono::{Datelike, Days, Local, NaiveDate, Weekday};
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, draw_popover_surface, icon_button, pill_button, switch_control, text_input_box,
};
use notoplus_domain::filters::active_projects;
use notoplus_domain::lunar::solar_to_lunar;
use notoplus_domain::models::{DateFormatMode, LocaleMode, Priority, RepeatUnit};
use notoplus_domain::recurrence::local_ms_to_naive_date;

/// Accurate duration formatting (`15m`, `1h`, `1h 30m`, `2d`, `1w`).
#[must_use]
pub(crate) fn format_duration_badge(mins: u32) -> String {
    if mins >= 10_080 && mins.is_multiple_of(10_080) {
        format!("{}w", mins / 10_080)
    } else if mins >= 1_440 && mins.is_multiple_of(1_440) {
        format!("{}d", mins / 1_440)
    } else if mins >= 60 {
        let h = mins / 60;
        let rem = mins % 60;
        if rem == 0 {
            format!("{h}h")
        } else {
            format!("{h}h {rem}m")
        }
    } else {
        format!("{mins}m")
    }
}

/// Smart date label (`Today`, `Tomorrow`, `DD/MM`, `DD/MM - DD/MM`).
#[must_use]
pub(crate) fn format_smart_date_label(
    start: NaiveDate,
    end: Option<NaiveDate>,
    locale: LocaleMode,
    fmt: DateFormatMode,
) -> String {
    let today = Local::now().date_naive();
    let tmrw = today + Days::new(1);
    let copy = copy_for(locale);
    if let Some(e) = end
        && e > start
    {
        return format!(
            "{} - {}",
            fmt.format_short_day_month(start),
            fmt.format_short_day_month(e)
        );
    }
    if start == today {
        copy.nav_today.to_string()
    } else if start == tmrw {
        copy.nav_tomorrow.to_string()
    } else {
        fmt.format_short_day_month(start)
    }
}

fn anchor_popover(anchor: Rect, w: f32, h: f32, viewport: Rect, prefer_above: bool) -> Rect {
    let y = if prefer_above {
        let above = anchor.y - h - 8.0;
        if above >= viewport.y + 12.0 {
            above
        } else {
            anchor.bottom() + 8.0
        }
    } else {
        let below = anchor.bottom() + 8.0;
        if below + h <= viewport.bottom() - 12.0 {
            below
        } else {
            anchor.y - h - 8.0
        }
    };
    Rect::new(anchor.x, y, w, h).clamp_to(viewport, 12.0)
}

/// Canonical 10×4 40-color swatch grid (reused in Detail Inline Create, Project Editor, Tag Editor).
pub(crate) fn render_palette_40_grid(
    ui: &mut Ui<'_, Action>,
    rect: Rect,
    selected: Option<&str>,
    id_prefix: &str,
    on_pick: impl Fn(Option<String>) -> Action,
) {
    let p = ui.palette;
    let cell_w = (rect.w / 10.0).floor();
    let cell_h = 24.0;
    for (idx, hex) in PALETTE_40.iter().enumerate() {
        let col = idx % 10;
        let row = idx / 10;
        let r = Rect::new(
            rect.x + count_f32(col) * cell_w,
            rect.y + count_f32(row) * cell_h,
            cell_w,
            cell_h,
        );
        let c = Color::from_hex(hex).unwrap_or(p.accent);
        let active = selected.is_some_and(|s| s.eq_ignore_ascii_case(hex));
        let center = Point::new(r.cx(), r.cy());
        ui.out.draw.circle(
            center,
            if active { 8.5 } else { 7.0 },
            Some(c),
            active.then_some((2.0, p.text)),
        );
        ui.click_spot(
            widget_id((id_prefix, idx)),
            r,
            on_pick(Some((*hex).to_string())),
            CursorKind::Hand,
            Some((*hex).to_string()),
        );
    }
}

/// Canonical 8×2 16-icon project grid (reused in Detail Inline Create & Project Editor).
pub(crate) fn render_icons_16_grid(
    ui: &mut Ui<'_, Action>,
    rect: Rect,
    selected: Option<&str>,
    id_prefix: &str,
    on_pick: impl Fn(Option<String>) -> Action,
) {
    let p = ui.palette;
    let cell_w = (rect.w / 8.0).floor();
    let cell_h = 30.0;
    for (idx, name) in PROJECT_ICONS_16.iter().enumerate() {
        let col = idx % 8;
        let row = idx / 8;
        let r = Rect::new(
            rect.x + count_f32(col) * cell_w + 1.0,
            rect.y + count_f32(row) * cell_h + 1.0,
            cell_w - 2.0,
            cell_h - 2.0,
        );
        let active = selected.unwrap_or("folder").eq_ignore_ascii_case(name);
        let id = widget_id((id_prefix, idx));
        if active {
            ui.out.draw.fill_rect(r, 6.0, p.accent_soft);
            ui.out.draw.stroke_rect(r, 6.0, 1.0, p.accent);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(r, 6.0, p.glow);
        }
        ui.out.draw.icon(
            r,
            icons::project_icon_glyph(Some(name)),
            14.0,
            if active { p.accent } else { p.text },
        );
        ui.click_spot(
            id,
            r,
            on_pick(Some((*name).to_string())),
            CursorKind::Hand,
            Some((*name).to_string()),
        );
    }
}

// ============================================================================
// 1. Solar + Lunar Schedule Calendar Popover (340px) & 64x64 Time Sub-view (300px)
// ============================================================================

pub(crate) fn render_schedule_calendar_popover(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    owner: PickerOwner,
    anchor: Rect,
    viewport: Rect,
    prefer_above: bool,
) {
    if owner == PickerOwner::Detail && state.detail_picker.picking_time {
        render_time_picker_popover(ui, state, owner, anchor, viewport, prefer_above);
        return;
    }
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let (cal_month, sub_view, lunar_on, multi_day, start_d, end_d, time_hm) = match owner {
        PickerOwner::QuickAdd => (
            state.quick_add.cal_month,
            state.quick_add.cal_sub_view,
            state.quick_add.lunar_on,
            state.quick_add.multi_day,
            state.quick_add.date_val,
            state.quick_add.end_date_val,
            state.quick_add.time_hm,
        ),
        PickerOwner::Detail => (
            state.detail_picker.cal_month,
            state.detail_picker.cal_sub_view,
            state.detail_picker.lunar_on,
            state.detail_picker.multi_day,
            state.detail_picker.draft_start,
            state.detail_picker.draft_end,
            state.detail_picker.draft_time_hm,
        ),
    };

    let pop_h = if lunar_on && sub_view == SidebarCalSubView::Date {
        448.0
    } else {
        400.0
    };
    let pop = anchor_popover(anchor, 340.0, pop_h, viewport, prefer_above);
    draw_popover_surface(ui, pop);
    let mut inner = pop.inset(12.0, 10.0);

    // Quick presets 2-row strip: Today / Tomorrow / Next week + Next month / Clear
    render_cal_presets_row(ui, owner, inner.cut_top(60.0), is_vi);
    let _ = inner.cut_top(6.0);

    // Range & Lunar toggles row
    render_cal_mode_row(ui, owner, inner.cut_top(26.0), multi_day, lunar_on, is_vi);
    let _ = inner.cut_top(6.0);

    // Month/Year navigation bar
    render_cal_nav_row(ui, owner, inner.cut_top(28.0), cal_month, sub_view, is_vi);
    let _ = inner.cut_top(4.0);

    let ftr = inner.cut_bottom(32.0);
    let _ = inner.cut_bottom(6.0);

    match sub_view {
        SidebarCalSubView::Date => {
            render_cal_42_grid(ui, owner, inner, cal_month, start_d, end_d, lunar_on, is_vi);
        }
        SidebarCalSubView::MonthGrid => {
            render_cal_month_grid(ui, owner, inner, cal_month.month(), is_vi);
        }
        SidebarCalSubView::YearGrid => {
            render_cal_year_grid(ui, owner, inner, cal_month.year());
        }
    }

    // Footer: Time button + Done/Save
    let mut frow = ftr;
    let time_lbl = time_hm.map_or_else(
        || if is_vi { "Thêm giờ" } else { "Add time" }.to_string(),
        |(h, m)| format!("{h:02}:{m:02}"),
    );
    let tw = (ui.measure(&time_lbl, 12.5, FontWeight::SemiBold, true) + 46.0).clamp(104.0, 156.0);
    pill_button(
        ui,
        widget_id(("pcal-time", owner)),
        frow.cut_left(tw),
        Some(icons::CLOCK),
        &time_lbl,
        if time_hm.is_some() {
            ButtonTone::Primary
        } else {
            ButtonTone::Secondary
        },
        Action::PickerCalToggleTimeView(owner),
    );
    let done_r = frow.cut_right(82.0);
    pill_button(
        ui,
        widget_id(("pcal-done", owner)),
        done_r,
        None,
        if is_vi { "Xong" } else { "Done" },
        ButtonTone::Primary,
        Action::PickerDateCommit(owner),
    );
    let _ = p;
}

fn render_cal_presets_row(
    ui: &mut Ui<'_, Action>,
    owner: PickerOwner,
    mut area: Rect,
    is_vi: bool,
) {
    let row1: [(&str, i64); 3] = [
        (if is_vi { "Hôm nay" } else { "Today" }, 0),
        (if is_vi { "Ngày mai" } else { "Tomorrow" }, 1),
        (if is_vi { "Tuần sau" } else { "Next week" }, 7),
    ];
    let r1 = area.cut_top(28.0);
    let w1 = (r1.w - 8.0) / 3.0;
    for (idx, (lbl, off)) in row1.into_iter().enumerate() {
        let r = Rect::new(r1.x + count_f32(idx) * (w1 + 4.0), r1.y, w1, r1.h);
        pill_button(
            ui,
            widget_id(("pcal-pre", owner, idx)),
            r,
            None,
            lbl,
            ButtonTone::Secondary,
            Action::PickerCalPreset(owner, off),
        );
    }
    let _ = area.cut_top(4.0);
    let r2 = area.cut_top(28.0);
    let w2 = (r2.w - 4.0) * 0.5;
    let row2: [(&str, i64, ButtonTone); 2] = [
        (
            if is_vi { "Tháng sau" } else { "Next month" },
            30,
            ButtonTone::Secondary,
        ),
        (
            if is_vi { "Xoá ngày" } else { "Clear date" },
            -1,
            ButtonTone::Ghost,
        ),
    ];
    for (idx, (lbl, off, tone)) in row2.into_iter().enumerate() {
        let r = Rect::new(r2.x + count_f32(idx) * (w2 + 4.0), r2.y, w2, r2.h);
        pill_button(
            ui,
            widget_id(("pcal-pre", owner, idx + 3)),
            r,
            None,
            lbl,
            tone,
            Action::PickerCalPreset(owner, off),
        );
    }
}

fn render_cal_mode_row(
    ui: &mut Ui<'_, Action>,
    owner: PickerOwner,
    mut row: Rect,
    multi_day: bool,
    lunar_on: bool,
    is_vi: bool,
) {
    let range_r = row.cut_left(136.0);
    pill_button(
        ui,
        widget_id(("pcal-multi", owner)),
        range_r,
        Some(icons::CALENDAR_DAY),
        if is_vi { "Nhiều ngày" } else { "Multi-day" },
        if multi_day {
            ButtonTone::Primary
        } else {
            ButtonTone::Ghost
        },
        Action::PickerCalToggleMultiDay(owner),
    );
    let lun_r = row.cut_right(92.0);
    pill_button(
        ui,
        widget_id(("pcal-lunar", owner)),
        lun_r,
        Some(icons::MOON),
        if is_vi { "Âm lịch" } else { "Lunar" },
        if lunar_on {
            ButtonTone::Primary
        } else {
            ButtonTone::Ghost
        },
        Action::PickerCalToggleLunar(owner),
    );
}

fn render_cal_nav_row(
    ui: &mut Ui<'_, Action>,
    owner: PickerOwner,
    mut row: Rect,
    cal_month: NaiveDate,
    sub_view: SidebarCalSubView,
    is_vi: bool,
) {
    let p = ui.palette;
    let prev_r = row.cut_left(26.0);
    let next_r = row.cut_right(26.0);
    let step = if sub_view == SidebarCalSubView::YearGrid {
        -144
    } else {
        -1
    };
    icon_button(
        ui,
        widget_id(("pcal-prev", owner)),
        prev_r,
        icons::CHEVRON_LEFT,
        11.0,
        false,
        "Prev",
        Action::PickerCalShiftMonth(owner, step),
    );
    icon_button(
        ui,
        widget_id(("pcal-next", owner)),
        next_r,
        icons::CHEVRON_RIGHT,
        11.0,
        false,
        "Next",
        Action::PickerCalShiftMonth(owner, -step),
    );
    let mid = row.inset(6.0, 0.0);
    let m_w = mid.w * 0.54;
    let m_r = Rect::new(mid.x, mid.y, m_w, mid.h);
    let y_r = Rect::new(mid.x + m_w + 4.0, mid.y, mid.w - m_w - 4.0, mid.h);
    let m_lbl = if is_vi {
        format!("Tháng {}", cal_month.month())
    } else {
        cal_month.format("%B").to_string()
    };
    let y_lbl = format!("{}", cal_month.year());
    let mid_m = widget_id(("pcal-mh", owner));
    if sub_view == SidebarCalSubView::MonthGrid || ui.is_hovered(mid_m) {
        ui.out.draw.fill_rect(m_r, 6.0, p.glow);
    }
    ui.out.draw.text(
        m_r,
        m_lbl,
        TextStyle::new(13.0, FontWeight::SemiBold, p.text).align(TextAlign::Center),
    );
    ui.click_spot(
        mid_m,
        m_r,
        Action::PickerCalSetSubView(owner, SidebarCalSubView::MonthGrid),
        CursorKind::Hand,
        None,
    );
    let mid_y = widget_id(("pcal-yh", owner));
    if sub_view == SidebarCalSubView::YearGrid || ui.is_hovered(mid_y) {
        ui.out.draw.fill_rect(y_r, 6.0, p.glow);
    }
    ui.out.draw.text(
        y_r,
        y_lbl,
        TextStyle::new(13.0, FontWeight::SemiBold, p.accent)
            .align(TextAlign::Center)
            .tabular(),
    );
    ui.click_spot(
        mid_y,
        y_r,
        Action::PickerCalSetSubView(owner, SidebarCalSubView::YearGrid),
        CursorKind::Hand,
        None,
    );
}

fn render_cal_42_grid(
    ui: &mut Ui<'_, Action>,
    owner: PickerOwner,
    mut rect: Rect,
    cal_month: NaiveDate,
    start_d: Option<NaiveDate>,
    end_d: Option<NaiveDate>,
    lunar_on: bool,
    is_vi: bool,
) {
    let pal = ui.palette;
    let today = Local::now().date_naive();
    let hdr = rect.cut_top(20.0);
    let cell_w = rect.w / 7.0;
    let days_lbl = if is_vi {
        ["CN", "T2", "T3", "T4", "T5", "T6", "T7"]
    } else {
        ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
    };
    for (idx, day_lbl) in days_lbl.iter().enumerate() {
        ui.out.draw.text(
            Rect::new(hdr.x + count_f32(idx) * cell_w, hdr.y, cell_w, hdr.h),
            *day_lbl,
            TextStyle::new(
                10.5,
                FontWeight::SemiBold,
                if idx == 0 { pal.danger } else { pal.muted },
            )
            .align(TextAlign::Center),
        );
    }
    let first = NaiveDate::from_ymd_opt(cal_month.year(), cal_month.month(), 1).unwrap_or(today);
    let lead = u64::from(first.weekday().num_days_from_sunday());
    let grid_start = first.checked_sub_days(Days::new(lead)).unwrap_or(first);
    let cell_h = (rect.h / 6.0).floor().max(28.0);
    for idx in 0..42_u64 {
        let day = grid_start + Days::new(idx);
        let col = usize::try_from(idx % 7).unwrap_or(0);
        let row = usize::try_from(idx / 7).unwrap_or(0);
        let cell_r = Rect::new(
            rect.x + count_f32(col) * cell_w + 1.0,
            rect.y + count_f32(row) * cell_h + 1.0,
            cell_w - 2.0,
            cell_h - 2.0,
        );
        let in_month = day.month() == cal_month.month();
        let is_endpoint = start_d == Some(day) || end_d == Some(day);
        let in_range = matches!((start_d, end_d), (Some(s), Some(e)) if day > s && day < e);
        render_cal_day_cell(
            ui,
            owner,
            idx,
            cell_r,
            day,
            (in_month, is_endpoint, in_range, day == today, lunar_on),
        );
    }
}

fn render_cal_day_cell(
    ui: &mut Ui<'_, Action>,
    owner: PickerOwner,
    idx: u64,
    cell_r: Rect,
    day: NaiveDate,
    flags: (bool, bool, bool, bool, bool),
) {
    let (in_month, is_endpoint, in_range, is_today, lunar_on) = flags;
    let pal = ui.palette;
    let id = widget_id(("pcal-day", owner, idx));
    if is_endpoint {
        ui.out.draw.fill_rect(cell_r, 7.0, pal.accent);
    } else if in_range {
        ui.out.draw.fill_rect(cell_r, 4.0, pal.accent_soft);
    } else if ui.is_hovered(id) {
        ui.out.draw.fill_rect(cell_r, 7.0, pal.glow);
    }
    if is_today && !is_endpoint {
        ui.out.draw.stroke_rect(cell_r, 7.0, 1.2, pal.accent);
    }
    let num_fg = if is_endpoint {
        pal.on_accent
    } else if !in_month {
        pal.muted.alpha(0.45)
    } else if day.weekday() == Weekday::Sun {
        pal.danger
    } else {
        pal.text
    };
    if lunar_on {
        let mut inner = cell_r;
        let top = inner.cut_top(inner.h * 0.56);
        ui.out.draw.text(
            top,
            format!("{}", day.day()),
            TextStyle::new(12.0, FontWeight::Medium, num_fg)
                .align(TextAlign::Center)
                .tabular(),
        );
        let lun = solar_to_lunar(day);
        let l_str = if lun.day == 1 {
            format!("{}/{}", lun.day, lun.month)
        } else {
            format!("{}", lun.day)
        };
        let special = l_str.contains('/') || l_str == "15";
        let l_fg = if is_endpoint {
            pal.on_accent.alpha(0.85)
        } else if special {
            pal.accent
        } else {
            pal.muted.alpha(if in_month { 0.85 } else { 0.35 })
        };
        ui.out.draw.text(
            inner,
            l_str,
            TextStyle::new(9.0, FontWeight::Regular, l_fg)
                .align(TextAlign::Center)
                .tabular(),
        );
    } else {
        ui.out.draw.text(
            cell_r,
            format!("{}", day.day()),
            TextStyle::new(12.5, FontWeight::Medium, num_fg)
                .align(TextAlign::Center)
                .tabular(),
        );
    }
    ui.click_spot(
        id,
        cell_r,
        Action::PickerCalSelectDay(owner, day),
        CursorKind::Hand,
        None,
    );
}

fn render_cal_month_grid(
    ui: &mut Ui<'_, Action>,
    owner: PickerOwner,
    rect: Rect,
    cur_month: u32,
    is_vi: bool,
) {
    let p = ui.palette;
    let cw = rect.w / 3.0;
    let ch = (rect.h / 4.0).floor().max(36.0);
    let en = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    for m in 1..=12_u32 {
        let idx = usize::try_from(m - 1).unwrap_or(0);
        let r = Rect::new(
            rect.x + count_f32(idx % 3) * cw + 3.0,
            rect.y + count_f32(idx / 3) * ch + 3.0,
            cw - 6.0,
            ch - 6.0,
        );
        let active = m == cur_month;
        let id = widget_id(("pcal-mg", owner, m));
        if active {
            ui.out.draw.fill_rect(r, 7.0, p.accent);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(r, 7.0, p.glow);
        }
        let lbl = if is_vi {
            format!("Th {m}")
        } else {
            en[idx].to_string()
        };
        ui.out.draw.text(
            r,
            lbl,
            TextStyle::new(
                12.5,
                FontWeight::SemiBold,
                if active { p.on_accent } else { p.text },
            )
            .align(TextAlign::Center),
        );
        ui.click_spot(
            id,
            r,
            Action::PickerCalSelectMonth(owner, m),
            CursorKind::Hand,
            None,
        );
    }
}

fn render_cal_year_grid(ui: &mut Ui<'_, Action>, owner: PickerOwner, rect: Rect, cur_year: i32) {
    let p = ui.palette;
    let base = (cur_year / 12) * 12;
    let cw = rect.w / 3.0;
    let ch = (rect.h / 4.0).floor().max(36.0);
    for i in 0..12_i32 {
        let yr = base + i;
        let idx = usize::try_from(i).unwrap_or(0);
        let r = Rect::new(
            rect.x + count_f32(idx % 3) * cw + 3.0,
            rect.y + count_f32(idx / 3) * ch + 3.0,
            cw - 6.0,
            ch - 6.0,
        );
        let active = yr == cur_year;
        let id = widget_id(("pcal-yg", owner, i));
        if active {
            ui.out.draw.fill_rect(r, 7.0, p.accent);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(r, 7.0, p.glow);
        }
        ui.out.draw.text(
            r,
            format!("{yr}"),
            TextStyle::new(
                12.5,
                FontWeight::SemiBold,
                if active { p.on_accent } else { p.text },
            )
            .align(TextAlign::Center)
            .tabular(),
        );
        ui.click_spot(
            id,
            r,
            Action::PickerCalSelectYear(owner, yr),
            CursorKind::Hand,
            None,
        );
    }
}

pub(crate) fn render_time_picker_popover(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    owner: PickerOwner,
    anchor: Rect,
    viewport: Rect,
    prefer_above: bool,
) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let (hm, pick_min) = match owner {
        PickerOwner::QuickAdd => (
            state.quick_add.time_hm,
            state.quick_add.time_picking_minutes,
        ),
        PickerOwner::Detail => (
            state.detail_picker.draft_time_hm,
            state.detail_picker.time_picking_minutes,
        ),
    };
    let (h24, min) = hm.unwrap_or((9, 0));
    let is_pm = h24 >= 12;
    let h12 = match h24 % 12 {
        0 => 12,
        n => n,
    };

    let pop = anchor_popover(anchor, 300.0, 290.0, viewport, prefer_above);
    draw_popover_surface(ui, pop);
    let mut inner = pop.inset(14.0, 12.0);

    // 64x64 HH : MM + AM/PM top display
    let mut top = inner.cut_top(68.0);
    let hh_r = top.cut_left(64.0).center(64.0, 64.0);
    let colon_r = top.cut_left(18.0);
    let mm_r = top.cut_left(64.0).center(64.0, 64.0);
    let _ = top.cut_left(12.0);
    let ampm = top.cut_left(58.0);

    for (box_r, val, active, to_min, k) in [
        (hh_r, format!("{h12:02}"), !pick_min, false, "hh"),
        (mm_r, format!("{min:02}"), pick_min, true, "mm"),
    ] {
        ui.out
            .draw
            .fill_rect(box_r, 10.0, if active { p.accent_soft } else { p.card });
        ui.out
            .draw
            .stroke_rect(box_r, 10.0, 1.2, if active { p.accent } else { p.hairline });
        ui.out.draw.text(
            box_r,
            val,
            TextStyle::new(
                26.0,
                FontWeight::Bold,
                if active { p.accent } else { p.text },
            )
            .align(TextAlign::Center)
            .tabular(),
        );
        ui.click_spot(
            widget_id(("pt-mode", owner, k)),
            box_r,
            Action::PickerTimeSelectMode(owner, to_min),
            CursorKind::Hand,
            None,
        );
    }
    ui.out.draw.text(
        colon_r,
        ":",
        TextStyle::new(24.0, FontWeight::Bold, p.muted).align(TextAlign::Center),
    );
    let am_r = Rect::new(ampm.x, ampm.y + 2.0, ampm.w, 30.0);
    let pm_r = Rect::new(ampm.x, ampm.y + 36.0, ampm.w, 30.0);
    pill_button(
        ui,
        widget_id(("pt-am", owner)),
        am_r,
        None,
        "AM",
        if is_pm {
            ButtonTone::Secondary
        } else {
            ButtonTone::Primary
        },
        Action::PickerTimeSetPm(owner, false),
    );
    pill_button(
        ui,
        widget_id(("pt-pm", owner)),
        pm_r,
        None,
        "PM",
        if is_pm {
            ButtonTone::Primary
        } else {
            ButtonTone::Secondary
        },
        Action::PickerTimeSetPm(owner, true),
    );

    let _ = inner.cut_top(10.0);
    let ftr = inner.cut_bottom(32.0);
    let _ = inner.cut_bottom(8.0);
    render_time_clock_grid(ui, owner, inner, pick_min, h12, min);

    let mut fr = ftr;
    pill_button(
        ui,
        widget_id(("pt-clear", owner)),
        fr.cut_left(86.0),
        None,
        if is_vi { "Xoá giờ" } else { "Clear" },
        ButtonTone::Ghost,
        Action::PickerTimeSet(owner, None),
    );
    pill_button(
        ui,
        widget_id(("pt-done", owner)),
        fr.cut_right(82.0),
        None,
        if is_vi { "Xong" } else { "Done" },
        ButtonTone::Primary,
        Action::PickerTimeSet(owner, Some((h24, min))),
    );
}

fn render_time_clock_grid(
    ui: &mut Ui<'_, Action>,
    owner: PickerOwner,
    inner: Rect,
    pick_min: bool,
    h12: u32,
    min: u32,
) {
    let pal = ui.palette;
    let cw = inner.w / 4.0;
    let ch = (inner.h / 3.0).floor().max(34.0);
    for idx in 0..12_u32 {
        let col = usize::try_from(idx % 4).unwrap_or(0);
        let row = usize::try_from(idx / 4).unwrap_or(0);
        let cell = Rect::new(
            inner.x + count_f32(col) * cw + 3.0,
            inner.y + count_f32(row) * ch + 3.0,
            cw - 6.0,
            ch - 6.0,
        );
        let (lbl, active, act) = if pick_min {
            let mm = idx * 5;
            (
                format!("{mm:02}"),
                min == mm,
                Action::PickerTimePickMinute(owner, mm),
            )
        } else {
            let hh = idx + 1;
            (
                format!("{hh}"),
                h12 == hh,
                Action::PickerTimePickHour12(owner, hh),
            )
        };
        let id = widget_id(("pt-cell", owner, pick_min, idx));
        if active {
            ui.out.draw.fill_rect(cell, 7.0, pal.accent);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(cell, 7.0, pal.glow);
        }
        ui.out.draw.text(
            cell,
            lbl,
            TextStyle::new(
                13.0,
                FontWeight::SemiBold,
                if active { pal.on_accent } else { pal.text },
            )
            .align(TextAlign::Center)
            .tabular(),
        );
        ui.click_spot(id, cell, act, CursorKind::Hand, None);
    }
}

// ============================================================================
// 2. Duration Popover (320px): 7 presets + None + Custom M/H/D/W
// ============================================================================

pub(crate) fn render_duration_popover(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    owner: PickerOwner,
    anchor: Rect,
    viewport: Rect,
    prefer_above: bool,
) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let (cur_mins, buf, unit, input_target) = match owner {
        PickerOwner::QuickAdd => (
            state.quick_add.duration_mins,
            &state.quick_add.dur_custom_buf,
            state.quick_add.dur_unit,
            InputTarget::QuickAddCustomDur,
        ),
        PickerOwner::Detail => {
            let cur = state
                .detail_draft
                .as_ref()
                .and_then(|d| state.snapshot.tasks.iter().find(|t| t.id == d.task_id))
                .and_then(|t| t.duration)
                .and_then(|v| u32::try_from(v).ok());
            (
                cur,
                &state.detail_picker.dur_custom_buf,
                state.detail_picker.dur_unit,
                InputTarget::DetailCustomDur,
            )
        }
    };
    let pop = anchor_popover(anchor, 320.0, 174.0, viewport, prefer_above);
    draw_popover_surface(ui, pop);
    let mut inner = pop.inset(12.0, 10.0);

    ui.out.draw.text(
        inner.cut_top(20.0),
        if is_vi { "Thời lượng" } else { "Duration" },
        TextStyle::new(12.0, FontWeight::SemiBold, p.muted),
    );
    let _ = inner.cut_top(6.0);

    // 4x2 grid: 15m, 30m, 45m, 1h / 1h 30m, 2h, 3h, None
    let presets: [(Option<u32>, &str); 8] = [
        (Some(15), "15m"),
        (Some(30), "30m"),
        (Some(45), "45m"),
        (Some(60), "1h"),
        (Some(90), "1h 30m"),
        (Some(120), "2h"),
        (Some(180), "3h"),
        (None, if is_vi { "Không" } else { "None" }),
    ];
    let grid = inner.cut_top(68.0);
    let cw = (grid.w - 18.0) / 4.0;
    for (idx, (mins, lbl)) in presets.into_iter().enumerate() {
        let r = Rect::new(
            grid.x + count_f32(idx % 4) * (cw + 6.0),
            grid.y + count_f32(idx / 4) * 34.0,
            cw,
            28.0,
        );
        pill_button(
            ui,
            widget_id(("pdur-pre", owner, idx)),
            r,
            None,
            lbl,
            if cur_mins == mins {
                ButtonTone::Primary
            } else {
                ButtonTone::Secondary
            },
            Action::PickerDurationPreset(owner, mins),
        );
    }
    let _ = inner.cut_top(8.0);
    ui.out.draw.line(
        Point::new(inner.x, inner.y),
        Point::new(inner.right(), inner.y),
        1.0,
        p.hairline,
    );
    let _ = inner.cut_top(8.0);

    // Custom input + M/H/D/W unit pills + Apply
    let mut crow = inner.cut_top(32.0);
    let apply_r = crow.cut_right(62.0);
    let _ = crow.cut_right(6.0);
    for u in [
        DurationUnit::Weeks,
        DurationUnit::Days,
        DurationUnit::Hours,
        DurationUnit::Minutes,
    ] {
        let ur = crow.cut_right(26.0);
        pill_button(
            ui,
            widget_id(("pdur-u", owner, u.short_label())),
            ur,
            None,
            u.short_label(),
            if unit == u {
                ButtonTone::Primary
            } else {
                ButtonTone::Ghost
            },
            Action::PickerDurationSetUnit(owner, u),
        );
        let _ = crow.cut_right(3.0);
    }
    text_input_box(
        ui,
        widget_id(("input", input_target)),
        crow,
        buf,
        if is_vi {
            "Tuỳ chỉnh..."
        } else {
            "Custom..."
        },
        Action::FocusInput(input_target),
    );
    pill_button(
        ui,
        widget_id(("pdur-apply", owner)),
        apply_r,
        None,
        if is_vi { "Đặt" } else { "Set" },
        ButtonTone::Primary,
        Action::PickerDurationApplyCustom(owner),
    );
}

// ============================================================================
// 3. Multi-Reminder Popover (288px): Timed/All-Day multi-select + Alarm + Constant + Custom
// ============================================================================

fn reminder_presets(has_time: bool, is_vi: bool) -> Vec<(i64, &'static str)> {
    if has_time {
        vec![
            (0, if is_vi { "Đúng giờ" } else { "At time" }),
            (
                -5,
                if is_vi {
                    "Trước 5 phút"
                } else {
                    "5 mins before"
                },
            ),
            (
                -15,
                if is_vi {
                    "Trước 15 phút"
                } else {
                    "15 mins before"
                },
            ),
            (
                -30,
                if is_vi {
                    "Trước 30 phút"
                } else {
                    "30 mins before"
                },
            ),
            (
                -60,
                if is_vi {
                    "Trước 1 giờ"
                } else {
                    "1 hour before"
                },
            ),
            (
                -1440,
                if is_vi {
                    "Trước 1 ngày"
                } else {
                    "1 day before"
                },
            ),
        ]
    } else {
        vec![
            (
                540,
                if is_vi {
                    "Trong ngày (09:00)"
                } else {
                    "On day (09:00)"
                },
            ),
            (
                -900,
                if is_vi {
                    "Trước 1 ngày (09:00)"
                } else {
                    "1 day before (09:00)"
                },
            ),
            (
                -2340,
                if is_vi {
                    "Trước 2 ngày (09:00)"
                } else {
                    "2 days before (09:00)"
                },
            ),
            (
                -9540,
                if is_vi {
                    "Trước 1 tuần (09:00)"
                } else {
                    "1 week before (09:00)"
                },
            ),
        ]
    }
}

fn reminder_popover_state(
    state: &AppState,
    owner: PickerOwner,
) -> (bool, Vec<i64>, bool, bool, bool) {
    match owner {
        PickerOwner::QuickAdd => (
            state.quick_add.time_hm.is_some(),
            state.quick_add.reminder_offsets.clone(),
            state.quick_add.is_alarm,
            state.quick_add.reminder_constant,
            state.quick_add.reminder_custom_open,
        ),
        PickerOwner::Detail => {
            let ht = state
                .detail_draft
                .as_ref()
                .and_then(|d| state.snapshot.tasks.iter().find(|t| t.id == d.task_id))
                .is_some_and(|t| t.has_time.unwrap_or(false));
            let offs: Vec<i64> = state
                .detail_picker
                .draft_reminders
                .iter()
                .filter_map(|r| r.offset_minutes)
                .collect();
            (
                ht,
                offs,
                state.detail_picker.reminder_is_alarm,
                state.detail_picker.reminder_constant,
                state.detail_picker.reminder_custom_open,
            )
        }
    }
}

pub(crate) fn render_reminder_popover(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    owner: PickerOwner,
    anchor: Rect,
    viewport: Rect,
    prefer_above: bool,
) {
    let pal = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let (has_time, selected_offsets, is_alarm, constant, custom_open) =
        reminder_popover_state(state, owner);
    let presets = reminder_presets(has_time, is_vi);
    let custom_h = if custom_open { 72.0 } else { 0.0 };
    let pop_h = count_f32(presets.len()) * 30.0 + 162.0 + custom_h;
    let pop = anchor_popover(anchor, 288.0, pop_h, viewport, prefer_above);
    draw_popover_surface(ui, pop);
    let mut inner = pop.inset(10.0, 10.0);

    for (idx, (off, lbl)) in presets.into_iter().enumerate() {
        let row = inner.cut_top(28.0);
        let active = selected_offsets.contains(&off);
        let id = widget_id(("prem-opt", owner, idx));
        if active {
            ui.out.draw.fill_rect(row, 6.0, pal.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row, 6.0, pal.glow);
        }
        let mut ri = row.inset(10.0, 0.0);
        if active {
            ui.out
                .draw
                .icon(ri.cut_right(16.0), icons::CHECK, 11.0, pal.accent);
        }
        ui.out.draw.text(
            ri,
            lbl,
            TextStyle::new(
                12.5,
                if active {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                if active { pal.accent } else { pal.text },
            ),
        );
        ui.click_spot(
            id,
            row,
            Action::PickerReminderToggleOffset(owner, off),
            CursorKind::Hand,
            None,
        );
        let _ = inner.cut_top(2.0);
    }

    let cust_btn = inner.cut_top(28.0);
    pill_button(
        ui,
        widget_id(("prem-cust-tog", owner)),
        cust_btn,
        Some(icons::ADD),
        if is_vi {
            "Tuỳ chỉnh..."
        } else {
            "Custom reminder..."
        },
        ButtonTone::Ghost,
        Action::PickerReminderToggleCustom(owner),
    );
    if custom_open {
        let _ = inner.cut_top(4.0);
        render_reminder_custom_row(ui, state, owner, inner.cut_top(64.0), has_time, is_vi);
    }
    let _ = inner.cut_top(6.0);
    ui.out.draw.line(
        Point::new(inner.x, inner.y),
        Point::new(inner.right(), inner.y),
        1.0,
        pal.hairline,
    );
    let _ = inner.cut_top(8.0);
    render_reminder_mode_and_const(ui, owner, &mut inner, is_alarm, constant, is_vi);
}

fn render_reminder_mode_and_const(
    ui: &mut Ui<'_, Action>,
    owner: PickerOwner,
    inner: &mut Rect,
    is_alarm: bool,
    constant: bool,
    is_vi: bool,
) {
    let pal = ui.palette;
    let mut mode_row = inner.cut_top(28.0);
    let half = (mode_row.w - 6.0) * 0.5;
    pill_button(
        ui,
        widget_id(("prem-m-noti", owner)),
        mode_row.cut_left(half),
        Some(icons::BELL),
        if is_vi { "Thông báo" } else { "Notification" },
        if is_alarm {
            ButtonTone::Secondary
        } else {
            ButtonTone::Primary
        },
        Action::PickerReminderSetAlarm(owner, false),
    );
    let _ = mode_row.cut_left(6.0);
    pill_button(
        ui,
        widget_id(("prem-m-alarm", owner)),
        mode_row,
        Some(icons::ALARM),
        if is_vi { "Báo thức" } else { "Alarm" },
        if is_alarm {
            ButtonTone::Primary
        } else {
            ButtonTone::Secondary
        },
        Action::PickerReminderSetAlarm(owner, true),
    );
    let _ = inner.cut_top(8.0);

    let mut const_row = inner.cut_top(26.0);
    let sw = const_row.cut_right(40.0).center(38.0, 22.0);
    ui.out.draw.text(
        const_row,
        if is_vi {
            "Nhắc liên tục (mỗi 5 phút)"
        } else {
            "Constant reminder (5m snooze)"
        },
        TextStyle::new(12.0, FontWeight::Regular, pal.dim),
    );
    switch_control(
        ui,
        widget_id(("prem-const", owner)),
        sw,
        constant,
        Action::PickerReminderToggleConstant(owner),
    );

    let _ = inner.cut_top(8.0);
    let mut ftr = inner.cut_top(30.0);
    pill_button(
        ui,
        widget_id(("prem-clear", owner)),
        ftr.cut_left(74.0),
        None,
        if is_vi { "Xoá hết" } else { "Clear" },
        ButtonTone::Ghost,
        Action::PickerReminderClearAll(owner),
    );
    pill_button(
        ui,
        widget_id(("prem-save", owner)),
        ftr.cut_right(80.0),
        None,
        if is_vi { "Lưu" } else { "Save" },
        ButtonTone::Primary,
        Action::PickerReminderCommit(owner),
    );
}

fn render_reminder_custom_row(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    owner: PickerOwner,
    mut rect: Rect,
    has_time: bool,
    is_vi: bool,
) {
    let (val_buf, unit, time_buf, val_target, time_target) = match owner {
        PickerOwner::QuickAdd => (
            &state.quick_add.reminder_custom_val,
            state.quick_add.reminder_custom_unit,
            &state.quick_add.reminder_custom_time,
            InputTarget::QuickAddRemCustomVal,
            InputTarget::QuickAddRemCustomTime,
        ),
        PickerOwner::Detail => (
            &state.detail_picker.reminder_custom_val,
            state.detail_picker.reminder_custom_unit,
            &state.detail_picker.reminder_custom_time,
            InputTarget::DetailRemCustomVal,
            InputTarget::DetailRemCustomTime,
        ),
    };
    let mut r1 = rect.cut_top(30.0);
    let add_r = r1.cut_right(54.0);
    let _ = r1.cut_right(4.0);
    if has_time {
        for u in [
            DurationUnit::Days,
            DurationUnit::Hours,
            DurationUnit::Minutes,
        ] {
            pill_button(
                ui,
                widget_id(("prem-cu", owner, u.short_label())),
                r1.cut_right(26.0),
                None,
                u.short_label(),
                if unit == u {
                    ButtonTone::Primary
                } else {
                    ButtonTone::Ghost
                },
                Action::PickerReminderSetCustomUnit(owner, u),
            );
            let _ = r1.cut_right(2.0);
        }
        text_input_box(
            ui,
            widget_id(("input", val_target)),
            r1,
            val_buf,
            "15",
            Action::FocusInput(val_target),
        );
    } else {
        let tr = r1.cut_right(68.0);
        let _ = r1.cut_right(4.0);
        text_input_box(
            ui,
            widget_id(("input", val_target)),
            r1,
            val_buf,
            if is_vi { "Số ngày" } else { "Days" },
            Action::FocusInput(val_target),
        );
        text_input_box(
            ui,
            widget_id(("input", time_target)),
            tr,
            time_buf,
            "09:00",
            Action::FocusInput(time_target),
        );
    }
    pill_button(
        ui,
        widget_id(("prem-cadd", owner)),
        add_r,
        None,
        if is_vi { "Thêm" } else { "Add" },
        ButtonTone::Primary,
        Action::PickerReminderAddCustom(owner),
    );
}

// ============================================================================
// 4. Priority (192px) & Anchor-aware Repeat (268px) Popovers
// ============================================================================

pub(crate) fn render_priority_popover(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    owner: PickerOwner,
    anchor: Rect,
    viewport: Rect,
    prefer_above: bool,
) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let cur = match owner {
        PickerOwner::QuickAdd => state.quick_add.priority,
        PickerOwner::Detail => state
            .detail_draft
            .as_ref()
            .and_then(|d| state.snapshot.tasks.iter().find(|t| t.id == d.task_id))
            .and_then(|t| t.priority)
            .unwrap_or(Priority::None),
    };
    let opts = [
        (copy.prio_urgent, Priority::Urgent),
        (copy.prio_high, Priority::High),
        (copy.prio_medium, Priority::Medium),
        (copy.prio_low, Priority::Low),
        (copy.prio_none, Priority::None),
    ];
    let pop = anchor_popover(
        anchor,
        192.0,
        count_f32(opts.len()) * 32.0 + 16.0,
        viewport,
        prefer_above,
    );
    draw_popover_surface(ui, pop);
    let mut list = pop.inset(8.0, 8.0);
    for (idx, (lbl, pr)) in opts.into_iter().enumerate() {
        let row = list.cut_top(30.0);
        let active = cur == pr;
        let id = widget_id(("pprio-opt", owner, idx));
        if active {
            ui.out.draw.fill_rect(row, 6.0, p.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row, 6.0, p.glow);
        }
        let mut ri = row.inset(8.0, 0.0);
        ui.out.draw.icon(
            ri.cut_left(18.0),
            icons::FLAG,
            13.0,
            priority_ring_color(&p, pr),
        );
        let _ = ri.cut_left(6.0);
        if active {
            ui.out
                .draw
                .icon(ri.cut_right(16.0), icons::CHECK, 11.0, p.accent);
        }
        ui.out.draw.text(
            ri,
            lbl,
            TextStyle::new(
                12.5,
                if active {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                if active { p.accent } else { p.text },
            ),
        );
        let act = match owner {
            PickerOwner::QuickAdd => Action::QuickAddSetPriority(pr),
            PickerOwner::Detail => Action::SetDetailPriority(pr),
        };
        ui.click_spot(id, row, act, CursorKind::Hand, None);
        let _ = list.cut_top(2.0);
    }
}

fn repeat_preset_options(
    cur_cfg: Option<&notoplus_domain::models::RepeatConfig>,
    date_anchor: NaiveDate,
    locale: LocaleMode,
) -> Vec<(String, u8, bool)> {
    let copy = copy_for(locale);
    let is_vi = locale == LocaleMode::Vi;
    let wd_str = weekday_short(date_anchor.weekday(), is_vi);
    vec![
        (copy.repeat_none.to_string(), 0, cur_cfg.is_none()),
        (
            copy.repeat_daily.to_string(),
            1,
            cur_cfg.is_some_and(|c| c.repeat_unit == RepeatUnit::Day && c.repeat_interval == 1),
        ),
        (
            if is_vi {
                format!("Hàng tuần ({wd_str})")
            } else {
                format!("Weekly (on {wd_str})")
            },
            2,
            cur_cfg.is_some_and(|c| {
                c.repeat_unit == RepeatUnit::Week
                    && c.repeat_interval == 1
                    && !c.skip_weekends.unwrap_or(false)
            }),
        ),
        (
            if is_vi {
                format!("Hàng tháng (ngày {})", date_anchor.day())
            } else {
                format!("Monthly (day {})", date_anchor.day())
            },
            3,
            cur_cfg.is_some_and(|c| c.repeat_unit == RepeatUnit::Month && c.repeat_interval == 1),
        ),
        (
            if is_vi {
                format!("Hàng năm ({}/{})", date_anchor.day(), date_anchor.month())
            } else {
                format!("Yearly ({}/{})", date_anchor.day(), date_anchor.month())
            },
            4,
            cur_cfg.is_some_and(|c| c.repeat_unit == RepeatUnit::Year && c.repeat_interval == 1),
        ),
        (
            if is_vi {
                "Ngày trong tuần (T2–T6)"
            } else {
                "Every weekday (Mon–Fri)"
            }
            .to_string(),
            5,
            cur_cfg.is_some_and(|c| {
                c.repeat_unit == RepeatUnit::Week && c.skip_weekends.unwrap_or(false)
            }),
        ),
    ]
}

pub(crate) fn render_repeat_popover(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    owner: PickerOwner,
    anchor: Rect,
    viewport: Rect,
    prefer_above: bool,
) {
    if owner == PickerOwner::Detail && state.detail_picker.repeat_custom.open {
        render_repeat_custom_builder(ui, state, anchor, viewport);
        return;
    }
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let today = Local::now().date_naive();
    let (cur_cfg, date_anchor) = match owner {
        PickerOwner::QuickAdd => (
            state.quick_add.repeat_config.as_ref(),
            state.quick_add.date_val.unwrap_or(today),
        ),
        PickerOwner::Detail => {
            let task = state
                .detail_draft
                .as_ref()
                .and_then(|d| state.snapshot.tasks.iter().find(|t| t.id == d.task_id));
            (
                task.and_then(|x| x.repeat_config.as_ref()),
                task.and_then(|x| x.scheduled_date.or(x.due_date))
                    .map_or(today, local_ms_to_naive_date),
            )
        }
    };
    let opts = repeat_preset_options(cur_cfg, date_anchor, state.prefs.locale);
    let has_split = owner == PickerOwner::Detail && cur_cfg.is_some();
    let extra = if owner == PickerOwner::Detail {
        if has_split { 72.0 } else { 38.0 }
    } else {
        0.0
    };
    let pop = anchor_popover(
        anchor,
        268.0,
        count_f32(opts.len()) * 32.0 + 16.0 + extra,
        viewport,
        prefer_above,
    );
    draw_popover_surface(ui, pop);
    let mut list = pop.inset(8.0, 8.0);
    for (idx, (lbl, preset, active)) in opts.into_iter().enumerate() {
        let row = list.cut_top(30.0);
        let id = widget_id(("prep-opt", owner, idx));
        if active {
            ui.out.draw.fill_rect(row, 6.0, pal.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row, 6.0, pal.glow);
        }
        let mut ri = row.inset(10.0, 0.0);
        if active {
            ui.out
                .draw
                .icon(ri.cut_right(16.0), icons::CHECK, 11.0, pal.accent);
        }
        ui.out.draw.text(
            ri,
            lbl,
            TextStyle::new(
                12.5,
                if active {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                if active { pal.accent } else { pal.text },
            ),
        );
        ui.click_spot(
            id,
            row,
            Action::PickerRepeatPreset(owner, preset),
            CursorKind::Hand,
            None,
        );
        let _ = list.cut_top(2.0);
    }
    if owner == PickerOwner::Detail {
        let _ = list.cut_top(4.0);
        ui.out.draw.line(
            Point::new(list.x, list.y),
            Point::new(list.right(), list.y),
            1.0,
            pal.hairline,
        );
        let _ = list.cut_top(4.0);
        pill_button(
            ui,
            widget_id("prep-custom-open"),
            list.cut_top(30.0),
            Some(icons::SETTINGS),
            if is_vi {
                "Tuỳ chỉnh lặp lại..."
            } else {
                "Custom repeat..."
            },
            ButtonTone::Ghost,
            Action::OpenRepeatCustomBuilder,
        );
        if has_split && let Some(tid) = state.detail_draft.as_ref().map(|d| d.task_id.clone()) {
            let _ = list.cut_top(4.0);
            pill_button(
                ui,
                widget_id("prep-split-one"),
                list.cut_top(30.0),
                Some(icons::REPEAT),
                copy.confirm_repeat_one,
                ButtonTone::Ghost,
                Action::SplitRecurringOccurrence(tid),
            );
        }
    }
}

fn weekday_short(wd: Weekday, is_vi: bool) -> &'static str {
    match (wd, is_vi) {
        (Weekday::Mon, true) => "T2",
        (Weekday::Tue, true) => "T3",
        (Weekday::Wed, true) => "T4",
        (Weekday::Thu, true) => "T5",
        (Weekday::Fri, true) => "T6",
        (Weekday::Sat, true) => "T7",
        (Weekday::Sun, true) => "CN",
        (Weekday::Mon, false) => "Mon",
        (Weekday::Tue, false) => "Tue",
        (Weekday::Wed, false) => "Wed",
        (Weekday::Thu, false) => "Thu",
        (Weekday::Fri, false) => "Fri",
        (Weekday::Sat, false) => "Sat",
        (Weekday::Sun, false) => "Sun",
    }
}

// ============================================================================
// 5. Searchable Tags (256px) & Searchable Project (256px) Popovers
// ============================================================================

fn collect_filtered_tags(state: &AppState, query_low: &str) -> Vec<String> {
    let mut tags: Vec<String> = state.snapshot.tags.iter().map(|t| t.name.clone()).collect();
    for task in &state.snapshot.tasks {
        if let Some(ts) = &task.tags {
            for name in ts {
                if !tags.iter().any(|x| x.eq_ignore_ascii_case(name)) {
                    tags.push(name.clone());
                }
            }
        }
    }
    tags.sort_by_key(|s| s.to_lowercase());
    tags.into_iter()
        .filter(|t| query_low.is_empty() || t.to_lowercase().contains(query_low))
        .collect()
}

pub(crate) fn render_tags_popover(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    owner: PickerOwner,
    anchor: Rect,
    viewport: Rect,
    prefer_above: bool,
) {
    let pal = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let (search_buf, selected_tags, input_target, show_inline_colors) = match owner {
        PickerOwner::QuickAdd => (
            &state.quick_add.search_buf,
            &state.quick_add.tags,
            InputTarget::QuickAddSearch,
            false,
        ),
        PickerOwner::Detail => (
            &state.detail_picker.search_buf,
            &state.detail_picker.draft_tags,
            InputTarget::DetailPickerSearch,
            state.detail_picker.inline_create_open,
        ),
    };
    let query = search_buf.text().trim().trim_start_matches('#');
    let filtered = collect_filtered_tags(state, &query.to_lowercase());
    let exact_exists = !query.is_empty() && filtered.iter().any(|t| t.eq_ignore_ascii_case(query));

    let pop_h = if show_inline_colors { 366.0 } else { 296.0 };
    let pop = anchor_popover(anchor, 256.0, pop_h, viewport, prefer_above);
    draw_popover_surface(ui, pop);
    let mut inner = pop.inset(10.0, 10.0);

    text_input_box(
        ui,
        widget_id(("input", input_target)),
        inner.cut_top(32.0),
        search_buf,
        if is_vi {
            "Tìm hoặc tạo thẻ..."
        } else {
            "Search or create tag..."
        },
        Action::FocusInput(input_target),
    );
    let _ = inner.cut_top(8.0);

    if owner == PickerOwner::Detail {
        let mut ftr = inner.cut_bottom(30.0);
        let save_r = ftr.cut_right(76.0);
        let _ = ftr.cut_right(6.0);
        let cancel_r = ftr.cut_right(70.0);
        pill_button(
            ui,
            widget_id("ptag-cancel"),
            cancel_r,
            None,
            if is_vi { "Huỷ" } else { "Cancel" },
            ButtonTone::Ghost,
            Action::CloseOverlays,
        );
        pill_button(
            ui,
            widget_id("ptag-save"),
            save_r,
            None,
            if is_vi { "Lưu" } else { "Save" },
            ButtonTone::Primary,
            Action::PickerTagSaveDetail,
        );
        let _ = inner.cut_bottom(6.0);
    }

    if !query.is_empty() && !exact_exists {
        let mut cr_row = inner.cut_top(30.0);
        if owner == PickerOwner::Detail {
            let col_btn = cr_row.cut_right(28.0);
            let cur_col = state
                .detail_picker
                .inline_create_color
                .as_deref()
                .and_then(Color::from_hex)
                .unwrap_or(pal.accent);
            ui.out.draw.circle(
                Point::new(col_btn.cx(), col_btn.cy()),
                7.5,
                Some(cur_col),
                None,
            );
            ui.click_spot(
                widget_id("ptag-col-tog"),
                col_btn,
                Action::PickerToggleInlineCreate,
                CursorKind::Hand,
                None,
            );
            let _ = cr_row.cut_right(4.0);
        }
        let lbl = if is_vi {
            format!("+ Tạo \"#{query}\"")
        } else {
            format!("+ Create \"#{query}\"")
        };
        pill_button(
            ui,
            widget_id(("ptag-create", owner)),
            cr_row,
            None,
            &lbl,
            ButtonTone::Primary,
            Action::PickerTagCreateInline(owner),
        );
        let _ = inner.cut_top(6.0);
        if show_inline_colors {
            render_palette_40_grid(
                ui,
                inner.cut_top(98.0),
                state.detail_picker.inline_create_color.as_deref(),
                "ptag-c40",
                Action::PickerInlineSetColor,
            );
            let _ = inner.cut_top(6.0);
        }
    }

    render_tags_picker_list(ui, state, owner, inner, &filtered, selected_tags, is_vi);
}

fn render_tags_picker_list(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    owner: PickerOwner,
    inner: Rect,
    filtered: &[String],
    selected_tags: &[String],
    is_vi: bool,
) {
    let pal = ui.palette;
    let est_h = count_f32(filtered.len()) * 32.0 + 8.0;
    let sy = ui.register_scroll(widget_id(("ptag-scroll", owner)), inner, est_h);
    ui.push_clip(inner, 4.0);
    let mut cur_y = inner.y - sy;
    if filtered.is_empty() {
        ui.out.draw.text(
            Rect::new(inner.x, cur_y + 12.0, inner.w, 24.0),
            if is_vi {
                "Chưa có thẻ nào"
            } else {
                "No tags yet"
            },
            TextStyle::new(12.0, FontWeight::Regular, pal.muted).align(TextAlign::Center),
        );
    }
    for (idx, tag) in filtered.iter().enumerate() {
        let row = Rect::new(inner.x, cur_y, inner.w, 30.0);
        let on = selected_tags.iter().any(|t| t.eq_ignore_ascii_case(tag));
        let id = widget_id(("ptag-row", owner, idx));
        if on {
            ui.out.draw.fill_rect(row, 6.0, pal.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row, 6.0, pal.glow);
        }
        let mut ri = row.inset(8.0, 0.0);
        let tint = pal.badge_tint(resolve_tag_color(state, tag));
        ui.out.draw.circle(
            Point::new(ri.cut_left(12.0).cx(), row.cy()),
            4.0,
            Some(tint),
            None,
        );
        let _ = ri.cut_left(6.0);
        if on {
            ui.out
                .draw
                .icon(ri.cut_right(16.0), icons::CHECK, 11.0, pal.accent);
        }
        ui.out.draw.text(
            ri,
            format!("#{tag}"),
            TextStyle::new(
                12.5,
                if on {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                pal.text,
            ),
        );
        ui.click_spot(
            id,
            row,
            Action::PickerTagToggle(owner, tag.clone()),
            CursorKind::Hand,
            None,
        );
        cur_y += 32.0;
    }
    ui.pop_clip();
}

pub(crate) fn render_project_popover(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    owner: PickerOwner,
    anchor: Rect,
    viewport: Rect,
    prefer_above: bool,
) {
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let (search_buf, cur_pid, input_target, inline_open) = match owner {
        PickerOwner::QuickAdd => (
            &state.quick_add.search_buf,
            state.quick_add.project_id.as_deref(),
            InputTarget::QuickAddSearch,
            false,
        ),
        PickerOwner::Detail => {
            let pid = state
                .detail_draft
                .as_ref()
                .and_then(|d| state.snapshot.tasks.iter().find(|t| t.id == d.task_id))
                .and_then(|t| t.project_id.as_deref());
            (
                &state.detail_picker.search_buf,
                pid,
                InputTarget::DetailPickerSearch,
                state.detail_picker.inline_create_open,
            )
        }
    };
    let q_low = search_buf.text().trim().to_lowercase();
    let projs: Vec<_> = active_projects(&state.snapshot)
        .into_iter()
        .filter(|pr| q_low.is_empty() || pr.name.to_lowercase().contains(&q_low))
        .collect();

    let pop_h = if inline_open { 420.0 } else { 296.0 };
    let pop = anchor_popover(anchor, 256.0, pop_h, viewport, prefer_above);
    draw_popover_surface(ui, pop);
    let mut inner = pop.inset(10.0, 10.0);

    text_input_box(
        ui,
        widget_id(("input", input_target)),
        inner.cut_top(32.0),
        search_buf,
        if is_vi {
            "Tìm dự án..."
        } else {
            "Search projects..."
        },
        Action::FocusInput(input_target),
    );
    let _ = inner.cut_top(8.0);

    if owner == PickerOwner::Detail {
        let ftr = inner.cut_bottom(30.0);
        pill_button(
            ui,
            widget_id("pproj-inline-tog"),
            ftr,
            Some(icons::ADD),
            if inline_open {
                if is_vi {
                    "Ẩn tạo nhanh"
                } else {
                    "Hide quick create"
                }
            } else if is_vi {
                "Tạo dự án mới"
            } else {
                "New project"
            },
            ButtonTone::Ghost,
            Action::PickerToggleInlineCreate,
        );
        let _ = inner.cut_bottom(6.0);
        if inline_open {
            render_project_inline_creator(ui, state, inner.cut_bottom(198.0), is_vi);
            let _ = inner.cut_bottom(6.0);
        }
    }

    render_project_picker_list(ui, state, owner, inner, &projs, cur_pid);
}

fn render_project_picker_list(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    owner: PickerOwner,
    inner: Rect,
    projs: &[notoplus_domain::models::ProjectRecord],
    cur_pid: Option<&str>,
) {
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let est_h = count_f32(projs.len() + 1) * 32.0 + 8.0;
    let sy = ui.register_scroll(widget_id(("pproj-scroll", owner)), inner, est_h);
    ui.push_clip(inner, 4.0);
    let mut cur_y = inner.y - sy;

    let none_r = Rect::new(inner.x, cur_y, inner.w, 30.0);
    let none_on = cur_pid.is_none();
    let none_id = widget_id(("pproj-none", owner));
    if none_on {
        ui.out.draw.fill_rect(none_r, 6.0, pal.accent_soft);
    } else if ui.is_hovered(none_id) {
        ui.out.draw.fill_rect(none_r, 6.0, pal.glow);
    }
    let mut nri = none_r.inset(8.0, 0.0);
    ui.out
        .draw
        .icon(nri.cut_left(18.0), icons::INBOX, 13.0, pal.muted);
    let _ = nri.cut_left(6.0);
    if none_on {
        ui.out
            .draw
            .icon(nri.cut_right(16.0), icons::CHECK, 11.0, pal.accent);
    }
    ui.out.draw.text(
        nri,
        copy.no_project,
        TextStyle::new(
            12.5,
            if none_on {
                FontWeight::SemiBold
            } else {
                FontWeight::Regular
            },
            if none_on { pal.accent } else { pal.text },
        ),
    );
    ui.click_spot(
        none_id,
        none_r,
        Action::PickerProjectSelect(owner, None),
        CursorKind::Hand,
        None,
    );
    cur_y += 32.0;

    for (idx, pr) in projs.iter().enumerate() {
        let row = Rect::new(inner.x, cur_y, inner.w, 30.0);
        let on = cur_pid == Some(pr.id.as_str());
        let id = widget_id(("pproj-row", owner, idx));
        if on {
            ui.out.draw.fill_rect(row, 6.0, pal.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row, 6.0, pal.glow);
        }
        let mut ri = row.inset(8.0, 0.0);
        let col = pr
            .color
            .as_deref()
            .and_then(Color::from_hex)
            .map_or(pal.accent, |c| pal.badge_tint(c));
        ui.out.draw.icon(
            ri.cut_left(18.0),
            icons::project_icon_glyph(pr.icon.as_deref()),
            13.0,
            col,
        );
        let _ = ri.cut_left(6.0);
        if on {
            ui.out
                .draw
                .icon(ri.cut_right(16.0), icons::CHECK, 11.0, pal.accent);
        }
        ui.out.draw.text(
            ri,
            &pr.name,
            TextStyle::new(
                12.5,
                if on {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                if on { pal.accent } else { pal.text },
            ),
        );
        ui.click_spot(
            id,
            row,
            Action::PickerProjectSelect(owner, Some(pr.id.clone())),
            CursorKind::Hand,
            None,
        );
        cur_y += 32.0;
    }
    ui.pop_clip();
}

fn render_project_inline_creator(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    mut rect: Rect,
    is_vi: bool,
) {
    let p = ui.palette;
    ui.out.draw.line(
        Point::new(rect.x, rect.y),
        Point::new(rect.right(), rect.y),
        1.0,
        p.hairline,
    );
    let _ = rect.cut_top(6.0);
    render_icons_16_grid(
        ui,
        rect.cut_top(62.0),
        state.detail_picker.inline_create_icon.as_deref(),
        "pproj-i16",
        Action::PickerInlineSetIcon,
    );
    let _ = rect.cut_top(4.0);
    render_palette_40_grid(
        ui,
        rect.cut_top(96.0),
        state.detail_picker.inline_create_color.as_deref(),
        "pproj-c40",
        Action::PickerInlineSetColor,
    );
    let _ = rect.cut_top(4.0);
    let name = state.detail_picker.search_buf.text().trim();
    let lbl = if name.is_empty() {
        if is_vi {
            "Nhập tên ở ô trên"
        } else {
            "Type name above"
        }
        .to_string()
    } else if is_vi {
        format!("Tạo \"{name}\"")
    } else {
        format!("Create \"{name}\"")
    };
    pill_button(
        ui,
        widget_id("pproj-inline-submit"),
        rect.cut_top(26.0),
        Some(icons::ADD),
        &lbl,
        ButtonTone::Primary,
        Action::PickerProjectCreateInlineDetail,
    );
}
