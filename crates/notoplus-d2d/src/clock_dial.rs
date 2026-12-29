//! Shared Material 3-style Analog Radial Clock Time Picker for Direct2D surfaces
//! (`apps/tasks-desktop-d2d` and `apps/widget-rust`).
//!
//! Pure dial trigonometry and 12h/24h conversion live alongside the Direct2D painter
//! so both desktop app and desktop widget share a single source of truth.

use crate::color::Color;
use crate::draw::{FontWeight, TextAlign, TextStyle};
use crate::geom::{Point, Rect};
use crate::icons;
use crate::text_edit::TextBuffer;
use crate::ui::{CursorKind, Ui, widget_id};
use crate::widgets::{ButtonTone, icon_button, pill_button, text_input_box};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Converts a 24-hour value (`0..=23`) into `(hour12: 1..=12, is_pm)`.
#[must_use]
pub const fn h24_to_12(hour24: u32) -> (u32, bool) {
    let clamped = hour24 % 24;
    let is_pm = clamped >= 12;
    let h12 = match clamped % 12 {
        0 => 12,
        n => n,
    };
    (h12, is_pm)
}

/// Converts a 12-hour value (`1..=12`) and AM/PM flag into a 24-hour value (`0..=23`).
#[must_use]
pub const fn h12_to_24(hour12: u32, is_pm: bool) -> u32 {
    let base = hour12 % 12;
    if is_pm { base + 12 } else { base }
}

/// Returns the clockwise angle in radians starting from 12 o'clock (`-PI/2`).
#[must_use]
pub fn angle_for_value(value: u32, picking_minutes: bool) -> f32 {
    if picking_minutes {
        let step = f32::from(u8::try_from(value % 60).unwrap_or(0));
        -FRAC_PI_2 + step * (TAU / 60.0)
    } else {
        let slot = f32::from(u8::try_from(value % 12).unwrap_or(0));
        -FRAC_PI_2 + slot * (TAU / 12.0)
    }
}

/// Computes the center point of one of the 12 evenly spaced dial slots (`0` = 12 o'clock).
#[must_use]
pub fn dial_slot_center(center: Point, ring_radius: f32, slot_index: u32) -> Point {
    let angle = -FRAC_PI_2 + f32::from(u8::try_from(slot_index % 12).unwrap_or(0)) * (TAU / 12.0);
    let (sin_a, cos_a) = angle.sin_cos();
    Point::new(
        center.x + ring_radius * cos_a,
        center.y + ring_radius * sin_a,
    )
}

/// Computes the exact selector knob center on the dial ring for either hours or minutes.
#[must_use]
pub fn dial_point_for_value(
    center: Point,
    ring_radius: f32,
    value: u32,
    picking_minutes: bool,
) -> Point {
    let angle = angle_for_value(value, picking_minutes);
    let (sin_a, cos_a) = angle.sin_cos();
    Point::new(
        center.x + ring_radius * cos_a,
        center.y + ring_radius * sin_a,
    )
}

/// Parses manual `HH` and `MM` inputs from keyboard entry mode.
///
/// Supports standard 12-hour input (`1..=12` combined with `is_pm`) and smartly accepts
/// direct 24-hour entries (`0` or `13..=23`) if the user types them.
#[must_use]
pub fn parse_manual_time_inputs(hh_text: &str, mm_text: &str, is_pm: bool) -> Option<(u32, u32)> {
    let hh = hh_text.trim().parse::<u32>().ok()?;
    let mm = mm_text.trim().parse::<u32>().ok()?;
    if mm >= 60 || hh >= 24 {
        return None;
    }
    let h24 = if (1..=12).contains(&hh) {
        h12_to_24(hh, is_pm)
    } else {
        hh
    };
    Some((h24, mm))
}

/// Visual state passed to [`render_radial_clock_picker`].
#[derive(Debug, Clone, Copy)]
pub struct ClockDialState<'a> {
    pub scope_key: &'a str,
    pub hour24: u32,
    pub minute: u32,
    pub picking_minutes: bool,
    pub keyboard_mode: bool,
    pub hh_buf: &'a TextBuffer,
    pub mm_buf: &'a TextBuffer,
}

/// Localized labels passed to [`render_radial_clock_picker`].
#[derive(Debug, Clone, Copy)]
pub struct ClockDialLabels<'a> {
    pub title: &'a str,
    pub hour_hint: &'a str,
    pub minute_hint: &'a str,
    pub keyboard_tip: &'a str,
    pub dial_tip: &'a str,
    pub clear_label: &'a str,
    pub confirm_label: &'a str,
}

/// Callback/action bundle emitted by [`render_radial_clock_picker`].
pub struct ClockDialActions<A, FH, FM> {
    pub on_select_hours: A,
    pub on_select_minutes: A,
    pub on_set_am: A,
    pub on_set_pm: A,
    pub on_pick_hour12: FH,
    pub on_pick_minute: FM,
    pub on_focus_hh: A,
    pub on_focus_mm: A,
    pub on_toggle_keyboard: A,
    pub on_clear: A,
    pub on_confirm: A,
}

/// Recommended popover height for dial vs. keyboard mode.
#[must_use]
pub const fn recommended_clock_height(keyboard_mode: bool, compact: bool) -> f32 {
    match (keyboard_mode, compact) {
        (true, true) => 204.0,
        (true, false) => 222.0,
        (false, true) => 348.0,
        (false, false) => 388.0,
    }
}

/// Renders the unified Material 3-style Analog Radial Clock Time Picker inside `inner`.
pub fn render_radial_clock_picker<A, FH, FM>(
    ui: &mut Ui<'_, A>,
    inner: Rect,
    state: ClockDialState<'_>,
    labels: ClockDialLabels<'_>,
    actions: ClockDialActions<A, FH, FM>,
) where
    FH: FnMut(u32) -> A,
    FM: FnMut(u32) -> A,
{
    let ClockDialActions {
        on_select_hours,
        on_select_minutes,
        on_set_am,
        on_set_pm,
        mut on_pick_hour12,
        mut on_pick_minute,
        on_focus_hh,
        on_focus_mm,
        on_toggle_keyboard,
        on_clear,
        on_confirm,
    } = actions;

    let p = ui.palette;
    let compact = inner.h < 330.0 || inner.w < 252.0;
    let (h12, is_pm) = h24_to_12(state.hour24);
    let mut r = inner;

    // 1. Header title ("Select Time" / "Chọn giờ")
    let title_h = if compact { 20.0 } else { 24.0 };
    ui.out.draw.text(
        r.cut_top(title_h),
        labels.title,
        TextStyle::new(
            if compact { 13.5 } else { 15.0 },
            FontWeight::SemiBold,
            p.text,
        ),
    );
    let _ = r.cut_top(if compact { 6.0 } else { 10.0 });

    // 2. Reserve footer at the bottom so the analog clock face centers cleanly in the middle.
    let footer_h = if compact { 30.0 } else { 32.0 };
    let footer_r = r.cut_bottom(footer_h);
    let _ = r.cut_bottom(if compact { 6.0 } else { 10.0 });

    // 3. Top digital HH : MM + unified stacked AM/PM box
    let top_h = if compact { 54.0 } else { 64.0 };
    let top_r = r.cut_top(top_h);
    let top_geom = compute_top_geometry(top_r, compact);

    if state.keyboard_mode {
        render_keyboard_top_boxes(
            ui,
            top_geom,
            compact,
            state,
            labels,
            on_focus_hh,
            on_focus_mm,
        );
    } else {
        render_dial_top_boxes(
            ui,
            top_geom,
            compact,
            h12,
            state.minute,
            state,
            on_select_hours,
            on_select_minutes,
        );
    }
    ui.out.draw.text(
        top_geom.colon,
        ":",
        TextStyle::new(if compact { 26.0 } else { 30.0 }, FontWeight::Bold, p.text)
            .align(TextAlign::Center),
    );
    render_unified_ampm(
        ui,
        top_geom.ampm,
        state.scope_key,
        is_pm,
        on_set_am,
        on_set_pm,
    );

    let _ = r.cut_top(if compact { 8.0 } else { 12.0 });

    // 4. Center: Analog Radial Clock Face (hidden in keyboard mode for compact direct entry)
    if !state.keyboard_mode {
        render_analog_dial(
            ui,
            r,
            state.scope_key,
            state.picking_minutes,
            h12,
            state.minute,
            &mut on_pick_hour12,
            &mut on_pick_minute,
        );
    }

    // 5. Footer: Left Keyboard <-> Clock toggle icon; Right Clear + OK
    render_clock_footer(
        ui,
        footer_r,
        state,
        labels,
        on_toggle_keyboard,
        on_clear,
        on_confirm,
    );
}

#[derive(Clone, Copy)]
struct TopRowGeometry {
    hh: Rect,
    colon: Rect,
    mm: Rect,
    ampm: Rect,
}

fn compute_top_geometry(top_r: Rect, compact: bool) -> TopRowGeometry {
    let ampm_w = if compact { 46.0 } else { 52.0 };
    let gap_ampm = if compact { 8.0 } else { 12.0 };
    let colon_w = if compact { 14.0 } else { 18.0 };
    let box_w = ((top_r.w - ampm_w - gap_ampm - colon_w) * 0.5).clamp(58.0, 88.0);
    let total_w = box_w * 2.0 + colon_w + gap_ampm + ampm_w;
    let mut row = top_r.center(total_w, top_r.h);
    let hh = row.cut_left(box_w);
    let colon = row.cut_left(colon_w);
    let mm = row.cut_left(box_w);
    let _ = row.cut_left(gap_ampm);
    let ampm = row.cut_left(ampm_w);
    TopRowGeometry {
        hh,
        colon,
        mm,
        ampm,
    }
}

fn render_dial_top_boxes<A>(
    ui: &mut Ui<'_, A>,
    geom: TopRowGeometry,
    compact: bool,
    h12: u32,
    minute: u32,
    state: ClockDialState<'_>,
    on_select_hours: A,
    on_select_minutes: A,
) {
    let p = ui.palette;
    let digit_size = if compact { 26.0 } else { 32.0 };
    let idle_fill = if p.is_dark { p.track } else { p.accent_soft };
    let idle_text = if p.is_dark { p.text } else { p.accent };

    for (box_r, text, active, tag, act) in [
        (
            geom.hh,
            format!("{h12:02}"),
            !state.picking_minutes,
            "hh",
            on_select_hours,
        ),
        (
            geom.mm,
            format!("{minute:02}"),
            state.picking_minutes,
            "mm",
            on_select_minutes,
        ),
    ] {
        let id = widget_id((state.scope_key, "clock-top", tag));
        let bg = if active {
            p.accent
        } else if ui.is_hovered(id) {
            idle_fill.mix(p.accent, 0.14)
        } else {
            idle_fill
        };
        let fg = if active { p.on_accent } else { idle_text };
        ui.out.draw.fill_rect(box_r, 10.0, bg);
        if !active {
            ui.out.draw.stroke_rect(box_r, 10.0, 1.0, p.hairline);
        }
        ui.out.draw.text(
            box_r,
            text,
            TextStyle::new(digit_size, FontWeight::Bold, fg)
                .align(TextAlign::Center)
                .tabular(),
        );
        ui.click_spot(id, box_r, act, CursorKind::Hand, None);
    }
}

fn render_keyboard_top_boxes<A>(
    ui: &mut Ui<'_, A>,
    geom: TopRowGeometry,
    compact: bool,
    state: ClockDialState<'_>,
    labels: ClockDialLabels<'_>,
    on_focus_hh: A,
    on_focus_mm: A,
) {
    let p = ui.palette;
    let input_h = if compact { 34.0 } else { 40.0 };
    let cap_h = 16.0;
    let hh_in = Rect::new(geom.hh.x, geom.hh.y, geom.hh.w, input_h);
    let mm_in = Rect::new(geom.mm.x, geom.mm.y, geom.mm.w, input_h);
    let hh_cap = Rect::new(geom.hh.x, hh_in.bottom() + 3.0, geom.hh.w, cap_h);
    let mm_cap = Rect::new(geom.mm.x, mm_in.bottom() + 3.0, geom.mm.w, cap_h);

    text_input_box(
        ui,
        widget_id((state.scope_key, "kb-hh")),
        hh_in,
        state.hh_buf,
        "09",
        on_focus_hh,
    );
    text_input_box(
        ui,
        widget_id((state.scope_key, "kb-mm")),
        mm_in,
        state.mm_buf,
        "00",
        on_focus_mm,
    );
    ui.out.draw.text(
        hh_cap,
        labels.hour_hint,
        TextStyle::new(11.0, FontWeight::Medium, p.muted).align(TextAlign::Center),
    );
    ui.out.draw.text(
        mm_cap,
        labels.minute_hint,
        TextStyle::new(11.0, FontWeight::Medium, p.muted).align(TextAlign::Center),
    );
}

fn render_unified_ampm<A>(
    ui: &mut Ui<'_, A>,
    ampm_r: Rect,
    scope_key: &str,
    is_pm: bool,
    morning_act: A,
    evening_act: A,
) {
    let p = ui.palette;
    let border_col = if p.is_dark {
        p.line
    } else {
        p.accent.alpha(0.55)
    };
    let surface_bg = if p.is_dark {
        p.track
    } else {
        Color::TRANSPARENT
    };
    ui.out.draw.fill_rect(ampm_r, 10.0, surface_bg);
    ui.out.draw.stroke_rect(ampm_r, 10.0, 1.2, border_col);

    let inner = ampm_r.inset(2.0, 2.0);
    let half_h = inner.h * 0.5;
    let am_r = Rect::new(inner.x, inner.y, inner.w, half_h);
    let pm_r = Rect::new(inner.x, inner.y + half_h, inner.w, half_h);
    ui.out.draw.line(
        Point::new(ampm_r.x + 1.0, inner.y + half_h),
        Point::new(ampm_r.right() - 1.0, inner.y + half_h),
        1.0,
        border_col,
    );

    let inactive_fg = if p.is_dark { p.text } else { p.accent };
    for (seg_r, lbl, active, tag, act) in [
        (am_r, "AM", !is_pm, "am", morning_act),
        (pm_r, "PM", is_pm, "pm", evening_act),
    ] {
        let id = widget_id((scope_key, "clock-ampm", tag));
        if active {
            ui.out.draw.fill_rect(seg_r, 7.0, p.accent);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(seg_r, 7.0, p.glow);
        }
        ui.out.draw.text(
            seg_r,
            lbl,
            TextStyle::new(
                12.0,
                FontWeight::SemiBold,
                if active { p.on_accent } else { inactive_fg },
            )
            .align(TextAlign::Center),
        );
        ui.click_spot(id, seg_r, act, CursorKind::Hand, None);
    }
}

fn render_analog_dial<A, FH, FM>(
    ui: &mut Ui<'_, A>,
    area: Rect,
    scope_key: &str,
    picking_minutes: bool,
    h12: u32,
    minute: u32,
    on_pick_hour12: &mut FH,
    on_pick_minute: &mut FM,
) where
    FH: FnMut(u32) -> A,
    FM: FnMut(u32) -> A,
{
    let p = ui.palette;
    let dial_diameter = area.w.min(area.h).clamp(156.0, 224.0);
    let dial_r = dial_diameter * 0.5;
    let center = Point::new(area.cx(), area.cy());
    let knob_r = (dial_r * 0.185).clamp(14.0, 18.0);
    let ring_r = (dial_r - knob_r - 5.0).max(40.0);

    // Dial background circle
    let dial_bg = if p.is_dark { p.card } else { p.accent_soft };
    ui.out
        .draw
        .circle(center, dial_r, Some(dial_bg), Some((1.0, p.hairline)));

    // Selector hand line + center pivot dot + active selector knob
    let selected_value = if picking_minutes { minute } else { h12 };
    let knob_pt = dial_point_for_value(center, ring_r, selected_value, picking_minutes);
    ui.out.draw.line(center, knob_pt, 2.0, p.accent);
    ui.out.draw.circle(center, 4.0, Some(p.accent), None);
    ui.out.draw.circle(knob_pt, knob_r, Some(p.accent), None);

    // When an off-5 exact minute (e.g. 23) is active, mark the knob center with a crisp dot.
    if picking_minutes && !minute.is_multiple_of(5) {
        ui.out.draw.circle(knob_pt, 3.0, Some(p.on_accent), None);
    }

    // 12 radial numbers clockwise from 12 o'clock
    let num_size = if dial_diameter < 180.0 { 12.0 } else { 13.5 };
    for slot in 0..12_u32 {
        let pt = dial_slot_center(center, ring_r, slot);
        let hit_r = Rect::new(pt.x - knob_r, pt.y - knob_r, knob_r * 2.0, knob_r * 2.0);
        let (lbl, is_active, act) = if picking_minutes {
            let mm = slot * 5;
            (format!("{mm:02}"), minute == mm, on_pick_minute(mm))
        } else {
            let hh = if slot == 0 { 12 } else { slot };
            (format!("{hh}"), h12 == hh, on_pick_hour12(hh))
        };
        let id = widget_id((scope_key, "dial-slot", picking_minutes, slot));
        if !is_active && ui.is_hovered(id) {
            ui.out.draw.circle(pt, knob_r, Some(p.glow), None);
        }
        ui.out.draw.text(
            hit_r,
            lbl,
            TextStyle::new(
                num_size,
                if is_active {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Medium
                },
                if is_active { p.on_accent } else { p.text },
            )
            .align(TextAlign::Center)
            .tabular(),
        );
        ui.click_spot(id, hit_r, act, CursorKind::Hand, None);
    }
}

fn render_clock_footer<A>(
    ui: &mut Ui<'_, A>,
    mut footer_r: Rect,
    state: ClockDialState<'_>,
    labels: ClockDialLabels<'_>,
    on_toggle_keyboard: A,
    on_clear: A,
    on_confirm: A,
) {
    let toggle_glyph = if state.keyboard_mode {
        icons::CLOCK
    } else {
        icons::KEYBOARD
    };
    let toggle_tip = if state.keyboard_mode {
        labels.dial_tip
    } else {
        labels.keyboard_tip
    };
    icon_button(
        ui,
        widget_id((state.scope_key, "clock-kb-toggle")),
        footer_r.cut_left(32.0),
        toggle_glyph,
        15.0,
        state.keyboard_mode,
        toggle_tip,
        on_toggle_keyboard,
    );

    let ok_w = (ui.measure(labels.confirm_label, 13.0, FontWeight::SemiBold, false) + 28.0)
        .clamp(56.0, 88.0);
    pill_button(
        ui,
        widget_id((state.scope_key, "clock-ok")),
        footer_r.cut_right(ok_w),
        None,
        labels.confirm_label,
        ButtonTone::Primary,
        on_confirm,
    );
    let _ = footer_r.cut_right(6.0);
    let clear_w = (ui.measure(labels.clear_label, 13.0, FontWeight::SemiBold, false) + 22.0)
        .clamp(64.0, 96.0);
    pill_button(
        ui,
        widget_id((state.scope_key, "clock-clear")),
        footer_r.cut_right(clear_w),
        None,
        labels.clear_label,
        ButtonTone::Ghost,
        on_clear,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::{Color, GlassPalette};
    use crate::draw::{ApproxTextMeasurer, DrawCmd};
    use crate::ui::UiState;

    #[test]
    fn h24_to_12_and_back_roundtrips_all_24_hours() {
        for h24 in 0..24_u32 {
            let (h12, is_pm) = h24_to_12(h24);
            assert!((1..=12).contains(&h12), "h12 out of range for {h24}: {h12}");
            assert_eq!(is_pm, h24 >= 12);
            assert_eq!(h12_to_24(h12, is_pm), h24);
        }
        assert_eq!(h24_to_12(0), (12, false));
        assert_eq!(h24_to_12(12), (12, true));
        assert_eq!(h24_to_12(13), (1, true));
        assert_eq!(h24_to_12(23), (11, true));
    }

    #[test]
    fn dial_slot_center_hits_cardinal_positions() {
        let c = Point::new(100.0, 100.0);
        let r = 80.0;
        let top = dial_slot_center(c, r, 0);
        let right = dial_slot_center(c, r, 3);
        let bottom = dial_slot_center(c, r, 6);
        let left = dial_slot_center(c, r, 9);
        assert!((top.x - 100.0).abs() < 0.01 && (top.y - 20.0).abs() < 0.01);
        assert!((right.x - 180.0).abs() < 0.01 && (right.y - 100.0).abs() < 0.01);
        assert!((bottom.x - 100.0).abs() < 0.01 && (bottom.y - 180.0).abs() < 0.01);
        assert!((left.x - 20.0).abs() < 0.01 && (left.y - 100.0).abs() < 0.01);
    }

    #[test]
    fn dial_point_for_value_supports_exact_non_multiple_of_five_minutes() {
        let c = Point::new(100.0, 100.0);
        let r = 80.0;
        let m15 = dial_point_for_value(c, r, 15, true);
        let m23 = dial_point_for_value(c, r, 23, true);
        assert!((m15.x - 180.0).abs() < 0.01 && (m15.y - 100.0).abs() < 0.01);
        // 23 minutes lies strictly in the bottom-right quadrant (between 15 and 30).
        assert!(m23.x > 100.0 && m23.y > 100.0);
    }

    #[test]
    fn parse_manual_time_inputs_handles_12h_24h_and_rejects_invalid_bounds() {
        assert_eq!(parse_manual_time_inputs("01", "00", true), Some((13, 0)));
        assert_eq!(parse_manual_time_inputs("12", "30", false), Some((0, 30)));
        assert_eq!(parse_manual_time_inputs("12", "05", true), Some((12, 5)));
        assert_eq!(parse_manual_time_inputs("14", "23", false), Some((14, 23)));
        assert_eq!(parse_manual_time_inputs("0", "45", true), Some((0, 45)));
        assert_eq!(parse_manual_time_inputs("24", "00", false), None);
        assert_eq!(parse_manual_time_inputs("09", "60", false), None);
        assert_eq!(parse_manual_time_inputs("", "15", false), None);
        assert_eq!(parse_manual_time_inputs("ab", "cd", false), None);
    }

    #[test]
    fn render_radial_clock_picker_emits_dial_circles_hand_line_and_12_slots() {
        let mut ui_state = UiState::default();
        let measurer = ApproxTextMeasurer;
        let palette = GlassPalette::build(false, Color::rgb_u8(0x47, 0x72, 0xFA), 0.7);
        let mut ui: Ui<'_, u32> = Ui::new(
            palette,
            Rect::new(0.0, 0.0, 304.0, 388.0),
            &mut ui_state,
            &measurer,
        );
        let hh = TextBuffer::from_text("01", false);
        let mm = TextBuffer::from_text("00", false);
        render_radial_clock_picker(
            &mut ui,
            Rect::new(14.0, 14.0, 276.0, 360.0),
            ClockDialState {
                scope_key: "test-clock",
                hour24: 13,
                minute: 0,
                picking_minutes: false,
                keyboard_mode: false,
                hh_buf: &hh,
                mm_buf: &mm,
            },
            ClockDialLabels {
                title: "Select Time",
                hour_hint: "Hour",
                minute_hint: "Minute",
                keyboard_tip: "Keyboard",
                dial_tip: "Clock",
                clear_label: "Clear",
                confirm_label: "OK",
            },
            ClockDialActions {
                on_select_hours: 1,
                on_select_minutes: 2,
                on_set_am: 3,
                on_set_pm: 4,
                on_pick_hour12: |h| 100 + h,
                on_pick_minute: |m| 200 + m,
                on_focus_hh: 5,
                on_focus_mm: 6,
                on_toggle_keyboard: 7,
                on_clear: 8,
                on_confirm: 9,
            },
        );
        let out = ui.finish();
        let circle_count = out
            .draw
            .commands()
            .iter()
            .filter(|cmd| matches!(cmd, DrawCmd::Circle { .. }))
            .count();
        let line_count = out
            .draw
            .commands()
            .iter()
            .filter(|cmd| matches!(cmd, DrawCmd::Line { .. }))
            .count();
        assert!(circle_count >= 3, "expected dial + pivot + knob circles");
        assert!(line_count >= 2, "expected AM/PM divider + clock hand line");
        let dial_spots = out
            .spots
            .iter()
            .filter(|s| s.action.is_some_and(|a| (101..=112).contains(&a)))
            .count();
        assert_eq!(dial_spots, 12, "expected 12 clickable hour slots on dial");
    }
}
