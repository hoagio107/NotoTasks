//! Column 3 Primary Tasks view + shared 52px Fern Header, 42px borderless Fern task rows,
//! Time-Block / Next-7-Days / All-Tasks / Overdue / Inbox / Single-Tag views, collapsible
//! Today Habits strip, and floating bottom-centered Bulk Action Bar (1:1 GPUI Fern parity).

use crate::actions::Action;
use crate::copy::copy_for;
use crate::state::{AppState, NavSection, TaskSubTab};
use crate::views::count_f32;
use chrono::{Datelike, Days, Local, NaiveDate, Timelike, Weekday};
use notoplus_d2d::attachment_badge::draw_task_row_attachments_trail;
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, HitSpot, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, checkbox_square, draw_popover_surface, icon_button, pill_button,
};
use notoplus_domain::filters::{
    ProjectedTaskRow, apply_task_view_filters_and_sort, filter_tasks_for_view, is_task_overdue,
    project_all_root_tasks, task_appears_on_date,
};
use notoplus_domain::habits_ops::list_habits_for_date;
use notoplus_domain::i18n::{desktop_strings_for, strings_for};
use notoplus_domain::lunar::format_lunar_badge;
use notoplus_domain::models::{
    HabitGoalType, LocaleMode, Priority, TaskRecord, TaskSortOption, WidgetViewMode,
};

pub(crate) const FERN_HEADER_HEIGHT: f32 = 52.0;

#[must_use]
pub(crate) fn priority_ring_color(p: &notoplus_d2d::color::GlassPalette, prio: Priority) -> Color {
    match prio {
        Priority::Urgent => p.urgent,
        Priority::High => p.high,
        Priority::Medium => p.medium,
        Priority::Low => p.low,
        Priority::None => p.none_prio,
    }
}

#[must_use]
pub(crate) fn deterministic_tag_color(tag: &str) -> Color {
    const PALETTE: [&str; 6] = [
        "#3B82F6", "#10B981", "#F59E0B", "#EC4899", "#8B5CF6", "#06B6D4",
    ];
    let hash = tag.bytes().fold(0_usize, |acc, b| {
        acc.wrapping_mul(31).wrapping_add(usize::from(b))
    });
    Color::from_hex(PALETTE[hash % PALETTE.len()]).unwrap_or_else(|| Color::rgb_u8(59, 130, 246))
}

#[must_use]
pub(crate) fn resolve_tag_color(state: &AppState, tag_name: &str) -> Color {
    let clean = tag_name.trim().trim_start_matches('#');
    state
        .snapshot
        .tags
        .iter()
        .find(|t| t.name.eq_ignore_ascii_case(clean))
        .map(|t| t.color.as_str())
        .filter(|s| !s.is_empty())
        .and_then(Color::from_hex)
        .unwrap_or_else(|| deterministic_tag_color(clean))
}

/// Shared 52px Minimalist Fern Header (`render_fern_list_header` 1:1):
/// optional collapse sidebar button + 24px Bold title + 13px muted subtitle + HTCAPTION drag spacer.
pub(crate) fn render_fern_header(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    rect: Rect,
    title: &str,
    subtitle: Option<&str>,
    right_width: f32,
    viewport_w: f32,
) -> Rect {
    let p = ui.palette;
    let mut row = rect.inset(20.0, 0.0);
    let right_slot = row.cut_right(right_width.min((row.w * 0.55).max(0.0)));

    if state.section_has_secondary_sidebar() {
        let collapsed = !state.is_secondary_sidebar_visible(viewport_w);
        let tip = match (state.prefs.locale, collapsed) {
            (LocaleMode::Vi, true) => "Mở danh sách (Ctrl+B)",
            (LocaleMode::Vi, false) => "Ẩn danh sách (Ctrl+B)",
            (LocaleMode::En, true) => "Show lists panel (Ctrl+B)",
            (LocaleMode::En, false) => "Hide lists panel (Ctrl+B)",
        };
        let btn = row.cut_left(28.0).center(28.0, 28.0);
        icon_button(
            ui,
            widget_id("fern-hdr-toggle-lists"),
            btn,
            if collapsed {
                icons::SIDEBAR_EXPAND
            } else {
                icons::SIDEBAR_COLLAPSE
            },
            15.0,
            false,
            tip,
            Action::ToggleSecondarySidebar,
        );
        let _ = row.cut_left(10.0);
    }

    let title_w = (ui.measure(title, 24.0, FontWeight::Bold, false) + 6.0).min(row.w);
    let title_r = row.cut_left(title_w);
    ui.out.draw.text(
        title_r,
        title,
        TextStyle::new(24.0, FontWeight::Bold, p.text),
    );

    if let Some(sub) = subtitle
        && !sub.is_empty()
        && row.w > 40.0
    {
        let _ = row.cut_left(10.0);
        let sub_w = (ui.measure(sub, 13.0, FontWeight::Regular, false) + 6.0).min(row.w);
        let sub_r = row.cut_left(sub_w);
        ui.out.draw.text(
            sub_r,
            sub,
            TextStyle::new(13.0, FontWeight::Regular, p.muted),
        );
    }

    if row.w > 12.0 {
        ui.add_caption(row);
    }
    right_slot
}

/// Renders GPUI's single `32×32` outlined `⋮` (`icons::MORE_VERTICAL`) toolbar trigger button
/// with an optional 6px accent indicator dot when filters or Multi-Select are active.
pub(crate) fn render_toolbar_more_button(ui: &mut Ui<'_, Action>, state: &AppState, rect: Rect) {
    let p = ui.palette;
    let id = widget_id("fern-tb-more");
    let active = state.show_toolbar_popover;
    let tip = if state.prefs.locale == LocaleMode::Vi {
        "Tùy chọn hiển thị"
    } else {
        "More Options"
    };
    let bg = if active {
        p.accent_soft
    } else if ui.is_hovered(id) {
        p.glow
    } else {
        Color::TRANSPARENT
    };
    ui.out.draw.fill_rect(rect, 7.0, bg);
    ui.out.draw.stroke_rect(rect, 7.0, 1.0, p.hairline);
    ui.out.draw.icon(
        rect,
        icons::MORE_VERTICAL,
        15.0,
        if active { p.accent } else { p.dim },
    );
    if state.has_active_task_filters() || state.is_selecting_mode {
        ui.out.draw.circle(
            Point::new(rect.right() - 5.0, rect.y + 5.0),
            3.0,
            Some(p.accent),
            None,
        );
    }
    ui.click_spot(
        id,
        rect,
        Action::ToggleToolbarPopover,
        CursorKind::Hand,
        Some(tip.to_string()),
    );
}

fn format_solar_wd(state: &AppState, date: NaiveDate, today: NaiveDate) -> String {
    let strings = desktop_strings_for(state.prefs.locale);
    let ws = strings_for(state.prefs.locale);
    let wd = match date.weekday() {
        Weekday::Mon => ws.weekday_mon,
        Weekday::Tue => ws.weekday_tue,
        Weekday::Wed => ws.weekday_wed,
        Weekday::Thu => ws.weekday_thu,
        Weekday::Fri => ws.weekday_fri,
        Weekday::Sat => ws.weekday_sat,
        Weekday::Sun => ws.weekday_sun,
    };
    let solar = state.prefs.date_format.format_short_day_month(date);
    if date == today {
        format!("{}, {solar}", strings.smart_today)
    } else if date == today + Days::new(1) {
        format!("{}, {solar}", strings.smart_tomorrow)
    } else {
        format!("{wd}, {solar}")
    }
}

fn format_day_heading(state: &AppState, date: NaiveDate, today: NaiveDate) -> String {
    let base = format_solar_wd(state, date, today);
    if state.prefs.task_view_prefs.show_lunar_calendar {
        let lunar = format_lunar_badge(date);
        if state.prefs.locale == LocaleMode::Vi {
            format!("{base} · {lunar} ÂL")
        } else {
            format!("{base} · Lunar {lunar}")
        }
    } else {
        base
    }
}

fn task_tab_title_and_sub(
    state: &AppState,
    today: NaiveDate,
    overdue_count: usize,
) -> (String, Option<String>) {
    let strings = desktop_strings_for(state.prefs.locale);
    match state.task_tab {
        TaskSubTab::Today => {
            if state.selected_date == today {
                (
                    strings.smart_today.to_string(),
                    Some(format_day_heading(state, today, today)),
                )
            } else {
                let solar = format_solar_wd(state, state.selected_date, today);
                let sub = if state.prefs.task_view_prefs.show_lunar_calendar {
                    let l = format_lunar_badge(state.selected_date);
                    Some(if state.prefs.locale == LocaleMode::Vi {
                        format!("{l} ÂL")
                    } else {
                        format!("Lunar {l}")
                    })
                } else {
                    None
                };
                (solar, sub)
            }
        }
        TaskSubTab::Tomorrow => (
            strings.smart_tomorrow.to_string(),
            Some(format_day_heading(state, today + Days::new(1), today)),
        ),
        TaskSubTab::Next7Days => (strings.smart_next_7_days.to_string(), None),
        TaskSubTab::Inbox => (strings.smart_inbox.to_string(), None),
        TaskSubTab::All => (strings.smart_all.to_string(), None),
        TaskSubTab::Overdue => (
            strings.task_nav_overdue.to_string(),
            (overdue_count > 0).then(|| overdue_count.to_string()),
        ),
        TaskSubTab::TagFilter => match &state.selected_tag_filter {
            Some(t) => (format!("#{t}"), None),
            None => (strings.task_nav_tags.to_string(), None),
        },
        TaskSubTab::Completed => (strings.smart_completed.to_string(), None),
        TaskSubTab::WontDo => (strings.smart_wont_do.to_string(), None),
        TaskSubTab::Trash => (strings.smart_trash.to_string(), None),
    }
}

fn render_group_header(
    ui: &mut Ui<'_, Action>,
    rect: Rect,
    group_key: &str,
    label: &str,
    count: usize,
    danger: bool,
    collapsed: bool,
    right_action: Option<(&str, Action)>,
) {
    let p = ui.palette;
    let has_right = right_action.is_some();
    let mut row = rect;
    if let Some((btn_lbl, act)) = right_action {
        let bw = (ui.measure(btn_lbl, 11.5, FontWeight::SemiBold, false) + 18.0).min(180.0);
        let br = row.cut_right(bw).center(bw, 24.0);
        let bid = widget_id(("grp-act", group_key));
        ui.out.draw.fill_rect(
            br,
            6.0,
            if ui.is_hovered(bid) {
                p.accent.alpha(0.24)
            } else {
                p.accent_soft
            },
        );
        ui.out.draw.text(
            br,
            btn_lbl,
            TextStyle::new(11.5, FontWeight::SemiBold, p.accent).align(TextAlign::Center),
        );
        ui.click_spot(bid, br, act, CursorKind::Hand, None);
    }

    let click_r = Rect::new(
        rect.x,
        rect.y,
        (rect.w - if has_right { 186.0 } else { 0.0 }).max(40.0),
        rect.h,
    );
    let id = widget_id(("grp-hdr", group_key));
    if ui.is_hovered(id) {
        ui.out.draw.fill_rect(click_r, 6.0, p.glow);
    }
    let chev = row.cut_left(18.0);
    ui.out.draw.icon(
        chev,
        if collapsed {
            icons::CHEVRON_RIGHT
        } else {
            icons::CHEVRON_DOWN
        },
        10.5,
        if danger { p.danger } else { p.muted },
    );
    let lbl_w = (ui.measure(label, 12.5, FontWeight::SemiBold, false) + 8.0).min(row.w - 30.0);
    let lbl_r = row.cut_left(lbl_w.max(20.0));
    ui.out.draw.text(
        lbl_r,
        label,
        TextStyle::new(
            12.5,
            FontWeight::SemiBold,
            if danger { p.danger } else { p.dim },
        ),
    );
    ui.out.draw.text(
        row,
        count.to_string(),
        TextStyle::new(11.5, FontWeight::Medium, p.muted).tabular(),
    );
    ui.click_spot(
        id,
        click_r,
        Action::ToggleGroupCollapsed(group_key.to_string()),
        CursorKind::Hand,
        None,
    );
}

fn subtasks_for_parent<'a>(state: &'a AppState, parent_id: &str) -> Vec<&'a TaskRecord> {
    let mut children: Vec<&TaskRecord> = state
        .snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.as_deref() == Some(parent_id) && !t.is_cancelled() && !t.is_trashed()
        })
        .collect();
    children.sort_by(|a, b| {
        a.order
            .unwrap_or(f64::INFINITY)
            .total_cmp(&b.order.unwrap_or(f64::INFINITY))
    });
    children
}

/// Renders one borderless Fern Task Row (42px or 56px with description preview) + inline subtasks.
/// Returns total vertical height consumed.
pub(crate) fn render_fern_task_row(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    row_data: &ProjectedTaskRow,
    x: f32,
    y: f32,
    w: f32,
) -> f32 {
    let p = ui.palette;
    let vp = &state.prefs.task_view_prefs;
    let is_virtual = row_data.is_virtual();
    let row_key = &row_data.id;
    let tid = &row_data.source_task_id;
    let expanded = vp.show_subtasks && state.expanded_subtasks.contains(tid);
    let desc_line = if vp.show_descriptions && !expanded {
        row_data
            .description
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    } else {
        None
    };
    let base_h = if desc_line.is_some() { 56.0 } else { 42.0 };
    let row_r = Rect::new(x, y, w, base_h);
    let row_id = widget_id(("fern-row", row_key.as_str()));
    let selected = state
        .detail_draft
        .as_ref()
        .is_some_and(|d| d.task_id == *tid)
        || state.selected_task_ids.contains(tid);
    let hovered = ui.is_hovered(row_id);
    let drag_target_over = ui.state.drag_active && !is_virtual && row_r.contains(ui.state.pointer);

    if selected {
        ui.out.draw.fill_rect(row_r, 7.0, p.accent_soft);
    } else if hovered {
        ui.out.draw.fill_rect(row_r, 7.0, p.glow);
    }
    if drag_target_over {
        ui.out.draw.line(
            Point::new(row_r.x + 6.0, row_r.y + 1.0),
            Point::new(row_r.right() - 6.0, row_r.y + 1.0),
            2.0,
            p.accent,
        );
    }
    if !selected {
        ui.out.draw.line(
            Point::new(row_r.x, row_r.bottom()),
            Point::new(row_r.right(), row_r.bottom()),
            1.0,
            p.hairline,
        );
    }

    // Full-row click/hover/right-click hit spot placed BEFORE inner controls so child buttons take priority
    let allow_drag = !is_virtual && vp.sort_by == TaskSortOption::Default;
    let row_click_act = if state.is_selecting_mode && !is_virtual {
        Action::ToggleTaskSelected(tid.clone())
    } else {
        Action::SelectTask(row_key.clone())
    };
    ui.add_spot(HitSpot {
        id: row_id,
        rect: row_r,
        action: Some(row_click_act),
        alt_action: Some(Action::OpenTaskContextMenu(row_key.clone())),
        hover_action: None,
        cursor: CursorKind::Hand,
        tooltip: None,
        is_text_input: false,
        drag_source: allow_drag.then(|| tid.clone()),
        drop_target: allow_drag.then(|| format!("reorder:{tid}")),
        layer: 0,
    });

    let mut inner = row_r.inset(10.0, 0.0);
    if state.is_selecting_mode && !is_virtual {
        let bulk_slot = inner.cut_left(22.0);
        let is_picked = state.selected_task_ids.contains(tid);
        checkbox_square(
            ui,
            widget_id(("bulk-chk", tid.as_str())),
            bulk_slot,
            is_picked,
            p.accent,
            Action::ToggleTaskSelected(tid.clone()),
        );
        let _ = inner.cut_left(4.0);
    }
    let chk_slot = inner.cut_left(24.0);
    let ring = priority_ring_color(&p, row_data.priority);
    checkbox_square(
        ui,
        widget_id(("task-chk", row_key.as_str())),
        chk_slot,
        row_data.completed,
        ring,
        Action::ToggleTaskComplete(row_key.clone()),
    );
    let _ = inner.cut_left(6.0);

    render_row_right_meta(ui, state, row_data, &mut inner);

    let title_col = if row_data.completed { p.muted } else { p.text };
    if let Some(desc) = desc_line {
        let title_r = Rect::new(inner.x, inner.y + 7.0, inner.w, 22.0);
        let desc_r = Rect::new(inner.x, inner.y + 30.0, inner.w, 18.0);
        ui.out.draw.text(
            title_r,
            &row_data.title,
            TextStyle::new(14.0, FontWeight::Regular, title_col).strike(row_data.completed),
        );
        ui.out.draw.text(
            desc_r,
            desc,
            TextStyle::new(12.0, FontWeight::Regular, p.muted),
        );
    } else {
        ui.out.draw.text(
            inner,
            &row_data.title,
            TextStyle::new(14.0, FontWeight::Regular, title_col).strike(row_data.completed),
        );
    }

    let mut consumed = base_h;
    if expanded {
        consumed += render_inline_expanded_subtasks(ui, state, tid, x, y + consumed, w);
    }
    consumed
}

fn render_inline_expanded_subtasks(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    parent_id: &str,
    x: f32,
    y: f32,
    w: f32,
) -> f32 {
    let p = ui.palette;
    let children = subtasks_for_parent(state, parent_id);
    if children.is_empty() {
        return 0.0;
    }
    let mut consumed = 0.0_f32;
    for (idx, sub) in children.iter().enumerate() {
        let sub_r = Rect::new(x + 34.0, y + consumed + 2.0, (w - 44.0).max(80.0), 26.0);
        let sid = widget_id(("in-sub-row", parent_id, idx));
        if ui.is_hovered(sid) {
            ui.out.draw.fill_rect(sub_r, 5.0, p.glow);
        }
        // Full 26px subtask row clickable to toggle (1:1 GPUI `task_row.rs:106-119`)
        ui.click_spot(
            sid,
            sub_r,
            Action::ToggleSubtask(sub.id.clone()),
            CursorKind::Hand,
            None,
        );
        let mut srow = sub_r.inset(4.0, 0.0);
        let schk = srow.cut_left(22.0);
        let box_r = schk.center(14.0, 14.0);
        if sub.completed {
            ui.out.draw.fill_rect(box_r, 3.5, p.accent);
            ui.out.draw.icon(box_r, icons::CHECK, 9.0, p.on_accent);
        } else {
            ui.out.draw.stroke_rect(box_r, 3.5, 1.5, p.none_prio);
        }
        let _ = srow.cut_left(4.0);
        ui.out.draw.text(
            srow,
            &sub.title,
            TextStyle::new(
                12.5,
                FontWeight::Regular,
                if sub.completed { p.muted } else { p.dim },
            )
            .strike(sub.completed),
        );
        consumed += 28.0;
    }
    consumed + 4.0
}

fn render_row_attachments_and_due(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    row_data: &ProjectedTaskRow,
    inner: &mut Rect,
) {
    let p = ui.palette;
    if !row_data.attachments.is_empty() && inner.w > 70.0 {
        let used_w = draw_task_row_attachments_trail(
            &mut ui.out.draw,
            inner.right(),
            inner.cy(),
            &row_data.attachments,
            &state.vault_dir,
            &p,
        );
        if used_w > 0.0 {
            let _ = inner.cut_right(used_w + 8.0);
        }
    }
    let combined_due = match (row_data.date_label.trim(), row_data.time_label.trim()) {
        ("", "") => String::new(),
        (d, "") => d.to_string(),
        ("", t) => t.to_string(),
        (d, t) => format!("{d} {t}"),
    };
    if !combined_due.is_empty() {
        let dw = (ui.measure(&combined_due, 12.5, FontWeight::Medium, true) + 6.0).min(138.0);
        let dr = inner.cut_right(dw);
        let dcol = if row_data.completed {
            p.muted
        } else if row_data.is_overdue() {
            p.danger
        } else {
            p.accent
        };
        ui.out.draw.text(
            dr,
            &combined_due,
            TextStyle::new(12.5, FontWeight::Medium, dcol)
                .align(TextAlign::Right)
                .tabular(),
        );
        let _ = inner.cut_right(6.0);
    }
}

fn render_row_right_meta(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    row_data: &ProjectedTaskRow,
    inner: &mut Rect,
) {
    let p = ui.palette;
    let vp = &state.prefs.task_view_prefs;
    let tid = &row_data.source_task_id;
    render_row_attachments_and_due(ui, state, row_data, inner);

    if row_data.has_alarm {
        ui.out
            .draw
            .icon(inner.cut_right(16.0), icons::ALARM, 12.5, p.warning);
        let _ = inner.cut_right(4.0);
    } else if row_data.has_reminder {
        ui.out
            .draw
            .icon(inner.cut_right(16.0), icons::BELL, 12.5, p.muted);
        let _ = inner.cut_right(4.0);
    }
    if row_data.has_repeat {
        ui.out
            .draw
            .icon(inner.cut_right(16.0), icons::REPEAT, 12.5, p.muted);
        let _ = inner.cut_right(4.0);
    }

    if vp.show_projects && !row_data.project_name.is_empty() && inner.w > 130.0 {
        let pw =
            (ui.measure(&row_data.project_name, 12.0, FontWeight::Regular, false) + 6.0).min(104.0);
        let pr = inner.cut_right(pw);
        ui.out.draw.text(
            pr,
            &row_data.project_name,
            TextStyle::new(12.0, FontWeight::Regular, p.muted).align(TextAlign::Right),
        );
        if let Some(pid) = &row_data.project_id {
            ui.click_spot(
                widget_id(("row-proj", tid.as_str())),
                pr,
                Action::SelectProject(pid.clone()),
                CursorKind::Hand,
                None,
            );
        }
        let _ = inner.cut_right(6.0);
    }

    if vp.show_subtasks && !row_data.subtask_summary.is_empty() && inner.w > 110.0 {
        let is_exp = state.expanded_subtasks.contains(tid);
        let sw = (ui.measure(&row_data.subtask_summary, 11.5, FontWeight::Medium, true) + 22.0)
            .min(68.0);
        let sr = inner.cut_right(sw).center(sw, 22.0);
        let sid = widget_id(("row-sub-exp", tid.as_str()));
        if is_exp || ui.is_hovered(sid) {
            ui.out.draw.fill_rect(sr, 4.0, p.glow);
        }
        let mut s_in = sr.inset(4.0, 0.0);
        ui.out.draw.icon(
            s_in.cut_left(13.0),
            if is_exp {
                icons::CHEVRON_DOWN
            } else {
                icons::LIST
            },
            10.5,
            p.muted,
        );
        ui.out.draw.text(
            s_in,
            &row_data.subtask_summary,
            TextStyle::new(11.5, FontWeight::Medium, p.muted).tabular(),
        );
        ui.click_spot(
            sid,
            sr,
            Action::ToggleTaskSubtasksExpanded(tid.clone()),
            CursorKind::Hand,
            None,
        );
        let _ = inner.cut_right(6.0);
    }

    if vp.show_tags && inner.w > 140.0 {
        for tag in row_data.tags.iter().take(2).rev() {
            let clean = tag.trim().trim_start_matches('#');
            if clean.is_empty() {
                continue;
            }
            let tw = (ui.measure(clean, 11.5, FontWeight::Medium, false) + 14.0).min(92.0);
            if inner.w < tw + 90.0 {
                break;
            }
            let tr = inner.cut_right(tw).center(tw, 22.0);
            let tint = p.badge_tint(resolve_tag_color(state, clean));
            ui.out.draw.fill_rect(tr, 11.0, tint.alpha(0.16));
            ui.out.draw.text(
                tr.inset(6.0, 0.0),
                clean,
                TextStyle::new(11.5, FontWeight::Medium, tint).align(TextAlign::Center),
            );
            let _ = inner.cut_right(5.0);
        }
    }
}

/// Collapsible Today's Habits Card matching GPUI `views/habits.rs:640-782` 1:1.
fn render_today_habits_strip(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    today: NaiveDate,
    x: f32,
    y: f32,
    w: f32,
) -> f32 {
    if state.task_tab != TaskSubTab::Today || state.selected_date != today {
        return 0.0;
    }
    let rows: Vec<_> = list_habits_for_date(&state.snapshot, today, false)
        .into_iter()
        .filter(|r| r.scheduled_today)
        .collect();
    if rows.is_empty() {
        return 0.0;
    }
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let done_cnt = rows.iter().filter(|r| r.is_done).count();

    // Compute wrapped chip layout height first
    let inner_w = (w - 24.0).max(120.0);
    let mut chip_positions: Vec<(f32, f32, f32, String)> = Vec::new();
    let mut rx = 0.0_f32;
    let mut ry = 0.0_f32;
    if !state.today_habits_collapsed {
        for hr in &rows {
            let lbl = if hr.habit.goal_type == HabitGoalType::Count {
                format!(
                    "{} {}/{}",
                    hr.habit.name,
                    hr.value,
                    hr.habit.target_value.max(1)
                )
            } else {
                hr.habit.name.clone()
            };
            let pw = (ui.measure(&lbl, 12.0, FontWeight::Medium, true) + 38.0).min(inner_w);
            if rx > 0.0 && rx + pw > inner_w {
                rx = 0.0;
                ry += 34.0;
            }
            chip_positions.push((rx, ry, pw, lbl));
            rx += pw + 8.0;
        }
    }
    let body_h = if state.today_habits_collapsed {
        0.0
    } else {
        ry + 36.0
    };
    let card_h = 38.0 + body_h;
    let card = Rect::new(x, y, w, card_h);
    ui.out.draw.fill_rect(card, 10.0, p.card);
    ui.out.draw.stroke_rect(card, 10.0, 1.0, p.hairline);

    // Header: chevron + flame + "Today's Habits" + done/total ... "Habits" link
    let mut hdr = Rect::new(card.x + 12.0, card.y + 4.0, inner_w, 30.0);
    let link_lbl = if is_vi { "Thói quen" } else { "Habits" };
    let link_w = ui.measure(link_lbl, 11.5, FontWeight::Medium, false) + 12.0;
    let link_r = hdr.cut_right(link_w);
    ui.out.draw.text(
        link_r,
        link_lbl,
        TextStyle::new(11.5, FontWeight::Medium, p.accent).align(TextAlign::Right),
    );
    ui.click_spot(
        widget_id("today-hab-nav"),
        link_r,
        Action::SelectSection(NavSection::Habits),
        CursorKind::Hand,
        None,
    );

    let tog_r = hdr;
    let chev = hdr.cut_left(16.0);
    ui.out.draw.icon(
        chev,
        if state.today_habits_collapsed {
            icons::CHEVRON_RIGHT
        } else {
            icons::CHEVRON_DOWN
        },
        10.0,
        p.muted,
    );
    let flame = hdr.cut_left(18.0);
    ui.out.draw.icon(flame, icons::FLAME, 12.5, p.warning);
    let title_str = if is_vi {
        "Thói quen hôm nay"
    } else {
        "Today's Habits"
    };
    let tw = ui.measure(title_str, 12.5, FontWeight::SemiBold, false) + 8.0;
    ui.out.draw.text(
        hdr.cut_left(tw),
        title_str,
        TextStyle::new(12.5, FontWeight::SemiBold, p.text),
    );
    ui.out.draw.text(
        hdr,
        format!("{done_cnt}/{}", rows.len()),
        TextStyle::new(11.5, FontWeight::Medium, p.muted).tabular(),
    );
    ui.click_spot(
        widget_id("today-habits-toggle"),
        tog_r,
        Action::ToggleTodayHabitsCollapsed,
        CursorKind::Hand,
        None,
    );

    if !state.today_habits_collapsed {
        render_today_habit_chips(
            ui,
            &rows,
            &chip_positions,
            today,
            card.x + 12.0,
            card.y + 38.0,
        );
    }
    card_h + 12.0
}

fn render_today_habit_chips(
    ui: &mut Ui<'_, Action>,
    rows: &[notoplus_domain::habits_ops::HabitDayRow],
    chip_positions: &[(f32, f32, f32, String)],
    today: NaiveDate,
    base_x: f32,
    base_y: f32,
) {
    let pal = ui.palette;
    for (idx, (hr, (cx, cy, pw, lbl))) in rows.iter().zip(chip_positions.iter()).enumerate() {
        let pr = Rect::new(base_x + *cx, base_y + *cy, *pw, 28.0);
        let id = widget_id(("today-hab-pill", idx));
        let tint = Color::from_hex(&hr.habit.color).map_or(pal.accent, |c| pal.badge_tint(c));
        let bg = if hr.is_done {
            tint.alpha(0.22)
        } else if ui.is_hovered(id) {
            pal.card_hover
        } else {
            pal.well
        };
        ui.out.draw.fill_rect(pr, 14.0, bg);
        ui.out.draw.stroke_rect(
            pr,
            14.0,
            1.0,
            if hr.is_done {
                tint.alpha(0.45)
            } else {
                pal.hairline
            },
        );
        let mut inner = pr.inset(8.0, 0.0);
        let ico = inner.cut_left(16.0);
        ui.out.draw.icon(
            ico,
            if hr.is_done {
                icons::CHECK
            } else {
                icons::habit_icon_glyph(&hr.habit.icon)
            },
            11.0,
            if hr.is_done { tint } else { tint.alpha(0.85) },
        );
        let _ = inner.cut_left(4.0);
        ui.out.draw.text(
            inner,
            lbl,
            TextStyle::new(
                12.0,
                FontWeight::Medium,
                if hr.is_done { tint } else { pal.text },
            )
            .tabular(),
        );
        let act = if hr.habit.goal_type == HabitGoalType::Count {
            Action::IncrementHabit {
                habit_id: hr.habit.id.clone(),
                delta: 1,
            }
        } else {
            Action::ToggleHabitCheckin {
                habit_id: hr.habit.id.clone(),
                date: today,
            }
        };
        ui.click_spot(id, pr, act, CursorKind::Hand, None);
    }
}

fn time_block_bucket(state: &AppState, row: &ProjectedTaskRow) -> u8 {
    let Some(task) = state
        .snapshot
        .tasks
        .iter()
        .find(|t| t.id == row.source_task_id)
    else {
        return 3;
    };
    if !task.has_time.unwrap_or(false) {
        return 3;
    }
    let Some(ms) = task.scheduled_date.or(task.due_date) else {
        return 3;
    };
    let Some(dt) = chrono::DateTime::from_timestamp_millis(ms) else {
        return 3;
    };
    let hour = dt.with_timezone(&Local).hour();
    if hour < 12 {
        0
    } else if hour < 17 {
        1
    } else {
        2
    }
}

/// Renders the complete Tasks main workspace column (1:1 GPUI `timeline.rs`, `unplanned.rs`, `overdue.rs`, `tags.rs`).
pub(crate) fn render_tasks_main_view(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    rect: Rect,
    viewport_w: f32,
) {
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let vp = &state.prefs.task_view_prefs;
    let ws = strings_for(state.prefs.locale);
    let q = state.live_task_search_query.as_str();
    let all_proj = project_all_root_tasks(&state.snapshot, true, today, now_ms, ws);
    let overdue_all: Vec<ProjectedTaskRow> = apply_task_view_filters_and_sort(
        all_proj
            .active
            .iter()
            .filter(|r| {
                state
                    .snapshot
                    .tasks
                    .iter()
                    .any(|t| t.id == r.source_task_id && is_task_overdue(t, today, now_ms))
            })
            .cloned()
            .collect(),
        q,
        vp,
    );

    let (title, subtitle) = task_tab_title_and_sub(state, today, overdue_all.len());
    let mut area = rect;
    let hdr_r = area.cut_top(FERN_HEADER_HEIGHT);
    let right_w = if state.task_tab == TaskSubTab::Overdue && !overdue_all.is_empty() {
        264.0
    } else {
        40.0
    };
    let mut tb = render_fern_header(
        ui,
        state,
        hdr_r,
        &title,
        subtitle.as_deref(),
        right_w,
        viewport_w,
    );

    let more_r = tb.cut_right(32.0).center(32.0, 32.0);
    render_toolbar_more_button(ui, state, more_r);
    if state.task_tab == TaskSubTab::Overdue && !overdue_all.is_empty() {
        let _ = tb.cut_right(8.0);
        let lbl = if state.prefs.locale == LocaleMode::Vi {
            "Chuyển sang hôm nay"
        } else {
            "Reschedule all to Today"
        };
        let bw = (ui.measure(lbl, 12.5, FontWeight::SemiBold, false) + 32.0).min(tb.w);
        if bw >= 60.0 {
            let br = tb.cut_right(bw).center(bw, 28.0);
            pill_button(
                ui,
                widget_id("od-resched-all"),
                br,
                None,
                lbl,
                ButtonTone::Secondary,
                Action::MoveOverdueToToday,
            );
        }
    }

    let scroll_vp = area.inset(16.0, 0.0);
    let est_h =
        estimate_tasks_scroll_height(state, all_proj.active.len() + all_proj.completed.len());
    let scroll_y = ui.register_scroll(widget_id("fern-tasks-scroll"), scroll_vp, est_h);

    ui.push_clip(scroll_vp, 0.0);
    let y0 = scroll_vp.y + 4.0 - scroll_y;
    let x = scroll_vp.x;
    let max_w = scroll_vp.w;

    match state.task_tab {
        TaskSubTab::Today | TaskSubTab::Tomorrow => {
            render_day_timeline_body(ui, state, today, now_ms, &overdue_all, x, y0, max_w);
        }
        TaskSubTab::Next7Days => {
            render_next7_body(ui, state, today, now_ms, &overdue_all, x, y0, max_w);
        }
        TaskSubTab::All => {
            render_all_tasks_body(ui, state, today, now_ms, &overdue_all, x, y0, max_w);
        }
        TaskSubTab::Inbox => {
            render_flat_inbox_or_tag_body(ui, state, today, now_ms, false, x, y0, max_w);
        }
        TaskSubTab::TagFilter => {
            render_flat_inbox_or_tag_body(ui, state, today, now_ms, true, x, y0, max_w);
        }
        TaskSubTab::Overdue => {
            render_overdue_body(ui, state, &overdue_all, x, y0, max_w);
        }
        _ => {}
    }

    ui.pop_clip();
}

fn estimate_tasks_scroll_height(state: &AppState, total_tasks: usize) -> f32 {
    let mut sub_lines = 0_usize;
    if state.prefs.task_view_prefs.show_subtasks {
        for pid in &state.expanded_subtasks {
            sub_lines += subtasks_for_parent(state, pid).len();
        }
    }
    let row_h = if state.prefs.task_view_prefs.show_descriptions {
        56.0
    } else {
        42.0
    };
    count_f32(total_tasks) * row_h + count_f32(sub_lines) * 28.0 + 360.0
}

fn render_day_timeline_body(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    today: NaiveDate,
    now_ms: i64,
    overdue_all: &[ProjectedTaskRow],
    x: f32,
    mut y: f32,
    max_w: f32,
) {
    let copy = copy_for(state.prefs.locale);
    let vp = &state.prefs.task_view_prefs;
    let ws = strings_for(state.prefs.locale);
    let q = state.live_task_search_query.as_str();
    let target_date = if state.task_tab == TaskSubTab::Tomorrow {
        today + Days::new(1)
    } else {
        state.selected_date
    };
    let day_view = filter_tasks_for_view(
        &state.snapshot,
        WidgetViewMode::Timeline,
        target_date,
        None,
        vp.show_completed,
        today,
        now_ms,
        ws,
    );
    let show_overdue = state.task_tab == TaskSubTab::Today && target_date == today;
    let ov_ids: std::collections::HashSet<&str> = if show_overdue {
        overdue_all
            .iter()
            .map(|r| r.source_task_id.as_str())
            .collect()
    } else {
        std::collections::HashSet::new()
    };
    let mut active = apply_task_view_filters_and_sort(day_view.active, q, vp);
    if show_overdue {
        active.retain(|r| !ov_ids.contains(r.source_task_id.as_str()));
    }
    let done = if vp.show_completed {
        apply_task_view_filters_and_sort(day_view.completed, q, vp)
    } else {
        Vec::new()
    };

    y += render_today_habits_strip(ui, state, today, x, y, max_w);

    let has_ov = show_overdue && !overdue_all.is_empty();
    if !has_ov && active.is_empty() && done.is_empty() {
        render_empty_tasks_placeholder(ui, state.prefs.locale, false, x, y, max_w);
        return;
    }

    if has_ov {
        let move_lbl = if state.prefs.locale == LocaleMode::Vi {
            "Chuyển sang hôm nay"
        } else {
            "Move to Today"
        };
        y = render_task_group_section(
            ui,
            state,
            "overdue",
            copy.nav_overdue,
            overdue_all,
            true,
            Some((move_lbl, Action::MoveOverdueToToday)),
            x,
            y,
            max_w,
        );
    }

    if !active.is_empty() {
        if vp.group_by_time_block {
            let is_vi = state.prefs.locale == LocaleMode::Vi;
            let labels = [
                ("tb-morning", if is_vi { "Buổi sáng" } else { "Morning" }),
                (
                    "tb-afternoon",
                    if is_vi { "Buổi chiều" } else { "Afternoon" },
                ),
                ("tb-evening", if is_vi { "Buổi tối" } else { "Evening" }),
                ("tb-allday", if is_vi { "Cả ngày" } else { "All day" }),
            ];
            for (b_idx, (key, lbl)) in labels.into_iter().enumerate() {
                let bucket_u8 = u8::try_from(b_idx).unwrap_or(3);
                let bucket_rows: Vec<ProjectedTaskRow> = active
                    .iter()
                    .filter(|r| time_block_bucket(state, r) == bucket_u8)
                    .cloned()
                    .collect();
                if !bucket_rows.is_empty() {
                    y = render_task_group_section(
                        ui,
                        state,
                        key,
                        lbl,
                        &bucket_rows,
                        false,
                        None,
                        x,
                        y,
                        max_w,
                    );
                }
            }
        } else {
            let grp_lbl = format_day_heading(state, target_date, today);
            y = render_task_group_section(
                ui, state, "active", &grp_lbl, &active, false, None, x, y, max_w,
            );
        }
    }

    if !done.is_empty() {
        let _ = render_task_group_section(
            ui,
            state,
            "completed",
            copy.completed,
            &done,
            false,
            None,
            x,
            y,
            max_w,
        );
    }
}

fn render_next7_body(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    today: NaiveDate,
    now_ms: i64,
    overdue_all: &[ProjectedTaskRow],
    x: f32,
    mut y: f32,
    max_w: f32,
) {
    let copy = copy_for(state.prefs.locale);
    let vp = &state.prefs.task_view_prefs;
    let ws = strings_for(state.prefs.locale);
    let q = state.live_task_search_query.as_str();

    if !overdue_all.is_empty() {
        let move_lbl = if state.prefs.locale == LocaleMode::Vi {
            "Chuyển sang hôm nay"
        } else {
            "Move to Today"
        };
        y = render_task_group_section(
            ui,
            state,
            "n7-overdue",
            copy.nav_overdue,
            overdue_all,
            true,
            Some((move_lbl, Action::MoveOverdueToToday)),
            x,
            y,
            max_w,
        );
    }
    let ov_ids: std::collections::HashSet<&str> = overdue_all
        .iter()
        .map(|r| r.source_task_id.as_str())
        .collect();

    for offset in 0..7_u64 {
        let day = today + Days::new(offset);
        let view = filter_tasks_for_view(
            &state.snapshot,
            WidgetViewMode::Timeline,
            day,
            None,
            vp.show_completed,
            today,
            now_ms,
            ws,
        );
        let mut rows = apply_task_view_filters_and_sort(view.active, q, vp);
        if offset == 0 {
            rows.retain(|r| !ov_ids.contains(r.source_task_id.as_str()));
        }
        if vp.show_completed {
            rows.extend(apply_task_view_filters_and_sort(view.completed, q, vp));
        }
        if rows.is_empty() && offset >= 2 {
            continue;
        }
        let key = format!("n7-day-{offset}");
        let lbl = format_day_heading(state, day, today);
        y = render_task_group_section(ui, state, &key, &lbl, &rows, false, None, x, y, max_w);
    }
}

fn render_all_tasks_body(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    today: NaiveDate,
    now_ms: i64,
    overdue_all: &[ProjectedTaskRow],
    x: f32,
    mut y: f32,
    max_w: f32,
) {
    let copy = copy_for(state.prefs.locale);
    let vp = &state.prefs.task_view_prefs;
    let ws = strings_for(state.prefs.locale);
    let q = state.live_task_search_query.as_str();
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let all = project_all_root_tasks(&state.snapshot, vp.show_completed, today, now_ms, ws);
    let open = apply_task_view_filters_and_sort(all.active, q, vp);
    let done = if vp.show_completed {
        apply_task_view_filters_and_sort(all.completed, q, vp)
    } else {
        Vec::new()
    };

    let ov_ids: std::collections::HashSet<&str> = overdue_all
        .iter()
        .map(|r| r.source_task_id.as_str())
        .collect();
    let mut scheduled = Vec::new();
    let mut inbox = Vec::new();
    for r in open {
        if ov_ids.contains(r.source_task_id.as_str()) {
            continue;
        }
        if r.sort_time_ms == i64::MAX {
            inbox.push(r);
        } else {
            scheduled.push(r);
        }
    }

    if overdue_all.is_empty() && scheduled.is_empty() && inbox.is_empty() && done.is_empty() {
        render_empty_tasks_placeholder(ui, state.prefs.locale, false, x, y, max_w);
        return;
    }

    if !overdue_all.is_empty() {
        y = render_task_group_section(
            ui,
            state,
            "all-ov",
            copy.nav_overdue,
            overdue_all,
            true,
            None,
            x,
            y,
            max_w,
        );
    }
    if !scheduled.is_empty() {
        y = render_task_group_section(
            ui,
            state,
            "all-sched",
            if is_vi {
                "Đã lên lịch"
            } else {
                "Scheduled"
            },
            &scheduled,
            false,
            None,
            x,
            y,
            max_w,
        );
    }
    if !inbox.is_empty() {
        y = render_task_group_section(
            ui,
            state,
            "all-inbox",
            copy.nav_inbox,
            &inbox,
            false,
            None,
            x,
            y,
            max_w,
        );
    }
    if !done.is_empty() {
        let _ = render_task_group_section(
            ui,
            state,
            "all-done",
            copy.completed,
            &done,
            false,
            None,
            x,
            y,
            max_w,
        );
    }
}

fn render_flat_inbox_or_tag_body(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    today: NaiveDate,
    now_ms: i64,
    is_tag: bool,
    x: f32,
    mut y: f32,
    max_w: f32,
) {
    let vp = &state.prefs.task_view_prefs;
    let ws = strings_for(state.prefs.locale);
    let q = state.live_task_search_query.as_str();
    let mut rows: Vec<ProjectedTaskRow> = if is_tag {
        let Some(tag) = state.selected_tag_filter.as_deref() else {
            return;
        };
        let all = project_all_root_tasks(&state.snapshot, vp.show_completed, today, now_ms, ws);
        let mut combined = all.active;
        if vp.show_completed {
            combined.extend(all.completed);
        }
        combined
            .into_iter()
            .filter(|r| {
                r.tags
                    .iter()
                    .any(|t| t.trim_start_matches('#').eq_ignore_ascii_case(tag))
            })
            .collect()
    } else {
        let v = filter_tasks_for_view(
            &state.snapshot,
            WidgetViewMode::Inbox,
            today,
            None,
            vp.show_completed,
            today,
            now_ms,
            ws,
        );
        let mut combined = v.active;
        if vp.show_completed {
            combined.extend(v.completed);
        }
        combined
    };
    rows = apply_task_view_filters_and_sort(rows, q, vp);

    if rows.is_empty() {
        render_empty_tasks_placeholder(ui, state.prefs.locale, false, x, y, max_w);
        return;
    }
    for r in &rows {
        y += render_fern_task_row(ui, state, r, x, y, max_w);
    }
}

fn render_overdue_body(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    overdue_all: &[ProjectedTaskRow],
    x: f32,
    mut y: f32,
    max_w: f32,
) {
    if overdue_all.is_empty() {
        render_empty_tasks_placeholder(ui, state.prefs.locale, true, x, y, max_w);
        return;
    }
    for r in overdue_all {
        y += render_fern_task_row(ui, state, r, x, y, max_w);
    }
    let _ = task_appears_on_date;
}

fn render_empty_tasks_placeholder(
    ui: &mut Ui<'_, Action>,
    locale: LocaleMode,
    is_overdue: bool,
    x: f32,
    y: f32,
    max_w: f32,
) {
    let p = ui.palette;
    let strings = desktop_strings_for(locale);
    let empty = Rect::new(x, y + 64.0, max_w, 96.0);
    if is_overdue {
        ui.out.draw.icon(
            Rect::new(empty.cx() - 18.0, empty.y, 36.0, 36.0),
            icons::CHECK_CIRCLE,
            28.0,
            p.success,
        );
        ui.out.draw.text(
            Rect::new(empty.x, empty.y + 42.0, empty.w, 22.0),
            strings.overdue_empty_title,
            TextStyle::new(15.0, FontWeight::SemiBold, p.text).align(TextAlign::Center),
        );
        ui.out.draw.text(
            Rect::new(empty.x, empty.y + 68.0, empty.w, 20.0),
            strings.overdue_empty_subtitle,
            TextStyle::new(12.5, FontWeight::Regular, p.muted).align(TextAlign::Center),
        );
    } else {
        ui.out.draw.icon(
            Rect::new(empty.cx() - 18.0, empty.y, 36.0, 36.0),
            icons::CHECK_ALL,
            26.0,
            p.muted.alpha(0.65),
        );
        ui.out.draw.text(
            Rect::new(empty.x, empty.y + 42.0, empty.w, 22.0),
            strings.empty_tasks_preview,
            TextStyle::new(14.0, FontWeight::Regular, p.muted).align(TextAlign::Center),
        );
    }
}

/// Floating bottom-centered Bulk Action Bar matching GPUI `toolbar.rs:980-1133` 1:1
/// (`[×] [N selected] | [Select All] [Move] [Delete]`).
pub(crate) fn render_floating_bulk_bar(ui: &mut Ui<'_, Action>, state: &AppState, col3_rect: Rect) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let bar_w = (col3_rect.w - 40.0).clamp(320.0, 468.0);
    let bar = Rect::new(
        col3_rect.cx() - bar_w * 0.5,
        col3_rect.bottom() - 28.0 - 44.0,
        bar_w,
        44.0,
    );
    draw_popover_surface(ui, bar);

    let mut row = bar.inset(10.0, 6.0);
    let close_r = row.cut_left(28.0).center(28.0, 28.0);
    icon_button(
        ui,
        widget_id("bulk-clear"),
        close_r,
        icons::CLOSE,
        12.0,
        false,
        if is_vi {
            "Thoát chọn"
        } else {
            "Exit select"
        },
        Action::ToggleSelectMode,
    );
    let _ = row.cut_left(6.0);
    let lbl = if is_vi {
        format!("Đã chọn {}", state.selected_task_ids.len())
    } else {
        format!("{} selected", state.selected_task_ids.len())
    };
    let lw = (ui.measure(&lbl, 12.5, FontWeight::SemiBold, true) + 8.0).min(110.0);
    ui.out.draw.text(
        row.cut_left(lw),
        lbl,
        TextStyle::new(12.5, FontWeight::SemiBold, p.text).tabular(),
    );

    let del_r = row.cut_right(78.0);
    pill_button(
        ui,
        widget_id("bulk-del"),
        del_r,
        Some(icons::DELETE),
        if is_vi { "Xoá" } else { "Delete" },
        ButtonTone::Danger,
        Action::RequestBulkDeleteSelected,
    );
    let _ = row.cut_right(6.0);
    let move_r = row.cut_right(86.0);
    pill_button(
        ui,
        widget_id("bulk-move"),
        move_r,
        Some(icons::FOLDER),
        if is_vi { "Chuyển" } else { "Move" },
        ButtonTone::Secondary,
        Action::OpenBulkMoveModal,
    );
    let _ = row.cut_right(6.0);
    let all_r = row.cut_right(88.0);
    pill_button(
        ui,
        widget_id("bulk-select-all"),
        all_r,
        None,
        if is_vi { "Chọn hết" } else { "Select All" },
        ButtonTone::Ghost,
        Action::BulkSelectAll,
    );
}

#[expect(
    clippy::too_many_arguments,
    reason = "Collapsible task group renders header + rows with key, label, danger flag, optional action, and layout coords"
)]
fn render_task_group_section(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    key: &str,
    label: &str,
    rows: &[ProjectedTaskRow],
    danger: bool,
    right_action: Option<(&str, Action)>,
    x: f32,
    mut y: f32,
    max_w: f32,
) -> f32 {
    let collapsed = state.collapsed_groups.contains(key);
    render_group_header(
        ui,
        Rect::new(x, y, max_w, 32.0),
        key,
        label,
        rows.len(),
        danger,
        collapsed,
        right_action,
    );
    y += 34.0;
    if !collapsed {
        for r in rows {
            y += render_fern_task_row(ui, state, r, x, y, max_w);
        }
        y += 12.0;
    }
    y
}
