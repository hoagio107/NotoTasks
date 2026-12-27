use crate::shell::settings_modal::TasksSettingsTab;
use crate::shell::sidebar::{NavSection, svg_icon};
use crate::shell::ui_kit::{arke_icon_btn, tauri_popover_shell, with_tooltip};
use crate::shell::{NotoShell, SyncRunState};
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette, elev_menu};
use chrono::Local;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, BoxShadow, Context, FontWeight, Hsla, InteractiveElement, IntoElement, MouseButton,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, WindowControlArea, div, point,
    rgb, rgba,
};
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for};
use notoplus_domain::models::{LocaleMode, NotificationKind, StoredNotification};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TrafficLightBtn {
    Close,
    Minimize,
    Maximize,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum NotificationsFilterTab {
    #[default]
    All,
    Unread,
}

fn format_relative_notif_time(ms: i64, locale: LocaleMode) -> String {
    let diff_secs = (Local::now().timestamp_millis() - ms).max(0) / 1000;
    let is_vi = locale == LocaleMode::Vi;
    if diff_secs < 60 {
        if is_vi { "Vừa xong" } else { "Just now" }.to_string()
    } else if diff_secs < 3600 {
        let mins = diff_secs / 60;
        if is_vi {
            format!("{mins} phút trước")
        } else {
            format!("{mins} min ago")
        }
    } else if diff_secs < 86_400 {
        let hrs = diff_secs / 3600;
        if is_vi {
            format!("{hrs} giờ trước")
        } else if hrs == 1 {
            "1 hour ago".to_string()
        } else {
            format!("{hrs} hours ago")
        }
    } else {
        let days = diff_secs / 86_400;
        if is_vi {
            format!("{days} ngày trước")
        } else if days == 1 {
            "1 day ago".to_string()
        } else {
            format!("{days} days ago")
        }
    }
}

fn account_initials(shell: &NotoShell) -> Option<String> {
    let name = shell
        .active_account
        .as_ref()
        .map(|a| a.name.trim())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            shell
                .pcloud_meta
                .as_ref()
                .map(|m| m.email.trim())
                .filter(|s| !s.is_empty())
        })?;
    let mut chars = name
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

fn render_rail_nav_icon(
    id: &'static str,
    icon: &'static str,
    tip: &'static str,
    active: bool,
    badge_dot: Option<gpui::Hsla>,
    p: NotoPalette,
    on_click: impl Fn(&mut NotoShell, &mut gpui::Window, &mut Context<NotoShell>) + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let icon_color = if active {
        p.rail_icon()
    } else {
        p.rail_icon_muted()
    };
    let hover_bg = p.rail_icon().opacity(if p.is_dark { 0.08 } else { 0.15 });
    let btn = div()
        .id(id)
        .relative()
        .size(px(34.))
        .rounded(px(8.))
        .bg(if active {
            p.rail_active_bg()
        } else {
            gpui::transparent_black()
        })
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| if active { s } else { s.bg(hover_bg) })
        .on_click(cx.listener(move |this, _, win, inner_cx| on_click(this, win, inner_cx)))
        .child(svg_icon(icon, 19.0, icon_color))
        .when_some(badge_dot, |el, dot| {
            el.child(
                div()
                    .absolute()
                    .top(px(5.))
                    .right(px(5.))
                    .size(px(7.))
                    .rounded(px(999.))
                    .bg(dot)
                    .border_1()
                    .border_color(p.rail_bg()),
            )
        });
    with_tooltip(btn, tip).into_any_element()
}

fn render_rail_avatar(
    shell: &NotoShell,
    strings: &DesktopStrings,
    is_syncing: bool,
    has_cloud: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let initials = account_initials(shell);
    let avatar_dot = if is_syncing {
        Some(p.primary)
    } else if has_cloud {
        Some(p.success())
    } else {
        None
    };
    let avatar_tip = if has_cloud {
        strings.pcloud_connected_badge
    } else {
        strings.settings_tab_sync_tasks
    };
    with_tooltip(
        div()
            .id("fern-rail-avatar")
            .relative()
            .size(px(32.))
            .rounded(px(8.))
            .bg(p.rail_icon().opacity(if p.is_dark { 0.14 } else { 0.22 }))
            .border_1()
            .border_color(p.rail_icon().opacity(0.24))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|s| s.opacity(0.88))
            .on_click(cx.listener(|this, _, _, inner_cx| {
                this.open_settings_modal(TasksSettingsTab::Sync, inner_cx);
            }))
            .child(if let Some(code) = initials {
                div()
                    .text_size(px(FS_XS))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.rail_icon())
                    .child(code)
                    .into_any_element()
            } else {
                svg_icon("icons/user-circle.svg", 18.0, p.rail_icon()).into_any_element()
            })
            .when_some(avatar_dot, |el, dot| {
                el.child(
                    div()
                        .absolute()
                        .bottom(px(-2.))
                        .right(px(-2.))
                        .size(px(9.))
                        .rounded(px(999.))
                        .bg(dot)
                        .border_2()
                        .border_color(p.rail_bg()),
                )
            }),
        avatar_tip,
    )
    .into_any_element()
}

fn render_rail_focus_clock(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.tasks_ui.focus_ui.is_running || shell.active_section == NavSection::Focus {
        return None;
    }
    let secs = match shell.tasks_ui.focus_ui.mode {
        crate::shell::tasks_state::FocusMode::Pomodoro => shell
            .tasks_ui
            .focus_ui
            .target_seconds
            .saturating_sub(shell.tasks_ui.focus_ui.elapsed_seconds),
        crate::shell::tasks_state::FocusMode::Stopwatch => shell.tasks_ui.focus_ui.elapsed_seconds,
    };
    let clock = format!("{:02}:{:02}", secs / 60, secs % 60);
    Some(
        div()
            .id("rail-focus-clock")
            .px(px(5.))
            .py(px(1.))
            .rounded(px(4.))
            .bg(p.rail_active_bg())
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, inner_cx| {
                this.active_section = NavSection::Focus;
                this.tasks_ui.search_modal_open = false;
                inner_cx.notify();
            }))
            .text_size(px(10.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.rail_icon())
            .child(clock)
            .into_any_element(),
    )
}

fn render_rail_section_btn(
    id: &'static str,
    icon: &'static str,
    tip: &'static str,
    section: NavSection,
    shell: &NotoShell,
    badge_dot: Option<Hsla>,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let active = shell.active_section == section && !shell.tasks_ui.search_modal_open;
    render_rail_nav_icon(
        id,
        icon,
        tip,
        active,
        badge_dot,
        p,
        move |this, _, inner_cx| {
            this.active_section = section;
            this.tasks_ui.calendar_hover = None;
            this.tasks_ui.search_modal_open = false;
            if section == NavSection::Projects && this.tasks_ui.selected_project_id.is_none() {
                this.tasks_ui.selected_project_id = this
                    .snapshot
                    .projects
                    .iter()
                    .find(|pr| pr.status.as_deref() != Some("archived"))
                    .map(|pr| pr.id.clone());
            }
            if matches!(
                section,
                NavSection::Tasks
                    | NavSection::Projects
                    | NavSection::Recurring
                    | NavSection::Statistics
            ) {
                this.refresh_view_cache();
            }
            inner_cx.notify();
        },
        cx,
    )
}

fn render_rail_top_nav(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let focus_dot = shell.tasks_ui.focus_ui.is_running.then_some(p.success());
    let focus_clock = render_rail_focus_clock(shell, p, cx);
    div()
        .pt(px(2.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(3.))
        .child(render_rail_section_btn(
            "rail-nav-tasks",
            "icons/square-check.svg",
            strings.rail_tasks,
            NavSection::Tasks,
            shell,
            None,
            p,
            cx,
        ))
        .child(render_rail_section_btn(
            "rail-nav-projects",
            "icons/folder.svg",
            strings.rail_projects,
            NavSection::Projects,
            shell,
            None,
            p,
            cx,
        ))
        .child(render_rail_section_btn(
            "rail-nav-recurring",
            "icons/repeat.svg",
            strings.rail_recurring,
            NavSection::Recurring,
            shell,
            None,
            p,
            cx,
        ))
        .child(render_rail_section_btn(
            "rail-nav-calendar",
            "icons/calendar.svg",
            strings.rail_calendar,
            NavSection::Calendar,
            shell,
            None,
            p,
            cx,
        ))
        .child(render_rail_section_btn(
            "rail-nav-habits",
            "icons/flame.svg",
            strings.rail_habits,
            NavSection::Habits,
            shell,
            None,
            p,
            cx,
        ))
        .child(render_rail_section_btn(
            "rail-nav-focus",
            "icons/target.svg",
            strings.rail_focus,
            NavSection::Focus,
            shell,
            focus_dot,
            p,
            cx,
        ))
        .children(focus_clock)
        .child(render_rail_section_btn(
            "rail-nav-kanban",
            "icons/layout-kanban.svg",
            strings.rail_kanban,
            NavSection::Kanban,
            shell,
            None,
            p,
            cx,
        ))
        .child(render_rail_section_btn(
            "rail-nav-stats",
            "icons/chart-pie.svg",
            strings.rail_statistics,
            NavSection::Statistics,
            shell,
            None,
            p,
            cx,
        ))
        .child(render_rail_nav_icon(
            "rail-nav-search",
            "icons/search.svg",
            strings.rail_search,
            shell.tasks_ui.search_modal_open,
            None,
            p,
            |this, win, inner_cx| {
                this.tasks_ui.search_modal_open = !this.tasks_ui.search_modal_open;
                if this.tasks_ui.search_modal_open {
                    let inp = this.tasks_ui.task_search_input.clone();
                    inp.update(inner_cx, |s, c| s.focus(win, c));
                }
                inner_cx.notify();
            },
            cx,
        ))
        .into_any_element()
}

fn render_rail_bottom_tools(
    shell: &NotoShell,
    strings: &DesktopStrings,
    is_syncing: bool,
    has_cloud: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let unread_count = shell.notifications.iter().filter(|n| n.unread).count();
    let notif_dot =
        (unread_count > 0 && shell.prefs.notifications.in_app_badges).then_some(p.destructive);
    let sync_dot = (has_cloud && !is_syncing).then_some(p.success());
    let undo_tip = if shell.locale == LocaleMode::Vi {
        "Hoàn tác (Ctrl+Z)"
    } else {
        "Undo (Ctrl+Z)"
    };
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(3.))
        .when(shell.undo_stack.can_undo(), |el| {
            el.child(render_rail_nav_icon(
                "rail-act-undo",
                "icons/undo.svg",
                undo_tip,
                false,
                None,
                p,
                |this, _, inner_cx| this.undo_last_change(inner_cx),
                cx,
            ))
        })
        .child(render_rail_nav_icon(
            "rail-act-sync",
            if is_syncing {
                "icons/loader.svg"
            } else {
                "icons/refresh.svg"
            },
            strings.action_sync_now,
            is_syncing,
            sync_dot,
            p,
            |this, _, inner_cx| this.trigger_manual_sync(inner_cx),
            cx,
        ))
        .child(render_rail_nav_icon(
            "rail-act-notif",
            "icons/bell.svg",
            strings.notifications_title,
            shell.notifications_open,
            notif_dot,
            p,
            |this, _, inner_cx| {
                this.notifications_open = !this.notifications_open;
                inner_cx.notify();
            },
            cx,
        ))
        .child(render_rail_nav_icon(
            "rail-act-settings",
            "icons/settings.svg",
            strings.sidebar_settings_label,
            shell.settings_modal_open,
            None,
            p,
            |this, _, inner_cx| {
                let tab = this.settings_tab;
                this.open_settings_modal(tab, inner_cx);
            },
            cx,
        ))
        .into_any_element()
}

struct TrafficLightSpec {
    id: &'static str,
    dot_id: &'static str,
    kind: TrafficLightBtn,
    icon: &'static str,
    rest_bg: Hsla,
    hover_bg: Hsla,
    active_bg: Hsla,
    glow: Hsla,
    glyph_fg: Hsla,
}

fn render_traffic_light_dot(
    spec: &TrafficLightSpec,
    is_hovered: bool,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let kind = spec.kind;
    let fill = if is_hovered {
        spec.hover_bg
    } else {
        spec.rest_bg
    };
    let active_bg = spec.active_bg;
    let hover_bg = spec.hover_bg;
    let rim = if is_hovered {
        Hsla::from(rgba(0xFFFF_FF72))
    } else {
        Hsla::from(rgba(0x0000_0030))
    };

    let mut dot = div()
        .id(spec.dot_id)
        .size(px(12.))
        .rounded(px(999.))
        .bg(fill)
        .border_1()
        .border_color(rim)
        .flex()
        .items_center()
        .justify_center()
        .group_hover(spec.id, move |s| s.bg(hover_bg))
        .active(move |s| s.bg(active_bg));

    if is_hovered {
        dot = dot
            .shadow(vec![BoxShadow {
                color: spec.glow,
                offset: point(px(0.), px(0.)),
                blur_radius: px(4.5),
                spread_radius: px(0.5),
                inset: false,
            }])
            .child(svg_icon(spec.icon, 8.0, spec.glyph_fg));
    } else {
        dot = dot.opacity(0.80);
    }

    div()
        .id(spec.id)
        .group(spec.id)
        .w(px(18.))
        .h(px(20.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, |_, win, c| {
            win.prevent_default();
            c.stop_propagation();
        })
        .on_hover(cx.listener(move |this, hovered: &bool, _, inner_cx| {
            this.set_traffic_light_hover(kind, *hovered, inner_cx);
        }))
        .on_click(cx.listener(move |this, _, win, inner_cx| match kind {
            TrafficLightBtn::Close => this.handle_traffic_close(win, inner_cx),
            TrafficLightBtn::Minimize => this.handle_traffic_minimize(win, inner_cx),
            TrafficLightBtn::Maximize => this.handle_traffic_maximize(win, inner_cx),
        }))
        .child(dot)
        .into_any_element()
}

/// Top-left macOS-style Red / Yellow / Green circular window controls (Close, Minimize, Maximize).
fn render_traffic_lights(shell: &NotoShell, cx: &mut Context<NotoShell>) -> AnyElement {
    let specs = [
        TrafficLightSpec {
            id: "traffic-btn-close",
            dot_id: "traffic-dot-close",
            kind: TrafficLightBtn::Close,
            icon: "icons/x.svg",
            rest_bg: Hsla::from(rgb(0x00DE_4E47)),
            hover_bg: Hsla::from(rgb(0x00FF_6159)),
            active_bg: Hsla::from(rgb(0x00C8_3D36)),
            glow: Hsla::from(rgba(0xFF5F_5788)),
            glyph_fg: Hsla::from(rgba(0x4D00_00CC)),
        },
        TrafficLightSpec {
            id: "traffic-btn-minimize",
            dot_id: "traffic-dot-minimize",
            kind: TrafficLightBtn::Minimize,
            icon: "icons/minus.svg",
            rest_bg: Hsla::from(rgb(0x00DF_A626)),
            hover_bg: Hsla::from(rgb(0x00FF_CE33)),
            active_bg: Hsla::from(rgb(0x00C7_8F16)),
            glow: Hsla::from(rgba(0xFEBC_2E88)),
            glyph_fg: Hsla::from(rgba(0x5C3A_00CC)),
        },
        TrafficLightSpec {
            id: "traffic-btn-maximize",
            dot_id: "traffic-dot-maximize",
            kind: TrafficLightBtn::Maximize,
            icon: "icons/plus.svg",
            rest_bg: Hsla::from(rgb(0x0024_AA39)),
            hover_bg: Hsla::from(rgb(0x0032_E24F)),
            active_bg: Hsla::from(rgb(0x001B_942D)),
            glow: Hsla::from(rgba(0x28C8_4088)),
            glyph_fg: Hsla::from(rgba(0x004B_0ECC)),
        },
    ];

    div()
        .id("rail-traffic-lights")
        .w_full()
        .px(px(4.))
        .flex()
        .items_center()
        .justify_center()
        .children(specs.iter().map(|spec| {
            render_traffic_light_dot(spec, shell.traffic_hovered == Some(spec.kind), cx)
        }))
        .into_any_element()
}

/// Floating tooltip revealed after 1s of uninterrupted hover over any sidebar traffic-light button.
pub(crate) fn render_traffic_light_tooltip(
    shell: &NotoShell,
    is_maximized: bool,
    p: NotoPalette,
) -> Option<AnyElement> {
    let btn = shell.traffic_tooltip_shown?;
    let strings = desktop_strings_for(shell.locale);
    let (label, dot_col, left_px) = match btn {
        TrafficLightBtn::Close => (strings.window_btn_close, Hsla::from(rgb(0x00FF_5F57)), 8.0),
        TrafficLightBtn::Minimize => (
            strings.window_btn_minimize,
            Hsla::from(rgb(0x00FE_BC2E)),
            20.0,
        ),
        TrafficLightBtn::Maximize => (
            if is_maximized {
                strings.window_btn_restore
            } else {
                strings.window_btn_maximize
            },
            Hsla::from(rgb(0x0028_C840)),
            34.0,
        ),
    };

    Some(
        div()
            .id("traffic-light-tooltip")
            .absolute()
            .top(px(34.))
            .left(px(left_px))
            .px(px(9.))
            .py(px(4.))
            .rounded(px(6.))
            .bg(p.popover)
            .border_1()
            .border_color(p.border)
            .shadow(elev_menu(p))
            .flex()
            .items_center()
            .gap(px(6.))
            .child(div().size(px(6.)).rounded(px(999.)).bg(dot_col))
            .child(
                div()
                    .whitespace_nowrap()
                    .text_size(px(FS_XS))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.foreground)
                    .child(label),
            )
            .into_any_element(),
    )
}

/// Column 1: Fern-inspired narrow vertical Icon Rail with top-left window traffic lights,
/// avatar, core views, draggable middle spacer, and pinned tools.
pub(crate) fn render_fern_icon_rail(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let is_syncing = shell.sync_state == SyncRunState::Syncing;
    let has_cloud = shell.pcloud_meta.is_some();

    div()
        .id("fern-icon-rail")
        .flex_none()
        .w(px(62.))
        .h_full()
        .pt(px(10.))
        .pb(px(12.))
        .bg(p.rail_bg())
        .border_r_1()
        .border_color(p.rail_border())
        .flex()
        .flex_col()
        .items_center()
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.))
                .child(render_traffic_lights(shell, cx))
                .child(render_rail_avatar(
                    shell, strings, is_syncing, has_cloud, p, cx,
                ))
                .child(render_rail_top_nav(shell, strings, p, cx)),
        )
        .child(
            div()
                .flex_1()
                .w_full()
                .min_h(px(16.))
                .window_control_area(WindowControlArea::Drag),
        )
        .child(render_rail_bottom_tools(
            shell, strings, is_syncing, has_cloud, p, cx,
        ))
        .into_any_element()
}

fn render_notif_row(
    item: &StoredNotification,
    locale: LocaleMode,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let id = item.id.clone();
    let task_id = item.task_id.clone();
    let (avatar_bg, icon_fg) = match item.kind {
        NotificationKind::TaskReminder | NotificationKind::TaskDue => (p.primary_soft(), p.primary),
        NotificationKind::SyncAlert => (p.destructive_soft(), p.destructive),
        NotificationKind::DailyDigest | NotificationKind::System => (p.muted, p.body_fg()),
    };
    let rel_time = format_relative_notif_time(item.created_at_ms, locale);
    let mut row = div()
        .id(SharedString::from(format!("notif-{id}")))
        .w_full()
        .p(px(16.))
        .border_b_1()
        .border_color(p.border)
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .active(move |s| s.bg(p.wash_strong()))
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.mark_notification_read(&id, inner_cx);
            if let Some(tid) = task_id.clone() {
                this.settings_modal_open = false;
                if !matches!(
                    this.active_section,
                    NavSection::Tasks
                        | NavSection::Projects
                        | NavSection::Recurring
                        | NavSection::Calendar
                        | NavSection::Kanban
                ) {
                    this.active_section = NavSection::Tasks;
                }
                this.select_task(Some(tid), inner_cx);
                this.notifications_open = false;
            }
        }))
        .flex()
        .items_start()
        .gap(px(14.));
    if !item.unread {
        row = row.opacity(0.65);
    }
    row.child(
        div()
            .relative()
            .flex_none()
            .size(px(36.))
            .rounded(px(999.))
            .bg(avatar_bg)
            .flex()
            .items_center()
            .justify_center()
            .child(svg_icon("icons/bell-ringing.svg", 16.0, icon_fg))
            .when(item.unread, |el| {
                el.child(
                    div()
                        .absolute()
                        .top(px(-2.))
                        .right(px(-2.))
                        .size(px(10.))
                        .rounded(px(999.))
                        .bg(p.destructive)
                        .border_2()
                        .border_color(p.popover),
                )
            }),
    )
    .child(
        div()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .text_size(px(FS_SM))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.heading_fg())
                    .child(item.title.clone()),
            )
            .child(
                div()
                    .text_size(px(FS_SM))
                    .text_color(p.muted_fg)
                    .child(item.detail.clone()),
            )
            .child(
                div()
                    .pt(px(2.))
                    .text_size(px(FS_XS))
                    .text_color(p.muted_fg)
                    .child(rel_time),
            ),
    )
    .into_any_element()
}

fn render_notif_underline_tab(
    id: &'static str,
    label: &'static str,
    count: usize,
    active: bool,
    target: NotificationsFilterTab,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut tab = div()
        .id(id)
        .relative()
        .h(px(40.))
        .px(px(10.))
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .hover(move |s| s.text_color(p.heading_fg()))
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.notifications_filter_tab = target;
            inner_cx.notify();
        }))
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if active { p.heading_fg() } else { p.muted_fg })
                .child(label),
        );
    if count > 0 {
        tab = tab.child(
            div()
                .h(px(20.))
                .px(px(6.))
                .rounded(px(999.))
                .bg(p.muted)
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.body_fg())
                .child(count.to_string()),
        );
    }
    if active {
        tab = tab.child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(2.))
                .bg(p.primary),
        );
    }
    tab.into_any_element()
}

fn render_notif_header(
    shell: &NotoShell,
    strings: &DesktopStrings,
    total_count: usize,
    unread_count: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tab_all = shell.notifications_filter_tab == NotificationsFilterTab::All;
    let tab_unread = shell.notifications_filter_tab == NotificationsFilterTab::Unread;

    let mut top = div()
        .w_full()
        .px(px(16.))
        .py(px(12.))
        .border_b_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(strings.notifications_title),
        );

    if total_count > 0 {
        top = top.child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(with_tooltip(
                    arke_icon_btn("notif-mark-all", 32.0, false, p)
                        .on_click(cx.listener(|this, _, _, inner_cx| {
                            this.mark_all_notifications_read(inner_cx);
                        }))
                        .child(svg_icon("icons/checks.svg", 16.0, p.body_fg())),
                    strings.notifications_mark_read,
                ))
                .child(with_tooltip(
                    arke_icon_btn("notif-clear-all", 32.0, false, p)
                        .on_click(cx.listener(|this, _, _, inner_cx| {
                            this.clear_all_notifications(inner_cx);
                        }))
                        .child(svg_icon("icons/trash.svg", 16.0, p.destructive)),
                    strings.notifications_clear,
                )),
        );
    }

    let tabs = div()
        .w_full()
        .h(px(40.))
        .px(px(8.))
        .border_b_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .gap(px(6.))
        .child(render_notif_underline_tab(
            "notif-tab-all",
            strings.notifications_tab_all,
            total_count,
            tab_all,
            NotificationsFilterTab::All,
            p,
            cx,
        ))
        .child(render_notif_underline_tab(
            "notif-tab-unread",
            strings.notifications_tab_unread,
            unread_count,
            tab_unread,
            NotificationsFilterTab::Unread,
            p,
            cx,
        ));

    div()
        .w_full()
        .flex()
        .flex_col()
        .child(top)
        .child(tabs)
        .into_any_element()
}

pub(crate) fn render_notifications_popover(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let total_count = shell.notifications.len();
    let unread_count = shell.notifications.iter().filter(|n| n.unread).count();
    let visible: Vec<&StoredNotification> = shell
        .notifications
        .iter()
        .filter(|n| match shell.notifications_filter_tab {
            NotificationsFilterTab::All => true,
            NotificationsFilterTab::Unread => n.unread,
        })
        .collect();

    let empty_text = if shell.notifications_filter_tab == NotificationsFilterTab::Unread {
        if shell.locale == LocaleMode::Vi {
            "Bạn đã đọc hết thông báo!"
        } else {
            "All caught up!"
        }
    } else {
        strings.notifications_empty
    };

    let mut list = div()
        .id("tasks-notif-scroll")
        .max_h(px(384.))
        .overflow_y_scroll()
        .flex()
        .flex_col();

    if visible.is_empty() {
        list = list.child(
            div()
                .p(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(empty_text),
        );
    } else {
        for item in visible {
            list = list.child(render_notif_row(item, shell.locale, p, cx));
        }
    }

    div()
        .id("tasks-notif-backdrop")
        .absolute()
        .inset_0()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, inner_cx| {
                this.notifications_open = false;
                inner_cx.notify();
            }),
        )
        .child(
            tauri_popover_shell("tasks-notif-popover", 384.0, p)
                .absolute()
                .bottom(px(16.))
                .left(px(70.))
                .overflow_hidden()
                .child(render_notif_header(
                    shell,
                    strings,
                    total_count,
                    unread_count,
                    p,
                    cx,
                ))
                .child(list),
        )
        .into_any_element()
}
