//! Floating overlays & modals matching GPUI `apps/tasks-desktop` 1:1 on Smooth frosted glass:
//! Search Modal (`Ctrl+K`), Notifications Popover (`All | Unread`), Toolbar View Options Popover,
//! Context Menu, New Project/Habit Modals, Delete/Repeat-Scope Confirm Modal, and Status Toast.

use crate::actions::Action;
use crate::copy::copy_for;
use crate::modal_state::{ConfirmModalState, ContextSubmenuKind};
use crate::runtime_io::format_relative_notif_time;
use crate::state::{AppState, InputTarget, NotificationsFilterTab};
use crate::views::count_f32;
use crate::views::tasks_list::resolve_tag_color;
use crate::views::toolbar_popover::render_cascading_toolbar_popover;
use chrono::Local;
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, draw_popover_surface, icon_button, pill_button, text_input_box,
};
use notoplus_domain::filters::active_projects;
use notoplus_domain::models::{LocaleMode, NotificationKind};

pub(crate) fn render_search_modal(ui: &mut Ui<'_, Action>, state: &AppState) {
    if !state.search_modal_open {
        return;
    }
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    ui.set_layer(2);

    ui.out.draw.fill_rect(
        ui.viewport,
        0.0,
        Color::BLACK.alpha(if p.is_dark { 0.45 } else { 0.22 }),
    );
    ui.click_spot(
        widget_id("search-scrim"),
        ui.viewport,
        Action::CloseOverlays,
        CursorKind::Arrow,
        None,
    );

    let mw = (ui.viewport.w - 32.0).clamp(320.0, 580.0);
    let mh = (ui.viewport.h - 96.0).clamp(220.0, 520.0);
    let modal = ui.viewport.center(mw, mh);
    draw_popover_surface(ui, modal);

    let mut inner = modal.inset(14.0, 12.0);
    let mut hdr = inner.cut_top(42.0);
    let close_r = hdr.cut_right(28.0).center(26.0, 26.0);
    icon_button(
        ui,
        widget_id("search-close"),
        close_r,
        icons::CLOSE,
        11.0,
        false,
        copy.cancel,
        Action::CloseOverlays,
    );
    let _ = hdr.cut_right(6.0);
    let ico_r = hdr.cut_left(22.0);
    ui.out.draw.icon(ico_r, icons::SEARCH, 14.0, p.muted);
    let _ = hdr.cut_left(4.0);
    text_input_box(
        ui,
        widget_id(("input", InputTarget::Search)),
        hdr,
        &state.search_buf,
        copy.search_placeholder,
        Action::FocusInput(InputTarget::Search),
    );
    let _ = inner.cut_top(10.0);

    render_search_results(ui, state, inner);
    ui.set_layer(0);
}

fn render_search_results(ui: &mut Ui<'_, Action>, state: &AppState, inner: Rect) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let q = state.search_buf.text().trim().to_lowercase();
    let matched_projects: Vec<_> = active_projects(&state.snapshot)
        .into_iter()
        .filter(|pr| q.is_empty() || pr.name.to_lowercase().contains(&q))
        .take(6)
        .collect();
    let matched_tasks: Vec<_> = state
        .snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id.is_none() && !t.is_trashed() && !t.is_cancelled())
        .filter(|t| {
            q.is_empty()
                || t.title.to_lowercase().contains(&q)
                || t.description
                    .as_deref()
                    .is_some_and(|d| d.to_lowercase().contains(&q))
        })
        .take(18)
        .collect();

    if matched_projects.is_empty() && matched_tasks.is_empty() {
        ui.out.draw.text(
            inner.inset(0.0, 48.0),
            if is_vi {
                "Không tìm thấy kết quả phù hợp."
            } else {
                "No matching tasks or projects."
            },
            TextStyle::new(13.0, FontWeight::Regular, p.muted).align(TextAlign::Center),
        );
        return;
    }

    let est_h =
        count_f32(matched_projects.len()) * 38.0 + count_f32(matched_tasks.len()) * 42.0 + 70.0;
    let scroll_y = ui.register_scroll(widget_id("search-results-scroll"), inner, est_h);
    ui.push_clip(inner, 4.0);
    let mut y = inner.y - scroll_y;

    if !matched_projects.is_empty() {
        ui.out.draw.text(
            Rect::new(inner.x, y, inner.w, 20.0),
            copy.group_projects,
            TextStyle::new(11.0, FontWeight::SemiBold, p.muted),
        );
        y += 22.0;
        for (idx, pr) in matched_projects.iter().enumerate() {
            let r = Rect::new(inner.x, y, inner.w, 36.0);
            let id = widget_id(("srch-proj", idx));
            if ui.is_hovered(id) {
                ui.out.draw.fill_rect(r, 7.0, p.glow);
            }
            let mut row = r.inset(10.0, 0.0);
            let dot = row.cut_left(16.0);
            let pcol = pr
                .color
                .as_deref()
                .and_then(Color::from_hex)
                .map_or(p.accent, |c| p.badge_tint(c));
            ui.out
                .draw
                .circle(Point::new(dot.cx(), dot.cy()), 4.5, Some(pcol), None);
            let _ = row.cut_left(8.0);
            ui.out.draw.text(
                row,
                &pr.name,
                TextStyle::new(13.0, FontWeight::Medium, p.text),
            );
            ui.click_spot(
                id,
                r,
                Action::SelectProject(pr.id.clone()),
                CursorKind::Hand,
                None,
            );
            y += 38.0;
        }
        y += 8.0;
    }

    if !matched_tasks.is_empty() {
        render_search_task_rows(ui, state, &matched_tasks, inner, y, is_vi);
    }
    ui.pop_clip();
}

fn render_search_task_rows(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    matched_tasks: &[&notoplus_domain::models::TaskRecord],
    inner: Rect,
    mut cur_y: f32,
    is_vi: bool,
) {
    let pal = ui.palette;
    ui.out.draw.text(
        Rect::new(inner.x, cur_y, inner.w, 20.0),
        if is_vi { "CÔNG VIỆC" } else { "TASKS" },
        TextStyle::new(11.0, FontWeight::SemiBold, pal.muted),
    );
    cur_y += 22.0;
    for (idx, task) in matched_tasks.iter().enumerate() {
        let row_r = Rect::new(inner.x, cur_y, inner.w, 42.0);
        let id = widget_id(("srch-task", idx));
        if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row_r, 7.0, pal.glow);
        }
        ui.out.draw.line(
            Point::new(row_r.x + 8.0, row_r.bottom()),
            Point::new(row_r.right() - 8.0, row_r.bottom()),
            1.0,
            pal.hairline,
        );
        let mut row = row_r.inset(10.0, 0.0);
        let chk = row.cut_left(18.0).center(14.0, 14.0);
        if task.completed {
            ui.out.draw.fill_rect(chk, 3.5, pal.accent);
            ui.out.draw.icon(chk, icons::CHECK, 9.0, pal.on_accent);
        } else {
            ui.out.draw.stroke_rect(chk, 3.5, 1.5, pal.none_prio);
        }
        let _ = row.cut_left(8.0);
        if let Some(pid) = task.project_id.as_deref()
            && let Some(pr) = state.snapshot.projects.iter().find(|x| x.id == pid)
        {
            let pw = (ui.measure(&pr.name, 11.5, FontWeight::Regular, false) + 8.0).min(110.0);
            let pr_r = row.cut_right(pw);
            ui.out.draw.text(
                pr_r,
                &pr.name,
                TextStyle::new(11.5, FontWeight::Regular, pal.muted).align(TextAlign::Right),
            );
            let _ = row.cut_right(6.0);
        }
        ui.out.draw.text(
            row,
            &task.title,
            TextStyle::new(
                13.0,
                FontWeight::Regular,
                if task.completed { pal.muted } else { pal.text },
            )
            .strike(task.completed),
        );
        ui.click_spot(
            id,
            row_r,
            Action::SelectTask(task.id.clone()),
            CursorKind::Hand,
            None,
        );
        cur_y += 42.0;
    }
}

pub(crate) fn render_toolbar_popover(ui: &mut Ui<'_, Action>, state: &AppState) {
    render_cascading_toolbar_popover(ui, state);
}

pub(crate) fn render_notifications_popover(ui: &mut Ui<'_, Action>, state: &AppState) {
    if !state.notifications_open {
        return;
    }
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let total_cnt = state.notifications.len();
    let unread_cnt = state.notifications.iter().filter(|n| n.unread).count();
    ui.set_layer(2);

    ui.click_spot(
        widget_id("notif-scrim"),
        ui.viewport,
        Action::CloseOverlays,
        CursorKind::Arrow,
        None,
    );
    let pop =
        Rect::new(70.0, ui.viewport.bottom() - 400.0, 384.0, 384.0).clamp_to(ui.viewport, 12.0);
    draw_popover_surface(ui, pop);

    let mut inner = pop.inset(14.0, 12.0);
    let mut hdr = inner.cut_top(28.0);
    if total_cnt > 0 {
        let clr_r = hdr.cut_right(26.0).center(26.0, 26.0);
        icon_button(
            ui,
            widget_id("notif-clear-all"),
            clr_r,
            icons::DELETE,
            12.5,
            false,
            if is_vi {
                "Xoá tất cả"
            } else {
                "Clear all"
            },
            Action::ClearAllNotifications,
        );
        let _ = hdr.cut_right(4.0);
        let mark_r = hdr.cut_right(26.0).center(26.0, 26.0);
        icon_button(
            ui,
            widget_id("notif-mark-all"),
            mark_r,
            icons::CHECK_ALL,
            13.0,
            false,
            if is_vi {
                "Đánh dấu đã đọc"
            } else {
                "Mark all read"
            },
            Action::MarkAllNotificationsRead,
        );
    }
    ui.out.draw.text(
        hdr,
        copy.notifications,
        TextStyle::new(14.5, FontWeight::SemiBold, p.text),
    );
    let _ = inner.cut_top(6.0);

    let mut tabs = inner.cut_top(30.0);
    let all_lbl = format!("{} ({total_cnt})", if is_vi { "Tất cả" } else { "All" });
    let unr_lbl = format!(
        "{} ({unread_cnt})",
        if is_vi { "Chưa đọc" } else { "Unread" }
    );
    let all_r = tabs.cut_left(104.0);
    let unr_r = tabs.cut_left(118.0);
    for (r, tab, lbl) in [
        (all_r, NotificationsFilterTab::All, all_lbl),
        (unr_r, NotificationsFilterTab::Unread, unr_lbl),
    ] {
        let active = state.notifications_tab == tab;
        ui.out.draw.text(
            r,
            &lbl,
            TextStyle::new(
                12.5,
                if active {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                if active { p.accent } else { p.muted },
            )
            .align(TextAlign::Center)
            .tabular(),
        );
        if active {
            ui.out.draw.fill_rect(
                Rect::new(r.x + 8.0, r.bottom() - 2.0, r.w - 16.0, 2.0),
                1.0,
                p.accent,
            );
        }
        ui.click_spot(
            widget_id(("notif-tab", tab as u8)),
            r,
            Action::SetNotificationsTab(tab),
            CursorKind::Hand,
            None,
        );
    }
    ui.out.draw.line(
        Point::new(inner.x, inner.y),
        Point::new(inner.right(), inner.y),
        1.0,
        p.hairline,
    );
    let _ = inner.cut_top(8.0);

    render_notification_items(ui, state, inner);
    ui.set_layer(0);
}

fn notif_kind_style(
    p: &notoplus_d2d::color::GlassPalette,
    kind: NotificationKind,
) -> (&'static str, Color) {
    match kind {
        NotificationKind::TaskReminder => (icons::BELL, p.accent),
        NotificationKind::TaskDue => (icons::ALARM, p.warning),
        NotificationKind::DailyDigest => (icons::SUN, p.info),
        NotificationKind::SyncAlert => (icons::SYNC, p.success),
        NotificationKind::System => (icons::INFO, p.dim),
    }
}

fn render_notification_items(ui: &mut Ui<'_, Action>, state: &AppState, inner: Rect) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let now_ms = Local::now().timestamp_millis();
    let list: Vec<_> = state
        .notifications
        .iter()
        .filter(|n| state.notifications_tab == NotificationsFilterTab::All || n.unread)
        .take(50)
        .collect();
    if list.is_empty() {
        let msg = if state.notifications_tab == NotificationsFilterTab::Unread {
            if is_vi {
                "Bạn đã đọc hết thông báo!"
            } else {
                "All caught up!"
            }
        } else if is_vi {
            "Chưa có thông báo nào."
        } else {
            "No notifications."
        };
        ui.out.draw.text(
            inner.inset(0.0, 64.0),
            msg,
            TextStyle::new(12.5, FontWeight::Regular, p.muted).align(TextAlign::Center),
        );
        return;
    }
    let est_h = count_f32(list.len()) * 58.0 + 12.0;
    let scroll_y = ui.register_scroll(widget_id("notif-list-scroll"), inner, est_h);
    ui.push_clip(inner, 4.0);
    let mut y = inner.y - scroll_y;
    for (idx, n) in list.iter().enumerate() {
        let r = Rect::new(inner.x, y, inner.w, 54.0);
        let id = widget_id(("notif-row", idx));
        if n.unread {
            ui.out.draw.fill_rect(r, 8.0, p.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(r, 8.0, p.glow);
        }
        let mut row = r.inset(8.0, 6.0);
        let av = row.cut_left(36.0).center(34.0, 34.0);
        let (gl, tint) = notif_kind_style(&p, n.kind);
        ui.out.draw.circle(
            Point::new(av.cx(), av.cy()),
            17.0,
            Some(tint.alpha(if n.unread { 0.18 } else { 0.10 })),
            None,
        );
        ui.out
            .draw
            .icon(av, gl, 14.0, if n.unread { tint } else { tint.alpha(0.65) });
        let _ = row.cut_left(8.0);
        let alpha_scale = if n.unread { 1.0 } else { 0.65 };
        let mut top_line = row.cut_top(20.0);
        if n.unread {
            let dot = top_line.cut_right(14.0);
            ui.out
                .draw
                .circle(Point::new(dot.cx(), dot.cy()), 4.0, Some(p.danger), None);
            let _ = top_line.cut_right(4.0);
        }
        let rel_t = format_relative_notif_time(n.created_at_ms, now_ms, state.prefs.locale);
        let tw = (ui.measure(&rel_t, 10.5, FontWeight::Regular, true) + 6.0).min(80.0);
        let tr = top_line.cut_right(tw);
        ui.out.draw.text(
            tr,
            &rel_t,
            TextStyle::new(10.5, FontWeight::Regular, p.muted)
                .align(TextAlign::Right)
                .tabular(),
        );
        ui.out.draw.text(
            top_line,
            &n.title,
            TextStyle::new(12.5, FontWeight::SemiBold, p.text.alpha(alpha_scale)),
        );
        ui.out.draw.text(
            row,
            &n.detail,
            TextStyle::new(11.5, FontWeight::Regular, p.muted.alpha(alpha_scale)),
        );
        ui.click_spot(
            id,
            r,
            Action::ClickNotification(n.id.clone()),
            CursorKind::Hand,
            None,
        );
        y += 58.0;
    }
    ui.pop_clip();
}

pub(crate) fn render_context_menu(ui: &mut Ui<'_, Action>, state: &AppState) {
    let Some(ctx) = &state.context_menu else {
        return;
    };
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let tid = ctx.task_id.clone();
    let real_id = notoplus_domain::recurrence::parse_virtual_task_id(&tid)
        .map_or(tid.as_str(), |(src, _)| src);
    let is_cancelled = state
        .snapshot
        .tasks
        .iter()
        .find(|t| t.id == real_id)
        .is_some_and(notoplus_domain::models::TaskRecord::is_cancelled);

    ui.set_layer(2);
    ui.click_spot(
        widget_id("ctx-scrim"),
        ui.viewport,
        Action::CloseOverlays,
        CursorKind::Arrow,
        None,
    );

    let top_items = [
        (
            icons::EDIT,
            if is_vi { "Chỉnh sửa" } else { "Edit" },
            false,
            Action::SelectTask(tid.clone()),
        ),
        (
            icons::FOLDER,
            if is_vi { "Chuyển đến" } else { "Move to" },
            true,
            Action::OpenContextSubmenu(ContextSubmenuKind::MoveTo),
        ),
        (
            icons::TAG,
            copy.nav_tags,
            true,
            Action::OpenContextSubmenu(ContextSubmenuKind::Tags),
        ),
        (
            icons::COPY,
            copy.duplicate,
            false,
            Action::DuplicateTask(tid.clone()),
        ),
        (
            if is_cancelled {
                icons::UNDO
            } else {
                icons::CANCEL_CIRCLE
            },
            if is_cancelled {
                if is_vi { "Khôi phục" } else { "Restore" }
            } else {
                copy.nav_wont_do
            },
            false,
            Action::ToggleTaskCancel(tid.clone()),
        ),
    ];

    let h = count_f32(top_items.len()) * 32.0 + 11.0 + 32.0 + 16.0;
    let pop = Rect::new(ctx.anchor.x, ctx.anchor.y, 208.0, h).clamp_to(ui.viewport, 12.0);
    draw_popover_surface(ui, pop);
    let p = ui.palette;
    let mut inner = pop.inset(8.0, 8.0);
    for (idx, (ico, lbl, has_sub, act)) in top_items.into_iter().enumerate() {
        let sub_active = matches!(
            (&state.context_submenu, idx),
            (Some(s), 1) if s.kind == ContextSubmenuKind::MoveTo
        ) || matches!(
            (&state.context_submenu, idx),
            (Some(s), 2) if s.kind == ContextSubmenuKind::Tags
        );
        render_context_menu_row(
            ui,
            inner.cut_top(30.0),
            widget_id(("ctx-item", idx)),
            ico,
            lbl,
            (sub_active, has_sub, false),
            act,
        );
        let _ = inner.cut_top(2.0);
    }
    let _ = inner.cut_top(3.0);
    ui.out.draw.line(
        Point::new(inner.x + 4.0, inner.y),
        Point::new(inner.right() - 4.0, inner.y),
        1.0,
        p.hairline,
    );
    let _ = inner.cut_top(6.0);
    render_context_menu_row(
        ui,
        inner.cut_top(30.0),
        widget_id("ctx-item-del"),
        icons::DELETE,
        copy.delete,
        (false, false, true),
        Action::RequestDeleteTask(tid),
    );

    if let Some(sub) = &state.context_submenu {
        render_context_submenu(ui, state, sub, pop);
    }
    ui.set_layer(0);
}

fn render_context_menu_row(
    ui: &mut Ui<'_, Action>,
    row_r: Rect,
    id: u64,
    ico: &str,
    lbl: &str,
    flags: (bool, bool, bool),
    act: Action,
) {
    let (sub_active, has_sub, is_danger) = flags;
    let pal = ui.palette;
    if sub_active {
        ui.out.draw.fill_rect(row_r, 6.0, pal.accent_soft);
    } else if ui.is_hovered(id) {
        let hover_bg = if is_danger {
            pal.danger.alpha(0.16)
        } else {
            pal.glow
        };
        ui.out.draw.fill_rect(row_r, 6.0, hover_bg);
    }
    let mut ri = row_r.inset(8.0, 0.0);
    let ico_fg = if is_danger {
        pal.danger
    } else if sub_active {
        pal.accent
    } else {
        pal.dim
    };
    ui.out.draw.icon(ri.cut_left(18.0), ico, 13.0, ico_fg);
    let _ = ri.cut_left(6.0);
    if has_sub {
        ui.out
            .draw
            .icon(ri.cut_right(14.0), icons::CHEVRON_RIGHT, 10.0, pal.muted);
    }
    let text_fg = if is_danger {
        pal.danger
    } else if sub_active {
        pal.accent
    } else {
        pal.text
    };
    let weight = if is_danger {
        FontWeight::Medium
    } else if sub_active {
        FontWeight::SemiBold
    } else {
        FontWeight::Regular
    };
    ui.out
        .draw
        .text(ri, lbl, TextStyle::new(12.5, weight, text_fg));
    ui.click_spot(id, row_r, act, CursorKind::Hand, None);
}

fn render_context_submenu(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    sub: &crate::modal_state::ContextSubmenuState,
    parent: Rect,
) {
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let sub_w = 256.0;
    let sub_h = 286.0;
    let pop_x = if parent.right() + 6.0 + sub_w <= ui.viewport.right() - 12.0 {
        parent.right() + 6.0
    } else {
        (parent.x - sub_w - 6.0).max(12.0)
    };
    let pop = Rect::new(pop_x, parent.y, sub_w, sub_h).clamp_to(ui.viewport, 12.0);
    draw_popover_surface(ui, pop);
    let mut inner = pop.inset(10.0, 10.0);
    let ph = match sub.kind {
        ContextSubmenuKind::MoveTo => {
            if is_vi {
                "Tìm dự án..."
            } else {
                "Search projects..."
            }
        }
        ContextSubmenuKind::Tags => {
            if is_vi {
                "Tìm thẻ..."
            } else {
                "Search tags..."
            }
        }
    };
    text_input_box(
        ui,
        widget_id(("input", InputTarget::ContextSubmenuSearch)),
        inner.cut_top(30.0),
        &sub.search_buf,
        ph,
        Action::FocusInput(InputTarget::ContextSubmenuSearch),
    );
    let _ = inner.cut_top(8.0);
    let query = sub.search_buf.text().trim().to_lowercase();

    if sub.kind == ContextSubmenuKind::MoveTo {
        render_context_move_submenu(ui, state, inner, &query);
    } else {
        render_context_tags_submenu(ui, state, sub, inner, &query);
    }
}

fn render_context_move_submenu(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    inner: Rect,
    query: &str,
) {
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let projs: Vec<_> = active_projects(&state.snapshot)
        .into_iter()
        .filter(|pr| query.is_empty() || pr.name.to_lowercase().contains(query))
        .collect();
    let sy = ui.register_scroll(
        widget_id("ctx-sub-move-scroll"),
        inner,
        count_f32(projs.len() + 1) * 32.0 + 8.0,
    );
    ui.push_clip(inner, 4.0);
    let mut cur_y = inner.y - sy;
    let none_r = Rect::new(inner.x, cur_y, inner.w, 30.0);
    let none_id = widget_id("ctx-move-inbox");
    if ui.is_hovered(none_id) {
        ui.out.draw.fill_rect(none_r, 6.0, pal.glow);
    }
    let mut ni = none_r.inset(8.0, 0.0);
    ui.out
        .draw
        .icon(ni.cut_left(18.0), icons::INBOX, 13.0, pal.muted);
    let _ = ni.cut_left(6.0);
    ui.out.draw.text(
        ni,
        copy.no_project,
        TextStyle::new(12.5, FontWeight::Regular, pal.text),
    );
    ui.click_spot(
        none_id,
        none_r,
        Action::ContextMoveTaskToProject(None),
        CursorKind::Hand,
        None,
    );
    cur_y += 32.0;
    for (idx, pr) in projs.iter().enumerate() {
        let row_r = Rect::new(inner.x, cur_y, inner.w, 30.0);
        let id = widget_id(("ctx-move-p", idx));
        if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row_r, 6.0, pal.glow);
        }
        let mut ri = row_r.inset(8.0, 0.0);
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
        ui.out.draw.text(
            ri,
            &pr.name,
            TextStyle::new(12.5, FontWeight::Regular, pal.text),
        );
        ui.click_spot(
            id,
            row_r,
            Action::ContextMoveTaskToProject(Some(pr.id.clone())),
            CursorKind::Hand,
            None,
        );
        cur_y += 32.0;
    }
    ui.pop_clip();
}

fn render_context_tags_submenu(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    sub: &crate::modal_state::ContextSubmenuState,
    mut inner: Rect,
    query: &str,
) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let mut ftr = inner.cut_bottom(30.0);
    let save_r = ftr.cut_right(74.0);
    let _ = ftr.cut_right(6.0);
    let cancel_r = ftr.cut_right(68.0);
    pill_button(
        ui,
        widget_id("ctx-tags-cancel"),
        cancel_r,
        None,
        copy.cancel,
        ButtonTone::Ghost,
        Action::CloseOverlays,
    );
    pill_button(
        ui,
        widget_id("ctx-tags-save"),
        save_r,
        None,
        copy.save,
        ButtonTone::Primary,
        Action::ContextSaveDraftTags,
    );
    let _ = inner.cut_bottom(6.0);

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
    let filtered: Vec<String> = tags
        .into_iter()
        .filter(|t| query.is_empty() || t.to_lowercase().contains(query))
        .collect();
    let sy = ui.register_scroll(
        widget_id("ctx-sub-tags-scroll"),
        inner,
        count_f32(filtered.len()) * 32.0 + 8.0,
    );
    ui.push_clip(inner, 4.0);
    let mut y = inner.y - sy;
    for (idx, tag) in filtered.iter().enumerate() {
        let r = Rect::new(inner.x, y, inner.w, 30.0);
        let on = sub.draft_tags.iter().any(|t| t.eq_ignore_ascii_case(tag));
        let id = widget_id(("ctx-tag-row", idx));
        if on {
            ui.out.draw.fill_rect(r, 6.0, p.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(r, 6.0, p.glow);
        }
        let mut ri = r.inset(8.0, 0.0);
        let tint = p.badge_tint(resolve_tag_color(state, tag));
        ui.out.draw.circle(
            Point::new(ri.cut_left(12.0).cx(), r.cy()),
            4.0,
            Some(tint),
            None,
        );
        let _ = ri.cut_left(6.0);
        if on {
            ui.out
                .draw
                .icon(ri.cut_right(16.0), icons::CHECK, 11.0, p.accent);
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
                p.text,
            ),
        );
        ui.click_spot(
            id,
            r,
            Action::ContextToggleDraftTag(tag.clone()),
            CursorKind::Hand,
            None,
        );
        y += 32.0;
    }
    ui.pop_clip();
}

pub(crate) fn render_confirm_and_input_modals(ui: &mut Ui<'_, Action>, state: &AppState) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);

    if let Some(del) = &state.delete_confirm {
        render_delete_confirm_modal(ui, del, &copy);
    }

    if state.project_context_menu.is_some() {
        crate::views::projects::render_project_context_menu(ui, state);
    }
    if state.project_editor.is_some() {
        crate::views::projects::render_project_editor_modal(ui, state);
    } else if state.habit_editor.is_some() {
        crate::views::habits::render_habit_editor_modal(ui, state);
    } else if state.tag_editor.is_some() {
        crate::views::organize::render_tag_editor_modal(ui, state);
    } else if state.new_project_modal_open {
        render_simple_input_modal(
            ui,
            copy.new_project,
            copy.project_name_placeholder,
            InputTarget::ProjectName,
            &state.project_name_buf,
            Action::CreateProjectSubmit,
        );
    } else if state.new_habit_modal_open {
        render_simple_input_modal(
            ui,
            copy.habit_new,
            copy.habit_name_placeholder,
            InputTarget::HabitName,
            &state.habit_name_buf,
            Action::CreateHabitSubmit,
        );
    }

    if let Some(cm) = &state.confirm_modal {
        render_global_confirm_modal(ui, cm, state.prefs.locale);
    }
    if state.move_tasks_modal_open {
        render_move_tasks_modal(ui, state);
    }

    if let Some(toast) = &state.toast {
        ui.set_layer(3);
        let tw =
            (ui.measure(&toast.text, 12.5, FontWeight::Medium, false) + 74.0).clamp(200.0, 420.0);
        // Bottom-right anchor matching GPUI `shell.rs:2077-2082`
        let tr = Rect::new(
            ui.viewport.right() - tw - 16.0,
            ui.viewport.bottom() - 36.0 - 38.0,
            tw,
            38.0,
        );
        draw_popover_surface(ui, tr);
        if toast.is_error {
            ui.out.draw.fill_rect(tr, 14.0, p.danger.alpha(0.16));
            ui.out.draw.stroke_rect(tr, 14.0, 1.0, p.danger.alpha(0.45));
        }
        let mut ti = tr.inset(12.0, 0.0);
        let lead = ti.cut_left(18.0);
        ui.out.draw.icon(
            lead,
            if toast.is_error {
                icons::WARNING
            } else {
                icons::CHECK_CIRCLE
            },
            13.5,
            if toast.is_error { p.danger } else { p.success },
        );
        let _ = ti.cut_left(6.0);
        let close = ti.cut_right(22.0).center(20.0, 20.0);
        icon_button(
            ui,
            widget_id("toast-dismiss"),
            close,
            icons::CLOSE,
            10.0,
            false,
            copy.cancel,
            Action::DismissToast,
        );
        ui.out.draw.text(
            ti,
            &toast.text,
            TextStyle::new(
                12.5,
                FontWeight::Medium,
                if toast.is_error { p.danger } else { p.text },
            ),
        );
        ui.set_layer(0);
    }
}

fn render_global_confirm_modal(
    ui: &mut Ui<'_, Action>,
    cm: &ConfirmModalState,
    locale: LocaleMode,
) {
    let p = ui.palette;
    let is_vi = locale == LocaleMode::Vi;
    let (title, body, confirm_lbl, confirm_act) = match cm {
        ConfirmModalState::BulkDeleteTasks { count } => (
            if is_vi {
                "Xoá các công việc đã chọn?"
            } else {
                "Delete selected tasks?"
            },
            if is_vi {
                format!("Di chuyển {count} công việc vào Thùng rác.")
            } else {
                format!("Move {count} tasks to Trash.")
            },
            if is_vi { "Xoá" } else { "Delete" },
            Action::ConfirmBulkDeleteSelected,
        ),
        ConfirmModalState::DeleteProject { project_id, name } => (
            if is_vi {
                "Xoá dự án?"
            } else {
                "Delete project?"
            },
            name.clone(),
            if is_vi { "Xoá" } else { "Delete" },
            Action::DeleteProject(project_id.clone()),
        ),
        ConfirmModalState::DeleteTag { tag_name } => (
            if is_vi { "Xoá thẻ?" } else { "Delete tag?" },
            format!("#{tag_name}"),
            if is_vi { "Xoá" } else { "Delete" },
            Action::DeleteTag(tag_name.clone()),
        ),
        ConfirmModalState::DeleteHabit { habit_id, name } => (
            if is_vi {
                "Xoá thói quen?"
            } else {
                "Delete habit?"
            },
            name.clone(),
            if is_vi { "Xoá" } else { "Delete" },
            Action::DeleteHabit(habit_id.clone()),
        ),
    };
    ui.set_layer(2);
    ui.out.draw.fill_rect(
        ui.viewport,
        0.0,
        Color::BLACK.alpha(if p.is_dark { 0.45 } else { 0.22 }),
    );
    ui.click_spot(
        widget_id("gcm-scrim"),
        ui.viewport,
        Action::CloseOverlays,
        CursorKind::Arrow,
        None,
    );
    let m = ui.viewport.center(420.0, 160.0);
    draw_popover_surface(ui, m);
    let mut inner = m.inset(18.0, 16.0);
    ui.out.draw.text(
        inner.cut_top(24.0),
        title,
        TextStyle::new(15.0, FontWeight::SemiBold, p.text),
    );
    let _ = inner.cut_top(6.0);
    ui.out.draw.text(
        inner.cut_top(24.0),
        &body,
        TextStyle::new(13.0, FontWeight::Regular, p.dim),
    );
    let mut ftr = inner.cut_bottom(34.0);
    let ok_r = ftr.cut_right(112.0);
    let _ = ftr.cut_right(8.0);
    let cancel_r = ftr.cut_right(84.0);
    pill_button(
        ui,
        widget_id("gcm-ok"),
        ok_r,
        None,
        confirm_lbl,
        ButtonTone::Danger,
        confirm_act,
    );
    pill_button(
        ui,
        widget_id("gcm-cancel"),
        cancel_r,
        None,
        if is_vi { "Huỷ" } else { "Cancel" },
        ButtonTone::Secondary,
        Action::CloseOverlays,
    );
    ui.set_layer(0);
}

fn render_move_tasks_modal(ui: &mut Ui<'_, Action>, state: &AppState) {
    let pal = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    ui.set_layer(2);
    ui.out.draw.fill_rect(
        ui.viewport,
        0.0,
        Color::BLACK.alpha(if pal.is_dark { 0.45 } else { 0.22 }),
    );
    ui.click_spot(
        widget_id("move-scrim"),
        ui.viewport,
        Action::CloseOverlays,
        CursorKind::Arrow,
        None,
    );
    let modal_r = ui.viewport.center(425.0, 380.0);
    draw_popover_surface(ui, modal_r);
    let mut inner = modal_r.inset(16.0, 14.0);
    ui.out.draw.text(
        inner.cut_top(24.0),
        if is_vi {
            "Chuyển công việc sang dự án"
        } else {
            "Move Tasks to Project"
        },
        TextStyle::new(15.0, FontWeight::SemiBold, pal.text),
    );
    ui.out.draw.text(
        inner.cut_top(18.0),
        if is_vi {
            format!("{} công việc đang chọn", state.selected_task_ids.len())
        } else {
            format!("{} tasks selected", state.selected_task_ids.len())
        },
        TextStyle::new(12.0, FontWeight::Regular, pal.muted).tabular(),
    );
    let _ = inner.cut_top(8.0);
    text_input_box(
        ui,
        widget_id(("input", InputTarget::MoveTasksSearch)),
        inner.cut_top(34.0),
        &state.move_tasks_search_buf,
        if is_vi {
            "Tìm dự án..."
        } else {
            "Search projects..."
        },
        Action::FocusInput(InputTarget::MoveTasksSearch),
    );
    let _ = inner.cut_top(8.0);
    let mut ftr = inner.cut_bottom(34.0);
    let cancel_r = ftr.cut_right(84.0);
    pill_button(
        ui,
        widget_id("move-cancel"),
        cancel_r,
        None,
        if is_vi { "Huỷ" } else { "Cancel" },
        ButtonTone::Secondary,
        Action::CloseOverlays,
    );
    let _ = inner.cut_bottom(6.0);
    render_move_tasks_project_list(ui, state, inner, is_vi);
    ui.set_layer(0);
}

fn render_move_tasks_project_list(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    inner: Rect,
    is_vi: bool,
) {
    let pal = ui.palette;
    let query = state.move_tasks_search_buf.text().trim().to_lowercase();
    let mut projs = active_projects(&state.snapshot);
    projs.retain(|pr| query.is_empty() || pr.name.to_lowercase().contains(&query));
    let est_h = count_f32(projs.len() + 1) * 40.0 + 12.0;
    let sy = ui.register_scroll(widget_id("move-proj-scroll"), inner, est_h);
    ui.push_clip(inner, 4.0);
    let mut cur_y = inner.y - sy;

    let none_r = Rect::new(inner.x, cur_y, inner.w, 38.0);
    let none_id = widget_id("move-proj-none");
    if ui.is_hovered(none_id) {
        ui.out.draw.fill_rect(none_r, 7.0, pal.glow);
    }
    ui.out.draw.text(
        none_r.inset(12.0, 0.0),
        if is_vi {
            "Không có dự án (Hộp thư đến)"
        } else {
            "No Project (Inbox)"
        },
        TextStyle::new(13.0, FontWeight::Medium, pal.text),
    );
    ui.click_spot(
        none_id,
        none_r,
        Action::BulkMoveSelectedToProject(None),
        CursorKind::Hand,
        None,
    );
    cur_y += 40.0;

    for (idx, pr) in projs.iter().enumerate() {
        let row_r = Rect::new(inner.x, cur_y, inner.w, 38.0);
        let id = widget_id(("move-proj-item", idx));
        if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row_r, 7.0, pal.glow);
        }
        let mut row = row_r.inset(12.0, 0.0);
        let col = pr
            .color
            .as_deref()
            .and_then(Color::from_hex)
            .map_or(pal.accent, |c| pal.badge_tint(c));
        ui.out.draw.icon(
            row.cut_left(20.0),
            icons::project_icon_glyph(pr.icon.as_deref()),
            13.5,
            col,
        );
        let _ = row.cut_left(8.0);
        ui.out.draw.text(
            row,
            &pr.name,
            TextStyle::new(13.0, FontWeight::Medium, pal.text),
        );
        ui.click_spot(
            id,
            row_r,
            Action::BulkMoveSelectedToProject(Some(pr.id.clone())),
            CursorKind::Hand,
            None,
        );
        cur_y += 40.0;
    }
    ui.pop_clip();
}

fn render_delete_confirm_modal(
    ui: &mut Ui<'_, Action>,
    del: &crate::state::DeleteConfirmState,
    copy: &crate::copy::AppCopy,
) {
    let p = ui.palette;
    ui.set_layer(2);
    ui.out.draw.fill_rect(
        ui.viewport,
        0.0,
        Color::BLACK.alpha(if p.is_dark { 0.45 } else { 0.22 }),
    );
    ui.click_spot(
        widget_id("del-scrim"),
        ui.viewport,
        Action::CloseOverlays,
        CursorKind::Arrow,
        None,
    );
    let m = ui
        .viewport
        .center(400.0, if del.is_recurring { 190.0 } else { 156.0 });
    draw_popover_surface(ui, m);
    let mut inner = m.inset(18.0, 16.0);
    ui.out.draw.text(
        inner.cut_top(24.0),
        if del.is_recurring {
            copy.confirm_repeat_title
        } else {
            copy.confirm_delete_title
        },
        TextStyle::new(14.5, FontWeight::SemiBold, p.text),
    );
    let _ = inner.cut_top(6.0);
    ui.out.draw.text(
        inner.cut_top(22.0),
        &del.title,
        TextStyle::new(13.0, FontWeight::Regular, p.dim),
    );
    let mut ftr = inner.cut_bottom(34.0);
    if del.is_recurring {
        let s_btn = ftr.cut_right(134.0);
        let _ = ftr.cut_right(6.0);
        let o_btn = ftr.cut_right(112.0);
        let _ = ftr.cut_right(6.0);
        let c_btn = ftr.cut_right(72.0);
        pill_button(
            ui,
            widget_id("del-series"),
            s_btn,
            None,
            copy.confirm_repeat_series,
            ButtonTone::Danger,
            Action::ConfirmDeleteTask {
                task_id: del.task_id.clone(),
                delete_series: true,
            },
        );
        pill_button(
            ui,
            widget_id("del-one"),
            o_btn,
            None,
            copy.confirm_repeat_one,
            ButtonTone::Secondary,
            Action::ConfirmDeleteTask {
                task_id: del.task_id.clone(),
                delete_series: false,
            },
        );
        pill_button(
            ui,
            widget_id("del-cancel"),
            c_btn,
            None,
            copy.cancel,
            ButtonTone::Ghost,
            Action::CloseOverlays,
        );
    } else {
        let d_btn = ftr.cut_right(92.0);
        let _ = ftr.cut_right(8.0);
        let c_btn = ftr.cut_right(82.0);
        pill_button(
            ui,
            widget_id("del-ok"),
            d_btn,
            Some(icons::DELETE),
            copy.delete,
            ButtonTone::Danger,
            Action::ConfirmDeleteTask {
                task_id: del.task_id.clone(),
                delete_series: false,
            },
        );
        pill_button(
            ui,
            widget_id("del-cancel"),
            c_btn,
            None,
            copy.cancel,
            ButtonTone::Secondary,
            Action::CloseOverlays,
        );
    }
    ui.set_layer(0);
}

fn render_simple_input_modal(
    ui: &mut Ui<'_, Action>,
    title: &str,
    placeholder: &str,
    target: InputTarget,
    buf: &notoplus_d2d::text_edit::TextBuffer,
    submit: Action,
) {
    let p = ui.palette;
    ui.set_layer(2);
    ui.out.draw.fill_rect(
        ui.viewport,
        0.0,
        Color::BLACK.alpha(if p.is_dark { 0.45 } else { 0.22 }),
    );
    ui.click_spot(
        widget_id(("sim-scrim", target)),
        ui.viewport,
        Action::CloseOverlays,
        CursorKind::Arrow,
        None,
    );
    let m = ui.viewport.center(380.0, 154.0);
    draw_popover_surface(ui, m);
    let mut inner = m.inset(18.0, 16.0);
    ui.out.draw.text(
        inner.cut_top(26.0),
        title,
        TextStyle::new(15.0, FontWeight::SemiBold, p.text),
    );
    let _ = inner.cut_top(10.0);
    text_input_box(
        ui,
        widget_id(("input", target)),
        inner.cut_top(36.0),
        buf,
        placeholder,
        Action::FocusInput(target),
    );
    let mut ftr = inner.cut_bottom(32.0);
    let ok_r = ftr.cut_right(92.0);
    let _ = ftr.cut_right(8.0);
    let cancel_r = ftr.cut_right(80.0);
    pill_button(
        ui,
        widget_id(("sim-ok", target)),
        ok_r,
        Some(icons::CHECK),
        "OK",
        ButtonTone::Primary,
        submit,
    );
    pill_button(
        ui,
        widget_id(("sim-cancel", target)),
        cancel_r,
        None,
        "Esc",
        ButtonTone::Secondary,
        Action::CloseOverlays,
    );
    ui.set_layer(0);
}

/// Renders a prominent in-app Alarm Alert modal with Complete, Snooze, and Dismiss actions.
pub(crate) fn render_active_alarm_modal(ui: &mut Ui<'_, Action>, state: &AppState) {
    let Some(alarm) = state.active_alarms.first() else {
        return;
    };
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    ui.set_layer(2);
    ui.out.draw.fill_rect(
        ui.viewport,
        0.0,
        Color::BLACK.alpha(if p.is_dark { 0.56 } else { 0.30 }),
    );
    ui.block_surface(widget_id("alarm-modal-scrim"), ui.viewport);
    let m = ui.viewport.center(436.0, 206.0);
    draw_popover_surface(ui, m);
    ui.out.draw.stroke_rect(m, 14.0, 1.5, p.accent.alpha(0.75));
    let mut inner = m.inset(20.0, 18.0);

    let mut hdr = inner.cut_top(30.0);
    let icon_r = hdr.cut_left(28.0).center(26.0, 26.0);
    ui.out.draw.fill_rect(icon_r, 8.0, p.accent.alpha(0.20));
    ui.out.draw.icon(icon_r, icons::BELL, 15.0, p.accent);
    let _ = hdr.cut_left(10.0);
    let hdr_lbl = if is_vi {
        if state.active_alarms.len() > 1 {
            format!("Báo thức công việc ({})", state.active_alarms.len())
        } else {
            "Báo thức công việc".to_string()
        }
    } else if state.active_alarms.len() > 1 {
        format!("Task Alarm ({})", state.active_alarms.len())
    } else {
        "Task Alarm".to_string()
    };
    ui.out.draw.text(
        hdr,
        hdr_lbl,
        TextStyle::new(14.5, FontWeight::SemiBold, p.accent),
    );
    let _ = inner.cut_top(8.0);

    ui.out.draw.text(
        inner.cut_top(28.0),
        &alarm.title,
        TextStyle::new(16.5, FontWeight::Bold, p.text),
    );
    let _ = inner.cut_top(4.0);
    let sub = if is_vi {
        if alarm.constant {
            format!(
                "{} • Nhắc liên tục mỗi {} phút cho đến khi tắt hoặc hoàn thành",
                alarm.time_label, alarm.snooze_minutes
            )
        } else {
            format!("Đến giờ lúc {}", alarm.time_label)
        }
    } else if alarm.constant {
        format!(
            "{} • Repeating every {}m until dismissed or completed",
            alarm.time_label, alarm.snooze_minutes
        )
    } else {
        format!("Due at {}", alarm.time_label)
    };
    ui.out.draw.text(
        inner.cut_top(22.0),
        sub,
        TextStyle::new(12.5, FontWeight::Regular, p.dim),
    );

    let mut ftr = inner.cut_bottom(36.0);
    let snooze_lbl = if is_vi {
        format!("Báo lại {}p", alarm.snooze_minutes)
    } else {
        format!("Snooze {}m", alarm.snooze_minutes)
    };
    let c_btn = ftr.cut_right(134.0);
    let _ = ftr.cut_right(8.0);
    let s_btn = ftr.cut_right(118.0);
    let _ = ftr.cut_right(8.0);
    pill_button(
        ui,
        widget_id("alarm-complete"),
        c_btn,
        Some(icons::CHECK),
        if is_vi { "Hoàn thành" } else { "Complete" },
        ButtonTone::Primary,
        Action::CompleteActiveAlarm {
            task_id: alarm.task_id.clone(),
            reminder_id: alarm.reminder_id.clone(),
        },
    );
    pill_button(
        ui,
        widget_id("alarm-snooze"),
        s_btn,
        Some(icons::CLOCK),
        &snooze_lbl,
        ButtonTone::Secondary,
        Action::SnoozeActiveAlarm {
            task_id: alarm.task_id.clone(),
            reminder_id: alarm.reminder_id.clone(),
            minutes: alarm.snooze_minutes,
        },
    );
    pill_button(
        ui,
        widget_id("alarm-dismiss"),
        ftr,
        Some(icons::CLOSE),
        if is_vi {
            "Tắt báo thức"
        } else {
            "Dismiss"
        },
        ButtonTone::Ghost,
        Action::DismissActiveAlarm {
            task_id: alarm.task_id.clone(),
            reminder_id: alarm.reminder_id.clone(),
        },
    );
    ui.set_layer(0);
}
