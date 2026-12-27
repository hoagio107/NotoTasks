//! Eisenhower Matrix (2x2 quadrants with I/II/III/IV badges + Project sub-grouping)
//! and Full-Bleed Calendar Gantt (`Day` 14d / `Week` 28d, Monday-aligned, 58px 2-tier header,
//! collapsible Project rows + Span Summary Bars, Unscheduled pills & Off-Window Jump Pills).

use crate::actions::Action;
use crate::copy::copy_for;
use crate::modal_state::{CalendarHoverState, GanttScale};
use crate::state::AppState;
use crate::views::projects::project_stats;
use crate::views::sidebar_calendar::month_short_label;
use crate::views::tasks_list::{priority_ring_color, resolve_tag_color};
use crate::views::{count_f32, i64_f32, u64_f32};
use chrono::{Datelike, Days, Local, NaiveDate, Weekday};
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, HitSpot, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, checkbox_square, draw_card_14, pill_button, progress_bar_4px,
};
use notoplus_domain::filters::{active_projects, is_task_overdue};
use notoplus_domain::lunar::solar_to_lunar;
use notoplus_domain::models::{LocaleMode, Priority, ProjectRecord, TaskRecord};
use notoplus_domain::recurrence::{has_explicit_time, local_hh_mm, local_ms_to_naive_date};
use notoplus_domain::tasks_ops::{
    MatrixQuadrant, classify_matrix_quadrant, project_date_span, task_date_span,
};

// ============================================================================
// 1. Eisenhower Matrix (1:1 GPUI: I/II/III/IV badges, Project sub-groups, no right-click)
// ============================================================================

pub(crate) fn render_matrix_grid(ui: &mut Ui<'_, Action>, state: &AppState, rect: Rect) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let today = Local::now().date_naive();
    let grid = rect.inset(16.0, 10.0);
    let gap = 12.0;
    let cw = (grid.w - gap) * 0.5;
    let ch = (grid.h - gap) * 0.5;

    let quads: [(MatrixQuadrant, &str, &str, &str, Color, u8, u8); 4] = [
        (
            MatrixQuadrant::UrgentImportant,
            "Q1",
            "I",
            copy.matrix_q1,
            p.urgent,
            0,
            0,
        ),
        (
            MatrixQuadrant::NotUrgentImportant,
            "Q2",
            "II",
            copy.matrix_q2,
            p.accent,
            1,
            0,
        ),
        (
            MatrixQuadrant::UrgentNotImportant,
            "Q3",
            "III",
            copy.matrix_q3,
            p.warning,
            0,
            1,
        ),
        (
            MatrixQuadrant::NotUrgentNotImportant,
            "Q4",
            "IV",
            copy.matrix_q4,
            p.muted,
            1,
            1,
        ),
    ];

    for (q, code, roman, label, accent, cx_i, cy_i) in quads {
        let cell = Rect::new(
            grid.x + f32::from(cx_i) * (cw + gap),
            grid.y + f32::from(cy_i) * (ch + gap),
            cw,
            ch,
        );
        render_matrix_quadrant(ui, state, q, code, roman, label, accent, today, cell);
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Quadrant cell needs quadrant enum, code, roman badge, label, accent color, today, and rect"
)]
fn render_matrix_quadrant(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    q: MatrixQuadrant,
    code: &str,
    roman: &str,
    label: &str,
    accent: Color,
    today: NaiveDate,
    cell: Rect,
) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let show_done = state.prefs.task_view_prefs.show_completed;
    let drag_over = ui.state.dragging_payload.is_some() && cell.contains(ui.state.pointer);
    draw_card_14(ui, cell, drag_over);
    if drag_over {
        ui.out.draw.stroke_rect(cell, 14.0, 1.5, accent);
    }

    let tasks: Vec<&TaskRecord> = state
        .snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && (show_done || !t.completed)
                && !t.is_cancelled()
                && !t.is_trashed()
                && classify_matrix_quadrant(t, today) == q
        })
        .collect();

    let mut inner = cell.inset(12.0, 10.0);
    let mut hdr = inner.cut_top(26.0);
    // 20x20 circular Roman badge (`I`, `II`, `III`, `IV`)
    let badge = hdr.cut_left(22.0).center(20.0, 20.0);
    ui.out.draw.circle(
        Point::new(badge.cx(), badge.cy()),
        10.0,
        Some(accent.alpha(0.20)),
        None,
    );
    ui.out.draw.text(
        badge,
        roman,
        TextStyle::new(10.5, FontWeight::Bold, accent).align(TextAlign::Center),
    );
    let _ = hdr.cut_left(6.0);
    ui.out.draw.text(
        hdr,
        format!("{label} ({})", tasks.len()),
        TextStyle::new(13.0, FontWeight::SemiBold, accent).tabular(),
    );
    let _ = inner.cut_top(6.0);

    if tasks.is_empty() {
        ui.out.draw.text(
            inner.inset(8.0, 24.0),
            if is_vi {
                "Không có công việc nào trong góc này."
            } else {
                "No tasks in this quadrant."
            },
            TextStyle::new(12.0, FontWeight::Regular, p.muted).align(TextAlign::Center),
        );
    } else {
        render_matrix_grouped_cards(ui, state, code, &tasks, inner, today, copy.nav_inbox);
    }

    ui.add_spot(HitSpot {
        id: widget_id(("mat-drop", code)),
        rect: cell,
        action: None,
        alt_action: None,
        hover_action: None,
        cursor: CursorKind::Arrow,
        tooltip: None,
        is_text_input: false,
        drag_source: None,
        drop_target: Some(format!("matrix:{code}")),
        layer: 0,
    });
}

fn render_matrix_grouped_cards(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    code: &str,
    tasks: &[&TaskRecord],
    inner: Rect,
    today: NaiveDate,
    inbox_lbl: &str,
) {
    let p = ui.palette;
    let now_ms = Local::now().timestamp_millis();
    // Group by Project (active projects in order, then Inbox)
    let mut groups: Vec<(String, Color, &'static str, Vec<&TaskRecord>)> = Vec::new();
    for pr in active_projects(&state.snapshot) {
        let matched: Vec<&TaskRecord> = tasks
            .iter()
            .copied()
            .filter(|t| t.project_id.as_deref() == Some(pr.id.as_str()))
            .collect();
        if !matched.is_empty() {
            let col = pr
                .color
                .as_deref()
                .and_then(Color::from_hex)
                .map_or(p.accent, |c| p.badge_tint(c));
            groups.push((
                pr.name,
                col,
                icons::project_icon_glyph(pr.icon.as_deref()),
                matched,
            ));
        }
    }
    let inbox_tasks: Vec<&TaskRecord> = tasks
        .iter()
        .copied()
        .filter(|t| {
            t.project_id.is_none()
                || !state.snapshot.projects.iter().any(|pr| {
                    Some(pr.id.as_str()) == t.project_id.as_deref()
                        && pr.status.as_deref() != Some("archived")
                })
        })
        .collect();
    if !inbox_tasks.is_empty() {
        groups.push((inbox_lbl.to_string(), p.muted, icons::INBOX, inbox_tasks));
    }

    let est_h = count_f32(groups.len()) * 24.0 + count_f32(tasks.len()) * 58.0 + 16.0;
    let sy = ui.register_scroll(widget_id(("matrix-q", code)), inner, est_h);
    ui.push_clip(inner, 6.0);
    let mut ty = inner.y - sy;

    for (gname, gcol, gico, gtasks) in groups {
        let mut gh = Rect::new(inner.x, ty, inner.w, 20.0);
        ui.out.draw.icon(gh.cut_left(14.0), gico, 11.0, gcol);
        let _ = gh.cut_left(5.0);
        ui.out
            .draw
            .text(gh, &gname, TextStyle::new(11.0, FontWeight::SemiBold, gcol));
        ty += 22.0;

        for task in gtasks {
            render_matrix_task_card(
                ui,
                state,
                task,
                Rect::new(inner.x, ty, inner.w, 50.0),
                today,
                now_ms,
            );
            ty += 56.0;
        }
        ty += 4.0;
    }
    ui.pop_clip();
}

fn render_matrix_task_card(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    task: &TaskRecord,
    card: Rect,
    today: NaiveDate,
    now_ms: i64,
) {
    let pal = ui.palette;
    let is_sel = state
        .detail_draft
        .as_ref()
        .is_some_and(|d| d.task_id == task.id);
    let rid = widget_id(("mat-task", task.id.as_str()));
    ui.out.draw.fill_rect(
        card,
        9.0,
        if ui.is_hovered(rid) {
            pal.card_hover
        } else {
            pal.card
        },
    );
    ui.out.draw.stroke_rect(
        card,
        9.0,
        if is_sel { 1.5 } else { 1.0 },
        if is_sel { pal.accent } else { pal.hairline },
    );
    let mut ci = card.inset(8.0, 5.0);
    let mut top = ci.cut_top(22.0);
    checkbox_square(
        ui,
        widget_id(("mat-chk", task.id.as_str())),
        top.cut_left(22.0),
        task.completed,
        priority_ring_color(&pal, task.priority.unwrap_or(Priority::None)),
        Action::ToggleTaskComplete(task.id.clone()),
    );
    ui.out.draw.text(
        top.inset(4.0, 0.0),
        &task.title,
        TextStyle::new(
            12.5,
            FontWeight::Medium,
            if task.completed { pal.muted } else { pal.text },
        )
        .strike(task.completed),
    );
    let meta = ci.cut_bottom(16.0);
    let mut mx = meta.x + 26.0;
    if let Some(ms) = task.scheduled_date.or(task.due_date) {
        let day = local_ms_to_naive_date(ms);
        let mut dl = state.prefs.date_format.format_short_day_month(day);
        if task.has_time.unwrap_or(false) || has_explicit_time(ms) {
            let (hour, min) = local_hh_mm(ms);
            dl = format!("{dl} {hour:02}:{min:02}");
        }
        let overdue = !task.completed && is_task_overdue(task, today, now_ms);
        let dw = (ui.measure(&dl, 10.5, FontWeight::Medium, true) + 6.0).min(100.0);
        ui.out.draw.text(
            Rect::new(mx, meta.y, dw, meta.h),
            dl,
            TextStyle::new(
                10.5,
                FontWeight::Medium,
                if overdue { pal.danger } else { pal.muted },
            )
            .tabular(),
        );
        mx += dw + 6.0;
    }
    if let Some(first_tag) = task.tags.as_deref().and_then(|ts| ts.first()) {
        let lbl = format!("#{}", first_tag.trim().trim_start_matches('#'));
        let tw = (ui.measure(&lbl, 9.5, FontWeight::Medium, false) + 10.0).min(78.0);
        if mx + tw <= meta.right() {
            let tr = Rect::new(mx, meta.y, tw, 15.0);
            let tc = pal.badge_tint(resolve_tag_color(state, first_tag));
            ui.out.draw.fill_rect(tr, 7.5, tc.alpha(0.16));
            ui.out.draw.text(
                tr.inset(4.0, 0.0),
                lbl,
                TextStyle::new(9.5, FontWeight::Medium, tc),
            );
        }
    }
    // NO right-click context menu on Matrix rows (1:1 GPUI!)
    ui.add_spot(HitSpot {
        id: rid,
        rect: Rect::new(card.x + 28.0, card.y, (card.w - 28.0).max(10.0), card.h),
        action: Some(Action::SelectTask(task.id.clone())),
        alt_action: None,
        hover_action: None,
        cursor: CursorKind::Hand,
        tooltip: None,
        is_text_input: false,
        drag_source: Some(task.id.clone()),
        drop_target: None,
        layer: 0,
    });
}

// ============================================================================
// 2. Full-Bleed Calendar Gantt (Day 14d / Week 28d, Monday-aligned, 58px 2-tier header)
// ============================================================================

struct GanttGroup<'a> {
    key: String,
    project: Option<&'a ProjectRecord>,
    title: String,
    accent: Color,
    icon: &'static str,
    tasks: Vec<&'a TaskRecord>,
}

pub(crate) fn render_gantt_grid(ui: &mut Ui<'_, Action>, state: &AppState, rect: Rect) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let today = Local::now().date_naive();
    let num_days: u64 = match state.gantt_scale {
        GanttScale::Day => 14,
        GanttScale::Week => 28,
    };
    let start = state.gantt_start_date;
    let end = start + Days::new(num_days - 1);
    let show_done = state.prefs.task_view_prefs.show_completed;
    let show_lunar = state.prefs.task_view_prefs.show_lunar_calendar;

    let mut area = rect;
    let tree_w = 268.0_f32.min(area.w * 0.34);
    let hdr_r = area.cut_top(58.0);
    let timeline_x = hdr_r.x + tree_w;
    let timeline_w = (hdr_r.w - tree_w).max(160.0);
    let col_w = timeline_w / u64_f32(num_days);

    // 58px 2-tier sticky header (full-bleed — NO outer draw_card_14!)
    render_gantt_header(
        ui, state, hdr_r, tree_w, start, num_days, col_w, today, show_lunar,
    );

    // Build collapsible Project groups + Inbox group
    let roots: Vec<&TaskRecord> = state
        .snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.is_trashed()
                && !t.is_cancelled()
                && (show_done || !t.completed)
        })
        .collect();
    let groups = build_gantt_groups(state, &roots, copy.nav_inbox);

    if groups.is_empty() {
        ui.out.draw.text(
            area.inset(24.0, 48.0),
            copy.gantt_empty,
            TextStyle::new(13.5, FontWeight::Regular, p.muted).align(TextAlign::Center),
        );
        return;
    }

    // Full-height weekend shading + subtle day gridlines + 1.5px Today line
    render_gantt_backdrop_lines(ui, area, timeline_x, start, num_days, col_w, today);

    // Scrollable tree + timeline rows
    let mut total_h = 20.0_f32;
    for g in &groups {
        total_h += 44.0;
        if !state.gantt_collapsed_projects.contains(&g.key) {
            total_h += count_f32(g.tasks.len()) * 58.0;
        }
    }
    let sy = ui.register_scroll(widget_id("cal-gantt-scroll"), area, total_h);
    ui.push_clip(area, 0.0);
    let mut y = area.y - sy;

    for g in &groups {
        let collapsed = state.gantt_collapsed_projects.contains(&g.key);
        let row_r = Rect::new(area.x, y, area.w, 44.0);
        render_gantt_project_row(
            ui, state, g, collapsed, row_r, tree_w, timeline_x, start, end, col_w, is_vi,
        );
        y += 44.0;

        if !collapsed {
            for t in &g.tasks {
                let tr = Rect::new(area.x, y, area.w, 58.0);
                render_gantt_task_row(
                    ui, state, t, g.accent, tr, tree_w, timeline_x, start, end, col_w, is_vi,
                );
                y += 58.0;
            }
        }
    }
    ui.pop_clip();
}

#[expect(
    clippy::too_many_arguments,
    reason = "2-tier Gantt header needs state, rect, tree width, start date, span days, col width, today, lunar flag"
)]
fn render_gantt_header(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    hdr_r: Rect,
    tree_w: f32,
    start: NaiveDate,
    num_days: u64,
    col_w: f32,
    today: NaiveDate,
    show_lunar: bool,
) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    ui.out.draw.fill_rect(hdr_r, 0.0, p.well);
    ui.out.draw.line(
        Point::new(hdr_r.x, hdr_r.bottom()),
        Point::new(hdr_r.right(), hdr_r.bottom()),
        1.0,
        p.hairline,
    );
    ui.out.draw.line(
        Point::new(hdr_r.x + tree_w, hdr_r.y),
        Point::new(hdr_r.x + tree_w, hdr_r.bottom()),
        1.0,
        p.hairline,
    );

    // Left 268px tree header + `+ New Project`
    let mut left = Rect::new(hdr_r.x, hdr_r.y, tree_w, hdr_r.h).inset(12.0, 10.0);
    pill_button(
        ui,
        widget_id("gantt-new-proj"),
        left.cut_right(94.0).center(94.0, 26.0),
        Some(icons::ADD),
        if is_vi { "Dự án" } else { "Project" },
        ButtonTone::Secondary,
        Action::OpenNewProjectModal,
    );
    ui.out.draw.text(
        left,
        if is_vi {
            "Dự án & Công việc"
        } else {
            "Projects & Tasks"
        },
        TextStyle::new(12.5, FontWeight::SemiBold, p.dim),
    );

    // Tier 1: Month/Year strip (22px)
    let tier1_y = hdr_r.y;
    let tier2_y = hdr_r.y + 22.0;
    let tier2_h = hdr_r.h - 22.0;
    let tx = hdr_r.x + tree_w;
    ui.out.draw.line(
        Point::new(tx, tier2_y),
        Point::new(hdr_r.right(), tier2_y),
        1.0,
        p.hairline,
    );

    let mut d = 0_u64;
    while d < num_days {
        let day = start + Days::new(d);
        let m = day.month();
        let y = day.year();
        let run_start = d;
        while d < num_days && (start + Days::new(d)).month() == m {
            d += 1;
        }
        let span_r = Rect::new(
            tx + u64_f32(run_start) * col_w,
            tier1_y,
            u64_f32(d - run_start) * col_w,
            22.0,
        );
        ui.out.draw.text(
            span_r.inset(6.0, 0.0),
            format!("{} {y}", month_short_label(m, state.prefs.locale)),
            TextStyle::new(11.0, FontWeight::SemiBold, p.dim).tabular(),
        );
    }

    render_gantt_header_days(
        ui,
        Rect::new(tx, tier2_y, hdr_r.right() - tx, tier2_h),
        start,
        num_days,
        col_w,
        today,
        show_lunar,
        is_vi,
    );
}

fn render_gantt_header_days(
    ui: &mut Ui<'_, Action>,
    tier2: Rect,
    start: NaiveDate,
    num_days: u64,
    col_w: f32,
    today: NaiveDate,
    show_lunar: bool,
    is_vi: bool,
) {
    let pal = ui.palette;
    for i in 0..num_days {
        let day = start + Days::new(i);
        let cell = Rect::new(tier2.x + u64_f32(i) * col_w, tier2.y, col_w, tier2.h);
        let is_today = day == today;
        let is_wknd = matches!(day.weekday(), Weekday::Sat | Weekday::Sun);
        if is_today {
            ui.out.draw.fill_rect(cell, 0.0, pal.accent.alpha(0.16));
        } else if is_wknd {
            ui.out.draw.fill_rect(cell, 0.0, pal.text.alpha(0.035));
        }
        let mut ci = cell;
        let num_fg = if is_today {
            pal.accent
        } else if is_wknd {
            pal.muted
        } else {
            pal.text
        };
        if num_days <= 14 {
            let wd = match (day.weekday(), is_vi) {
                (Weekday::Mon, true) => "T2",
                (Weekday::Tue, true) => "T3",
                (Weekday::Wed, true) => "T4",
                (Weekday::Thu, true) => "T5",
                (Weekday::Fri, true) => "T6",
                (Weekday::Sat, true) => "T7",
                (Weekday::Sun, true) => "CN",
                (Weekday::Mon, false) => "Mo",
                (Weekday::Tue, false) => "Tu",
                (Weekday::Wed, false) => "We",
                (Weekday::Thu, false) => "Th",
                (Weekday::Fri, false) => "Fr",
                (Weekday::Sat, false) => "Sa",
                (Weekday::Sun, false) => "Su",
            };
            ui.out.draw.text(
                ci.cut_top(16.0),
                format!("{wd} {}", day.day()),
                TextStyle::new(
                    10.5,
                    if is_today {
                        FontWeight::Bold
                    } else {
                        FontWeight::Medium
                    },
                    num_fg,
                )
                .align(TextAlign::Center)
                .tabular(),
            );
            if show_lunar {
                let lun = solar_to_lunar(day);
                let ltxt = if lun.day == 1 {
                    format!("1/{}", lun.month)
                } else {
                    format!("{}", lun.day)
                };
                ui.out.draw.text(
                    ci,
                    ltxt,
                    TextStyle::new(9.0, FontWeight::Regular, pal.muted)
                        .align(TextAlign::Center)
                        .tabular(),
                );
            }
        } else {
            ui.out.draw.text(
                ci,
                format!("{}", day.day()),
                TextStyle::new(
                    10.0,
                    if is_today {
                        FontWeight::Bold
                    } else {
                        FontWeight::Regular
                    },
                    num_fg,
                )
                .align(TextAlign::Center)
                .tabular(),
            );
        }
    }
}

fn render_gantt_backdrop_lines(
    ui: &mut Ui<'_, Action>,
    area: Rect,
    timeline_x: f32,
    start: NaiveDate,
    num_days: u64,
    col_w: f32,
    today: NaiveDate,
) {
    let p = ui.palette;
    ui.out.draw.line(
        Point::new(timeline_x, area.y),
        Point::new(timeline_x, area.bottom()),
        1.0,
        p.hairline,
    );
    for i in 0..num_days {
        let day = start + Days::new(i);
        let x = timeline_x + u64_f32(i) * col_w;
        if matches!(day.weekday(), Weekday::Sat | Weekday::Sun) {
            ui.out.draw.fill_rect(
                Rect::new(x, area.y, col_w, area.h),
                0.0,
                p.text.alpha(0.028),
            );
        }
        ui.out.draw.line(
            Point::new(x, area.y),
            Point::new(x, area.bottom()),
            1.0,
            p.hairline,
        );
        if day == today {
            ui.out.draw.line(
                Point::new(x + col_w * 0.5, area.y),
                Point::new(x + col_w * 0.5, area.bottom()),
                1.5,
                p.accent,
            );
        }
    }
}

fn build_gantt_groups<'a>(
    state: &'a AppState,
    roots: &[&'a TaskRecord],
    inbox_lbl: &str,
) -> Vec<GanttGroup<'a>> {
    let p = state.palette();
    let mut groups = Vec::new();
    let active: Vec<&ProjectRecord> = state
        .snapshot
        .projects
        .iter()
        .filter(|pr| pr.status.as_deref() != Some("archived"))
        .collect();
    for pr in active {
        let tasks: Vec<&TaskRecord> = roots
            .iter()
            .copied()
            .filter(|t| t.project_id.as_deref() == Some(pr.id.as_str()))
            .collect();
        let col = pr
            .color
            .as_deref()
            .and_then(Color::from_hex)
            .map_or(p.accent, |c| p.badge_tint(c));
        groups.push(GanttGroup {
            key: format!("proj:{}", pr.id),
            project: Some(pr),
            title: pr.name.clone(),
            accent: col,
            icon: icons::project_icon_glyph(pr.icon.as_deref()),
            tasks,
        });
    }
    let inbox: Vec<&TaskRecord> = roots
        .iter()
        .copied()
        .filter(|t| t.project_id.is_none())
        .collect();
    if !inbox.is_empty() {
        groups.push(GanttGroup {
            key: "inbox".to_string(),
            project: None,
            title: inbox_lbl.to_string(),
            accent: p.muted,
            icon: icons::INBOX,
            tasks: inbox,
        });
    }
    groups
}

#[expect(
    clippy::too_many_arguments,
    reason = "Project summary row renders tree toggle, mini progress bar, and timeline span summary bar"
)]
fn render_gantt_project_row(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    g: &GanttGroup<'_>,
    collapsed: bool,
    row_r: Rect,
    tree_w: f32,
    timeline_x: f32,
    start: NaiveDate,
    end: NaiveDate,
    col_w: f32,
    is_vi: bool,
) {
    let p = ui.palette;
    ui.out.draw.fill_rect(row_r, 0.0, p.well);
    ui.out.draw.line(
        Point::new(row_r.x, row_r.bottom()),
        Point::new(row_r.right(), row_r.bottom()),
        1.0,
        p.hairline,
    );

    let mut left = Rect::new(row_r.x, row_r.y, tree_w, row_r.h).inset(10.0, 6.0);
    let chev = left.cut_left(18.0);
    ui.out.draw.icon(
        chev,
        if collapsed {
            icons::CHEVRON_RIGHT
        } else {
            icons::CHEVRON_DOWN
        },
        10.0,
        p.muted,
    );
    ui.out
        .draw
        .icon(left.cut_left(18.0), g.icon, 13.0, g.accent);
    let _ = left.cut_left(6.0);
    if let Some(pr) = g.project {
        let (done, total, _) = project_stats(state, &pr.id);
        let mut col_stack = left;
        ui.out.draw.text(
            col_stack.cut_top(18.0),
            format!("{} ({})", g.title, g.tasks.len()),
            TextStyle::new(12.5, FontWeight::SemiBold, p.text).tabular(),
        );
        if total > 0 {
            progress_bar_4px(ui, col_stack, done, total, g.accent);
        }
    } else {
        ui.out.draw.text(
            left,
            format!("{} ({})", g.title, g.tasks.len()),
            TextStyle::new(12.5, FontWeight::SemiBold, p.text).tabular(),
        );
    }
    ui.click_spot(
        widget_id(("gantt-grp-tog", g.key.as_str())),
        Rect::new(row_r.x, row_r.y, tree_w, row_r.h),
        Action::ToggleGanttProjectCollapsed(g.key.clone()),
        CursorKind::Hand,
        None,
    );

    // Clickable Project Span Summary Bar on timeline
    if let Some(pr) = g.project
        && let Some((ps, pe, _)) = project_date_span(pr, &g.tasks)
        && pe >= start
        && ps <= end
    {
        let s_off = (ps.max(start) - start).num_days();
        let e_off = (pe.min(end) - start).num_days();
        let bx = timeline_x + i64_f32(s_off) * col_w + 3.0;
        let bw = (i64_f32(e_off - s_off + 1) * col_w - 6.0).max(24.0);
        let bar = Rect::new(bx, row_r.y + 11.0, bw, 22.0);
        ui.out.draw.fill_rect(bar, 6.0, g.accent.alpha(0.24));
        ui.out.draw.stroke_rect(bar, 6.0, 1.0, g.accent.alpha(0.65));
        let span_lbl = format!(
            "{} – {}",
            state.prefs.date_format.format_short_day_month(ps),
            state.prefs.date_format.format_short_day_month(pe)
        );
        ui.out.draw.text(
            bar.inset(6.0, 0.0),
            span_lbl,
            TextStyle::new(10.5, FontWeight::SemiBold, g.accent).tabular(),
        );
        ui.click_spot(
            widget_id(("gantt-pspan", pr.id.as_str())),
            bar,
            Action::OpenEditProjectModal(pr.id.clone()),
            CursorKind::Hand,
            Some(
                if is_vi {
                    "Chỉnh ngày dự án"
                } else {
                    "Edit project dates"
                }
                .to_string(),
            ),
        );
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Gantt task row renders tree title/checkbox and timeline bar, unscheduled pill, or off-window jump pill"
)]
fn render_gantt_task_row(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    t: &TaskRecord,
    accent: Color,
    row_r: Rect,
    tree_w: f32,
    timeline_x: f32,
    start: NaiveDate,
    end: NaiveDate,
    col_w: f32,
    is_vi: bool,
) {
    let p = ui.palette;
    let is_sel = state
        .detail_draft
        .as_ref()
        .is_some_and(|d| d.task_id == t.id);
    if is_sel {
        ui.out.draw.fill_rect(row_r, 0.0, p.accent_soft);
    }
    ui.out.draw.line(
        Point::new(row_r.x, row_r.bottom()),
        Point::new(row_r.right(), row_r.bottom()),
        1.0,
        p.hairline,
    );

    // Left 268px tree task cell
    let mut left = Rect::new(row_r.x + 16.0, row_r.y, tree_w - 20.0, row_r.h).inset(4.0, 8.0);
    checkbox_square(
        ui,
        widget_id(("gantt-chk", t.id.as_str())),
        left.cut_left(22.0),
        t.completed,
        priority_ring_color(&p, t.priority.unwrap_or(Priority::None)),
        Action::ToggleTaskComplete(t.id.clone()),
    );
    let _ = left.cut_left(6.0);
    let title_r = left.cut_top(22.0);
    ui.out.draw.text(
        title_r,
        &t.title,
        TextStyle::new(
            12.5,
            FontWeight::Medium,
            if t.completed { p.muted } else { p.text },
        )
        .strike(t.completed),
    );
    if let Some((s, e)) = task_date_span(t) {
        let dl = if s == e {
            state.prefs.date_format.format_short_day_month(s)
        } else {
            format!(
                "{} – {}",
                state.prefs.date_format.format_short_day_month(s),
                state.prefs.date_format.format_short_day_month(e)
            )
        };
        ui.out.draw.text(
            left,
            dl,
            TextStyle::new(10.5, FontWeight::Regular, p.muted).tabular(),
        );
    }
    ui.add_spot(HitSpot {
        id: widget_id(("gantt-tree-t", t.id.as_str())),
        rect: Rect::new(row_r.x + 42.0, row_r.y, (tree_w - 44.0).max(20.0), row_r.h),
        layer: 0,
        action: Some(Action::SelectTask(t.id.clone())),
        alt_action: Some(Action::OpenTaskContextMenu(t.id.clone())),
        hover_action: None,
        cursor: CursorKind::Hand,
        tooltip: None,
        is_text_input: false,
        drag_source: None,
        drop_target: None,
    });

    render_gantt_timeline_bar(
        ui,
        state,
        t,
        accent,
        is_sel,
        row_r,
        timeline_x,
        (start, end),
        col_w,
        is_vi,
    );
}

#[expect(
    clippy::too_many_arguments,
    reason = "Timeline bar renderer needs state, task, accent, selection, geometry, and date window"
)]
fn render_gantt_timeline_bar(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    task: &TaskRecord,
    accent: Color,
    is_sel: bool,
    row_r: Rect,
    timeline_x: f32,
    window: (NaiveDate, NaiveDate),
    col_w: f32,
    is_vi: bool,
) {
    let (start, end) = window;
    let pal = ui.palette;
    let Some((ts, te)) = task_date_span(task) else {
        let pill = Rect::new(timeline_x + 12.0, row_r.cy() - 13.0, 142.0, 26.0);
        pill_button(
            ui,
            widget_id(("gantt-unsched", task.id.as_str())),
            pill,
            Some(icons::CALENDAR),
            if is_vi {
                "Chưa có ngày"
            } else {
                "Unscheduled"
            },
            ButtonTone::Ghost,
            Action::SelectTask(task.id.clone()),
        );
        return;
    };

    if te < start {
        let lbl = format!("← {}", state.prefs.date_format.format_short_day_month(ts));
        let jump = Rect::new(timeline_x + 8.0, row_r.cy() - 13.0, 96.0, 26.0);
        pill_button(
            ui,
            widget_id(("gantt-jump-l", task.id.as_str())),
            jump,
            None,
            &lbl,
            ButtonTone::Secondary,
            Action::CalendarJumpToDate(ts),
        );
        return;
    }
    if ts > end {
        let lbl = format!("{} →", state.prefs.date_format.format_short_day_month(ts));
        let jump = Rect::new(row_r.right() - 104.0, row_r.cy() - 13.0, 96.0, 26.0);
        pill_button(
            ui,
            widget_id(("gantt-jump-r", task.id.as_str())),
            jump,
            None,
            &lbl,
            ButtonTone::Secondary,
            Action::CalendarJumpToDate(ts),
        );
        return;
    }

    let s_off = (ts.max(start) - start).num_days();
    let e_off = (te.min(end) - start).num_days();
    let bx = timeline_x + i64_f32(s_off) * col_w + 3.0;
    let bw = (i64_f32(e_off - s_off + 1) * col_w - 6.0).max(28.0);
    let bar = Rect::new(bx, row_r.y + 6.0, bw, 46.0);
    let bid = widget_id(("gantt-bar", task.id.as_str()));
    ui.out.draw.fill_rect(
        bar,
        8.0,
        accent.alpha(if task.completed {
            0.22
        } else if ui.is_hovered(bid) {
            0.42
        } else {
            0.30
        }),
    );
    ui.out.draw.stroke_rect(
        bar,
        8.0,
        if is_sel { 1.5 } else { 1.0 },
        accent.alpha(if is_sel { 0.95 } else { 0.65 }),
    );
    let mut bi = bar.inset(8.0, 5.0);
    ui.out.draw.text(
        bi.cut_top(18.0),
        &task.title,
        TextStyle::new(
            12.0,
            FontWeight::SemiBold,
            if task.completed { pal.muted } else { pal.text },
        )
        .strike(task.completed),
    );
    let mut meta_s = if let Some(ms) = task.scheduled_date
        && (task.has_time.unwrap_or(false) || has_explicit_time(ms))
    {
        let (hour, min) = local_hh_mm(ms);
        format!("{hour:02}:{min:02}")
    } else {
        String::new()
    };
    if task.repeat_config.is_some() {
        if !meta_s.is_empty() {
            meta_s.push_str(" · ");
        }
        meta_s.push_str(if is_vi { "Lặp" } else { "Repeat" });
    }
    if !meta_s.is_empty() {
        ui.out.draw.text(
            bi,
            meta_s,
            TextStyle::new(10.5, FontWeight::Regular, pal.dim).tabular(),
        );
    }
    ui.add_spot(HitSpot {
        id: bid,
        rect: bar,
        layer: 0,
        action: Some(Action::SelectTask(task.id.clone())),
        alt_action: Some(Action::OpenTaskContextMenu(task.id.clone())),
        hover_action: Some(Action::SetCalendarHover(Some(CalendarHoverState {
            task_id: task.id.clone(),
            anchor: Point::new(bar.cx(), bar.bottom()),
            is_virtual: false,
        }))),
        cursor: CursorKind::Hand,
        tooltip: None,
        is_text_input: false,
        drag_source: None,
        drop_target: None,
    });
}
