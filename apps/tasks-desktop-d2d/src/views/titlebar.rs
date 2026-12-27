//! Dedicated frosted-glass top titlebar (`34px`) with:
//! - Left: Exact `NotoTasks` APK vector logo (`#201E1E` rounded badge + white 2-wing + dot mark) + wordmark
//! - Center: Sleek frosted Search Bar pill (`Ctrl+K`) opening the global Search Modal
//! - Right: Glowing traffic-light controls in Windows order `[Minimize | Maximize/Restore | Close]`
//!   (with native Windows 11 Snap Layouts `HTMAXBUTTON` on Maximize and zero inner icons).
//!
//! Shares `p.rail_bg` seamlessly with the Left Icon Rail (zero bottom border under the titlebar).

use crate::actions::Action;
use crate::state::AppState;
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::models::LocaleMode;

pub(crate) const TITLEBAR_HEIGHT: f32 = 34.0;

struct LampSpec {
    key: &'static str,
    rest: Color,
    lit: Color,
    halo: Color,
    tooltip: &'static str,
    action: Action,
}

/// Draws the exact `NotoTasks` APK launcher logo (`#201E1E` badge + white tilted left wing,
/// bottom dot, and right wing) using infinite-resolution Direct2D vector geometry.
fn render_nototasks_logo(ui: &mut Ui<'_, Action>, rect: Rect, active: bool) {
    let p = ui.palette;
    let alpha = if active { 1.0 } else { 0.68 };
    let badge_bg = Color::rgb_u8(32, 30, 30).alpha(alpha);
    let rim = if p.is_dark {
        Color::WHITE.alpha(0.16 * alpha)
    } else {
        Color::BLACK.alpha(0.14 * alpha)
    };
    ui.out.draw.fill_rect(rect, 5.5, badge_bg);
    ui.out.draw.stroke_rect(rect, 5.5, 0.8, rim);

    let s = rect.w.min(rect.h);
    let ox = rect.cx() - s * 0.5;
    let oy = rect.cy() - s * 0.5;
    let fg = Color::WHITE.alpha(alpha);

    // Exact normalized proportions measured from `app-nototasks/src/main/res/mipmap-xxxhdpi/ic_launcher.png`.
    ui.out.draw.ellipse(
        Point::new(ox + 0.2614 * s, oy + 0.5042 * s),
        0.1473 * s,
        0.0534 * s,
        45.0,
        fg,
    );
    ui.out.draw.circle(
        Point::new(ox + 0.4423 * s, oy + 0.6667 * s),
        0.0521 * s,
        Some(fg),
        None,
    );
    ui.out.draw.ellipse(
        Point::new(ox + 0.6783 * s, oy + 0.4494 * s),
        0.2247 * s,
        0.0535 * s,
        -45.0,
        fg,
    );
}

fn render_titlebar_search_bar(ui: &mut Ui<'_, Action>, state: &AppState, bar_rect: Rect) {
    let p = ui.palette;
    let strings = desktop_strings_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;

    let left_limit = bar_rect.x + 128.0;
    let right_limit = bar_rect.right() - 96.0;
    let max_avail = right_limit - left_limit;
    if max_avail < 120.0 {
        return;
    }

    let w = (bar_rect.w * 0.34).clamp(160.0, 380.0).min(max_avail);
    let x = (bar_rect.cx() - w * 0.5).clamp(left_limit, right_limit - w);
    // Sit at y=[6..28] so the centered search pill stays cleanly below the 6px top resize border.
    let pill = Rect::new(x, bar_rect.y + 6.0, w, 22.0);
    let id = widget_id("titlebar-search");
    let hovered = ui.is_hovered(id);
    let open = state.search_modal_open;

    let bg = if open {
        p.accent_soft
    } else if hovered {
        p.card_hover
    } else {
        p.card
    };
    let border = if open || hovered {
        p.accent.alpha(0.55)
    } else {
        p.hairline
    };
    ui.out.draw.fill_rect(pill, 7.0, bg);
    ui.out.draw.stroke_rect(pill, 7.0, 1.0, border);

    let mut inner = pill.inset(8.0, 0.0);
    let ico_r = inner.cut_left(16.0);
    ui.out.draw.icon(
        ico_r,
        icons::SEARCH,
        11.5,
        if open || hovered { p.accent } else { p.muted },
    );
    let _ = inner.cut_left(4.0);

    if w >= 220.0 {
        let kbd_r = inner.cut_right(42.0).center(42.0, 16.0);
        ui.out.draw.fill_rect(kbd_r, 4.0, p.track);
        ui.out.draw.text(
            kbd_r,
            "Ctrl+K",
            TextStyle::new(9.5, FontWeight::Medium, p.dim)
                .align(TextAlign::Center)
                .tabular(),
        );
        let _ = inner.cut_right(6.0);
    }

    let placeholder = match (is_vi, w >= 250.0) {
        (true, true) => "Tìm kiếm công việc, dự án...",
        (true, false) => "Tìm kiếm...",
        (false, true) => "Search tasks, projects...",
        (false, false) => "Search...",
    };
    ui.out.draw.text(
        inner,
        placeholder,
        TextStyle::new(
            11.5,
            FontWeight::Regular,
            if open { p.text } else { p.muted },
        ),
    );

    ui.click_spot(
        id,
        pill,
        Action::ToggleSearchModal,
        CursorKind::Hand,
        Some(strings.rail_search.to_string()),
    );
}

fn render_single_lamp(ui: &mut Ui<'_, Action>, spec: &LampSpec, center: Point, rest_alpha: f32) {
    let p = ui.palette;
    let base_r = 6.0;
    let id = widget_id(("titlebar", spec.key));
    let glow_id = widget_id(("titlebar-glow", spec.key));
    let hovered = ui.is_hovered(id);
    let pressed = ui.is_pressed(id);
    let spring_glow = ui
        .state
        .spring_value(glow_id, if hovered { 1.0 } else { 0.0 })
        .clamp(0.0, 1.0);
    // Guarantee instant visual ignition on the first hovered frame, then bloom smoothly via spring.
    let glow = if hovered {
        spring_glow.max(0.55)
    } else {
        spring_glow
    };

    // Hit target sits inside y=[6..28] so it never collides with the 6px top resize border.
    let hit_r = Rect::new(center.x - 10.0, center.y - 11.0, 20.0, 22.0);
    if glow > 0.02 {
        // 4-step feathered optical bloom so the lit lamp glows smoothly without hard ring edges.
        let boost = if p.is_dark { 1.0 } else { 1.08 };
        for (extra_r, alpha) in [(6.4, 0.08), (4.4, 0.14), (2.6, 0.22), (1.3, 0.30)] {
            ui.out.draw.circle(
                center,
                base_r + extra_r * glow,
                Some(spec.halo.alpha((alpha * boost * glow).min(0.45))),
                None,
            );
        }
    }

    let core_r = if pressed {
        base_r - 0.35
    } else {
        base_r + 0.45 * glow
    };
    let fill_col = if pressed {
        spec.lit.mix(spec.rest, 0.28)
    } else {
        spec.rest.alpha(rest_alpha).mix(spec.lit, glow)
    };
    let rim_col = if glow > 0.05 {
        spec.lit
            .mix(Color::WHITE, 0.58)
            .alpha((0.20 + 0.52 * glow).min(0.82))
    } else if p.is_dark {
        Color::WHITE.alpha(0.16)
    } else {
        Color::BLACK.alpha(0.14)
    };
    ui.out
        .draw
        .circle(center, core_r, Some(fill_col), Some((0.9, rim_col)));

    if glow > 0.10 && !pressed {
        ui.out.draw.circle(
            Point::new(center.x - 1.5, center.y - 1.5),
            1.9,
            Some(Color::WHITE.alpha(0.42 * glow)),
            None,
        );
    }

    if spec.action == Action::WindowToggleMaximize {
        ui.set_maximize_button_rect(hit_r);
    }
    ui.click_spot(
        id,
        hit_r,
        spec.action.clone(),
        CursorKind::Hand,
        Some(spec.tooltip.to_string()),
    );
}

fn render_window_traffic_lights(ui: &mut Ui<'_, Action>, state: &AppState, right_area: Rect) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let max_tip = match (is_vi, state.window_is_maximized) {
        (true, true) => "Khôi phục",
        (true, false) => "Phóng to",
        (false, true) => "Restore",
        (false, false) => "Maximize",
    };

    // Strict Windows top-right order (left -> right): Minimize, Maximize/Restore, Close.
    let specs = [
        LampSpec {
            key: "win-tl-min",
            rest: Color::rgb_u8(204, 152, 42),
            lit: Color::rgb_u8(255, 198, 46),
            halo: Color::rgb_u8(255, 206, 68),
            tooltip: if is_vi { "Thu nhỏ" } else { "Minimize" },
            action: Action::WindowMinimize,
        },
        LampSpec {
            key: "win-tl-max",
            rest: Color::rgb_u8(42, 158, 66),
            lit: Color::rgb_u8(52, 218, 86),
            halo: Color::rgb_u8(66, 232, 102),
            tooltip: max_tip,
            action: Action::WindowToggleMaximize,
        },
        LampSpec {
            key: "win-tl-close",
            rest: Color::rgb_u8(204, 72, 66),
            lit: Color::rgb_u8(255, 92, 84),
            halo: Color::rgb_u8(255, 102, 94),
            tooltip: if is_vi { "Đóng" } else { "Close" },
            action: Action::WindowClose,
        },
    ];

    let spacing = 20.0;
    let cy = right_area.cy();
    // Anchor the rightmost (Close) dot 16px from the right edge so it stays clear of the 6px resize border.
    let first_cx = right_area.right() - 16.0 - spacing * 2.0;
    let rest_alpha = match (state.window_active, p.is_dark) {
        (false, true) => 0.34,
        (false, false) => 0.40,
        (true, true) => 0.56,
        (true, false) => 0.68,
    };

    for (idx, spec) in specs.iter().enumerate() {
        let idx_f = f32::from(u8::try_from(idx).unwrap_or(0));
        render_single_lamp(
            ui,
            spec,
            Point::new(first_cx + idx_f * spacing, cy),
            rest_alpha,
        );
    }
}

/// Renders the full-width frosted titlebar (`34px`) at the top of the window on Layer 3 so
/// window drag, centered search bar, and all 3 glowing lamps stay interactive above Layer 2 modals.
pub(crate) fn render_titlebar(ui: &mut Ui<'_, Action>, state: &AppState, rect: Rect) {
    let p = ui.palette;
    ui.set_layer(3);

    // Seamless outer shell frame matching the Left Icon Rail (NO bottom border across the titlebar).
    ui.out.draw.fill_rect(rect, 0.0, p.rail_bg);

    // Left: Exact NotoTasks APK logo + wordmark.
    let logo_r = Rect::new(rect.x + 12.0, rect.cy() - 10.0, 20.0, 20.0);
    render_nototasks_logo(ui, logo_r, state.window_active);
    let title_col = if state.window_active { p.dim } else { p.muted };
    ui.out.draw.text(
        Rect::new(rect.x + 39.0, rect.y, 110.0, rect.h),
        "NotoTasks",
        TextStyle::new(12.5, FontWeight::SemiBold, title_col),
    );

    // Center: Sleek frosted Search Bar pill opening Search Modal.
    render_titlebar_search_bar(ui, state, rect);

    // Right: Glowing traffic-light controls (Minimize | Maximize | Close).
    let controls_r = Rect::new(rect.right() - 84.0, rect.y, 84.0, rect.h);
    render_window_traffic_lights(ui, state, controls_r);

    // Entire titlebar except the interactive search bar & 3 traffic lights acts as HTCAPTION drag zone.
    ui.add_caption(rect);
    ui.set_layer(0);
}
