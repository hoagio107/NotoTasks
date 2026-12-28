//! Centralized Smooth-aligned frosted-glass UI primitives (14px cards, pills, inputs, charts).

use crate::color::Color;
use crate::draw::{FontWeight, TextAlign, TextStyle};
use crate::geom::{Point, Rect};
use crate::icons;
use crate::text_edit::TextBuffer;
use crate::ui::{CursorKind, HitSpot, TextInputGeometry, Ui, widget_id};

pub const CARD_RADIUS: f32 = 14.0;
pub const CONTROL_RADIUS: f32 = 9.0;
pub const PILL_RADIUS: f32 = 999.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonTone {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

/// Draws the canonical 14px translucent glass card with 1px hairline border.
pub fn draw_card_14<A>(ui: &mut Ui<'_, A>, rect: Rect, hovered: bool) {
    let p = ui.palette;
    let fill = if hovered { p.card_hover } else { p.card };
    ui.out.draw.fill_rect(rect, CARD_RADIUS, fill);
    ui.out.draw.stroke_rect(rect, CARD_RADIUS, 1.0, p.line);
}

/// Draws a floating elevated popover surface with soft shadow, 1px specular rim, and opaque hit blocker.
pub fn draw_popover_surface<A>(ui: &mut Ui<'_, A>, rect: Rect) {
    let p = ui.palette;
    let shadow_alpha = if p.is_dark { 0.42 } else { 0.16 };
    ui.out.draw.shadow(
        rect,
        CARD_RADIUS,
        10.0,
        5.0,
        Color::BLACK.alpha(shadow_alpha),
    );
    if p.popover_uses_wallpaper {
        ui.out.draw.wallpaper_backdrop(rect, CARD_RADIUS);
    }
    ui.out.draw.fill_rect(rect, CARD_RADIUS, p.popover);
    ui.out.draw.stroke_rect(rect, CARD_RADIUS, 1.0, p.rim);
    ui.block_surface(
        widget_id(("popover_block", rect.x.to_bits(), rect.y.to_bits())),
        rect,
    );
}

/// Renders a standardized rounded pill button with hover & press states.
pub fn pill_button<A>(
    ui: &mut Ui<'_, A>,
    id: u64,
    rect: Rect,
    icon: Option<&str>,
    label: &str,
    tone: ButtonTone,
    action: A,
) {
    let p = ui.palette;
    let hovered = ui.is_hovered(id);
    let pressed = ui.is_pressed(id);
    let (bg, fg, border) = match tone {
        ButtonTone::Primary => {
            let base = if pressed {
                p.accent.mix(Color::BLACK, 0.14)
            } else if hovered {
                p.accent.mix(Color::WHITE, 0.10)
            } else {
                p.accent
            };
            (base, p.on_accent, Color::TRANSPARENT)
        }
        ButtonTone::Secondary => {
            let base = if pressed {
                p.raised
            } else if hovered {
                p.card_hover
            } else {
                p.track
            };
            (base, p.text, p.line)
        }
        ButtonTone::Ghost => {
            let base = if pressed {
                p.raised
            } else if hovered {
                p.glow
            } else {
                Color::TRANSPARENT
            };
            (base, p.text, Color::TRANSPARENT)
        }
        ButtonTone::Danger => {
            let base = if pressed {
                p.danger.alpha(0.32)
            } else if hovered {
                p.danger.alpha(0.22)
            } else {
                p.danger.alpha(0.14)
            };
            (base, p.danger, p.danger.alpha(0.32))
        }
    };
    let radius = (rect.h * 0.5).min(CONTROL_RADIUS);
    ui.out.draw.fill_rect(rect, radius, bg);
    if border.a > 0.001 {
        ui.out.draw.stroke_rect(rect, radius, 1.0, border);
    }

    let text_w = ui.measure(label, 13.0, FontWeight::SemiBold, false);
    let icon_w = if icon.is_some() { 18.0 } else { 0.0 };
    let gap = if icon.is_some() && !label.is_empty() {
        6.0
    } else {
        0.0
    };
    let total_w = (icon_w + gap + text_w).min(rect.w - 16.0);
    let mut x = rect.cx() - total_w * 0.5;
    if let Some(gl) = icon {
        ui.out
            .draw
            .icon(Rect::new(x, rect.y, 16.0, rect.h), gl, 13.0, fg);
        x += 16.0 + gap;
    }
    if !label.is_empty() {
        let label_w = (rect.right() - 8.0 - x).max(0.0);
        ui.out.draw.text(
            Rect::new(x, rect.y, label_w, rect.h),
            label,
            TextStyle::new(13.0, FontWeight::SemiBold, fg),
        );
    }
    ui.click_spot(id, rect, action, CursorKind::Hand, None);
}

/// Renders a square/rounded icon-only button with tooltip.
pub fn icon_button<A>(
    ui: &mut Ui<'_, A>,
    id: u64,
    rect: Rect,
    glyph: &str,
    size: f32,
    active: bool,
    tooltip: &str,
    action: A,
) {
    let p = ui.palette;
    let hovered = ui.is_hovered(id);
    let pressed = ui.is_pressed(id);
    let bg = if active {
        p.accent_soft
    } else if pressed {
        p.raised
    } else if hovered {
        p.glow
    } else {
        Color::TRANSPARENT
    };
    let fg = if active {
        p.accent
    } else if hovered {
        p.text
    } else {
        p.dim
    };
    ui.out.draw.fill_rect(rect, 8.0, bg);
    ui.out.draw.icon(rect, glyph, size, fg);
    ui.click_spot(
        id,
        rect,
        action,
        CursorKind::Hand,
        Some(tooltip.to_string()),
    );
}

/// Renders a Smooth-style spring-animated pill toggle switch.
pub fn switch_control<A>(ui: &mut Ui<'_, A>, id: u64, rect: Rect, checked: bool, action: A) {
    let p = ui.palette;
    let t = ui
        .state
        .spring_value(widget_id(("sw", id)), if checked { 1.0 } else { 0.0 })
        .clamp(0.0, 1.0);
    let pill = rect.center(40.0, 22.0);
    let bg = p.track.mix(p.accent, t);
    ui.out.draw.fill_rect(pill, 11.0, bg);
    if !checked {
        ui.out.draw.stroke_rect(pill, 11.0, 1.0, p.line);
    }
    let knob_x = pill.x + 11.0 + t * 18.0;
    let knob_col = if checked {
        p.on_accent
    } else if p.is_dark {
        p.text
    } else {
        Color::WHITE
    };
    let knob_stroke = if !checked && !p.is_dark {
        Some((1.0, p.line))
    } else {
        None
    };
    ui.out.draw.circle(
        Point::new(knob_x, pill.cy()),
        7.5,
        Some(knob_col),
        knob_stroke,
    );
    ui.click_spot(id, rect, action, CursorKind::Hand, None);
}

/// Renders a Smooth-style segmented control with gliding spring active pill.
pub fn segmented_control<A: Clone>(
    ui: &mut Ui<'_, A>,
    group_id: u64,
    rect: Rect,
    items: &[(&str, A)],
    selected_idx: usize,
) {
    if items.is_empty() {
        return;
    }
    let p = ui.palette;
    ui.out.draw.fill_rect(rect, 10.0, p.well);
    ui.out.draw.stroke_rect(rect, 10.0, 1.0, p.line);

    let inner = rect.inset(3.0, 3.0);
    let count_u32 = u32::try_from(items.len()).unwrap_or(1);
    #[expect(
        clippy::cast_precision_loss,
        reason = "Segmented control item count is always small (< 10)"
    )]
    let seg_w = inner.w / (count_u32 as f32);
    let target_idx = u32::try_from(selected_idx.min(items.len() - 1)).unwrap_or(0);
    #[expect(
        clippy::cast_precision_loss,
        reason = "Segmented control index is always small"
    )]
    let anim_idx = ui
        .state
        .spring_value(widget_id(("seg", group_id)), target_idx as f32);
    let thumb = Rect::new(inner.x + anim_idx * seg_w, inner.y, seg_w, inner.h);
    ui.out.draw.fill_rect(thumb, 7.0, p.raised);
    ui.out.draw.stroke_rect(thumb, 7.0, 1.0, p.rim.alpha(0.35));

    for (idx, (label, action)) in items.iter().enumerate() {
        let idx_u32 = u32::try_from(idx).unwrap_or(0);
        #[expect(
            clippy::cast_precision_loss,
            reason = "Segmented control index is always small"
        )]
        let cell = Rect::new(inner.x + (idx_u32 as f32) * seg_w, inner.y, seg_w, inner.h);
        let is_sel = idx == selected_idx;
        let fg = if is_sel { p.text } else { p.dim };
        let weight = if is_sel {
            FontWeight::SemiBold
        } else {
            FontWeight::Regular
        };
        ui.out.draw.text(
            cell.inset(4.0, 0.0),
            *label,
            TextStyle::new(12.5, weight, fg).align(TextAlign::Center),
        );
        ui.click_spot(
            widget_id(("seg_item", group_id, idx)),
            cell,
            action.clone(),
            CursorKind::Hand,
            None,
        );
    }
}

/// Renders a sidebar navigation row with icon, label, and optional tabular count badge.
#[expect(
    clippy::too_many_arguments,
    reason = "Sidebar item accepts icon, color accent, badge count, selection state, and action"
)]
pub fn sidebar_nav_item<A>(
    ui: &mut Ui<'_, A>,
    id: u64,
    rect: Rect,
    glyph: &str,
    icon_tint: Option<Color>,
    label: &str,
    badge: Option<usize>,
    selected: bool,
    action: A,
) {
    let p = ui.palette;
    let hovered = ui.is_hovered(id);
    if selected {
        ui.out.draw.fill_rect(rect, 9.0, p.accent_soft);
        ui.out.draw.fill_rect(
            Rect::new(rect.x + 2.0, rect.y + 7.0, 3.0, (rect.h - 14.0).max(4.0)),
            1.5,
            p.accent,
        );
    } else if hovered {
        ui.out.draw.fill_rect(rect, 9.0, p.glow);
    }

    let mut row = rect.inset(10.0, 0.0);
    let ico_rect = row.cut_left(22.0);
    let ico_col = icon_tint.unwrap_or(if selected { p.accent } else { p.dim });
    ui.out.draw.icon(ico_rect, glyph, 14.0, ico_col);
    let _ = row.cut_left(6.0);

    if let Some(n) = badge
        && n > 0
    {
        let badge_str = n.to_string();
        let badge_r = row.cut_right(30.0);
        ui.out.draw.text(
            badge_r,
            badge_str,
            TextStyle::new(
                11.5,
                FontWeight::Medium,
                if selected { p.accent } else { p.muted },
            )
            .align(TextAlign::Right)
            .tabular(),
        );
    }

    ui.out.draw.text(
        row,
        label,
        TextStyle::new(
            13.0,
            if selected {
                FontWeight::SemiBold
            } else {
                FontWeight::Regular
            },
            if selected { p.text } else { p.dim },
        ),
    );
    ui.click_spot(id, rect, action, CursorKind::Hand, None);
}

/// Renders a priority/completion task checkbox circle with crisp vector checkmark.
pub fn checkbox_circle<A>(
    ui: &mut Ui<'_, A>,
    id: u64,
    rect: Rect,
    checked: bool,
    ring_color: Color,
    action: A,
) {
    let p = ui.palette;
    let center = Point::new(rect.cx(), rect.cy());
    if checked {
        ui.out.draw.circle(center, 8.5, Some(p.accent), None);
        ui.out.draw.icon(rect, icons::CHECK, 10.0, p.on_accent);
    } else {
        let fill = if ui.is_hovered(id) {
            ring_color.alpha(0.16)
        } else {
            Color::TRANSPARENT
        };
        ui.out
            .draw
            .circle(center, 8.5, Some(fill), Some((1.7, ring_color)));
    }
    ui.click_spot(id, rect, action, CursorKind::Hand, None);
}

/// Renders a priority/completion task rounded-square checkbox (`16×16`, `r=4px`, 2px priority ring
/// + subtle tint) matching GPUI Fern `task_row.rs` 1:1.
pub fn checkbox_square<A>(
    ui: &mut Ui<'_, A>,
    id: u64,
    rect: Rect,
    checked: bool,
    ring_color: Color,
    action: A,
) {
    let p = ui.palette;
    let box_r = rect.center(16.0, 16.0);
    if checked {
        ui.out.draw.fill_rect(box_r, 4.0, p.accent);
        ui.out.draw.icon(box_r, icons::CHECK, 10.0, p.on_accent);
    } else {
        let fill = if ui.is_hovered(id) {
            ring_color.alpha(0.18)
        } else {
            ring_color.alpha(0.08)
        };
        ui.out.draw.fill_rect(box_r, 4.0, fill);
        ui.out.draw.stroke_rect(box_r, 4.0, 1.8, ring_color);
    }
    ui.click_spot(id, rect, action, CursorKind::Hand, None);
}

/// Renders a 4px mini rounded progress bar with right-aligned tabular `%` label
/// matching GPUI `projects_panel.rs` & `habits.rs`.
pub fn progress_bar_4px<A>(
    ui: &mut Ui<'_, A>,
    rect: Rect,
    done: usize,
    total: usize,
    accent: Color,
) {
    if total == 0 || rect.is_empty() {
        return;
    }
    let p = ui.palette;
    let done_f = f32::from(u16::try_from(done.min(usize::from(u16::MAX))).unwrap_or(0));
    let total_f = f32::from(u16::try_from(total.min(usize::from(u16::MAX))).unwrap_or(1)).max(1.0);
    let ratio = (done_f / total_f).clamp(0.0, 1.0);
    let pct = (done.saturating_mul(100) / total).min(100);
    let is_complete = done >= total;
    let fill_col = if is_complete { p.success } else { accent };
    let mut row = rect;
    let pct_r = row.cut_right(32.0);
    let _ = row.cut_right(6.0);
    let track_r = Rect::new(row.x, row.cy() - 2.0, row.w.max(8.0), 4.0);
    ui.out.draw.fill_rect(track_r, 2.0, p.track);
    let fill_w = (track_r.w * ratio).max(if ratio > 0.0 { 4.0 } else { 0.0 });
    if fill_w > 0.5 {
        ui.out
            .draw
            .fill_rect(Rect::new(track_r.x, track_r.y, fill_w, 4.0), 2.0, fill_col);
    }
    ui.out.draw.text(
        pct_r,
        format!("{pct}%"),
        TextStyle::new(
            11.0,
            FontWeight::Medium,
            if is_complete { p.success } else { p.muted },
        )
        .align(TextAlign::Right)
        .tabular(),
    );
}

/// Draws GPUI `focus.rs` vivid Orange (`#FF5C00`) to Amber (`#FFA812`) 270° Focus Circular Gauge
/// (`135°` to `405°`) with glowing white-ring + orange-dot tip knob.
pub fn focus_orange_amber_gauge<A>(
    ui: &mut Ui<'_, A>,
    center: Point,
    radius: f32,
    stroke: f32,
    progress: f32,
) {
    let p = ui.palette;
    let start_deg = 135.0_f32;
    let total_sweep = 270.0_f32;
    let clamped = if progress.is_finite() {
        progress.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let track_col = if p.is_dark {
        Color::rgba(1.0, 1.0, 1.0, 0.09)
    } else {
        Color::rgba(0.05, 0.07, 0.14, 0.09)
    };
    ui.out.draw.ring_arc(
        center,
        radius,
        stroke,
        start_deg,
        total_sweep,
        track_col,
        None,
    );

    let orange = Color::rgb_u8(255, 92, 0);
    let amber = Color::rgb_u8(255, 168, 18);
    if clamped > 0.002 {
        const SEGMENTS: u16 = 36;
        let seg_sweep = (total_sweep * clamped) / f32::from(SEGMENTS);
        for i in 0..SEGMENTS {
            let t = (f32::from(i) + 0.5) / f32::from(SEGMENTS);
            let a0 = start_deg + f32::from(i) * seg_sweep;
            let col = orange.mix(amber, t * clamped);
            ui.out.draw.ring_arc(
                center,
                radius,
                stroke,
                a0,
                (seg_sweep + 1.2).min(total_sweep),
                col,
                None,
            );
        }
    }

    let tip_rad = (start_deg + total_sweep * clamped).to_radians();
    let tip = Point::new(
        center.x + radius * tip_rad.cos(),
        center.y + radius * tip_rad.sin(),
    );
    let scale = (radius / 136.0).clamp(0.45, 1.3);
    let halo = Color::BLACK.alpha(if p.is_dark { 0.36 } else { 0.12 });
    let outer_ring = if p.is_dark { p.popover } else { Color::WHITE };
    let inner_dot = Color::rgb_u8(255, 100, 0);
    ui.out.draw.circle(
        Point::new(tip.x, tip.y + 2.0 * scale),
        17.0 * scale,
        Some(halo),
        None,
    );
    ui.out
        .draw
        .circle(tip, 15.0 * scale, Some(outer_ring), None);
    ui.out.draw.circle(tip, 8.2 * scale, Some(inner_dot), None);
}

/// Renders a single-line or multi-line translucent text input with Vietnamese IME preedit underline & caret.
pub fn text_input_box<A>(
    ui: &mut Ui<'_, A>,
    id: u64,
    rect: Rect,
    buf: &TextBuffer,
    placeholder: &str,
    focus_action: A,
) {
    text_input_styled(
        ui,
        id,
        rect,
        buf,
        placeholder,
        13.0,
        FontWeight::Regular,
        true,
        focus_action,
    );
}

struct TextOverlayCtx<'a> {
    display: &'a str,
    sel_range: std::ops::Range<usize>,
    comp_range: Option<std::ops::Range<usize>>,
    caret_byte: usize,
    font_size: f32,
    weight: FontWeight,
    focused: bool,
}

/// Canonical line height for multiline text inputs matching `TextBuffer::hit_test_offset`.
#[must_use]
pub fn multiline_line_height(font_size: f32) -> f32 {
    (font_size * 1.42).max(16.0)
}

/// Computes a compact borderless height for multiline text inputs so the gap between the last
/// line of text and the focus underline matches single-line title and subtask inputs.
#[must_use]
pub fn borderless_multiline_height(line_count: usize, font_size: f32) -> f32 {
    let lines = f32::from(u16::try_from(line_count.clamp(1, usize::from(u16::MAX))).unwrap_or(1));
    lines * multiline_line_height(font_size) + 8.0
}

fn draw_multiline_text_and_overlays<A>(ui: &mut Ui<'_, A>, inner: Rect, ctx: &TextOverlayCtx<'_>) {
    let p = ui.palette;
    let display = ctx.display;
    let line_h = multiline_line_height(ctx.font_size);
    let lines = TextBuffer::line_ranges(display);
    for (idx, range) in lines.iter().enumerate() {
        let idx_f = f32::from(u16::try_from(idx.min(usize::from(u16::MAX))).unwrap_or(0));
        let ly = inner.y + idx_f * line_h;
        if ly > inner.bottom() {
            break;
        }
        let line_slice = &display[range.clone()];
        let line_rect = Rect::new(inner.x, ly, inner.w, line_h);

        if ctx.focused && ctx.sel_range.start < ctx.sel_range.end {
            let s0 = ctx.sel_range.start.max(range.start);
            let s1 = ctx.sel_range.end.min(range.end);
            if s0 < s1 || (s0 == s1 && ctx.sel_range.end > range.end && s0 == range.end) {
                let x0 = inner.x
                    + ui.measure(&display[range.start..s0], ctx.font_size, ctx.weight, false);
                let x1 = inner.x
                    + ui.measure(&display[range.start..s1], ctx.font_size, ctx.weight, false);
                let sel_r = Rect::new(x0, ly + 1.0, (x1 - x0).max(5.0), line_h - 2.0);
                ui.out.draw.fill_rect(sel_r, 3.0, p.accent.alpha(0.32));
            }
        }

        if !line_slice.is_empty() {
            ui.out.draw.text(
                line_rect,
                line_slice,
                TextStyle::new(ctx.font_size, ctx.weight, p.text),
            );
        }

        if let Some(cr) = &ctx.comp_range {
            let c0 = cr.start.max(range.start);
            let c1 = cr.end.min(range.end);
            if c0 < c1 {
                let x0 = inner.x
                    + ui.measure(&display[range.start..c0], ctx.font_size, ctx.weight, false);
                let x1 = inner.x
                    + ui.measure(&display[range.start..c1], ctx.font_size, ctx.weight, false);
                let uy = (ly + line_h - 2.0).min(inner.bottom() - 1.0);
                ui.out.draw.line(
                    Point::new(x0, uy),
                    Point::new(x1.max(x0 + 4.0), uy),
                    1.6,
                    p.accent,
                );
            }
        }

        if ctx.focused && ctx.caret_byte >= range.start && ctx.caret_byte <= range.end {
            let safe_end = if display.is_char_boundary(ctx.caret_byte) {
                ctx.caret_byte
            } else {
                range.end
            };
            let cx = (inner.x
                + ui.measure(
                    &display[range.start..safe_end],
                    ctx.font_size,
                    ctx.weight,
                    false,
                ))
            .min(inner.right() - 2.0);
            let caret_h = (ctx.font_size + 4.0).min(line_h);
            let caret_r = Rect::new(cx, ly + (line_h - caret_h) * 0.5, 1.5, caret_h);
            ui.out.active_caret_rect = Some(caret_r);
            if ui.state.caret_blink_visible {
                ui.out.draw.fill_rect(caret_r, 0.75, p.accent);
            }
        }
    }
}

fn draw_single_line_text_and_overlays<A>(
    ui: &mut Ui<'_, A>,
    id: u64,
    inner: Rect,
    ctx: &TextOverlayCtx<'_>,
) -> f32 {
    let p = ui.palette;
    let display = ctx.display;
    let safe_caret = ctx.caret_byte.min(display.len());
    let caret_prefix = if display.is_char_boundary(safe_caret) {
        &display[..safe_caret]
    } else {
        display
    };
    let caret_px = ui.measure(caret_prefix, ctx.font_size, ctx.weight, false);
    let total_px = ui.measure(display, ctx.font_size, ctx.weight, false);
    let mut scroll_x = ui.state.text_scroll_x.get(&id).copied().unwrap_or(0.0);
    let max_scroll = (total_px - (inner.w - 8.0)).max(0.0);
    if ctx.focused {
        if caret_px - scroll_x > inner.w - 8.0 {
            scroll_x = caret_px - (inner.w - 8.0);
        } else if caret_px - scroll_x < 0.0 {
            scroll_x = caret_px;
        }
    } else {
        scroll_x = 0.0;
    }
    scroll_x = scroll_x.clamp(0.0, max_scroll);
    ui.state.text_scroll_x.insert(id, scroll_x);

    let text_x = inner.x - scroll_x;
    if ctx.focused && ctx.sel_range.start < ctx.sel_range.end {
        let s0 = ctx.sel_range.start.min(display.len());
        let s1 = ctx.sel_range.end.min(display.len());
        if display.is_char_boundary(s0) && display.is_char_boundary(s1) {
            let prefix_w = ui.measure(&display[..s0], ctx.font_size, ctx.weight, false);
            let sel_w = ui.measure(&display[s0..s1], ctx.font_size, ctx.weight, false);
            let sel_r = Rect::new(
                text_x + prefix_w,
                inner.y + 3.0,
                sel_w.max(4.0),
                (inner.h - 6.0).max(ctx.font_size + 2.0),
            );
            ui.out.draw.fill_rect(sel_r, 3.0, p.accent.alpha(0.32));
        }
    }
    let draw_w = total_px.max(inner.w) + 24.0;
    ui.out.draw.text(
        Rect::new(text_x, inner.y, draw_w, inner.h),
        display,
        TextStyle::new(ctx.font_size, ctx.weight, p.text),
    );
    if let Some(cr) = &ctx.comp_range {
        let c0 = cr.start.min(display.len());
        let c1 = cr.end.min(display.len());
        if display.is_char_boundary(c0) && display.is_char_boundary(c1) {
            let x0 = text_x + ui.measure(&display[..c0], ctx.font_size, ctx.weight, false);
            let x1 = text_x + ui.measure(&display[..c1], ctx.font_size, ctx.weight, false);
            let uy = (inner.cy() + ctx.font_size * 0.68).min(inner.bottom() - 2.0);
            ui.out.draw.line(
                Point::new(x0, uy),
                Point::new(x1.max(x0 + 4.0), uy),
                1.6,
                p.accent,
            );
        }
    }
    if ctx.focused {
        let cx = (text_x + caret_px).clamp(inner.x, inner.right() - 2.0);
        let caret_h = (ctx.font_size + 5.0).min(inner.h.max(12.0));
        let caret_r = Rect::new(cx, inner.cy() - caret_h * 0.5, 1.5, caret_h);
        ui.out.active_caret_rect = Some(caret_r);
        if ui.state.caret_blink_visible {
            ui.out.draw.fill_rect(caret_r, 0.75, p.accent);
        }
    }
    scroll_x
}

/// Renders a borderless text input matching GPUI `Input::new(...).appearance(false)` for headings & Quick Add.
#[expect(
    clippy::too_many_arguments,
    reason = "Styled text input takes font size, weight, chrome flag, buffer, placeholder, and action"
)]
pub fn text_input_styled<A>(
    ui: &mut Ui<'_, A>,
    id: u64,
    rect: Rect,
    buf: &TextBuffer,
    placeholder: &str,
    font_size: f32,
    weight: FontWeight,
    draw_box: bool,
    focus_action: A,
) {
    let p = ui.palette;
    let focused = ui.is_focused(id);
    let hovered = ui.is_hovered(id);
    if draw_box {
        let border = if focused {
            p.accent
        } else if hovered {
            p.rim.alpha(0.45)
        } else {
            p.line
        };
        ui.out.draw.fill_rect(rect, CONTROL_RADIUS, p.well);
        ui.out.draw.stroke_rect(
            rect,
            CONTROL_RADIUS,
            if focused { 1.5 } else { 1.0 },
            border,
        );
    } else if focused {
        ui.out.draw.line(
            Point::new(rect.x, rect.bottom() - 1.0),
            Point::new(rect.right(), rect.bottom() - 1.0),
            1.4,
            p.accent.alpha(0.65),
        );
    }

    let inner = if draw_box {
        rect.inset(10.0, 4.0)
    } else {
        rect.inset(2.0, 2.0)
    };
    let (display, comp_range, caret_byte) = buf.display_text_and_ranges();

    ui.push_clip(inner, 4.0);
    let mut scroll_x = 0.0_f32;
    if display.is_empty() {
        if buf.is_multiline() {
            let line_h = multiline_line_height(font_size);
            let ph_rect = Rect::new(inner.x, inner.y, inner.w, line_h.min(inner.h));
            ui.out.draw.text(
                ph_rect,
                placeholder,
                TextStyle::new(font_size, weight, p.muted),
            );
            if focused {
                let caret_h = (font_size + 4.0).min(line_h).min(inner.h.max(12.0));
                let caret_r = Rect::new(inner.x, inner.y + (line_h - caret_h) * 0.5, 1.5, caret_h);
                ui.out.active_caret_rect = Some(caret_r);
                if ui.state.caret_blink_visible {
                    ui.out.draw.fill_rect(caret_r, 0.75, p.accent);
                }
            }
        } else {
            ui.out.draw.text(
                inner,
                placeholder,
                TextStyle::new(font_size, weight, p.muted),
            );
            if focused {
                let caret_h = (font_size + 5.0).min(inner.h.max(12.0));
                let caret_r = Rect::new(inner.x, inner.cy() - caret_h * 0.5, 1.5, caret_h);
                ui.out.active_caret_rect = Some(caret_r);
                if ui.state.caret_blink_visible {
                    ui.out.draw.fill_rect(caret_r, 0.75, p.accent);
                }
            }
        }
    } else {
        let ctx = TextOverlayCtx {
            display: &display,
            sel_range: buf.selection_range(),
            comp_range,
            caret_byte,
            font_size,
            weight,
            focused,
        };
        if buf.is_multiline() {
            draw_multiline_text_and_overlays(ui, inner, &ctx);
        } else {
            scroll_x = draw_single_line_text_and_overlays(ui, id, inner, &ctx);
        }
    }
    ui.pop_clip();

    ui.state.text_input_boxes.insert(
        id,
        TextInputGeometry {
            inner,
            font_size,
            weight,
            multiline: buf.is_multiline(),
            scroll_x,
        },
    );

    ui.add_spot(HitSpot {
        id,
        rect,
        action: Some(focus_action),
        alt_action: None,
        hover_action: None,
        cursor: CursorKind::IBeam,
        tooltip: None,
        is_text_input: true,
        drag_source: None,
        drop_target: None,
        layer: 0,
    });
}

/// Renders the active tooltip pill at top layer (clamped inside viewport).
pub fn render_tooltip_overlay<A>(
    ui: &mut Ui<'_, A>,
    text: &str,
    anchor: Rect,
    dot_color: Option<Color>,
) {
    if text.is_empty() {
        return;
    }
    let p = ui.palette;
    let text_w = ui.measure(text, 11.5, FontWeight::Medium, false);
    let dot_w = if dot_color.is_some() { 14.0 } else { 0.0 };
    let tw = (text_w + dot_w + 18.0).clamp(44.0, 280.0);
    let th = 26.0;
    let raw_x = anchor.cx() - tw * 0.5;
    let raw_y = if anchor.y > ui.viewport.y + th + 12.0 {
        anchor.y - th - 6.0
    } else {
        anchor.bottom() + 6.0
    };
    let r = Rect::new(raw_x, raw_y, tw, th).clamp_to(ui.viewport, 8.0);
    ui.out.draw.shadow(
        r,
        7.0,
        6.0,
        3.0,
        Color::BLACK.alpha(if p.is_dark { 0.40 } else { 0.14 }),
    );
    ui.out.draw.fill_rect(r, 7.0, p.popover);
    ui.out.draw.stroke_rect(r, 7.0, 1.0, p.rim);
    let mut inner = r.inset(9.0, 0.0);
    if let Some(dc) = dot_color {
        let d = inner.cut_left(10.0);
        ui.out
            .draw
            .circle(Point::new(d.cx(), d.cy()), 3.5, Some(dc), None);
        let _ = inner.cut_left(4.0);
    }
    ui.out.draw.text(
        inner,
        text,
        TextStyle::new(11.5, FontWeight::Medium, p.text),
    );
}

/// Renders a translucent floating drag ghost pill following the cursor during an active drag.
pub fn render_drag_ghost<A>(ui: &mut Ui<'_, A>, pos: Point, label: &str) {
    if label.is_empty() {
        return;
    }
    let p = ui.palette;
    let w = (ui.measure(label, 12.5, FontWeight::SemiBold, false) + 28.0).clamp(96.0, 240.0);
    let r = Rect::new(pos.x + 12.0, pos.y - 16.0, w, 32.0).clamp_to(ui.viewport, 6.0);
    ui.out
        .draw
        .shadow(r, 9.0, 8.0, 4.0, Color::BLACK.alpha(0.32));
    ui.out.draw.fill_rect(r, 9.0, p.popover.alpha(0.94));
    ui.out.draw.stroke_rect(r, 9.0, 1.2, p.accent);
    ui.out.draw.text(
        r.inset(12.0, 0.0),
        label,
        TextStyle::new(12.5, FontWeight::SemiBold, p.text),
    );
}

/// Renders an interactive continuous horizontal slider (`0.0..=1.0`) with clickable/draggable track.
pub fn slider_control<A>(ui: &mut Ui<'_, A>, id: u64, rect: Rect, ratio: f32, on_click_action: A) {
    let p = ui.palette;
    let t = if ratio.is_finite() {
        ratio.clamp(0.0, 1.0)
    } else {
        0.5
    };
    let track = Rect::new(
        rect.x + 8.0,
        rect.cy() - 2.5,
        (rect.w - 16.0).max(12.0),
        5.0,
    );
    ui.out.draw.fill_rect(track, 2.5, p.track);
    let fill_w = (track.w * t).max(4.0);
    ui.out
        .draw
        .fill_rect(Rect::new(track.x, track.y, fill_w, 5.0), 2.5, p.accent);
    let knob_x = track.x + track.w * t;
    let knob_r = if ui.is_hovered(id) || ui.is_pressed(id) {
        8.0
    } else {
        7.0
    };
    ui.out.draw.circle(
        Point::new(knob_x, track.cy()),
        knob_r,
        Some(if p.is_dark { p.text } else { Color::WHITE }),
        Some((1.5, p.accent)),
    );
    ui.click_spot(id, rect, on_click_action, CursorKind::Hand, None);
}

/// Renders a compact tinted semantic chip/badge with guaranteed readable contrast.
pub fn badge_chip<A>(ui: &mut Ui<'_, A>, rect: Rect, text: &str, tint: Color) {
    ui.out.draw.fill_rect(rect, rect.h * 0.5, tint.alpha(0.16));
    ui.out.draw.text(
        rect.inset(7.0, 0.0),
        text,
        TextStyle::new(11.5, FontWeight::Medium, tint)
            .align(TextAlign::Center)
            .tabular(),
    );
}

/// Renders a horizontal Direct2D bar chart inside `rect`.
pub fn draw_bar_chart<A>(ui: &mut Ui<'_, A>, rect: Rect, bars: &[(&str, f32, Color)]) {
    if bars.is_empty() || rect.is_empty() {
        return;
    }
    let p = ui.palette;
    let max_val = bars
        .iter()
        .map(|b| if b.1.is_finite() { b.1.max(0.0) } else { 0.0 })
        .fold(1.0_f32, f32::max);
    let label_h = 20.0;
    let chart_h = (rect.h - label_h - 8.0).max(16.0);
    let n = u32::try_from(bars.len()).unwrap_or(1);
    #[expect(
        clippy::cast_precision_loss,
        reason = "Chart bar counts are bounded (< 64)"
    )]
    let slot_w = rect.w / (n as f32);
    let bar_w = (slot_w * 0.56).clamp(8.0, 34.0);

    for (idx, (label, val, col)) in bars.iter().enumerate() {
        let idx_u32 = u32::try_from(idx).unwrap_or(0);
        #[expect(clippy::cast_precision_loss, reason = "Chart bar index is bounded")]
        let cx = rect.x + ((idx_u32 as f32) + 0.5) * slot_w;
        let ratio = (if val.is_finite() { val.max(0.0) } else { 0.0 } / max_val).clamp(0.0, 1.0);
        let h = (chart_h * ratio).max(if ratio > 0.0 { 4.0 } else { 2.0 });
        let bar_r = Rect::new(cx - bar_w * 0.5, rect.y + chart_h - h, bar_w, h);
        ui.out.draw.fill_rect(bar_r, 5.0, *col);
        ui.out.draw.text(
            Rect::new(cx - slot_w * 0.5, rect.y + chart_h + 4.0, slot_w, label_h),
            *label,
            TextStyle::new(11.0, FontWeight::Regular, p.dim)
                .align(TextAlign::Center)
                .tabular(),
        );
    }
}
