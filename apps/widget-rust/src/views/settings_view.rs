//! Independent Direct2D Widget Settings popover matching main `NotoTasks` Desktop's full Appearance
//! settings (Theme, Dark Shade, Glass Mode, Tint slider, Motion, Wallpaper/Preset Accent, 50–200% Zoom)
//! alongside Widget behavior controls (Hide Completed, Lock on Desktop, Startup, VI/EN, Open Desktop App).

use crate::actions::WidgetAction;
use crate::delegate::WidgetApp;
use crate::views::{tint_percent_u32, zoom_percent_u32};
use notoplus_d2d::color::{Color, accent_for_preset};
use notoplus_d2d::draw::{FontWeight, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, draw_popover_surface, icon_button, pill_button, segmented_control, slider_control,
    switch_control,
};
use notoplus_domain::i18n::{WidgetStrings, strings_for};
use notoplus_domain::models::{
    AccentPreset, DarkShade, GLASS_TINT_MAX, GLASS_TINT_MIN, GlassMode, LocaleMode, MotionMode,
    ThemeMode, WidgetCardStyle, WidgetConfig, WidgetLayoutStyle,
};

fn section_label(ui: &mut Ui<'_, WidgetAction>, r: Rect, label: &str) {
    ui.out.draw.text(
        r,
        label,
        TextStyle::new(11.0, FontWeight::SemiBold, ui.palette.muted),
    );
}

fn toggle_row(
    ui: &mut Ui<'_, WidgetAction>,
    key: &str,
    mut r: Rect,
    label: &str,
    checked: bool,
    action: WidgetAction,
) {
    let sw = r.cut_right(44.0).center(42.0, 22.0);
    switch_control(ui, widget_id(("w-set-sw", key)), sw, checked, action);
    ui.out.draw.text(
        r,
        label,
        TextStyle::new(12.5, FontWeight::Medium, ui.palette.text),
    );
}

pub(crate) fn render_settings_popover(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, vp: Rect) {
    let p = ui.palette;
    let cfg = &app.state.config;
    let strings = strings_for(cfg.locale);
    let is_vi = cfg.locale == LocaleMode::Vi;

    let pop_w = (vp.w - 20.0).clamp(260.0, 344.0);
    let pop_h = (vp.h - 60.0).clamp(260.0, 560.0);
    let pop_r = Rect::new(vp.right() - pop_w - 10.0, vp.y + 48.0, pop_w, pop_h).clamp_to(vp, 8.0);
    draw_popover_surface(ui, pop_r);

    let mut inner = pop_r.inset(12.0, 10.0);
    render_settings_header(ui, cfg, strings, is_vi, inner.cut_top(30.0));

    let _ = inner.cut_top(6.0);
    ui.out.draw.line(
        Point::new(inner.x, inner.y),
        Point::new(inner.right(), inner.y),
        1.0,
        p.hairline,
    );
    let _ = inner.cut_top(6.0);

    let content_h = 850.0;
    let scroll_y = ui.register_scroll(widget_id("w-set-scroll"), inner, content_h);
    ui.push_clip(inner, 0.0);
    let mut y = inner.y - scroll_y;
    let x = inner.x;
    let w = inner.w;

    y = render_theme_and_glass_section(ui, cfg, strings, is_vi, x, y, w);
    y = render_tint_motion_and_accent(ui, cfg, is_vi, x, y, w);
    y = render_zoom_section(ui, cfg, is_vi, x, y, w);
    y = render_layout_gallery_section(ui, cfg, is_vi, x, y, w);
    render_behavior_section(ui, cfg, strings, x, y, w);

    ui.pop_clip();
}

fn render_layout_gallery_section(
    ui: &mut Ui<'_, WidgetAction>,
    cfg: &WidgetConfig,
    is_vi: bool,
    x: f32,
    mut y: f32,
    w: f32,
) -> f32 {
    let p = ui.palette;
    section_label(
        ui,
        Rect::new(x, y, w, 16.0),
        if is_vi {
            "BỐ CỤC WIDGET"
        } else {
            "WIDGET LAYOUT"
        },
    );
    y += 20.0;

    let gap = 6.0;
    let col_w = ((w - gap) * 0.5).max(100.0);
    let btn_h = 28.0;
    for (idx, style) in WidgetLayoutStyle::ALL.iter().copied().enumerate() {
        let col = idx % 2;
        let row = idx / 2;
        let bx = x + if col == 1 { col_w + gap } else { 0.0 };
        let by = y + f32::from(u16::try_from(row).unwrap_or(0)) * (btn_h + gap);
        let selected = cfg.layout_style == style;
        pill_button(
            ui,
            widget_id(("w-set-layout", idx)),
            Rect::new(bx, by, col_w, btn_h),
            None,
            style.label(cfg.locale),
            if selected {
                ButtonTone::Primary
            } else {
                ButtonTone::Secondary
            },
            WidgetAction::SetLayoutStyle(style),
        );
    }
    y += 4.0 * (btn_h + gap) + 4.0;

    section_label(
        ui,
        Rect::new(x, y, w, 16.0),
        if is_vi {
            "PHONG CÁCH THẺ"
        } else {
            "CARD STYLE"
        },
    );
    y += 20.0;
    let active_card = WidgetCardStyle::ALL
        .iter()
        .position(|s| *s == cfg.card_style)
        .unwrap_or(0);
    segmented_control(
        ui,
        widget_id("w-set-card-style"),
        Rect::new(x, y, w, 28.0),
        &[
            (
                WidgetCardStyle::Default.label(cfg.locale),
                WidgetAction::SetCardStyle(WidgetCardStyle::Default),
            ),
            (
                WidgetCardStyle::Ruled.label(cfg.locale),
                WidgetAction::SetCardStyle(WidgetCardStyle::Ruled),
            ),
            (
                WidgetCardStyle::PaperGrid.label(cfg.locale),
                WidgetAction::SetCardStyle(WidgetCardStyle::PaperGrid),
            ),
            (
                WidgetCardStyle::ColorBands.label(cfg.locale),
                WidgetAction::SetCardStyle(WidgetCardStyle::ColorBands),
            ),
        ],
        active_card,
    );
    y += 36.0;

    toggle_row(
        ui,
        "show-lunar",
        Rect::new(x, y, w, 28.0),
        if is_vi {
            "Hiển thị Âm lịch"
        } else {
            "Show Lunar Date"
        },
        cfg.show_lunar,
        WidgetAction::ToggleShowLunar,
    );
    y += 34.0;
    ui.out
        .draw
        .line(Point::new(x, y), Point::new(x + w, y), 1.0, p.hairline);
    y + 10.0
}

fn render_settings_header(
    ui: &mut Ui<'_, WidgetAction>,
    cfg: &WidgetConfig,
    strings: &WidgetStrings,
    is_vi: bool,
    mut head: Rect,
) {
    icon_button(
        ui,
        widget_id("w-set-close"),
        head.cut_right(26.0),
        icons::CLOSE,
        12.5,
        false,
        strings.cancel,
        WidgetAction::DismissOverlay,
    );
    let _ = head.cut_right(2.0);
    icon_button(
        ui,
        widget_id("w-set-hide"),
        head.cut_right(26.0),
        icons::MINUS,
        12.5,
        false,
        if is_vi { "Ẩn Widget" } else { "Hide Widget" },
        WidgetAction::HideWidget,
    );
    let _ = head.cut_right(2.0);
    icon_button(
        ui,
        widget_id("w-set-open-app"),
        head.cut_right(26.0),
        icons::EXTERNAL_LINK,
        12.5,
        false,
        strings.open_app,
        WidgetAction::OpenDesktopApp,
    );
    let _ = head.cut_right(2.0);
    icon_button(
        ui,
        widget_id("w-set-pin"),
        head.cut_right(26.0),
        icons::PIN,
        12.5,
        cfg.always_on_top,
        strings.pin_desktop_label,
        WidgetAction::TogglePinDesktop,
    );
    ui.out.draw.text(
        head,
        strings.settings_title,
        TextStyle::new(14.0, FontWeight::SemiBold, ui.palette.text),
    );
}

fn render_theme_and_glass_section(
    ui: &mut Ui<'_, WidgetAction>,
    cfg: &WidgetConfig,
    strings: &WidgetStrings,
    is_vi: bool,
    x: f32,
    mut y: f32,
    w: f32,
) -> f32 {
    section_label(ui, Rect::new(x, y, w, 18.0), strings.theme_label);
    y += 20.0;
    let theme_idx = match cfg.theme {
        ThemeMode::Light => 0,
        ThemeMode::Dark => 1,
        ThemeMode::System => 2,
    };
    segmented_control(
        ui,
        widget_id("w-set-theme"),
        Rect::new(x, y, w, 30.0),
        &[
            (
                strings.theme_light,
                WidgetAction::SetTheme(ThemeMode::Light),
            ),
            (strings.theme_dark, WidgetAction::SetTheme(ThemeMode::Dark)),
            (
                strings.theme_system,
                WidgetAction::SetTheme(ThemeMode::System),
            ),
        ],
        theme_idx,
    );
    y += 38.0;

    section_label(
        ui,
        Rect::new(x, y, w, 18.0),
        if is_vi {
            "Sắc độ nền tối"
        } else {
            "Dark Surface Shade"
        },
    );
    y += 20.0;
    segmented_control(
        ui,
        widget_id("w-set-shade"),
        Rect::new(x, y, w, 30.0),
        &[
            (
                if is_vi { "Xám tối" } else { "Dark Gray" },
                WidgetAction::SetDarkShade(DarkShade::Gray),
            ),
            ("Obsidian", WidgetAction::SetDarkShade(DarkShade::Dark)),
        ],
        usize::from(cfg.dark_shade == DarkShade::Dark),
    );
    y += 38.0;

    section_label(
        ui,
        Rect::new(x, y, w, 18.0),
        if is_vi {
            "Nền kính mờ"
        } else {
            "Glass Background"
        },
    );
    y += 20.0;
    let glass_idx = match cfg.glass_mode {
        GlassMode::Live => 0,
        GlassMode::Wallpaper => 1,
        GlassMode::Solid => 2,
    };
    segmented_control(
        ui,
        widget_id("w-set-glass"),
        Rect::new(x, y, w, 30.0),
        &[
            (
                if is_vi { "Trực tiếp" } else { "Live" },
                WidgetAction::SetGlassMode(GlassMode::Live),
            ),
            (
                if is_vi {
                    "Mờ hình nền"
                } else {
                    "Wallpaper"
                },
                WidgetAction::SetGlassMode(GlassMode::Wallpaper),
            ),
            (
                if is_vi { "Đặc" } else { "Solid" },
                WidgetAction::SetGlassMode(GlassMode::Solid),
            ),
        ],
        glass_idx,
    );
    y + 38.0
}

fn render_tint_motion_and_accent(
    ui: &mut Ui<'_, WidgetAction>,
    cfg: &WidgetConfig,
    is_vi: bool,
    x: f32,
    mut y: f32,
    w: f32,
) -> f32 {
    let p = ui.palette;
    let tint = cfg.normalized_glass_tint();
    let tint_pct = tint_percent_u32(tint);
    let mut tint_hdr = Rect::new(x, y, w, 18.0);
    ui.out.draw.text(
        tint_hdr.cut_right(44.0),
        format!("{tint_pct}%"),
        TextStyle::new(11.5, FontWeight::SemiBold, p.accent).tabular(),
    );
    section_label(
        ui,
        tint_hdr,
        if is_vi {
            "Độ đậm kính"
        } else {
            "Glass Tint"
        },
    );
    y += 20.0;
    let tint_idx = if tint < 0.58 {
        0
    } else if tint < 0.78 {
        1
    } else {
        2
    };
    segmented_control(
        ui,
        widget_id("w-set-tint"),
        Rect::new(x, y, w, 28.0),
        &[
            ("50%", WidgetAction::SetGlassTint(0.50)),
            ("68%", WidgetAction::SetGlassTint(0.68)),
            ("85%", WidgetAction::SetGlassTint(0.85)),
        ],
        tint_idx,
    );
    y += 32.0;
    let tint_ratio = (tint - GLASS_TINT_MIN) / (GLASS_TINT_MAX - GLASS_TINT_MIN);
    slider_control(
        ui,
        widget_id("w-set-tint-slider"),
        Rect::new(x, y, w, 22.0),
        tint_ratio,
        WidgetAction::None,
    );
    y += 28.0;

    section_label(
        ui,
        Rect::new(x, y, w, 18.0),
        if is_vi { "Chuyển động" } else { "Motion" },
    );
    y += 20.0;
    let mot_idx = match cfg.motion_mode {
        MotionMode::Springy => 0,
        MotionMode::Calm => 1,
        MotionMode::Reduced => 2,
    };
    segmented_control(
        ui,
        widget_id("w-set-motion"),
        Rect::new(x, y, w, 28.0),
        &[
            (
                if is_vi { "Đàn hồi" } else { "Springy" },
                WidgetAction::SetMotionMode(MotionMode::Springy),
            ),
            (
                if is_vi { "Dịu nhẹ" } else { "Calm" },
                WidgetAction::SetMotionMode(MotionMode::Calm),
            ),
            (
                if is_vi { "Giảm" } else { "Reduced" },
                WidgetAction::SetMotionMode(MotionMode::Reduced),
            ),
        ],
        mot_idx,
    );
    y += 36.0;

    toggle_row(
        ui,
        "accent-wp",
        Rect::new(x, y, w, 28.0),
        if is_vi {
            "Màu nhấn theo hình nền"
        } else {
            "Accent from wallpaper"
        },
        cfg.accent_from_wallpaper,
        WidgetAction::ToggleAccentFromWallpaper,
    );
    y += 32.0;
    render_accent_swatches(ui, cfg, Rect::new(x, y, w, 28.0));
    y + 36.0
}

fn render_accent_swatches(ui: &mut Ui<'_, WidgetAction>, cfg: &WidgetConfig, sw_row: Rect) {
    let p = ui.palette;
    let count = f32::from(u16::try_from(AccentPreset::ALL.len()).unwrap_or(10));
    let sw_step = sw_row.w / count;
    for (i, preset) in AccentPreset::ALL.iter().copied().enumerate() {
        let cx = sw_row.x + f32::from(u16::try_from(i).unwrap_or(0)) * sw_step + sw_step * 0.5;
        let cy = sw_row.cy();
        let sw_r = Rect::new(cx - 11.0, cy - 11.0, 22.0, 22.0);
        let col_sw = accent_for_preset(preset);
        let selected = !cfg.accent_from_wallpaper && cfg.accent_color == preset;
        ui.out.draw.circle(
            Point::new(cx, cy),
            9.0,
            Some(col_sw),
            selected.then_some((2.0, p.text)),
        );
        if selected {
            ui.out.draw.icon(sw_r, icons::CHECK, 9.0, Color::WHITE);
        }
        ui.click_spot(
            widget_id(("w-set-accent", i)),
            sw_r,
            WidgetAction::SetAccentPreset(preset),
            CursorKind::Hand,
            Some(format!("{preset:?}")),
        );
    }
}

fn render_zoom_section(
    ui: &mut Ui<'_, WidgetAction>,
    cfg: &WidgetConfig,
    is_vi: bool,
    x: f32,
    mut y: f32,
    w: f32,
) -> f32 {
    let zoom = cfg.normalized_ui_zoom();
    let z_pct = zoom_percent_u32(zoom);
    let mut z_hdr = Rect::new(x, y, w, 26.0);
    pill_button(
        ui,
        widget_id("w-set-zoom-rst"),
        z_hdr.cut_right(52.0),
        None,
        "100%",
        ButtonTone::Ghost,
        WidgetAction::SetUiZoom(1.0),
    );
    let _ = z_hdr.cut_right(2.0);
    icon_button(
        ui,
        widget_id("w-set-zoom-inc"),
        z_hdr.cut_right(24.0),
        icons::ADD,
        10.5,
        false,
        "+10%",
        WidgetAction::SetUiZoom((zoom + 0.1).min(2.0)),
    );
    icon_button(
        ui,
        widget_id("w-set-zoom-dec"),
        z_hdr.cut_right(24.0),
        icons::MINUS,
        10.5,
        false,
        "-10%",
        WidgetAction::SetUiZoom((zoom - 0.1).max(0.5)),
    );
    ui.out.draw.text(
        z_hdr,
        format!("{} ({z_pct}%)", if is_vi { "Thu phóng" } else { "UI Zoom" }),
        TextStyle::new(12.0, FontWeight::Medium, ui.palette.text).tabular(),
    );
    y += 28.0;
    slider_control(
        ui,
        widget_id("w-set-zoom-slider"),
        Rect::new(x, y, w, 22.0),
        (zoom - 0.5) / 1.5,
        WidgetAction::None,
    );
    y + 28.0
}

fn render_behavior_section(
    ui: &mut Ui<'_, WidgetAction>,
    cfg: &WidgetConfig,
    strings: &WidgetStrings,
    x: f32,
    mut y: f32,
    w: f32,
) {
    let p = ui.palette;
    ui.out
        .draw
        .line(Point::new(x, y), Point::new(x + w, y), 1.0, p.hairline);
    y += 10.0;

    toggle_row(
        ui,
        "hide-done",
        Rect::new(x, y, w, 30.0),
        strings.hide_completed_label,
        cfg.hide_completed,
        WidgetAction::ToggleHideCompleted,
    );
    y += 34.0;
    toggle_row(
        ui,
        "pin-desk",
        Rect::new(x, y, w, 30.0),
        strings.pin_desktop_label,
        cfg.always_on_top,
        WidgetAction::TogglePinDesktop,
    );
    y += 34.0;
    toggle_row(
        ui,
        "startup",
        Rect::new(x, y, w, 30.0),
        strings.startup_label,
        cfg.run_on_startup,
        WidgetAction::ToggleRunOnStartup,
    );
    y += 38.0;

    let mut loc_r = Rect::new(x, y, w, 30.0);
    segmented_control(
        ui,
        widget_id("w-set-loc"),
        loc_r.cut_right(96.0),
        &[
            ("VI", WidgetAction::SetLocale(LocaleMode::Vi)),
            ("EN", WidgetAction::SetLocale(LocaleMode::En)),
        ],
        usize::from(cfg.locale == LocaleMode::En),
    );
    ui.out.draw.text(
        loc_r,
        strings.locale_label,
        TextStyle::new(12.5, FontWeight::Medium, p.text),
    );
    y += 40.0;

    pill_button(
        ui,
        widget_id("w-set-open-btn"),
        Rect::new(x, y, w, 32.0),
        Some(icons::EXTERNAL_LINK),
        strings.open_app,
        ButtonTone::Secondary,
        WidgetAction::OpenDesktopApp,
    );
}
