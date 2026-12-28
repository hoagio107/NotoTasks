//! Column 1: Exact 62px GPUI Fern Left Icon Rail styled on Smooth frosted glass.

use crate::actions::Action;
use crate::state::{AppState, NavSection};
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::models::{CloudSyncProvider, LocaleMode};

pub(crate) const FERN_RAIL_WIDTH: f32 = 62.0;

fn account_initials(state: &AppState) -> Option<String> {
    let gg = state
        .active_google
        .as_ref()
        .map(|a| a.name.trim())
        .filter(|s| !s.is_empty());
    let pc = state
        .pcloud_meta
        .as_ref()
        .map(|m| m.email.trim())
        .filter(|s| !s.is_empty());
    let name = match state.prefs.cloud_sync_provider {
        CloudSyncProvider::GoogleDrive => gg.or(pc),
        CloudSyncProvider::PCloud => pc.or(gg),
    }?;
    let mut chars: String = name
        .split_whitespace()
        .filter_map(|part| part.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase();
    if chars.is_empty() {
        chars = name.chars().take(2).collect::<String>().to_uppercase();
    }
    (!chars.is_empty()).then_some(chars)
}

fn render_rail_avatar(ui: &mut Ui<'_, Action>, state: &AppState, rect: Rect) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let has_cloud = state.sync_provider_connected();
    let id = widget_id("fern-rail-avatar");
    let hovered = ui.is_hovered(id);
    let active = state.account_popover_open;
    let bg = if active {
        p.rail_active_bg
    } else {
        p.rail_icon.alpha(if p.is_dark {
            if hovered { 0.22 } else { 0.14 }
        } else if hovered {
            0.24
        } else {
            0.16
        })
    };
    let ring = if active {
        p.accent
    } else {
        p.rail_icon.alpha(0.28)
    };
    let radius = rect.w.min(rect.h) * 0.5;
    let center = Point::new(rect.cx(), rect.cy());
    ui.out
        .draw
        .circle(center, radius, Some(bg), Some((1.2, ring)));

    if let Some(code) = account_initials(state) {
        ui.out.draw.text(
            rect,
            code,
            TextStyle::new(11.5, FontWeight::SemiBold, p.rail_icon).align(TextAlign::Center),
        );
    } else {
        ui.out.draw.icon(rect, icons::USER, 16.0, p.rail_icon);
    }

    let dot_col = if state.syncing {
        Some(p.accent)
    } else if has_cloud {
        Some(p.success)
    } else {
        None
    };
    if let Some(dot) = dot_col {
        let offset = radius * 0.72;
        let pt = Point::new(center.x + offset, center.y + offset);
        ui.out
            .draw
            .circle(pt, 4.2, Some(dot), Some((1.6, p.rail_bg.over(p.solid))));
    }
    let tip = match (
        state.prefs.cloud_sync_provider,
        &state.active_google,
        &state.pcloud_meta,
    ) {
        (CloudSyncProvider::GoogleDrive, Some(acct), _) => {
            format!("{} · Google Drive", acct.email)
        }
        (CloudSyncProvider::PCloud, _, Some(meta)) => format!("{} · pCloud", meta.email),
        _ if is_vi => "Tài khoản Local · Đăng nhập / Đồng bộ".to_string(),
        _ => "Local Account · Sign in / Sync".to_string(),
    };
    ui.click_spot(
        id,
        rect,
        Action::ToggleAccountPopover,
        CursorKind::Hand,
        Some(tip),
    );
}

fn rail_icon_btn(
    ui: &mut Ui<'_, Action>,
    id: u64,
    rect: Rect,
    glyph: &str,
    tip: &str,
    active: bool,
    badge_dot: Option<Color>,
    action: Action,
) {
    let p = ui.palette;
    let hovered = ui.is_hovered(id);
    if active {
        ui.out.draw.fill_rect(rect, 8.0, p.rail_active_bg);
    } else if hovered {
        ui.out.draw.fill_rect(
            rect,
            8.0,
            p.rail_icon.alpha(if p.is_dark { 0.09 } else { 0.12 }),
        );
    }
    let col = if active || hovered {
        p.rail_icon
    } else {
        p.rail_icon_muted
    };
    ui.out.draw.icon(rect, glyph, 17.0, col);
    if let Some(dot) = badge_dot {
        ui.out.draw.circle(
            Point::new(rect.right() - 6.0, rect.y + 6.0),
            3.5,
            Some(dot),
            Some((1.2, p.rail_bg.over(p.solid))),
        );
    }
    ui.click_spot(id, rect, action, CursorKind::Hand, Some(tip.to_string()));
}

/// Renders the full 62px Fern Left Icon Rail (Column 1).
pub(crate) fn render_fern_icon_rail(ui: &mut Ui<'_, Action>, state: &AppState, rect: Rect) {
    let p = ui.palette;

    // Seamless outer shell frame matching the Titlebar (workspace inset L-border is drawn in `layout.rs`).
    ui.out.draw.fill_rect(rect, 0.0, p.rail_bg);

    let mut col = Rect::new(rect.x, rect.y + 6.0, rect.w, (rect.h - 18.0).max(0.0));

    render_rail_nav_sections(ui, state, &mut col);
    render_rail_bottom_tools(ui, state, &mut col);

    if col.h > 8.0 {
        ui.add_caption(col);
    }
}

fn render_rail_nav_sections(ui: &mut Ui<'_, Action>, state: &AppState, col: &mut Rect) {
    let p = ui.palette;
    let strings = desktop_strings_for(state.prefs.locale);
    let focus_running = state.pomodoro.running;
    let nav_items: [(&str, &str, &str, NavSection, Option<Color>); 8] = [
        (
            "tasks",
            icons::CHECK_BOX,
            strings.rail_tasks,
            NavSection::Tasks,
            None,
        ),
        (
            "projects",
            icons::FOLDER,
            strings.rail_projects,
            NavSection::Projects,
            None,
        ),
        (
            "recurring",
            icons::REPEAT,
            strings.rail_recurring,
            NavSection::Recurring,
            None,
        ),
        (
            "calendar",
            icons::CALENDAR,
            strings.rail_calendar,
            NavSection::Calendar,
            None,
        ),
        (
            "habits",
            icons::FLAME,
            strings.rail_habits,
            NavSection::Habits,
            None,
        ),
        (
            "focus",
            icons::TARGET,
            strings.rail_focus,
            NavSection::Focus,
            focus_running.then_some(p.success),
        ),
        (
            "kanban",
            icons::KANBAN,
            strings.rail_kanban,
            NavSection::Kanban,
            None,
        ),
        (
            "stats",
            icons::PIE_CHART,
            strings.rail_statistics,
            NavSection::Statistics,
            None,
        ),
    ];

    for (key, glyph, tip, sec, dot) in nav_items {
        let slot = col.cut_top(37.0);
        let active = state.active_section == sec && !state.search_modal_open;
        rail_icon_btn(
            ui,
            widget_id(("rail-sec", key)),
            slot.center(34.0, 34.0),
            glyph,
            tip,
            active,
            dot,
            Action::SelectSection(sec),
        );
        if sec == NavSection::Focus && focus_running && state.active_section != NavSection::Focus {
            let clk_slot = col.cut_top(18.0);
            let secs = if state.pomodoro.is_stopwatch {
                state.pomodoro.elapsed_secs
            } else {
                state.pomodoro.remaining_secs
            };
            let pill = clk_slot.center(42.0, 16.0);
            ui.out.draw.fill_rect(pill, 4.0, p.rail_active_bg);
            ui.out.draw.text(
                pill,
                format!("{:02}:{:02}", secs / 60, secs % 60),
                TextStyle::new(9.5, FontWeight::SemiBold, p.rail_icon)
                    .align(TextAlign::Center)
                    .tabular(),
            );
            ui.click_spot(
                widget_id("rail-focus-clock"),
                pill,
                Action::SelectSection(NavSection::Focus),
                CursorKind::Hand,
                None,
            );
        }
    }
}

fn render_rail_bottom_tools(ui: &mut Ui<'_, Action>, state: &AppState, col: &mut Rect) {
    let p = ui.palette;
    let strings = desktop_strings_for(state.prefs.locale);
    let set_slot = col.cut_bottom(37.0);
    rail_icon_btn(
        ui,
        widget_id("rail-settings"),
        set_slot.center(34.0, 34.0),
        icons::SETTINGS,
        strings.sidebar_settings_label,
        state.settings_open,
        None,
        Action::OpenSettings(state.settings_category),
    );

    let unread = state.notifications.iter().filter(|n| n.unread).count();
    let notif_dot = (unread > 0 && state.prefs.notifications.in_app_badges).then_some(p.danger);
    let notif_slot = col.cut_bottom(37.0);
    rail_icon_btn(
        ui,
        widget_id("rail-notif"),
        notif_slot.center(34.0, 34.0),
        icons::BELL,
        strings.notifications_title,
        state.notifications_open,
        notif_dot,
        Action::ToggleNotifications,
    );

    let sync_dot = (state.sync_provider_connected() && !state.syncing).then_some(p.success);
    let sync_slot = col.cut_bottom(37.0);
    rail_icon_btn(
        ui,
        widget_id("rail-sync"),
        sync_slot.center(34.0, 34.0),
        if state.syncing {
            icons::LOADER
        } else {
            icons::SYNC
        },
        strings.action_sync_now,
        state.syncing,
        sync_dot,
        Action::SyncNow,
    );

    if !state.undo_stack.is_empty() {
        let undo_slot = col.cut_bottom(37.0);
        let tip = if state.prefs.locale == LocaleMode::Vi {
            "Hoàn tác (Ctrl+Z)"
        } else {
            "Undo (Ctrl+Z)"
        };
        rail_icon_btn(
            ui,
            widget_id("rail-undo"),
            undo_slot.center(34.0, 34.0),
            icons::UNDO,
            tip,
            false,
            None,
            Action::Undo,
        );
    }

    // Open Desktop Widget sits directly below the circular account Avatar in the sidebar rail.
    let widget_slot = col.cut_bottom(37.0);
    rail_icon_btn(
        ui,
        widget_id("rail-open-widget"),
        widget_slot.center(34.0, 34.0),
        icons::EXTERNAL_LINK,
        strings.action_open_widget,
        false,
        None,
        Action::OpenWidgetApp,
    );

    // Circular account avatar sits directly above Open Widget -> Sync / Notifications / Settings.
    let _ = col.cut_bottom(4.0);
    let av_slot = col.cut_bottom(38.0);
    render_rail_avatar(ui, state, av_slot.center(32.0, 32.0));
}
