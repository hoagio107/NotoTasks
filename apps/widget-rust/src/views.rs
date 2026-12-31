pub(crate) mod header_and_list;
pub(crate) mod layouts;
pub(crate) mod mode_and_detail;
pub(crate) mod quick_add_view;
pub(crate) mod settings_view;

use crate::actions::{ActiveOverlay, WidgetAction};
use crate::delegate::WidgetApp;
use notoplus_d2d::color::Color;
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::ui::{Ui, widget_id};
use notoplus_d2d::widgets::render_tooltip_overlay;
use notoplus_domain::models::{GlassMode, Priority, WidgetLayoutStyle, WidgetViewMode};

pub(crate) fn priority_color(priority: Priority, p: &notoplus_d2d::color::GlassPalette) -> Color {
    match priority {
        Priority::Urgent => p.urgent,
        Priority::High => p.high,
        Priority::Medium => p.medium,
        Priority::Low => p.low,
        Priority::None => p.muted,
    }
}

pub(crate) fn parse_hex_color(hex: Option<&str>, fallback: Color) -> Color {
    hex.and_then(Color::from_hex).unwrap_or(fallback)
}

pub(crate) fn zoom_percent_u32(zoom: f32) -> u32 {
    let clamped = zoom.clamp(0.5, 2.0);
    let mut pct = 50_u32;
    let target = (clamped * 100.0).round();
    while pct < 200 && f32::from(u16::try_from(pct).unwrap_or(100)) < target {
        pct += 1;
    }
    pct
}

pub(crate) fn tint_percent_u32(tint: f32) -> u32 {
    let clamped = tint.clamp(0.35, 1.0);
    let mut pct = 35_u32;
    let target = (clamped * 100.0).round();
    while pct < 100 && f32::from(u16::try_from(pct).unwrap_or(68)) < target {
        pct += 1;
    }
    pct
}

/// Renders the entire Direct2D Desktop Widget frame across Layers 0–3.
pub(crate) fn render_widget_frame(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp) {
    let p = ui.palette;
    let vp = ui.viewport;

    // Layer 0: Distinct 3-mode frosted glass canvas matching nototasks-d2d (`Solid`, `Wallpaper`, `Live`).
    // Use 0.0 fill radius so Windows 11 `DWMWCP_ROUND` clips seamlessly, then paint Smooth's exact
    // 1px vertical-gradient glass pill rim (`0.16 -> 0.048` dark / `0.70 -> 0.21` light, single 0.5px inset).
    ui.set_layer(0);
    if app.effective_glass_mode() == GlassMode::Solid {
        ui.out.draw.fill_rect(vp, 0.0, p.solid);
    } else if app.uses_wallpaper_backdrop() {
        let (top_mul, bot_mul) = if p.is_dark {
            (0.78, 0.86)
        } else {
            (0.90, 0.94)
        };
        let top_a = (p.tint_top.a * top_mul).clamp(0.28, 0.86);
        let bot_a = (p.tint_bottom.a * bot_mul).clamp(0.34, 0.90);
        ui.out
            .draw
            .fill_gradient(vp, 0.0, p.tint_top.alpha(top_a), p.tint_bottom.alpha(bot_a));
    } else {
        ui.out
            .draw
            .fill_gradient(vp, 0.0, p.tint_top, p.tint_bottom);
    }
    layouts::render_card_style_overlay(ui, vp, app.state.config.card_style);
    ui.out
        .draw
        .stroke_gradient(vp, 8.0, 1.0, p.rim, p.rim_bottom);

    // Layer 1: Header + customizable widget layout body + optional bottom-right (+) FAB.
    ui.set_layer(1);
    let mut area = vp.inset(10.0, 8.0);
    let header_r = area.cut_top(40.0);
    header_and_list::render_header(ui, app, header_r);

    let layout = app.state.config.layout_style;
    let is_habits = app.state.config.view_mode == WidgetViewMode::Habits;
    let show_week = is_habits
        || (app.state.config.view_mode == WidgetViewMode::Timeline
            && layout == WidgetLayoutStyle::WeekAgenda);
    if show_week {
        let _ = area.cut_top(4.0);
        let strip_r = area.cut_top(if app.state.config.show_lunar {
            66.0
        } else {
            54.0
        });
        header_and_list::render_week_strip(ui, app, strip_r);
    }

    let _ = area.cut_top(6.0);
    ui.out.draw.line(
        Point::new(area.x, area.y),
        Point::new(area.right(), area.y),
        1.0,
        p.hairline,
    );
    let _ = area.cut_top(6.0);

    let list_r = area;
    if is_habits {
        header_and_list::render_habits_list(ui, app, list_r);
    } else {
        match layout {
            WidgetLayoutStyle::WeekAgenda | WidgetLayoutStyle::StandardList => {
                header_and_list::render_tasks_list(ui, app, list_r);
            }
            WidgetLayoutStyle::Compact => layouts::render_compact_layout(ui, app, list_r),
            WidgetLayoutStyle::TodaySchedule => {
                layouts::render_today_schedule_layout(ui, app, list_r);
            }
            WidgetLayoutStyle::NextTask => layouts::render_next_task_layout(ui, app, list_r),
            WidgetLayoutStyle::MonthSplit => layouts::render_month_split_layout(ui, app, list_r),
            WidgetLayoutStyle::MonthGrid => layouts::render_month_grid_layout(ui, app, list_r),
            WidgetLayoutStyle::CompletedChart => {
                layouts::render_completed_chart_layout(ui, app, list_r);
            }
        }
    }

    let show_fab = !matches!(
        layout,
        WidgetLayoutStyle::TodaySchedule
            | WidgetLayoutStyle::NextTask
            | WidgetLayoutStyle::CompletedChart
    ) || is_habits;
    if show_fab && app.overlay == ActiveOverlay::None && !app.quick_add.modal_open {
        quick_add_view::render_fab(ui, vp, false);
    }

    // Layer 2: Active Modal / Floating Popovers (Mode Menu, Settings, Detail, or Quick Add + 8 sub-popovers).
    ui.set_layer(2);
    if app.quick_add.modal_open {
        quick_add_view::render_quick_add_overlay(ui, app, vp);
    } else {
        match app.overlay {
            ActiveOverlay::None => {}
            ActiveOverlay::ModeMenu => {
                render_scrim(ui, vp, WidgetAction::DismissOverlay);
                mode_and_detail::render_mode_menu(ui, app, vp);
            }
            ActiveOverlay::Settings => {
                render_scrim(ui, vp, WidgetAction::DismissOverlay);
                settings_view::render_settings_popover(ui, app, vp);
            }
            ActiveOverlay::Detail => {
                render_scrim(ui, vp, WidgetAction::DismissOverlay);
                mode_and_detail::render_detail_popover(ui, app, vp);
            }
        }
    }

    // Layer 3: Crisp floating hover tooltips (after hover dwell >= 0.45s).
    ui.set_layer(3);
    if let Some(hid) = ui.state.hovered_id
        && ui.state.hover_elapsed >= 0.45
        && let Some(spot) = ui.out.spots.iter().rev().find(|s| s.id == hid)
        && let Some(tip) = spot.tooltip.clone()
    {
        let anchor = spot.rect;
        render_tooltip_overlay(ui, &tip, anchor, None);
    }
}

pub(crate) fn render_scrim(ui: &mut Ui<'_, WidgetAction>, vp: Rect, dismiss: WidgetAction) {
    let scrim = if ui.palette.is_dark {
        Color::BLACK.alpha(0.32)
    } else {
        Color::BLACK.alpha(0.14)
    };
    ui.out.draw.fill_rect(vp, 0.0, scrim);
    ui.click_spot(
        widget_id("widget-overlay-scrim"),
        vp,
        dismiss,
        notoplus_d2d::ui::CursorKind::Arrow,
        None,
    );
}
