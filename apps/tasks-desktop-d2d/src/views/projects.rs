//! Column 2 Projects Panel (308px, top header + search + Active/Archived + hover ⋯ & right-click),
//! Column 3 Project Board (icon-only List|Kanban + Toolbar ⋮ + Project ⋯ + 7px Progress Strip +
//! flat filtered List + horizontally scrolling 276px Kanban sections with inline rename/add/delete),
//! plus Project Context Menu and 425px Project Create/Edit Modal (16 icons, 40 colors, start/end dates).

use crate::actions::Action;
use crate::copy::copy_for;
use crate::modal_state::ProjectEditorState;
use crate::state::{AppState, InputTarget, ProjectViewMode};
use crate::views::count_f32;
use crate::views::pickers::{render_icons_16_grid, render_palette_40_grid};
use crate::views::tasks_list::{
    FERN_HEADER_HEIGHT, priority_ring_color, render_fern_header, render_fern_task_row,
    render_toolbar_more_button, resolve_tag_color,
};
use chrono::{Datelike, Days, Local, NaiveDate};
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, HitSpot, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, checkbox_square, draw_card_14, draw_popover_surface, icon_button, pill_button,
    progress_bar_4px, segmented_control, text_input_box,
};
use notoplus_domain::filters::{
    apply_task_view_filters_and_sort, is_task_overdue, project_all_root_tasks,
};
use notoplus_domain::i18n::strings_for;
use notoplus_domain::lunar::solar_to_lunar;
use notoplus_domain::models::{LocaleMode, Priority, ProjectRecord, TaskRecord};
use notoplus_domain::recurrence::{has_explicit_time, local_hh_mm, local_ms_to_naive_date};
use notoplus_domain::tasks_ops::{project_date_span, sections_for_project};

pub(crate) fn project_stats(state: &AppState, pid: &str) -> (usize, usize, usize) {
    let mut done = 0_usize;
    let mut total = 0_usize;
    let mut open = 0_usize;
    for t in &state.snapshot.tasks {
        if t.parent_id.is_none()
            && !t.is_trashed()
            && !t.is_cancelled()
            && t.project_id.as_deref() == Some(pid)
        {
            total += 1;
            if t.completed {
                done += 1;
            } else {
                open += 1;
            }
        }
    }
    (done, total, open)
}

/// Column 2 (`308px`) Projects Panel matching GPUI `projects_panel.rs` 1:1
/// (Top 36px `"Projects"` + count + top-right `+`, NO bottom footer button).
pub(crate) fn render_projects_sidebar(ui: &mut Ui<'_, Action>, state: &AppState, rect: Rect) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;

    ui.out.draw.fill_rect(rect, 0.0, p.lists_bg);
    ui.out.draw.line(
        Point::new(rect.right(), rect.y),
        Point::new(rect.right(), rect.bottom()),
        1.0,
        p.hairline,
    );

    let mut col = rect;
    ui.add_caption(col.cut_top(10.0));

    let query = state.project_search_buf.text().trim().to_lowercase();
    let mut projects: Vec<&ProjectRecord> = state
        .snapshot
        .projects
        .iter()
        .filter(|pr| (pr.status.as_deref() == Some("archived")) == state.show_archived_projects)
        .filter(|pr| query.is_empty() || pr.name.to_lowercase().contains(&query))
        .collect();
    projects.sort_by(|a, b| {
        a.order
            .unwrap_or(f64::MAX)
            .partial_cmp(&b.order.unwrap_or(f64::MAX))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    // Top 36px header: "Projects" + count + top-right `+`
    let mut top_hdr = col.cut_top(36.0).inset(12.0, 2.0);
    let add_r = top_hdr.cut_right(28.0).center(28.0, 28.0);
    icon_button(
        ui,
        widget_id("proj-top-add"),
        add_r,
        icons::ADD,
        14.0,
        false,
        copy.new_project,
        Action::OpenNewProjectModal,
    );
    ui.out.draw.text(
        top_hdr,
        format!("{} ({})", copy.group_projects, projects.len()),
        TextStyle::new(14.0, FontWeight::SemiBold, p.text).tabular(),
    );

    // Search input with leading magnifier + clear `×`
    let mut srch = col.cut_top(40.0).inset(12.0, 4.0);
    if !state.project_search_buf.text().is_empty() {
        let clr = srch.cut_right(26.0);
        icon_button(
            ui,
            widget_id("proj-srch-clr"),
            clr,
            icons::CLOSE,
            10.0,
            false,
            copy.cancel,
            Action::FocusInput(InputTarget::ProjectSearch),
        );
    }
    let mag = srch.cut_left(22.0);
    ui.out.draw.icon(mag, icons::SEARCH, 12.5, p.muted);
    text_input_box(
        ui,
        widget_id(("input", InputTarget::ProjectSearch)),
        srch,
        &state.project_search_buf,
        if is_vi {
            "Tìm dự án..."
        } else {
            "Search projects..."
        },
        Action::FocusInput(InputTarget::ProjectSearch),
    );

    let seg_r = col.cut_top(36.0).inset(12.0, 3.0);
    segmented_control(
        ui,
        widget_id("proj-arch-seg"),
        seg_r,
        &[
            (
                if is_vi { "Đang mở" } else { "Active" },
                Action::SetShowArchivedProjects(false),
            ),
            (
                if is_vi { "Lưu trữ" } else { "Archived" },
                Action::SetShowArchivedProjects(true),
            ),
        ],
        usize::from(state.show_archived_projects),
    );

    let scroll_vp = col.inset(8.0, 6.0);
    if projects.is_empty() {
        ui.out.draw.text(
            scroll_vp.inset(12.0, 36.0),
            if state.show_archived_projects {
                if is_vi {
                    "Chưa có dự án lưu trữ."
                } else {
                    "No archived projects."
                }
            } else if is_vi {
                "Chưa có dự án nào."
            } else {
                "No projects yet."
            },
            TextStyle::new(12.5, FontWeight::Regular, p.muted).align(TextAlign::Center),
        );
        return;
    }

    let content_h = count_f32(projects.len()) * 58.0 + 20.0;
    let scroll_y = ui.register_scroll(widget_id("proj-panel-scroll"), scroll_vp, content_h);
    ui.push_clip(scroll_vp, 0.0);
    let mut y = scroll_vp.y - scroll_y;
    for (idx, proj) in projects.iter().enumerate() {
        y += render_project_sidebar_row(ui, state, proj, idx, scroll_vp.x, y, scroll_vp.w);
    }
    ui.pop_clip();
}

fn render_project_sidebar_row(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    proj: &ProjectRecord,
    idx: usize,
    x: f32,
    y: f32,
    w: f32,
) -> f32 {
    let p = ui.palette;
    let (done, total, open) = project_stats(state, &proj.id);
    let row_h = if total > 0 { 52.0 } else { 38.0 };
    let row = Rect::new(x, y, w, row_h);
    let id = widget_id(("proj-panel-row", idx));
    let sel = state.selected_project_id.as_deref() == Some(proj.id.as_str());
    let hovered = ui.is_hovered(id);
    if sel {
        ui.out.draw.fill_rect(row, 8.0, p.lists_active_bg);
    } else if hovered {
        ui.out.draw.fill_rect(row, 8.0, p.glow);
    }

    let tint = proj
        .color
        .as_deref()
        .and_then(Color::from_hex)
        .map_or(p.accent, |c| p.badge_tint(c));
    let mut inner = row.inset(10.0, 6.0);
    let mut top = inner.cut_top(22.0);
    let ico = top.cut_left(18.0);
    ui.out.draw.icon(
        ico,
        icons::project_icon_glyph(proj.icon.as_deref()),
        14.0,
        tint,
    );
    let _ = top.cut_left(8.0);
    let more_r = top.cut_right(22.0);
    if hovered || sel {
        icon_button(
            ui,
            widget_id(("proj-row-more", idx)),
            more_r,
            icons::MORE,
            12.0,
            false,
            "Options",
            Action::OpenProjectContextMenu(proj.id.clone()),
        );
    } else if open > 0 {
        ui.out.draw.text(
            more_r,
            open.to_string(),
            TextStyle::new(11.5, FontWeight::Medium, p.muted)
                .align(TextAlign::Right)
                .tabular(),
        );
    }
    ui.out.draw.text(
        top,
        &proj.name,
        TextStyle::new(
            13.0,
            if sel {
                FontWeight::SemiBold
            } else {
                FontWeight::Regular
            },
            if sel { p.text } else { p.dim },
        ),
    );
    if total > 0 {
        let _ = inner.cut_top(4.0);
        let bar_r = Rect::new(inner.x + 26.0, inner.y, (inner.w - 26.0).max(40.0), 14.0);
        let bar_col = if done == total { p.success } else { tint };
        progress_bar_4px(ui, bar_r, done, total, bar_col);
    }
    ui.add_spot(HitSpot {
        id,
        rect: Rect::new(row.x, row.y, (row.w - 28.0).max(20.0), row.h),
        layer: 0,
        action: Some(Action::SelectProject(proj.id.clone())),
        alt_action: Some(Action::OpenProjectContextMenu(proj.id.clone())),
        hover_action: None,
        cursor: CursorKind::Hand,
        tooltip: None,
        is_text_input: false,
        drag_source: None,
        drop_target: None,
    });
    row_h + 4.0
}

/// Column 3 Project Board matching GPUI `board.rs` 1:1
/// (Icon-only List|Kanban + `TaskToolbar` ⋮ + Project ⋯ + 7px Progress Strip + Flat List / Scrolling 276px Kanban).
pub(crate) fn render_project_board_view(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    rect: Rect,
    viewport_w: f32,
) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let Some(pid) = state.selected_project_id.as_deref() else {
        let mut area = rect;
        let _ = render_fern_header(
            ui,
            state,
            area.cut_top(FERN_HEADER_HEIGHT),
            copy.group_projects,
            None,
            0.0,
            viewport_w,
        );
        ui.out.draw.text(
            area.inset(24.0, 48.0),
            copy.no_tasks_title,
            TextStyle::new(14.0, FontWeight::Regular, p.muted).align(TextAlign::Center),
        );
        return;
    };
    let Some(proj) = state.snapshot.projects.iter().find(|pr| pr.id == pid) else {
        return;
    };

    let mut area = rect;
    let mut tb = render_fern_header(
        ui,
        state,
        area.cut_top(FERN_HEADER_HEIGHT),
        &proj.name,
        None,
        152.0,
        viewport_w,
    );
    // Project Options (`⋯`) — replaces raw unconfirmed Delete trash button!
    let opt_r = tb.cut_right(32.0).center(32.0, 32.0);
    icon_button(
        ui,
        widget_id(("proj-hdr-more", pid)),
        opt_r,
        icons::MORE,
        15.0,
        false,
        "Project options",
        Action::OpenProjectContextMenu(pid.to_string()),
    );
    let _ = tb.cut_right(6.0);
    // TaskToolbar (`⋮`) with active filter indicator dot (shared SSOT helper)
    let menu_r = tb.cut_right(32.0).center(32.0, 32.0);
    render_toolbar_more_button(ui, state, menu_r);
    let _ = tb.cut_right(8.0);

    // Icon-only List | Kanban switcher (1:1 GPUI — NO text labels!)
    let sw_r = tb.cut_right(68.0).center(68.0, 30.0);
    ui.out.draw.fill_rect(sw_r, 8.0, p.well);
    ui.out.draw.stroke_rect(sw_r, 8.0, 1.0, p.hairline);
    let list_r = Rect::new(sw_r.x + 2.0, sw_r.y + 2.0, 31.0, 26.0);
    let kb_r = Rect::new(sw_r.x + 35.0, sw_r.y + 2.0, 31.0, 26.0);
    let is_kb = state.project_view_mode == ProjectViewMode::Kanban;
    if is_kb {
        ui.out.draw.fill_rect(kb_r, 6.0, p.card_hover);
    } else {
        ui.out.draw.fill_rect(list_r, 6.0, p.card_hover);
    }
    ui.out.draw.icon(
        list_r,
        icons::LIST,
        13.5,
        if is_kb { p.muted } else { p.accent },
    );
    ui.out.draw.icon(
        kb_r,
        icons::KANBAN,
        13.5,
        if is_kb { p.accent } else { p.muted },
    );
    ui.click_spot(
        widget_id("proj-sw-list"),
        list_r,
        Action::SetProjectViewMode(ProjectViewMode::List),
        CursorKind::Hand,
        Some(copy.view_list.to_string()),
    );
    ui.click_spot(
        widget_id("proj-sw-kb"),
        kb_r,
        Action::SetProjectViewMode(ProjectViewMode::Kanban),
        CursorKind::Hand,
        Some(copy.view_kanban.to_string()),
    );

    // Project Progress Strip (7px bar + % + done/total completed + clickable Dates pill)
    render_project_progress_strip(ui, state, proj, area.cut_top(42.0));

    match state.project_view_mode {
        ProjectViewMode::List => render_project_list_mode(ui, state, pid, area),
        ProjectViewMode::Kanban => render_project_kanban_mode(ui, state, pid, area),
    }
}

fn render_project_progress_strip(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    proj: &ProjectRecord,
    rect: Rect,
) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let (done, total, _) = project_stats(state, &proj.id);
    let pct = (done * 100).checked_div(total).unwrap_or(0);
    let tint = proj
        .color
        .as_deref()
        .and_then(Color::from_hex)
        .map_or(p.accent, |c| p.badge_tint(c));
    let bar_col = if total > 0 && done == total {
        p.success
    } else {
        tint
    };

    let mut row = rect.inset(20.0, 6.0);
    // Clickable Dates pill on right
    let proj_tasks: Vec<&TaskRecord> = state
        .snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.is_trashed()
                && t.project_id.as_deref() == Some(proj.id.as_str())
        })
        .collect();
    let date_lbl = if let Some((s, e, _)) = project_date_span(proj, &proj_tasks) {
        if s == e {
            state.prefs.date_format.format_short_day_month(s)
        } else {
            format!(
                "{} – {}",
                state.prefs.date_format.format_short_day_month(s),
                state.prefs.date_format.format_short_day_month(e)
            )
        }
    } else if is_vi {
        "Đặt ngày".to_string()
    } else {
        "Set dates".to_string()
    };
    let dw = (ui.measure(&date_lbl, 12.5, FontWeight::SemiBold, true) + 48.0).clamp(96.0, 200.0);
    let date_r = row.cut_right(dw).center(dw, 26.0);
    pill_button(
        ui,
        widget_id(("proj-strip-dates", proj.id.as_str())),
        date_r,
        Some(icons::CALENDAR),
        &date_lbl,
        ButtonTone::Secondary,
        Action::OpenEditProjectModal(proj.id.clone()),
    );
    let _ = row.cut_right(12.0);

    let pct_s = format!("{pct}%");
    let stat_s = if is_vi {
        format!("{done}/{total} hoàn thành")
    } else {
        format!("{done}/{total} completed")
    };
    let stat_w = (ui.measure(&stat_s, 12.0, FontWeight::Regular, true) + 8.0).min(130.0);
    ui.out.draw.text(
        row.cut_right(stat_w),
        stat_s,
        TextStyle::new(12.0, FontWeight::Regular, p.muted)
            .align(TextAlign::Right)
            .tabular(),
    );
    let _ = row.cut_right(8.0);
    ui.out.draw.text(
        row.cut_left(38.0),
        pct_s,
        TextStyle::new(12.0, FontWeight::SemiBold, bar_col).tabular(),
    );
    let track = Rect::new(row.x + 6.0, row.cy() - 3.5, (row.w - 12.0).max(40.0), 7.0);
    ui.out.draw.fill_rect(track, 3.5, p.well);
    if total > 0 && done > 0 {
        let ratio = (count_f32(done) / count_f32(total)).clamp(0.0, 1.0);
        ui.out.draw.fill_rect(
            Rect::new(track.x, track.y, (track.w * ratio).max(6.0), 7.0),
            3.5,
            bar_col,
        );
    }
    ui.out.draw.line(
        Point::new(rect.x + 20.0, rect.bottom()),
        Point::new(rect.right() - 20.0, rect.bottom()),
        1.0,
        p.hairline,
    );
}

fn render_project_list_mode(ui: &mut Ui<'_, Action>, state: &AppState, pid: &str, area: Rect) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let ws = strings_for(state.prefs.locale);
    let show_done = state.prefs.task_view_prefs.show_completed;
    let view = project_all_root_tasks(&state.snapshot, show_done, today, now_ms, ws);
    let raw_rows: Vec<_> = view
        .active
        .into_iter()
        .chain(if show_done {
            view.completed
        } else {
            Vec::new()
        })
        .filter(|r| r.project_id.as_deref() == Some(pid))
        .collect();
    // Flat filtered/sorted list matching GPUI (NO extra section grouping inside List mode!)
    let rows = apply_task_view_filters_and_sort(
        raw_rows,
        state.live_task_search_query.as_str(),
        &state.prefs.task_view_prefs,
    );

    let scroll_vp = area.inset(20.0, 8.0);
    if rows.is_empty() {
        ui.out.draw.text(
            scroll_vp.inset(0.0, 48.0),
            copy.no_tasks_title,
            TextStyle::new(14.0, FontWeight::Regular, p.muted).align(TextAlign::Center),
        );
        return;
    }
    let max_w = scroll_vp.w.min(920.0);
    let est_h = count_f32(rows.len()) * 56.0 + 80.0;
    let scroll_y = ui.register_scroll(widget_id(("proj-list-scroll", pid)), scroll_vp, est_h);
    ui.push_clip(scroll_vp, 0.0);
    let mut y = scroll_vp.y - scroll_y;
    for r in &rows {
        y += render_fern_task_row(ui, state, r, scroll_vp.x, y, max_w);
    }
    ui.pop_clip();
}

/// Shared rich Kanban card used across both Project Kanban and Global Kanban (1:1 GPUI SSOT).
pub(crate) fn render_rich_kanban_card(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    task: &TaskRecord,
    origin_x: f32,
    origin_y: f32,
    width: f32,
    id_prefix: &str,
) -> f32 {
    let pal = ui.palette;
    let is_sel = state
        .detail_draft
        .as_ref()
        .is_some_and(|d| d.task_id == task.id);
    let sub_total = state
        .snapshot
        .tasks
        .iter()
        .filter(|s| s.parent_id.as_deref() == Some(task.id.as_str()) && !s.is_trashed())
        .count();
    let sub_done = state
        .snapshot
        .tasks
        .iter()
        .filter(|s| {
            s.parent_id.as_deref() == Some(task.id.as_str()) && !s.is_trashed() && s.completed
        })
        .count();
    let has_meta = task.scheduled_date.is_some()
        || task.due_date.is_some()
        || sub_total > 0
        || task.tags.as_deref().is_some_and(|ts| !ts.is_empty());
    let card_h = if has_meta { 78.0 } else { 52.0 };
    let card = Rect::new(origin_x, origin_y, width, card_h);
    let cid = widget_id((id_prefix, task.id.as_str()));
    draw_card_14(ui, card, ui.is_hovered(cid));
    if is_sel {
        ui.out.draw.stroke_rect(card, 14.0, 1.5, pal.accent);
    }

    let mut ci = card.inset(10.0, 8.0);
    let mut top = ci.cut_top(24.0);
    checkbox_square(
        ui,
        widget_id((id_prefix, "chk", task.id.as_str())),
        top.cut_left(22.0),
        task.completed,
        priority_ring_color(&pal, task.priority.unwrap_or(Priority::None)),
        Action::ToggleTaskComplete(task.id.clone()),
    );
    ui.out.draw.text(
        top.inset(4.0, 0.0),
        &task.title,
        TextStyle::new(
            13.0,
            FontWeight::Medium,
            if task.completed { pal.muted } else { pal.text },
        )
        .strike(task.completed),
    );
    if has_meta {
        render_kanban_card_meta(ui, state, task, ci.cut_bottom(22.0), sub_done, sub_total);
    }

    ui.add_spot(HitSpot {
        id: cid,
        rect: Rect::new(card.x + 30.0, card.y, (card.w - 30.0).max(10.0), card.h),
        action: Some(Action::SelectTask(task.id.clone())),
        alt_action: Some(Action::OpenTaskContextMenu(task.id.clone())),
        hover_action: None,
        cursor: CursorKind::Hand,
        tooltip: None,
        is_text_input: false,
        drag_source: Some(task.id.clone()),
        drop_target: None,
        layer: 0,
    });
    card_h + 8.0
}

fn render_kanban_card_meta(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    task: &TaskRecord,
    meta: Rect,
    sub_done: usize,
    sub_total: usize,
) {
    let pal = ui.palette;
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let mut mx = meta.x + 26.0;
    if let Some(ms) = task.scheduled_date.or(task.due_date) {
        let day = local_ms_to_naive_date(ms);
        let mut lbl = state.prefs.date_format.format_short_day_month(day);
        if task.has_time.unwrap_or(false) || has_explicit_time(ms) {
            let (hour, min) = local_hh_mm(ms);
            lbl = format!("{lbl} {hour:02}:{min:02}");
        }
        let overdue = !task.completed && is_task_overdue(task, today, now_ms);
        let dw = (ui.measure(&lbl, 11.0, FontWeight::Medium, true) + 6.0).min(100.0);
        ui.out.draw.text(
            Rect::new(mx, meta.y, dw, meta.h),
            lbl,
            TextStyle::new(
                11.0,
                FontWeight::Medium,
                if overdue { pal.danger } else { pal.muted },
            )
            .tabular(),
        );
        mx += dw + 6.0;
    }
    if sub_total > 0 {
        let sl = format!("{sub_done}/{sub_total}");
        let sw = ui.measure(&sl, 10.5, FontWeight::Medium, true) + 18.0;
        if mx + sw < meta.right() {
            ui.out.draw.icon(
                Rect::new(mx, meta.y, 12.0, meta.h),
                icons::LIST,
                10.5,
                pal.muted,
            );
            ui.out.draw.text(
                Rect::new(mx + 14.0, meta.y, sw - 14.0, meta.h),
                sl,
                TextStyle::new(10.5, FontWeight::Medium, pal.muted).tabular(),
            );
            mx += sw + 4.0;
        }
    }
    if let Some(tags) = task.tags.as_deref() {
        for tag in tags.iter().take(2) {
            let lbl = format!("#{}", tag.trim().trim_start_matches('#'));
            let tw = (ui.measure(&lbl, 10.0, FontWeight::Medium, false) + 12.0).min(72.0);
            if mx + tw > meta.right() {
                break;
            }
            let tr = Rect::new(mx, meta.y + 2.0, tw, 18.0);
            let col = pal.badge_tint(resolve_tag_color(state, tag));
            ui.out.draw.fill_rect(tr, 9.0, col.alpha(0.16));
            ui.out.draw.text(
                tr.inset(5.0, 0.0),
                lbl,
                TextStyle::new(10.0, FontWeight::Medium, col),
            );
            mx += tw + 4.0;
        }
    }
}

fn render_project_kanban_mode(ui: &mut Ui<'_, Action>, state: &AppState, pid: &str, area: Rect) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let sections = sections_for_project(&state.snapshot, pid);
    let valid_sec_ids: std::collections::HashSet<&str> =
        sections.iter().map(|s| s.id.as_str()).collect();
    let mut cols: Vec<(Option<String>, String)> =
        vec![(None, if is_vi { "Chung" } else { "General" }.to_string())];
    for s in &sections {
        cols.push((Some(s.id.clone()), s.name.clone()));
    }

    let board = area.inset(16.0, 10.0);
    let col_w = 276.0_f32;
    let gap = 12.0_f32;
    let total_w = (count_f32(cols.len() + 1)) * (col_w + gap);
    let scroll_x = ui.register_hscroll(widget_id(("proj-kb-hscroll", pid)), board, total_w);
    ui.push_clip(board, 0.0);

    let show_done = state.prefs.task_view_prefs.show_completed;
    let search_q = state.live_task_search_query.trim().to_lowercase();
    for (idx, (sec_id, sec_name)) in cols.iter().enumerate() {
        let col_r = Rect::new(
            board.x + count_f32(idx) * (col_w + gap) - scroll_x,
            board.y,
            col_w,
            board.h,
        );
        if col_r.right() < board.x - 16.0 || col_r.x > board.right() + 16.0 {
            continue;
        }
        let tasks: Vec<&TaskRecord> = state
            .snapshot
            .tasks
            .iter()
            .filter(|t| {
                t.parent_id.is_none()
                    && !t.is_trashed()
                    && !t.is_cancelled()
                    && (show_done || !t.completed)
                    && t.project_id.as_deref() == Some(pid)
                    && (search_q.is_empty() || t.title.to_lowercase().contains(&search_q))
                    && match sec_id {
                        Some(sid) => t.section_id.as_deref() == Some(sid.as_str()),
                        // Orphaned section_id falls back cleanly into General column!
                        None => t
                            .section_id
                            .as_deref()
                            .is_none_or(|sid| !valid_sec_ids.contains(sid)),
                    }
            })
            .collect();
        render_project_kanban_column(
            ui,
            state,
            pid,
            idx,
            sec_id.as_deref(),
            sec_name,
            &tasks,
            col_r,
        );
    }

    // Trailing "+ New Section" dashed card (1:1 GPUI — replaces permanent top bar!)
    let trail_x = board.x + count_f32(cols.len()) * (col_w + gap) - scroll_x;
    let trail_r = Rect::new(
        trail_x,
        board.y,
        col_w,
        if state.inline_new_section_open {
            96.0
        } else {
            44.0
        },
    );
    render_trailing_new_section_card(ui, state, pid, trail_r);
    ui.pop_clip();
    let _ = p;
}

fn render_project_kanban_column(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    pid: &str,
    idx: usize,
    sec_id: Option<&str>,
    sec_name: &str,
    tasks: &[&TaskRecord],
    col_r: Rect,
) {
    let pal = ui.palette;
    let drop_key = format!("section:{}", sec_id.unwrap_or("none"));
    let drag_over = ui.state.dragging_payload.is_some() && col_r.contains(ui.state.pointer);
    ui.out.draw.fill_rect(
        col_r,
        12.0,
        if drag_over { pal.accent_soft } else { pal.well },
    );
    ui.out.draw.stroke_rect(
        col_r,
        12.0,
        1.0,
        if drag_over { pal.accent } else { pal.hairline },
    );

    let mut inner = col_r.inset(10.0, 10.0);
    render_kanban_column_header(
        ui,
        state,
        idx,
        sec_id,
        sec_name,
        tasks.len(),
        inner.cut_top(28.0),
    );
    let _ = inner.cut_top(6.0);
    render_kanban_column_footer(ui, state, idx, sec_id, &mut inner);
    let _ = inner.cut_bottom(6.0);

    let scroll_id = widget_id(("proj-kb-col", pid, idx));
    let content_h = count_f32(tasks.len()) * 86.0 + 16.0;
    let scroll_y = ui.register_scroll(scroll_id, inner, content_h);
    ui.push_clip(inner, 6.0);
    let mut cy = inner.y - scroll_y;
    for task in tasks {
        cy += render_rich_kanban_card(ui, state, task, inner.x, cy, inner.w, "proj-kb");
    }
    ui.pop_clip();

    ui.add_spot(HitSpot {
        id: widget_id(("proj-kb-drop", pid, idx)),
        rect: col_r,
        action: None,
        alt_action: None,
        hover_action: None,
        cursor: CursorKind::Arrow,
        tooltip: None,
        is_text_input: false,
        drag_source: None,
        drop_target: Some(drop_key),
        layer: 0,
    });
}

fn render_kanban_column_header(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    idx: usize,
    sec_id: Option<&str>,
    sec_name: &str,
    task_count: usize,
    mut hdr: Rect,
) {
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let renaming = sec_id.is_some_and(|sid| {
        state
            .inline_section_rename
            .as_ref()
            .is_some_and(|(rid, _)| rid == sid)
    });
    if renaming && let Some((_, rbuf)) = &state.inline_section_rename {
        let cancel_r = hdr.cut_right(22.0);
        let ok_r = hdr.cut_right(24.0);
        let _ = hdr.cut_right(4.0);
        text_input_box(
            ui,
            widget_id(("input", InputTarget::InlineSectionRename)),
            hdr,
            rbuf,
            "",
            Action::FocusInput(InputTarget::InlineSectionRename),
        );
        icon_button(
            ui,
            widget_id(("sec-ren-ok", idx)),
            ok_r,
            icons::CHECK,
            11.0,
            true,
            copy.save,
            Action::CommitInlineSectionRename,
        );
        icon_button(
            ui,
            widget_id(("sec-ren-cancel", idx)),
            cancel_r,
            icons::CLOSE,
            10.0,
            false,
            copy.cancel,
            Action::CancelInlineSectionRename,
        );
    } else {
        if let Some(sid) = sec_id {
            icon_button(
                ui,
                widget_id(("sec-del", idx)),
                hdr.cut_right(24.0),
                icons::DELETE,
                11.5,
                false,
                copy.delete,
                Action::DeleteSection(sid.to_string()),
            );
            icon_button(
                ui,
                widget_id(("sec-edit", idx)),
                hdr.cut_right(24.0),
                icons::EDIT,
                11.5,
                false,
                if is_vi { "Đổi tên" } else { "Rename" },
                Action::StartInlineSectionRename(sid.to_string()),
            );
        }
        ui.out.draw.text(
            hdr,
            format!("{sec_name} · {task_count}"),
            TextStyle::new(13.0, FontWeight::SemiBold, pal.text).tabular(),
        );
    }
}

fn render_kanban_column_footer(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    idx: usize,
    sec_id: Option<&str>,
    inner: &mut Rect,
) {
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let adding_here = state
        .inline_section_add_task
        .as_ref()
        .is_some_and(|(s, _)| s.as_deref() == sec_id);
    let ftr = inner.cut_bottom(if adding_here { 64.0 } else { 32.0 });
    if adding_here && let Some((_, abuf)) = &state.inline_section_add_task {
        let mut f = ftr;
        text_input_box(
            ui,
            widget_id(("input", InputTarget::InlineSectionAddTask)),
            f.cut_top(30.0),
            abuf,
            if is_vi {
                "Tên công việc..."
            } else {
                "Task title..."
            },
            Action::FocusInput(InputTarget::InlineSectionAddTask),
        );
        let _ = f.cut_top(4.0);
        let mut brow = f;
        pill_button(
            ui,
            widget_id(("sec-addt-ok", idx)),
            brow.cut_left(68.0),
            None,
            copy.add_btn,
            ButtonTone::Primary,
            Action::CommitInlineSectionAddTask,
        );
        let _ = brow.cut_left(6.0);
        pill_button(
            ui,
            widget_id(("sec-addt-cancel", idx)),
            brow.cut_left(64.0),
            None,
            copy.cancel,
            ButtonTone::Ghost,
            Action::CancelInlineSectionAddTask,
        );
    } else {
        pill_button(
            ui,
            widget_id(("sec-addt-open", idx)),
            ftr,
            Some(icons::ADD),
            if is_vi { "Thêm việc" } else { "Add Task" },
            ButtonTone::Ghost,
            Action::StartInlineSectionAddTask(sec_id.map(str::to_string)),
        );
    }
}

fn render_trailing_new_section_card(ui: &mut Ui<'_, Action>, state: &AppState, pid: &str, r: Rect) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    ui.out.draw.fill_rect(r, 12.0, p.well);
    ui.out.draw.stroke_rect(r, 12.0, 1.0, p.hairline);
    if state.inline_new_section_open {
        let mut inner = r.inset(10.0, 10.0);
        text_input_box(
            ui,
            widget_id(("input", InputTarget::SectionName)),
            inner.cut_top(32.0),
            &state.section_name_buf,
            copy.new_section_placeholder,
            Action::FocusInput(InputTarget::SectionName),
        );
        let _ = inner.cut_top(8.0);
        let mut brow = inner.cut_top(30.0);
        pill_button(
            ui,
            widget_id(("sec-new-ok", pid)),
            brow.cut_left(84.0),
            Some(icons::ADD),
            copy.add_btn,
            ButtonTone::Primary,
            Action::CreateSectionSubmit(pid.to_string()),
        );
        let _ = brow.cut_left(6.0);
        pill_button(
            ui,
            widget_id("sec-new-cancel"),
            brow.cut_left(72.0),
            None,
            copy.cancel,
            ButtonTone::Ghost,
            Action::ToggleInlineNewSection,
        );
    } else {
        pill_button(
            ui,
            widget_id("sec-new-open"),
            r.inset(4.0, 4.0),
            Some(icons::ADD),
            if is_vi { "Nhóm mới" } else { "New Section" },
            ButtonTone::Ghost,
            Action::ToggleInlineNewSection,
        );
    }
}

/// Right-click / `⋯` Project Context Menu (`Edit | Archive/Unarchive | Delete`).
pub(crate) fn render_project_context_menu(ui: &mut Ui<'_, Action>, state: &AppState) {
    let Some((pid, anchor)) = &state.project_context_menu else {
        return;
    };
    let Some(proj) = state.snapshot.projects.iter().find(|pr| pr.id == *pid) else {
        return;
    };
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let is_arch = proj.status.as_deref() == Some("archived");

    ui.set_layer(2);
    ui.click_spot(
        widget_id("proj-ctx-scrim"),
        ui.viewport,
        Action::CloseOverlays,
        CursorKind::Arrow,
        None,
    );
    let pop = Rect::new(anchor.x, anchor.y, 196.0, 120.0).clamp_to(ui.viewport, 12.0);
    draw_popover_surface(ui, pop);
    let mut inner = pop.inset(8.0, 8.0);
    let items = [
        (
            icons::EDIT,
            if is_vi {
                "Chỉnh sửa dự án"
            } else {
                "Edit project"
            },
            false,
            Action::OpenEditProjectModal(pid.clone()),
        ),
        (
            icons::ARCHIVE,
            if is_arch {
                if is_vi {
                    "Bỏ lưu trữ"
                } else {
                    "Unarchive"
                }
            } else if is_vi {
                "Lưu trữ"
            } else {
                "Archive"
            },
            false,
            Action::ToggleArchiveProject(pid.clone()),
        ),
    ];
    for (idx, (ico, lbl, _, act)) in items.into_iter().enumerate() {
        let r = inner.cut_top(30.0);
        let id = widget_id(("pctx-item", idx));
        if ui.is_hovered(id) {
            ui.out.draw.fill_rect(r, 6.0, p.glow);
        }
        let mut ri = r.inset(8.0, 0.0);
        ui.out.draw.icon(ri.cut_left(18.0), ico, 13.0, p.dim);
        let _ = ri.cut_left(6.0);
        ui.out
            .draw
            .text(ri, lbl, TextStyle::new(12.5, FontWeight::Regular, p.text));
        ui.click_spot(id, r, act, CursorKind::Hand, None);
        let _ = inner.cut_top(2.0);
    }
    let _ = inner.cut_top(2.0);
    ui.out.draw.line(
        Point::new(inner.x + 4.0, inner.y),
        Point::new(inner.right() - 4.0, inner.y),
        1.0,
        p.hairline,
    );
    let _ = inner.cut_top(4.0);
    let del_r = inner.cut_top(30.0);
    let del_id = widget_id("pctx-del");
    if ui.is_hovered(del_id) {
        ui.out.draw.fill_rect(del_r, 6.0, p.danger.alpha(0.16));
    }
    let mut di = del_r.inset(8.0, 0.0);
    ui.out
        .draw
        .icon(di.cut_left(18.0), icons::DELETE, 13.0, p.danger);
    let _ = di.cut_left(6.0);
    ui.out.draw.text(
        di,
        copy.delete,
        TextStyle::new(12.5, FontWeight::Medium, p.danger),
    );
    ui.click_spot(
        del_id,
        del_r,
        Action::RequestDeleteProject(pid.clone()),
        CursorKind::Hand,
        None,
    );
    ui.set_layer(0);
}

/// Full `425px` Create/Edit Project Modal matching GPUI 1:1
/// (Name, 16-icon picker, 40-color picker + Default Color, Start/End Date Solar+Lunar pickers).
pub(crate) fn render_project_editor_modal(ui: &mut Ui<'_, Action>, state: &AppState) {
    let Some(ed) = &state.project_editor else {
        return;
    };
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;

    ui.set_layer(2);
    ui.out.draw.fill_rect(
        ui.viewport,
        0.0,
        Color::BLACK.alpha(if p.is_dark { 0.45 } else { 0.22 }),
    );
    ui.click_spot(
        widget_id("ped-scrim"),
        ui.viewport,
        Action::CloseOverlays,
        CursorKind::Arrow,
        None,
    );

    let extra_h: f32 = if ed.show_color_picker {
        112.0
    } else if ed.show_icon_picker {
        72.0
    } else if ed.picking_date.is_some() {
        236.0
    } else {
        0.0
    };
    let mh = (272.0_f32 + extra_h).min(ui.viewport.h - 40.0);
    let modal = ui.viewport.center(425.0, mh);
    draw_popover_surface(ui, modal);
    let mut inner = modal.inset(18.0, 16.0);

    let title = match (ed.editing_id.is_some(), is_vi) {
        (true, true) => "Chỉnh sửa dự án",
        (true, false) => "Edit Project",
        (false, true) => "Tạo dự án mới",
        (false, false) => "New Project",
    };
    ui.out.draw.text(
        inner.cut_top(26.0),
        title,
        TextStyle::new(15.5, FontWeight::SemiBold, p.text),
    );
    let _ = inner.cut_top(10.0);

    text_input_box(
        ui,
        widget_id(("input", InputTarget::ProjectEditorName)),
        inner.cut_top(36.0),
        &ed.name_buf,
        copy.project_name_placeholder,
        Action::FocusInput(InputTarget::ProjectEditorName),
    );
    let _ = inner.cut_top(12.0);

    // Icon + Color selector triggers
    render_project_editor_style_row(ui, ed, inner.cut_top(34.0), is_vi);
    let _ = inner.cut_top(8.0);
    if ed.show_icon_picker {
        render_icons_16_grid(
            ui,
            inner.cut_top(64.0),
            ed.icon.as_deref(),
            "ped-i16",
            Action::ProjectEditorSetIcon,
        );
        let _ = inner.cut_top(8.0);
    } else if ed.show_color_picker {
        render_palette_40_grid(
            ui,
            inner.cut_top(98.0),
            ed.color.as_deref(),
            "ped-c40",
            Action::ProjectEditorSetColor,
        );
        let _ = inner.cut_top(8.0);
    }

    // Start Date & End Date pickers with individual × clears
    render_project_editor_dates_row(ui, state, ed, inner.cut_top(34.0), is_vi);
    if ed.picking_date.is_some() {
        let _ = inner.cut_top(8.0);
        render_project_editor_mini_cal(ui, ed, inner.cut_top(224.0), is_vi);
    }

    let mut ftr = inner.cut_bottom(34.0);
    let ok_r = ftr.cut_right(96.0);
    let _ = ftr.cut_right(8.0);
    let cancel_r = ftr.cut_right(82.0);
    pill_button(
        ui,
        widget_id("ped-cancel"),
        cancel_r,
        None,
        copy.cancel,
        ButtonTone::Secondary,
        Action::CloseOverlays,
    );
    pill_button(
        ui,
        widget_id("ped-save"),
        ok_r,
        None,
        if ed.editing_id.is_some() {
            copy.save
        } else {
            copy.add_btn
        },
        ButtonTone::Primary,
        Action::ProjectEditorSubmit,
    );
    ui.set_layer(0);
}

fn render_project_editor_style_row(
    ui: &mut Ui<'_, Action>,
    ed: &ProjectEditorState,
    mut row: Rect,
    is_vi: bool,
) {
    let p = ui.palette;
    let half = (row.w - 8.0) * 0.5;
    let ico_r = row.cut_left(half);
    let _ = row.cut_left(8.0);
    let col_r = row;
    pill_button(
        ui,
        widget_id("ped-ico-tog"),
        ico_r,
        Some(icons::project_icon_glyph(ed.icon.as_deref())),
        if is_vi { "Biểu tượng" } else { "Icon" },
        if ed.show_icon_picker {
            ButtonTone::Primary
        } else {
            ButtonTone::Secondary
        },
        Action::ProjectEditorToggleIconPicker,
    );
    let swatch = ed
        .color
        .as_deref()
        .and_then(Color::from_hex)
        .unwrap_or(p.accent);
    let cid = widget_id("ped-col-tog");
    ui.out.draw.fill_rect(
        col_r,
        8.0,
        if ed.show_color_picker {
            p.accent_soft
        } else if ui.is_hovered(cid) {
            p.card_hover
        } else {
            p.card
        },
    );
    ui.out.draw.stroke_rect(col_r, 8.0, 1.0, p.hairline);
    let mut ci = col_r.inset(10.0, 0.0);
    ui.out.draw.circle(
        Point::new(ci.cut_left(16.0).cx(), col_r.cy()),
        6.5,
        Some(swatch),
        None,
    );
    let _ = ci.cut_left(6.0);
    ui.out.draw.text(
        ci,
        if is_vi { "Màu sắc" } else { "Color" },
        TextStyle::new(12.5, FontWeight::Medium, p.text),
    );
    ui.click_spot(
        cid,
        col_r,
        Action::ProjectEditorToggleColorPicker,
        CursorKind::Hand,
        None,
    );
}

fn render_project_editor_dates_row(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    ed: &ProjectEditorState,
    mut row: Rect,
    is_vi: bool,
) {
    let half = (row.w - 8.0) * 0.5;
    let start_slot = row.cut_left(half);
    let _ = row.cut_left(8.0);
    let end_slot = row;
    for (slot, is_start, val, ph) in [
        (
            start_slot,
            true,
            ed.start_date,
            if is_vi { "Bắt đầu" } else { "Start date" },
        ),
        (
            end_slot,
            false,
            ed.end_date,
            if is_vi { "Kết thúc" } else { "End date" },
        ),
    ] {
        let mut sr = slot;
        if val.is_some() {
            icon_button(
                ui,
                widget_id(("ped-dclr", is_start)),
                sr.cut_right(26.0),
                icons::CLOSE,
                10.0,
                false,
                "Clear",
                Action::ProjectEditorClearDate(is_start),
            );
            let _ = sr.cut_right(4.0);
        }
        let lbl = val.map_or_else(
            || ph.to_string(),
            |d| state.prefs.date_format.format_short_day_month(d),
        );
        pill_button(
            ui,
            widget_id(("ped-dpick", is_start)),
            sr,
            Some(icons::CALENDAR),
            &lbl,
            if ed.picking_date == Some(is_start) {
                ButtonTone::Primary
            } else {
                ButtonTone::Secondary
            },
            Action::ProjectEditorPickDate(Some(is_start)),
        );
    }
}

fn render_project_editor_mini_cal(
    ui: &mut Ui<'_, Action>,
    ed: &ProjectEditorState,
    mut rect: Rect,
    is_vi: bool,
) {
    let p = ui.palette;
    let today = Local::now().date_naive();
    let mut nav = rect.cut_top(26.0);
    icon_button(
        ui,
        widget_id("ped-cal-prev"),
        nav.cut_left(24.0),
        icons::CHEVRON_LEFT,
        10.5,
        false,
        "<",
        Action::ProjectEditorCalShift(-1),
    );
    icon_button(
        ui,
        widget_id("ped-cal-next"),
        nav.cut_right(24.0),
        icons::CHEVRON_RIGHT,
        10.5,
        false,
        ">",
        Action::ProjectEditorCalShift(1),
    );
    let m_lbl = if is_vi {
        format!("Tháng {} {}", ed.cal_month.month(), ed.cal_month.year())
    } else {
        ed.cal_month.format("%B %Y").to_string()
    };
    ui.out.draw.text(
        nav,
        m_lbl,
        TextStyle::new(12.5, FontWeight::SemiBold, p.text).align(TextAlign::Center),
    );
    let _ = rect.cut_top(4.0);
    let first =
        NaiveDate::from_ymd_opt(ed.cal_month.year(), ed.cal_month.month(), 1).unwrap_or(today);
    let lead = u64::from(first.weekday().num_days_from_sunday());
    let grid_start = first.checked_sub_days(Days::new(lead)).unwrap_or(first);
    let cw = rect.w / 7.0;
    let ch = (rect.h / 6.0).floor().max(26.0);
    let active_d = match ed.picking_date {
        Some(true) => ed.start_date,
        Some(false) => ed.end_date,
        None => None,
    };
    for idx in 0..42_u64 {
        let day = grid_start + Days::new(idx);
        let col = usize::try_from(idx % 7).unwrap_or(0);
        let row = usize::try_from(idx / 7).unwrap_or(0);
        let cr = Rect::new(
            rect.x + count_f32(col) * cw + 1.0,
            rect.y + count_f32(row) * ch + 1.0,
            cw - 2.0,
            ch - 2.0,
        );
        let sel = active_d == Some(day);
        let in_m = day.month() == ed.cal_month.month();
        let id = widget_id(("ped-cd", idx));
        if sel {
            ui.out.draw.fill_rect(cr, 6.0, p.accent);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(cr, 6.0, p.glow);
        }
        let lun = solar_to_lunar(day);
        let mut ci = cr;
        ui.out.draw.text(
            ci.cut_top(ci.h * 0.56),
            format!("{}", day.day()),
            TextStyle::new(
                11.0,
                FontWeight::Medium,
                if sel {
                    p.on_accent
                } else if in_m {
                    p.text
                } else {
                    p.muted.alpha(0.45)
                },
            )
            .align(TextAlign::Center)
            .tabular(),
        );
        ui.out.draw.text(
            ci,
            if lun.day == 1 {
                format!("1/{}", lun.month)
            } else {
                format!("{}", lun.day)
            },
            TextStyle::new(
                8.5,
                FontWeight::Regular,
                if sel {
                    p.on_accent.alpha(0.85)
                } else {
                    p.muted
                },
            )
            .align(TextAlign::Center)
            .tabular(),
        );
        ui.click_spot(
            id,
            cr,
            Action::ProjectEditorSelectDate(day),
            CursorKind::Hand,
            None,
        );
    }
}
