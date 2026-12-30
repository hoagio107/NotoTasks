//! Full-Parity 2-Column Settings Overlay (`clamp(440..896) × clamp(280..660)`):
//! Full-width Header + `192px` Left Rail + Scrollable Right Body + Full-Bleed Footer
//! (`Reset to defaults | Cancel | Save preferences`), matching GPUI `views/settings.rs` 1:1
//! across General + Updates, Appearance + Dark Shade + 50–200% Zoom Slider + Language,
//! Dual-Tab Sync (`Cloud & Google Tasks | Local Folder`), and Full Notifications + DND Schedule.

use crate::actions::Action;
use crate::copy::copy_for;
use crate::modal_state::SettingsSyncSubTab;
use crate::state::{AppState, InputTarget, SettingsCategory};
use crate::views::count_f32;
use notoplus_d2d::color::{Color, accent_for_preset};
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, draw_card_14, draw_popover_surface, icon_button, pill_button, segmented_control,
    sidebar_nav_item, slider_control, switch_control, text_input_box,
};
use notoplus_domain::models::{
    AccentPreset, CloudSyncProvider, DarkShade, DateFormatMode, GlassMode, LocaleMode, MotionMode,
    NotificationSoundKind, ThemeMode,
};
use notoplus_sync::GoogleTaskTargetType;

fn setting_toggle_row(
    ui: &mut Ui<'_, Action>,
    id: &str,
    row: Rect,
    title: &str,
    checked: bool,
    action: Action,
) {
    let p = ui.palette;
    let mut r = row;
    let sw = r.cut_right(48.0);
    switch_control(ui, widget_id(("set_sw", id)), sw, checked, action);
    ui.out
        .draw
        .text(r, title, TextStyle::new(13.0, FontWeight::Medium, p.text));
}

fn setting_toggle_row_with_sub(
    ui: &mut Ui<'_, Action>,
    id: &str,
    row: Rect,
    title: &str,
    subtitle: &str,
    checked: bool,
    dimmed: bool,
    action: Action,
) {
    let p = ui.palette;
    let mut r = row;
    let sw = r.cut_right(48.0).center(44.0, 24.0);
    switch_control(ui, widget_id(("set_sw", id)), sw, checked, action);
    let _ = r.cut_right(8.0);
    let title_color = if dimmed { p.dim } else { p.text };
    let title_r = r.cut_top(20.0);
    ui.out.draw.text(
        title_r,
        title,
        TextStyle::new(13.0, FontWeight::Medium, title_color),
    );
    ui.out.draw.text(
        r,
        subtitle,
        TextStyle::new(11.5, FontWeight::Regular, p.dim),
    );
}

fn draw_card_divider(ui: &mut Ui<'_, Action>, area: &mut Rect) {
    let _ = area.cut_top(5.0);
    let line_r = area.cut_top(1.0);
    ui.out.draw.line(
        Point::new(line_r.x, line_r.y),
        Point::new(line_r.right(), line_r.y),
        1.0,
        ui.palette.hairline,
    );
    let _ = area.cut_top(5.0);
}

fn section_subheader(ui: &mut Ui<'_, Action>, rect: Rect, label: &str) {
    let p = ui.palette;
    ui.out.draw.text(
        rect,
        label,
        TextStyle::new(11.0, FontWeight::SemiBold, p.muted),
    );
}

// ============================================================================
// Tab 1: General (Vault + Explorer, Startup, Close to Tray, Date Format, Support, Updates)
// ============================================================================

fn render_general_tab(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    mut cur_y: f32,
    width: f32,
) -> f32 {
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let pal = ui.palette;

    let vcard = Rect::new(origin_x, cur_y, width, 78.0);
    draw_card_14(ui, vcard, false);
    let mut vault_in = vcard.inset(16.0, 12.0);
    let mut vr = vault_in.cut_top(30.0);
    pill_button(
        ui,
        widget_id("set-gen-exp"),
        vr.cut_right(134.0),
        Some(icons::FOLDER),
        if is_vi {
            "Mở Explorer"
        } else {
            "Open in Explorer"
        },
        ButtonTone::Secondary,
        Action::OpenVaultInExplorer,
    );
    let _ = vr.cut_right(6.0);
    pill_button(
        ui,
        widget_id("set-gen-pick"),
        vr.cut_right(112.0),
        None,
        copy.settings_choose_folder,
        ButtonTone::Ghost,
        Action::ChooseLocalVaultFolder,
    );
    ui.out.draw.text(
        vr,
        copy.settings_local_vault,
        TextStyle::new(13.0, FontWeight::SemiBold, pal.text),
    );
    ui.out.draw.text(
        vault_in,
        state.vault_dir.to_string_lossy().to_string(),
        TextStyle::new(11.5, FontWeight::Regular, pal.dim),
    );
    cur_y += 90.0;
    cur_y = render_general_startup_card(ui, state, origin_x, cur_y, width);

    let card1 = Rect::new(origin_x, cur_y, width, 152.0);
    draw_card_14(ui, card1, false);
    let mut c1 = card1.inset(16.0, 14.0);
    setting_toggle_row(
        ui,
        "close_tray",
        c1.cut_top(34.0),
        copy.settings_close_tray,
        state.prefs.close_to_tray,
        Action::ToggleCloseToTray,
    );
    let _ = c1.cut_top(10.0);
    let mut r_df = c1.cut_top(34.0);
    segmented_control(
        ui,
        widget_id("set_datefmt"),
        r_df.cut_right(212.0).center(208.0, 30.0),
        &[
            ("MM/DD/YYYY", Action::SetDateFormat(DateFormatMode::Mdy)),
            ("DD/MM/YYYY", Action::SetDateFormat(DateFormatMode::Dmy)),
        ],
        usize::from(state.prefs.date_format == DateFormatMode::Dmy),
    );
    ui.out.draw.text(
        r_df,
        copy.settings_date_format,
        TextStyle::new(13.0, FontWeight::Medium, pal.text),
    );
    let _ = c1.cut_top(10.0);
    let mut r_sup = c1.cut_top(32.0);
    pill_button(
        ui,
        widget_id("set-support"),
        r_sup.cut_right(148.0),
        Some(icons::LINK),
        if is_vi {
            "Báo lỗi / Hỗ trợ"
        } else {
            "Report a Bug"
        },
        ButtonTone::Secondary,
        Action::OpenSupportUrl,
    );
    ui.out.draw.text(
        r_sup,
        if is_vi {
            "Hỗ trợ & Phản hồi"
        } else {
            "Support & Feedback"
        },
        TextStyle::new(13.0, FontWeight::Medium, pal.text),
    );
    cur_y += 164.0;
    render_general_updates_card(ui, state, origin_x, cur_y, width)
}

fn render_general_startup_card(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    mut cur_y: f32,
    width: f32,
) -> f32 {
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let header = copy.settings_startup.to_uppercase();
    section_subheader(ui, Rect::new(origin_x, cur_y, width, 20.0), &header);
    cur_y += 24.0;

    let card_h = 246.0;
    let card = Rect::new(origin_x, cur_y, width, card_h);
    draw_card_14(ui, card, false);
    let mut inner = card.inset(16.0, 14.0);

    setting_toggle_row_with_sub(
        ui,
        "startup",
        inner.cut_top(42.0),
        if is_vi {
            "Ứng dụng chính NotoTasks"
        } else {
            "NotoTasks Desktop App"
        },
        if is_vi {
            "Mở ứng dụng quản lý công việc khi đăng nhập Windows"
        } else {
            "Launch the main tasks app when signing in to Windows"
        },
        state.startup_enabled,
        false,
        Action::ToggleStartup,
    );
    let _ = inner.cut_top(8.0);
    let mut min_row = inner.cut_top(40.0);
    let _ = min_row.cut_left(16.0);
    setting_toggle_row_with_sub(
        ui,
        "startup_minimized",
        min_row,
        if is_vi {
            "Khởi chạy ẩn dưới khay hệ thống"
        } else {
            "Start minimized to system tray"
        },
        if is_vi {
            "Tự động thu nhỏ vào khay, không bật cửa sổ chính khi khởi động"
        } else {
            "Launch silently in the tray without popping up the main window"
        },
        state.startup_enabled && state.startup_minimized,
        !state.startup_enabled,
        Action::ToggleStartupMinimized,
    );

    draw_card_divider(ui, &mut inner);
    setting_toggle_row_with_sub(
        ui,
        "startup_widget",
        inner.cut_top(42.0),
        if is_vi {
            "Widget màn hình Desktop"
        } else {
            "Desktop Widget"
        },
        if is_vi {
            "Tự động mở widget danh sách việc hôm nay trên màn hình nền"
        } else {
            "Automatically pin today's tasks widget on your desktop"
        },
        state.widget_startup_enabled,
        false,
        Action::ToggleWidgetStartup,
    );

    draw_card_divider(ui, &mut inner);
    setting_toggle_row_with_sub(
        ui,
        "startup_daemon",
        inner.cut_top(42.0),
        if is_vi {
            "Dịch vụ nhắc việc chạy nền"
        } else {
            "Background Reminder Daemon"
        },
        if is_vi {
            "Bắn thông báo & báo thức ngay cả khi chưa mở ứng dụng chính"
        } else {
            "Deliver reminders & alarms even before opening the main app"
        },
        state.reminder_daemon_startup_enabled,
        false,
        Action::ToggleReminderDaemonStartup,
    );

    cur_y + card_h + 12.0
}

fn render_general_updates_card(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    cur_y: f32,
    width: f32,
) -> f32 {
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let pal = ui.palette;
    let has_notes = state
        .updater
        .release_notes
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty());
    let u_h = if has_notes { 256.0 } else { 190.0 };
    let ucard = Rect::new(origin_x, cur_y, width, u_h);
    draw_card_14(ui, ucard, false);
    let mut upd_in = ucard.inset(16.0, 14.0);
    let mut head = upd_in.cut_top(32.0);
    pill_button(
        ui,
        widget_id("set_check_upd"),
        head.cut_right(176.0).center(172.0, 30.0),
        Some(icons::REFRESH),
        copy.settings_check_update,
        ButtonTone::Secondary,
        Action::CheckForUpdates,
    );
    ui.out.draw.text(
        head,
        format!("{} (v{})", copy.settings_updates, env!("CARGO_PKG_VERSION")),
        TextStyle::new(13.5, FontWeight::SemiBold, pal.text).tabular(),
    );
    let _ = upd_in.cut_top(8.0);
    setting_toggle_row(
        ui,
        "auto_upd",
        upd_in.cut_top(30.0),
        if is_vi {
            "Tự động kiểm tra bản cập nhật lúc khởi động"
        } else {
            "Auto-check for updates on startup"
        },
        state.prefs.auto_check_updates,
        Action::ToggleAutoCheckUpdates,
    );
    let _ = upd_in.cut_top(8.0);
    let mut repo_r = upd_in.cut_top(32.0);
    ui.out.draw.text(
        repo_r.cut_left(108.0),
        "GitHub Repo",
        TextStyle::new(12.5, FontWeight::Medium, pal.dim),
    );
    text_input_box(
        ui,
        widget_id(("input", InputTarget::UpdateRepo)),
        repo_r,
        &state.update_repo_buf,
        "owner/repo",
        Action::FocusInput(InputTarget::UpdateRepo),
    );
    let _ = upd_in.cut_top(8.0);
    if let Some(notes) = state
        .updater
        .release_notes
        .as_deref()
        .filter(|s| !s.trim().is_empty())
    {
        let nr = upd_in.cut_top(58.0);
        ui.out.draw.fill_rect(nr, 8.0, pal.well);
        ui.out.draw.text(
            nr.inset(10.0, 6.0),
            notes.lines().take(3).collect::<Vec<_>>().join(" "),
            TextStyle::new(11.5, FontWeight::Regular, pal.dim),
        );
        let _ = upd_in.cut_top(8.0);
    }
    render_general_updates_footer(ui, state, upd_in.cut_top(32.0));
    cur_y + u_h + 16.0
}

fn render_general_updates_footer(ui: &mut Ui<'_, Action>, state: &AppState, mut foot: Rect) {
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let pal = ui.palette;
    if state.updater.available_release.is_some() {
        let dl_lbl = if state.updater.downloading {
            if is_vi {
                "Đang tải..."
            } else {
                "Downloading..."
            }
        } else if is_vi {
            "Tải & Cài đặt ngay"
        } else {
            "Download & Install"
        };
        pill_button(
            ui,
            widget_id("set_dl_inst"),
            foot.cut_right(148.0),
            Some(icons::DOWNLOAD),
            dl_lbl,
            ButtonTone::Primary,
            Action::DownloadAndInstallUpdate,
        );
        let _ = foot.cut_right(6.0);
    }
    pill_button(
        ui,
        widget_id("set_open_rel"),
        foot.cut_right(118.0),
        Some(icons::LINK),
        if is_vi {
            "Mở Releases"
        } else {
            "Open Releases"
        },
        ButtonTone::Secondary,
        Action::OpenReleaseUrl,
    );
    let msg = if state.updater.checking {
        if is_vi {
            "Đang kiểm tra..."
        } else {
            "Checking..."
        }
        .to_string()
    } else if state.updater.status_message.is_empty() {
        state.updater.latest_version.as_deref().map_or_else(
            || format!("v{}", env!("CARGO_PKG_VERSION")),
            |v| format!("Latest: {v}"),
        )
    } else {
        state.updater.status_message.clone()
    };
    ui.out.draw.text(
        foot,
        &msg,
        TextStyle::new(12.0, FontWeight::Regular, pal.dim),
    );
}

// ============================================================================
// Tab 2: Appearance (Theme, Dark Shade, Glass/Tint/Motion, Accent, 50-200% Zoom Slider, Language)
// ============================================================================

fn zoom_percent_u32(zoom: f32) -> u32 {
    let clamped = zoom.clamp(0.5, 2.0);
    let mut pct = 50_u32;
    let target = (clamped * 100.0).round();
    while pct < 200 && f32::from(u16::try_from(pct).unwrap_or(100)) < target {
        pct += 1;
    }
    pct
}

fn render_appearance_tab(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    mut cur_y: f32,
    width: f32,
) -> f32 {
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let pal = ui.palette;

    let card1 = Rect::new(origin_x, cur_y, width, 242.0);
    draw_card_14(ui, card1, false);
    let mut c1 = card1.inset(16.0, 14.0);

    let mut r_theme = c1.cut_top(34.0);
    let t_idx = match state.prefs.theme_mode {
        ThemeMode::Light => 0,
        ThemeMode::Dark => 1,
        ThemeMode::System => 2,
    };
    segmented_control(
        ui,
        widget_id("set_theme"),
        r_theme.cut_right(302.0).center(298.0, 30.0),
        &[
            (
                copy.settings_theme_light,
                Action::SetThemeMode(ThemeMode::Light),
            ),
            (
                copy.settings_theme_dark,
                Action::SetThemeMode(ThemeMode::Dark),
            ),
            (
                copy.settings_theme_auto,
                Action::SetThemeMode(ThemeMode::System),
            ),
        ],
        t_idx,
    );
    ui.out.draw.text(
        r_theme,
        copy.settings_theme,
        TextStyle::new(13.0, FontWeight::Medium, pal.text),
    );
    let _ = c1.cut_top(10.0);

    let mut r_shade = c1.cut_top(34.0);
    segmented_control(
        ui,
        widget_id("set_shade"),
        r_shade.cut_right(230.0).center(226.0, 30.0),
        &[
            (
                if is_vi { "Xám tối" } else { "Dark Gray" },
                Action::SetDarkShade(DarkShade::Gray),
            ),
            ("Obsidian", Action::SetDarkShade(DarkShade::Dark)),
        ],
        usize::from(state.prefs.dark_shade == DarkShade::Dark),
    );
    ui.out.draw.text(
        r_shade,
        if is_vi {
            "Sắc độ nền tối"
        } else {
            "Dark Surface Shade"
        },
        TextStyle::new(13.0, FontWeight::Medium, pal.text),
    );
    let _ = c1.cut_top(10.0);

    render_appearance_glass_and_motion(ui, state, &mut c1);
    cur_y += 254.0;
    cur_y = render_appearance_accent_card(ui, state, origin_x, cur_y, width);
    render_appearance_zoom_and_lang_card(ui, state, origin_x, cur_y, width)
}

fn render_appearance_glass_and_motion(ui: &mut Ui<'_, Action>, state: &AppState, c1: &mut Rect) {
    let copy = copy_for(state.prefs.locale);
    let pal = ui.palette;
    let mut r_glass = c1.cut_top(34.0);
    let g_idx = match state.prefs.glass_mode {
        GlassMode::Live => 0,
        GlassMode::Wallpaper => 1,
        GlassMode::Solid => 2,
    };
    segmented_control(
        ui,
        widget_id("set_glass"),
        r_glass.cut_right(316.0).center(312.0, 30.0),
        &[
            (
                copy.settings_glass_live,
                Action::SetGlassMode(GlassMode::Live),
            ),
            (
                copy.settings_glass_wallpaper,
                Action::SetGlassMode(GlassMode::Wallpaper),
            ),
            (
                copy.settings_glass_solid,
                Action::SetGlassMode(GlassMode::Solid),
            ),
        ],
        g_idx,
    );
    ui.out.draw.text(
        r_glass,
        copy.settings_glass,
        TextStyle::new(13.0, FontWeight::Medium, pal.text),
    );
    let _ = c1.cut_top(10.0);

    let mut r_tint = c1.cut_top(34.0);
    let tint = state.prefs.normalized_glass_tint();
    let tint_idx = if tint < 0.58 {
        0
    } else if tint < 0.78 {
        1
    } else {
        2
    };
    segmented_control(
        ui,
        widget_id("set_tint"),
        r_tint.cut_right(226.0).center(222.0, 30.0),
        &[
            ("50%", Action::SetGlassTint(0.50)),
            ("68%", Action::SetGlassTint(0.68)),
            ("85%", Action::SetGlassTint(0.85)),
        ],
        tint_idx,
    );
    ui.out.draw.text(
        r_tint,
        copy.settings_tint,
        TextStyle::new(13.0, FontWeight::Medium, pal.text),
    );
    let _ = c1.cut_top(10.0);

    let mut r_mot = c1.cut_top(34.0);
    let m_idx = match state.prefs.motion_mode {
        MotionMode::Springy => 0,
        MotionMode::Calm => 1,
        MotionMode::Reduced => 2,
    };
    segmented_control(
        ui,
        widget_id("set_motion"),
        r_mot.cut_right(288.0).center(284.0, 30.0),
        &[
            (
                copy.settings_motion_springy,
                Action::SetMotionMode(MotionMode::Springy),
            ),
            (
                copy.settings_motion_calm,
                Action::SetMotionMode(MotionMode::Calm),
            ),
            (
                copy.settings_motion_reduced,
                Action::SetMotionMode(MotionMode::Reduced),
            ),
        ],
        m_idx,
    );
    ui.out.draw.text(
        r_mot,
        copy.settings_motion,
        TextStyle::new(13.0, FontWeight::Medium, pal.text),
    );
}

fn render_appearance_accent_card(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    cur_y: f32,
    width: f32,
) -> f32 {
    let copy = copy_for(state.prefs.locale);
    let pal = ui.palette;
    let card2 = Rect::new(origin_x, cur_y, width, 108.0);
    draw_card_14(ui, card2, false);
    let mut c2 = card2.inset(16.0, 14.0);
    setting_toggle_row(
        ui,
        "accent_wp",
        c2.cut_top(32.0),
        copy.settings_accent_wp,
        state.prefs.accent_from_wallpaper,
        Action::ToggleAccentFromWallpaper,
    );
    let _ = c2.cut_top(10.0);
    let mut sw_row = c2.cut_top(32.0);
    for preset in AccentPreset::ALL {
        let cell_r = sw_row.cut_left(30.0);
        let col_sw = accent_for_preset(preset);
        let selected = !state.prefs.accent_from_wallpaper && state.prefs.accent_color == preset;
        let center = Point::new(cell_r.cx(), cell_r.cy());
        ui.out.draw.circle(
            center,
            11.0,
            Some(col_sw),
            selected.then_some((2.0, pal.text)),
        );
        if selected {
            ui.out.draw.icon(cell_r, icons::CHECK, 10.0, Color::WHITE);
        }
        ui.click_spot(
            widget_id(("accent_sw", format!("{preset:?}"))),
            cell_r,
            Action::SetAccentPreset(preset),
            CursorKind::Hand,
            Some(format!("{preset:?}")),
        );
        let _ = sw_row.cut_left(6.0);
    }
    cur_y + 120.0
}

fn render_appearance_zoom_and_lang_card(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    cur_y: f32,
    width: f32,
) -> f32 {
    let copy = copy_for(state.prefs.locale);
    let pal = ui.palette;
    let card3 = Rect::new(origin_x, cur_y, width, 134.0);
    draw_card_14(ui, card3, false);
    let mut c3 = card3.inset(16.0, 14.0);
    let zoom = state.prefs.normalized_ui_zoom();
    let z_pct = zoom_percent_u32(zoom);
    let mut z_hdr = c3.cut_top(28.0);
    pill_button(
        ui,
        widget_id("set-zoom-rst"),
        z_hdr.cut_right(60.0),
        None,
        "100%",
        ButtonTone::Ghost,
        Action::SetUiZoom(1.0),
    );
    let _ = z_hdr.cut_right(4.0);
    icon_button(
        ui,
        widget_id("set-zoom-inc"),
        z_hdr.cut_right(26.0),
        icons::ADD,
        11.0,
        false,
        "+10%",
        Action::SetUiZoom((zoom + 0.1).min(2.0)),
    );
    icon_button(
        ui,
        widget_id("set-zoom-dec"),
        z_hdr.cut_right(26.0),
        icons::MINUS,
        11.0,
        false,
        "-10%",
        Action::SetUiZoom((zoom - 0.1).max(0.5)),
    );
    ui.out.draw.text(
        z_hdr,
        format!("{} ({z_pct}%)", copy.settings_zoom),
        TextStyle::new(13.0, FontWeight::Medium, pal.text).tabular(),
    );
    let sl_r = c3.cut_top(26.0);
    let ratio = ((zoom - 0.5) / 1.5).clamp(0.0, 1.0);
    let track_w = (sl_r.w - 16.0).max(12.0);
    let clicked_ratio = ((ui.state.pointer.x - (sl_r.x + 8.0)) / track_w).clamp(0.0, 1.0);
    let snapped_zoom = ((0.5 + clicked_ratio * 1.5) * 20.0).round() / 20.0;
    slider_control(
        ui,
        widget_id("set-zoom-slider"),
        sl_r,
        ratio,
        Action::SetUiZoom(snapped_zoom.clamp(0.5, 2.0)),
    );
    let _ = c3.cut_top(12.0);

    let mut r_lang = c3.cut_top(34.0);
    segmented_control(
        ui,
        widget_id("set_locale"),
        r_lang.cut_right(172.0).center(168.0, 30.0),
        &[
            ("Tiếng Việt", Action::SetLocale(LocaleMode::Vi)),
            ("English", Action::SetLocale(LocaleMode::En)),
        ],
        usize::from(state.prefs.locale == LocaleMode::En),
    );
    ui.out.draw.text(
        r_lang,
        copy.settings_language,
        TextStyle::new(13.0, FontWeight::Medium, pal.text),
    );
    cur_y + 150.0
}

// ============================================================================
// Tab 3: Sync (`Cloud & Google Tasks` | `Local Folder` segmented sub-tabs)
// ============================================================================

fn render_sync_tab(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    mut cur_y: f32,
    width: f32,
) -> f32 {
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let pal = ui.palette;

    segmented_control(
        ui,
        widget_id("set-sync-subtab"),
        Rect::new(origin_x, cur_y, width.min(340.0), 32.0),
        &[
            (
                if is_vi {
                    "Đám mây & Google Tasks"
                } else {
                    "Cloud & Google Tasks"
                },
                Action::SetSettingsSyncSubTab(SettingsSyncSubTab::CloudAndGTasks),
            ),
            (
                if is_vi {
                    "Thư mục cục bộ"
                } else {
                    "Local Folder"
                },
                Action::SetSettingsSyncSubTab(SettingsSyncSubTab::LocalFolder),
            ),
        ],
        usize::from(state.settings_sync_sub_tab == SettingsSyncSubTab::LocalFolder),
    );
    cur_y += 44.0;

    if state.settings_sync_sub_tab == SettingsSyncSubTab::LocalFolder {
        return render_local_folder_subtab(ui, state, origin_x, cur_y, width);
    }

    let show_interval = state.prefs.auto_sync_enabled;
    let auto_h = 62.0
        + if show_interval { 62.0 } else { 0.0 }
        + if state.last_sync_report.is_some() {
            32.0
        } else {
            0.0
        };
    let acard = Rect::new(origin_x, cur_y, width, auto_h);
    draw_card_14(ui, acard, false);
    let mut ac = acard.inset(16.0, 12.0);
    let mut top = ac.cut_top(34.0);
    pill_button(
        ui,
        widget_id("set-sync-now"),
        top.cut_right(112.0).center(108.0, 30.0),
        Some(icons::SYNC),
        copy.sync_now,
        ButtonTone::Primary,
        Action::SyncNow,
    );
    let _ = top.cut_right(10.0);
    setting_toggle_row(
        ui,
        "auto_sync",
        top,
        if is_vi {
            "Tự động đồng bộ nền"
        } else {
            "Auto-sync in background"
        },
        state.prefs.auto_sync_enabled,
        Action::ToggleAutoSync,
    );
    if show_interval {
        render_auto_sync_interval_controls(ui, state, &mut ac);
    }
    if let Some(rep) = &state.last_sync_report {
        let _ = ac.cut_top(6.0);
        let chip = ac.cut_top(26.0);
        ui.out.draw.fill_rect(chip, 7.0, pal.accent_soft);
        let msg = format!(
            "↑ {} · ↓ {} · GTasks ↑{} ↓{}",
            rep.pushed_tasks, rep.pulled_tasks, rep.google_tasks_pushed, rep.google_tasks_pulled
        );
        ui.out.draw.text(
            chip.inset(10.0, 0.0),
            msg,
            TextStyle::new(11.5, FontWeight::Medium, pal.accent).tabular(),
        );
    }
    cur_y += auto_h + 12.0;

    cur_y = render_cloud_storage_card(ui, state, origin_x, cur_y, width);
    render_google_tasks_card(ui, state, origin_x, cur_y, width)
}

fn render_auto_sync_interval_controls(ui: &mut Ui<'_, Action>, state: &AppState, ac: &mut Rect) {
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let pal = ui.palette;
    let _ = ac.cut_top(8.0);
    let mut int_row = ac.cut_top(30.0);
    let sel_idx = match state.prefs.auto_sync_interval_minutes {
        15 => 1,
        30 => 2,
        0 => 3,
        _ => 0,
    };
    let seg_w = if is_vi { 296.0 } else { 268.0 };
    segmented_control(
        ui,
        widget_id("set-sync-interval"),
        int_row.cut_right(seg_w).center(seg_w - 2.0, 28.0),
        &[
            (
                if is_vi { "5 phút" } else { "5m" },
                Action::SetAutoSyncInterval(5),
            ),
            (
                if is_vi { "15 phút" } else { "15m" },
                Action::SetAutoSyncInterval(15),
            ),
            (
                if is_vi { "30 phút" } else { "30m" },
                Action::SetAutoSyncInterval(30),
            ),
            (
                if is_vi {
                    "Chỉ khi sửa"
                } else {
                    "Edits only"
                },
                Action::SetAutoSyncInterval(0),
            ),
        ],
        sel_idx,
    );
    ui.out.draw.text(
        int_row,
        if is_vi {
            "Chu kỳ kiểm tra nền"
        } else {
            "Background check interval"
        },
        TextStyle::new(12.5, FontWeight::Medium, pal.text),
    );
    let _ = ac.cut_top(4.0);
    ui.out.draw.text(
        ac.cut_top(18.0),
        if is_vi {
            "Đẩy sau 8 giây khi sửa · Tạm dừng kiểm tra khi ẩn xuống khay"
        } else {
            "Pushes 8s after edits · Pauses periodic checks when minimized to tray"
        },
        TextStyle::new(11.0, FontWeight::Regular, pal.dim),
    );
}

fn render_local_folder_subtab(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    cur_y: f32,
    width: f32,
) -> f32 {
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let pal = ui.palette;
    let card = Rect::new(origin_x, cur_y, width, 134.0);
    draw_card_14(ui, card, false);
    let mut inner = card.inset(16.0, 14.0);
    ui.out.draw.text(
        inner.cut_top(22.0),
        copy.settings_local_vault,
        TextStyle::new(13.5, FontWeight::SemiBold, pal.text),
    );
    ui.out.draw.text(
        inner.cut_top(24.0),
        state.vault_dir.to_string_lossy().to_string(),
        TextStyle::new(12.0, FontWeight::Regular, pal.dim),
    );
    let _ = inner.cut_top(14.0);
    let mut brow = inner.cut_top(32.0);
    pill_button(
        ui,
        widget_id("set_vault_dir"),
        brow.cut_left(148.0),
        Some(icons::FOLDER),
        copy.settings_choose_folder,
        ButtonTone::Primary,
        Action::ChooseLocalVaultFolder,
    );
    let _ = brow.cut_left(8.0);
    pill_button(
        ui,
        widget_id("set_vault_exp"),
        brow.cut_left(142.0),
        Some(icons::LINK),
        if is_vi {
            "Mở Explorer"
        } else {
            "Open in Explorer"
        },
        ButtonTone::Secondary,
        Action::OpenVaultInExplorer,
    );
    let _ = brow.cut_left(8.0);
    pill_button(
        ui,
        widget_id("set_open_wid"),
        brow.cut_left(150.0),
        Some(icons::LAYER),
        if is_vi {
            "Mở Desktop Widget"
        } else {
            "Open Desktop Widget"
        },
        ButtonTone::Secondary,
        Action::OpenWidgetApp,
    );
    cur_y + 150.0
}

fn render_cloud_storage_card(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    cur_y: f32,
    width: f32,
) -> f32 {
    let copy = copy_for(state.prefs.locale);
    let pal = ui.palette;
    let is_pcloud = state.prefs.cloud_sync_provider == CloudSyncProvider::PCloud;
    let extra_pc = if is_pcloud && state.pcloud_meta.is_none() {
        84.0
    } else {
        0.0
    };
    let card_h = 152.0 + extra_pc;
    let card = Rect::new(origin_x, cur_y, width, card_h);
    draw_card_14(ui, card, false);
    let mut c1 = card.inset(16.0, 14.0);

    ui.out.draw.text(
        c1.cut_top(20.0),
        copy.settings_cloud_mode,
        TextStyle::new(13.5, FontWeight::SemiBold, pal.text),
    );
    ui.out.draw.text(
        c1.cut_top(18.0),
        copy.settings_cloud_hint,
        TextStyle::new(11.5, FontWeight::Regular, pal.dim),
    );
    let _ = c1.cut_top(8.0);
    segmented_control(
        ui,
        widget_id("set_cloud_prov"),
        c1.cut_top(34.0),
        &[
            (
                copy.settings_gdrive,
                Action::SetCloudProvider(CloudSyncProvider::GoogleDrive),
            ),
            (
                copy.settings_pcloud,
                Action::SetCloudProvider(CloudSyncProvider::PCloud),
            ),
        ],
        usize::from(is_pcloud),
    );
    let _ = c1.cut_top(10.0);

    if is_pcloud {
        render_pcloud_connection_section(ui, state, &mut c1);
    } else {
        render_gdrive_connection_row(ui, state, c1.cut_top(32.0));
    }
    cur_y + card_h + 12.0
}

fn render_gdrive_connection_row(ui: &mut Ui<'_, Action>, state: &AppState, mut conn_row: Rect) {
    let copy = copy_for(state.prefs.locale);
    let pal = ui.palette;
    if let Some(acct) = &state.active_google {
        pill_button(
            ui,
            widget_id("sync_gd_disc"),
            conn_row.cut_right(120.0),
            None,
            copy.settings_disconnect,
            ButtonTone::Danger,
            Action::DisconnectGoogle,
        );
        ui.out.draw.text(
            conn_row,
            format!("{}: {}", copy.settings_connected, acct.email),
            TextStyle::new(12.5, FontWeight::Medium, pal.success),
        );
    } else {
        if state.connecting_auth {
            pill_button(
                ui,
                widget_id("sync_oauth_cancel"),
                conn_row.cut_right(104.0),
                None,
                copy.cancel,
                ButtonTone::Danger,
                Action::CancelOAuth,
            );
            let _ = conn_row.cut_right(6.0);
        }
        pill_button(
            ui,
            widget_id("sync_gd_conn"),
            conn_row.cut_right(112.0),
            Some(icons::CLOUD),
            copy.settings_connect,
            ButtonTone::Primary,
            Action::ConnectGoogle,
        );
        ui.out.draw.text(
            conn_row,
            copy.settings_not_connected,
            TextStyle::new(12.5, FontWeight::Regular, pal.dim),
        );
    }
}

fn render_pcloud_connection_section(ui: &mut Ui<'_, Action>, state: &AppState, c1: &mut Rect) {
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let pal = ui.palette;
    let mut conn_row = c1.cut_top(32.0);
    if let Some(meta) = &state.pcloud_meta {
        pill_button(
            ui,
            widget_id("sync_pc_disc"),
            conn_row.cut_right(120.0),
            None,
            copy.settings_disconnect,
            ButtonTone::Danger,
            Action::DisconnectPCloud,
        );
        let reg = if meta.api_hostname.contains("eapi") {
            "EU"
        } else {
            "US"
        };
        ui.out.draw.text(
            conn_row,
            format!("{}: {} ({reg})", copy.settings_connected, meta.email),
            TextStyle::new(12.5, FontWeight::Medium, pal.success),
        );
    } else {
        if state.connecting_auth {
            pill_button(
                ui,
                widget_id("sync_pc_cancel"),
                conn_row.cut_right(104.0),
                None,
                copy.cancel,
                ButtonTone::Danger,
                Action::CancelOAuth,
            );
            let _ = conn_row.cut_right(6.0);
        }
        pill_button(
            ui,
            widget_id("sync_pc_conn"),
            conn_row.cut_right(112.0),
            Some(icons::CLOUD),
            copy.settings_connect,
            ButtonTone::Primary,
            Action::ConnectPCloud,
        );
        ui.out.draw.text(
            conn_row,
            copy.settings_not_connected,
            TextStyle::new(12.5, FontWeight::Regular, pal.dim),
        );
        let _ = c1.cut_top(8.0);
        let mut r_cid = c1.cut_top(30.0);
        ui.out.draw.text(
            r_cid.cut_left(110.0),
            "pCloud Client ID",
            TextStyle::new(11.5, FontWeight::Medium, pal.dim),
        );
        text_input_box(
            ui,
            widget_id(("input", InputTarget::PCloudClientId)),
            r_cid,
            &state.pcloud_client_id_buf,
            "Client ID...",
            Action::FocusInput(InputTarget::PCloudClientId),
        );
        let _ = c1.cut_top(6.0);
        let mut r_red = c1.cut_top(30.0);
        pill_button(
            ui,
            widget_id("sync_pc_redir"),
            r_red.cut_right(124.0),
            None,
            if is_vi {
                "Dán URL kết nối"
            } else {
                "Connect URL"
            },
            ButtonTone::Secondary,
            Action::ConnectPCloudFromRedirect,
        );
        let _ = r_red.cut_right(6.0);
        text_input_box(
            ui,
            widget_id(("input", InputTarget::PCloudRedirectUrl)),
            r_red,
            &state.pcloud_redirect_buf,
            if is_vi {
                "Dán redirect URL..."
            } else {
                "Paste redirect URL..."
            },
            Action::FocusInput(InputTarget::PCloudRedirectUrl),
        );
    }
}

fn render_google_tasks_card(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    cur_y: f32,
    width: f32,
) -> f32 {
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let pal = ui.palette;
    let map_len = state.google_tasks_config.mappings.len();
    let list_h = if state.active_google.is_some() && map_len > 0 {
        (count_f32(map_len) * 36.0).min(180.0) + 12.0
    } else {
        0.0
    };
    let warn_h = if state.client_config.is_none() || state.gtasks_scope_required {
        38.0
    } else {
        0.0
    };
    let card_h = 136.0 + warn_h + list_h;
    let card = Rect::new(origin_x, cur_y, width, card_h);
    draw_card_14(ui, card, false);
    let mut c2 = card.inset(16.0, 14.0);

    setting_toggle_row(
        ui,
        "gtasks_en",
        c2.cut_top(30.0),
        copy.settings_gtasks,
        state.google_tasks_config.is_enabled,
        Action::ToggleGoogleTasksEnabled,
    );
    ui.out.draw.text(
        c2.cut_top(18.0),
        copy.settings_gtasks_hint,
        TextStyle::new(11.5, FontWeight::Regular, pal.dim),
    );
    let _ = c2.cut_top(8.0);

    if state.client_config.is_none() {
        let wr = c2.cut_top(30.0);
        ui.out.draw.fill_rect(wr, 7.0, pal.warning.alpha(0.18));
        ui.out.draw.text(
            wr.inset(10.0, 0.0),
            if is_vi {
                "Thiếu Google OAuth Client ID (NOTOPLUS_GOOGLE_CLIENT_ID)."
            } else {
                "Missing Google OAuth Client ID (NOTOPLUS_GOOGLE_CLIENT_ID)."
            },
            TextStyle::new(11.5, FontWeight::Medium, pal.warning),
        );
        let _ = c2.cut_top(8.0);
    } else if state.gtasks_scope_required {
        let wr = c2.cut_top(30.0);
        ui.out.draw.fill_rect(wr, 7.0, pal.danger.alpha(0.18));
        ui.out.draw.text(
            wr.inset(10.0, 0.0),
            if is_vi {
                "Cần cấp lại quyền Google Tasks — hãy kết nối lại tài khoản."
            } else {
                "Google Tasks scope required — please reconnect Google account."
            },
            TextStyle::new(11.5, FontWeight::Medium, pal.danger),
        );
        let _ = c2.cut_top(8.0);
    }

    let mut gt_row = c2.cut_top(32.0);
    if let Some(acct) = &state.active_google {
        pill_button(
            ui,
            widget_id("gt_signout"),
            gt_row.cut_right(104.0),
            None,
            copy.settings_disconnect,
            ButtonTone::Danger,
            Action::DisconnectGoogle,
        );
        let _ = gt_row.cut_right(6.0);
        pill_button(
            ui,
            widget_id("gt_force_full"),
            gt_row.cut_right(124.0),
            Some(icons::SYNC),
            if is_vi {
                "Đồng bộ lại hết"
            } else {
                "Force Full Sync"
            },
            ButtonTone::Secondary,
            Action::ForceFullGoogleTasksSync,
        );
        let _ = gt_row.cut_right(6.0);
        pill_button(
            ui,
            widget_id("gt_refresh"),
            gt_row.cut_right(94.0),
            Some(icons::REFRESH),
            if is_vi { "Tải lại" } else { "Refresh" },
            ButtonTone::Secondary,
            Action::RefreshGoogleLists,
        );
        ui.out.draw.text(
            gt_row,
            format!("{} ({map_len})", acct.email),
            TextStyle::new(11.5, FontWeight::Medium, pal.success).tabular(),
        );
        if map_len > 0 {
            let _ = c2.cut_top(8.0);
            render_google_tasks_mappings(ui, state, c2.cut_top(list_h - 8.0));
        }
    } else {
        pill_button(
            ui,
            widget_id("gt_connect"),
            gt_row.cut_right(112.0),
            Some(icons::LINK),
            copy.settings_connect,
            ButtonTone::Primary,
            Action::ConnectGoogle,
        );
        ui.out.draw.text(
            gt_row,
            copy.settings_not_connected,
            TextStyle::new(12.0, FontWeight::Regular, pal.dim),
        );
    }
    cur_y + card_h + 16.0
}

fn render_google_tasks_mappings(ui: &mut Ui<'_, Action>, state: &AppState, m_vp: Rect) {
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let map_len = state.google_tasks_config.mappings.len();
    let msy = ui.register_scroll(
        widget_id("gt-maps-scroll"),
        m_vp,
        count_f32(map_len) * 36.0 + 4.0,
    );
    ui.push_clip(m_vp, 4.0);
    let mut my = m_vp.y - msy;
    for mapping in &state.google_tasks_config.mappings {
        let mut mr = Rect::new(m_vp.x, my, m_vp.w, 32.0);
        let sw = mr.cut_right(44.0);
        switch_control(
            ui,
            widget_id(("gt-sw", mapping.google_task_list_id.as_str())),
            sw,
            mapping.is_enabled,
            Action::ToggleGoogleListMapping(mapping.google_task_list_id.clone()),
        );
        let _ = mr.cut_right(6.0);
        pill_button(
            ui,
            widget_id(("gt-mkp", mapping.google_task_list_id.as_str())),
            mr.cut_right(76.0),
            Some(icons::ADD),
            if is_vi { "Dự án" } else { "Proj" },
            ButtonTone::Ghost,
            Action::AutoCreateProjectForGoogleList(mapping.google_task_list_id.clone()),
        );
        let _ = mr.cut_right(4.0);
        let target_lbl = if mapping.target_type == GoogleTaskTargetType::Inbox {
            copy.nav_inbox.to_string()
        } else {
            mapping
                .project_id
                .as_deref()
                .and_then(|pid| state.snapshot.projects.iter().find(|pr| pr.id == pid))
                .map_or_else(|| copy.nav_inbox.to_string(), |pr| pr.name.clone())
        };
        pill_button(
            ui,
            widget_id(("gt-cyc", mapping.google_task_list_id.as_str())),
            mr.cut_right(112.0),
            Some(icons::FOLDER),
            &target_lbl,
            ButtonTone::Secondary,
            Action::CycleGoogleListTarget(mapping.google_task_list_id.clone()),
        );
        ui.out.draw.text(
            mr,
            &mapping.google_task_list_title,
            TextStyle::new(12.5, FontWeight::Medium, pal.text),
        );
        my += 36.0;
    }
    ui.pop_clip();
}

// ============================================================================
// Tab 4: Notifications (Test btn, Section headers, Daemon, In-App Badges, Sound Kind, DND Pills)
// ============================================================================

fn render_notifications_tab(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    mut cur_y: f32,
    width: f32,
) -> f32 {
    cur_y = render_notifications_channels_card(ui, state, origin_x, cur_y, width);
    render_notifications_events_and_dnd(ui, state, origin_x, cur_y, width)
}

fn render_notifications_channels_card(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    mut cur_y: f32,
    width: f32,
) -> f32 {
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let pal = ui.palette;

    let mut top = Rect::new(origin_x, cur_y, width, 34.0);
    pill_button(
        ui,
        widget_id("set-test-notif"),
        top.cut_right(146.0),
        Some(icons::BELL),
        if is_vi {
            "Thử thông báo"
        } else {
            "Test Notification"
        },
        ButtonTone::Secondary,
        Action::SendTestNotification,
    );
    section_subheader(
        ui,
        top,
        if is_vi {
            "KÊNH THÔNG BÁO"
        } else {
            "DELIVERY CHANNELS"
        },
    );
    cur_y += 38.0;

    let c1_r = Rect::new(origin_x, cur_y, width, 198.0);
    draw_card_14(ui, c1_r, false);
    let mut c1 = c1_r.inset(16.0, 12.0);
    setting_toggle_row(
        ui,
        "notif_push",
        c1.cut_top(32.0),
        copy.settings_desktop_push,
        state.prefs.notifications.desktop_push,
        Action::ToggleDesktopPush,
    );
    let _ = c1.cut_top(6.0);
    setting_toggle_row(
        ui,
        "notif_daemon",
        c1.cut_top(32.0),
        if is_vi {
            "Dịch vụ nhắc nền (chạy ngay cả khi đóng app)"
        } else {
            "Background reminder daemon (runs when app closed)"
        },
        state.prefs.notifications.background_daemon_enabled,
        Action::ToggleBackgroundDaemon,
    );
    let _ = c1.cut_top(6.0);
    setting_toggle_row(
        ui,
        "notif_badges",
        c1.cut_top(32.0),
        if is_vi {
            "Huy hiệu thông báo trong ứng dụng"
        } else {
            "In-app notification badges"
        },
        state.prefs.notifications.in_app_badges,
        Action::ToggleInAppBadges,
    );
    let _ = c1.cut_top(6.0);
    setting_toggle_row(
        ui,
        "notif_sound",
        c1.cut_top(32.0),
        copy.settings_sound,
        state.prefs.notifications.sound_enabled,
        Action::ToggleSoundEnabled,
    );
    let _ = c1.cut_top(6.0);
    let mut s_row = c1.cut_top(30.0);
    let sk_idx = match state.prefs.notifications.sound_kind {
        NotificationSoundKind::Chime => 0,
        NotificationSoundKind::Pop => 1,
        NotificationSoundKind::Subtle => 2,
    };
    segmented_control(
        ui,
        widget_id("notif_sound_kind"),
        s_row.cut_right(236.0).center(232.0, 28.0),
        &[
            (
                "Chime",
                Action::SetNotificationSoundKind(NotificationSoundKind::Chime),
            ),
            (
                "Pop",
                Action::SetNotificationSoundKind(NotificationSoundKind::Pop),
            ),
            (
                "Subtle",
                Action::SetNotificationSoundKind(NotificationSoundKind::Subtle),
            ),
        ],
        sk_idx,
    );
    ui.out.draw.text(
        s_row,
        if is_vi {
            "Kiểu âm thanh"
        } else {
            "Sound style"
        },
        TextStyle::new(12.5, FontWeight::Regular, pal.dim),
    );
    cur_y + 210.0
}

fn render_notifications_events_and_dnd(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    origin_x: f32,
    mut cur_y: f32,
    width: f32,
) -> f32 {
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;

    section_subheader(
        ui,
        Rect::new(origin_x, cur_y, width, 22.0),
        if is_vi {
            "SỰ KIỆN NHẮC NHỞ"
        } else {
            "EVENTS"
        },
    );
    cur_y += 24.0;
    let c2_r = Rect::new(origin_x, cur_y, width, 128.0);
    draw_card_14(ui, c2_r, false);
    let mut c2 = c2_r.inset(16.0, 12.0);
    setting_toggle_row(
        ui,
        "notif_trem",
        c2.cut_top(32.0),
        if is_vi {
            "Nhắc hạn công việc"
        } else {
            "Task reminders"
        },
        state.prefs.notifications.task_reminders,
        Action::ToggleTaskReminders,
    );
    let _ = c2.cut_top(6.0);
    setting_toggle_row(
        ui,
        "notif_digest",
        c2.cut_top(32.0),
        if is_vi {
            "Tổng hợp sáng hằng ngày (08:00)"
        } else {
            "Daily morning digest (08:00)"
        },
        state.prefs.notifications.daily_digest,
        Action::ToggleDailyDigest,
    );
    let _ = c2.cut_top(6.0);
    setting_toggle_row(
        ui,
        "notif_sync",
        c2.cut_top(32.0),
        copy.settings_sync_alerts,
        state.prefs.notifications.sync_alerts,
        Action::ToggleSyncAlerts,
    );
    cur_y += 140.0;

    section_subheader(
        ui,
        Rect::new(origin_x, cur_y, width, 22.0),
        if is_vi {
            "KHÔNG LÀM PHIỀN"
        } else {
            "DO NOT DISTURB"
        },
    );
    cur_y += 24.0;
    let dnd_h = if state.prefs.notifications.dnd_enabled {
        126.0
    } else {
        58.0
    };
    let c3_r = Rect::new(origin_x, cur_y, width, dnd_h);
    draw_card_14(ui, c3_r, false);
    let mut c3 = c3_r.inset(16.0, 12.0);
    setting_toggle_row(
        ui,
        "notif_dnd",
        c3.cut_top(32.0),
        copy.settings_dnd,
        state.prefs.notifications.dnd_enabled,
        Action::ToggleDndEnabled,
    );
    if state.prefs.notifications.dnd_enabled {
        let _ = c3.cut_top(8.0);
        render_dnd_pills_row(
            ui,
            c3.cut_top(28.0),
            if is_vi { "Bắt đầu" } else { "Start" },
            &state.prefs.notifications.dnd_start,
            &["21:00", "22:00", "23:00", "00:00"],
            "dnd-s",
            Action::SetDndStart,
        );
        let _ = c3.cut_top(6.0);
        render_dnd_pills_row(
            ui,
            c3.cut_top(28.0),
            if is_vi { "Kết thúc" } else { "End" },
            &state.prefs.notifications.dnd_end,
            &["06:00", "07:00", "08:00", "09:00"],
            "dnd-e",
            Action::SetDndEnd,
        );
    }
    cur_y + dnd_h + 16.0
}

fn render_dnd_pills_row(
    ui: &mut Ui<'_, Action>,
    mut row: Rect,
    label: &str,
    current: &str,
    choices: &[&str],
    id_prefix: &str,
    make_act: impl Fn(String) -> Action,
) {
    let p = ui.palette;
    ui.out.draw.text(
        row.cut_left(96.0),
        label,
        TextStyle::new(12.0, FontWeight::Medium, p.dim),
    );
    let pw = 58.0;
    for (idx, &val) in choices.iter().enumerate() {
        let r = row.cut_left(pw);
        pill_button(
            ui,
            widget_id((id_prefix, idx)),
            r,
            None,
            val,
            if current == val {
                ButtonTone::Primary
            } else {
                ButtonTone::Secondary
            },
            make_act(val.to_string()),
        );
        let _ = row.cut_left(6.0);
    }
}

// ============================================================================
// Root Settings Overlay (`clamp(440..896) × clamp(280..660)` + Full Footer)
// ============================================================================

pub(crate) fn render_settings_overlay(ui: &mut Ui<'_, Action>, state: &AppState) {
    if !state.settings_open {
        return;
    }
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);

    ui.set_layer(2);
    ui.out.draw.fill_rect(
        ui.viewport,
        0.0,
        Color::BLACK.alpha(if pal.is_dark { 0.48 } else { 0.24 }),
    );
    ui.click_spot(
        widget_id("settings_scrim"),
        ui.viewport,
        Action::CancelSettingsModal,
        CursorKind::Arrow,
        None,
    );

    let mw = (ui.viewport.w - 40.0).clamp(440.0, 896.0);
    let mh = (ui.viewport.h - 48.0).clamp(280.0, 660.0);
    let modal = ui.viewport.center(mw, mh);
    draw_popover_surface(ui, modal);

    let mut shell = modal;
    render_settings_header_and_footer(ui, state, &mut shell);

    let rail_w = 192.0_f32.min(shell.w * 0.32);
    let rail = shell.cut_left(rail_w);
    ui.out.draw.line(
        Point::new(rail.right(), rail.y),
        Point::new(rail.right(), rail.bottom()),
        1.0,
        pal.hairline,
    );
    let mut r_in = rail.inset(10.0, 12.0);
    let tabs = [
        (
            SettingsCategory::General,
            icons::SETTINGS,
            copy.settings_general,
        ),
        (
            SettingsCategory::Appearance,
            icons::PALETTE,
            copy.settings_appearance,
        ),
        (SettingsCategory::Sync, icons::CLOUD, copy.settings_sync),
        (
            SettingsCategory::Notifications,
            icons::BELL,
            copy.settings_notifications,
        ),
    ];
    for (cat, ico, lbl) in tabs {
        let row = r_in.cut_top(38.0);
        sidebar_nav_item(
            ui,
            widget_id(("set_cat", lbl)),
            row,
            ico,
            None,
            lbl,
            None,
            state.settings_category == cat,
            Action::OpenSettings(cat),
        );
        let _ = r_in.cut_top(4.0);
    }

    let body_vp = shell.inset(20.0, 14.0);
    let has_release_notes = state
        .updater
        .release_notes
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty());
    let est_h = match state.settings_category {
        SettingsCategory::General => {
            if has_release_notes {
                820.0
            } else {
                754.0
            }
        }
        SettingsCategory::Appearance => 540.0,
        SettingsCategory::Sync => 860.0,
        SettingsCategory::Notifications => 580.0,
    };
    let sy = ui.register_scroll(
        widget_id(("set-body-scroll", format!("{:?}", state.settings_category))),
        body_vp,
        est_h,
    );
    ui.push_clip(body_vp, 0.0);
    let y0 = body_vp.y - sy;
    match state.settings_category {
        SettingsCategory::General => {
            let _ = render_general_tab(ui, state, body_vp.x, y0, body_vp.w);
        }
        SettingsCategory::Appearance => {
            let _ = render_appearance_tab(ui, state, body_vp.x, y0, body_vp.w);
        }
        SettingsCategory::Sync => {
            let _ = render_sync_tab(ui, state, body_vp.x, y0, body_vp.w);
        }
        SettingsCategory::Notifications => {
            let _ = render_notifications_tab(ui, state, body_vp.x, y0, body_vp.w);
        }
    }
    ui.pop_clip();
    ui.set_layer(0);
    let _ = TextAlign::Left;
}

fn render_settings_header_and_footer(ui: &mut Ui<'_, Action>, state: &AppState, shell: &mut Rect) {
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;

    let hdr_r = shell.cut_top(56.0);
    ui.out.draw.line(
        Point::new(hdr_r.x, hdr_r.bottom()),
        Point::new(hdr_r.right(), hdr_r.bottom()),
        1.0,
        pal.hairline,
    );
    let mut hi = hdr_r.inset(20.0, 10.0);
    icon_button(
        ui,
        widget_id("set_close"),
        hi.cut_right(32.0).center(32.0, 32.0),
        icons::CLOSE,
        13.0,
        false,
        copy.cancel,
        Action::CancelSettingsModal,
    );
    ui.out.draw.text(
        hi.cut_top(20.0),
        if is_vi { "Cài đặt" } else { "Settings" },
        TextStyle::new(16.0, FontWeight::Bold, pal.text),
    );
    ui.out.draw.text(
        hi,
        if is_vi {
            "Tuỳ chỉnh ứng dụng, giao diện, đồng bộ đám mây và thông báo"
        } else {
            "Configure workspace, appearance, cloud sync, and notifications"
        },
        TextStyle::new(11.5, FontWeight::Regular, pal.muted),
    );

    let ftr_r = shell.cut_bottom(54.0);
    ui.out.draw.line(
        Point::new(ftr_r.x, ftr_r.y),
        Point::new(ftr_r.right(), ftr_r.y),
        1.0,
        pal.hairline,
    );
    let mut fi = ftr_r.inset(20.0, 10.0);
    pill_button(
        ui,
        widget_id("set_reset_def"),
        fi.cut_left(156.0),
        Some(icons::RESET),
        if is_vi {
            "Khôi phục mặc định"
        } else {
            "Reset to defaults"
        },
        ButtonTone::Ghost,
        Action::ResetSettingsToDefaults,
    );
    pill_button(
        ui,
        widget_id("set_save_prefs"),
        fi.cut_right(134.0),
        Some(icons::CHECK),
        if is_vi {
            "Lưu cài đặt"
        } else {
            "Save preferences"
        },
        ButtonTone::Primary,
        Action::SaveSettingsModal,
    );
    let _ = fi.cut_right(8.0);
    pill_button(
        ui,
        widget_id("set_cancel_prefs"),
        fi.cut_right(84.0),
        None,
        copy.cancel,
        ButtonTone::Secondary,
        Action::CancelSettingsModal,
    );
}
