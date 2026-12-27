//! Global Kanban view matching GPUI `views/tasks/kanban.rs` 1:1
//! (`By Project | By Priority | By Schedule (6 cols) | Eisenhower Matrix` — Gantt lives in Calendar!).

use crate::actions::Action;
use crate::copy::copy_for;
use crate::state::{AppState, GlobalKanbanMode};
use crate::views::count_f32;
use crate::views::matrix_gantt::render_matrix_grid;
use crate::views::projects::render_rich_kanban_card;
use crate::views::tasks_list::{FERN_HEADER_HEIGHT, render_fern_header};
use chrono::{Days, Local};
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::Rect;
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, HitSpot, Ui, widget_id};
use notoplus_d2d::widgets::{ButtonTone, icon_button, pill_button, segmented_control};
use notoplus_domain::filters::{active_projects, is_task_overdue};
use notoplus_domain::models::{LocaleMode, Priority, TaskRecord};
use notoplus_domain::recurrence::local_ms_to_naive_date;

struct KanbanColumn<'a> {
    key: String,
    icon: &'static str,
    title: String,
    accent: Color,
    drop_target: Option<String>,
    tasks: Vec<&'a TaskRecord>,
}

pub(crate) fn render_global_kanban_view(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    rect: Rect,
    viewport_w: f32,
) {
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let copy = copy_for(state.prefs.locale);
    let show_done = state.prefs.task_view_prefs.show_completed;
    let count = state
        .snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.is_trashed()
                && !t.is_cancelled()
                && (show_done || !t.completed)
        })
        .count();

    let title = if state.global_kanban_mode == GlobalKanbanMode::Eisenhower {
        if is_vi {
            format!("Ma trận · {count}")
        } else {
            format!("Matrix · {count}")
        }
    } else {
        format!("{} · {count}", copy.view_kanban)
    };

    let mut area = rect;
    let mut right_slot = render_fern_header(
        ui,
        state,
        area.cut_top(FERN_HEADER_HEIGHT),
        &title,
        None,
        452.0,
        viewport_w,
    );
    // `+` Quick Add + Show/Hide Completed + 4-mode switcher (Project | Priority | Schedule | Matrix)
    icon_button(
        ui,
        widget_id("gkb-add-btn"),
        right_slot.cut_right(30.0).center(30.0, 30.0),
        icons::ADD,
        14.0,
        false,
        copy.add_btn,
        Action::ToggleQuickAddModal,
    );
    let _ = right_slot.cut_right(6.0);
    icon_button(
        ui,
        widget_id("gkb-show-done"),
        right_slot.cut_right(30.0).center(30.0, 30.0),
        icons::CHECK_CIRCLE,
        14.0,
        show_done,
        copy.show_completed,
        Action::ToggleShowCompleted,
    );
    let _ = right_slot.cut_right(8.0);

    let sel_idx = match state.global_kanban_mode {
        GlobalKanbanMode::ByProject => 0,
        GlobalKanbanMode::ByPriority => 1,
        GlobalKanbanMode::BySchedule => 2,
        GlobalKanbanMode::Eisenhower => 3,
    };
    segmented_control(
        ui,
        widget_id("global-kb-mode"),
        right_slot.center(right_slot.w.min(368.0), 30.0),
        &[
            (
                if is_vi { "Dự án" } else { "Project" },
                Action::SetGlobalKanbanMode(GlobalKanbanMode::ByProject),
            ),
            (
                if is_vi { "Ưu tiên" } else { "Priority" },
                Action::SetGlobalKanbanMode(GlobalKanbanMode::ByPriority),
            ),
            (
                if is_vi { "Lịch" } else { "Schedule" },
                Action::SetGlobalKanbanMode(GlobalKanbanMode::BySchedule),
            ),
            (
                if is_vi { "Ma trận" } else { "Matrix" },
                Action::SetGlobalKanbanMode(GlobalKanbanMode::Eisenhower),
            ),
        ],
        sel_idx,
    );

    match state.global_kanban_mode {
        GlobalKanbanMode::Eisenhower => render_matrix_grid(ui, state, area),
        mode => {
            let cols = build_columns(state, mode);
            render_kanban_columns(ui, state, &cols, area, mode == GlobalKanbanMode::ByProject);
        }
    }
}

const fn prio_rank(p: Priority) -> u8 {
    match p {
        Priority::Urgent => 4,
        Priority::High => 3,
        Priority::Medium => 2,
        Priority::Low => 1,
        Priority::None => 0,
    }
}

fn sort_kanban_tasks(tasks: &mut [&TaskRecord]) {
    tasks.sort_by(|a, b| {
        a.completed
            .cmp(&b.completed)
            .then_with(|| {
                let pa = prio_rank(a.priority.unwrap_or(Priority::None));
                let pb = prio_rank(b.priority.unwrap_or(Priority::None));
                pb.cmp(&pa)
            })
            .then_with(|| a.created_at.cmp(&b.created_at))
    });
}

fn build_columns(state: &AppState, mode: GlobalKanbanMode) -> Vec<KanbanColumn<'_>> {
    let p = state.palette();
    let copy = copy_for(state.prefs.locale);
    let show_done = state.prefs.task_view_prefs.show_completed;
    let visible: Vec<&TaskRecord> = state
        .snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.is_cancelled()
                && !t.is_trashed()
                && (show_done || !t.completed)
        })
        .collect();

    match mode {
        GlobalKanbanMode::ByProject => build_project_columns(state, &visible),
        GlobalKanbanMode::ByPriority => {
            let defs = [
                (Priority::Urgent, "Urgent", copy.prio_urgent, p.urgent),
                (Priority::High, "High", copy.prio_high, p.high),
                (Priority::Medium, "Medium", copy.prio_medium, p.medium),
                (Priority::Low, "Low", copy.prio_low, p.low),
                (Priority::None, "None", copy.prio_none, p.none_prio),
            ];
            defs.into_iter()
                .map(|(prio, code, lbl, col)| {
                    let mut tasks: Vec<&TaskRecord> = visible
                        .iter()
                        .copied()
                        .filter(|t| t.priority.unwrap_or(Priority::None) == prio)
                        .collect();
                    sort_kanban_tasks(&mut tasks);
                    KanbanColumn {
                        key: format!("prio-{code}"),
                        icon: icons::FLAG,
                        title: lbl.to_string(),
                        accent: col,
                        drop_target: Some(format!("prio:{code}")),
                        tasks,
                    }
                })
                .collect()
        }
        GlobalKanbanMode::BySchedule => build_schedule_columns(state, &visible),
        GlobalKanbanMode::Eisenhower => Vec::new(),
    }
}

fn build_project_columns<'a>(
    state: &'a AppState,
    visible: &[&'a TaskRecord],
) -> Vec<KanbanColumn<'a>> {
    let p = state.palette();
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let active = active_projects(&state.snapshot);
    let active_ids: std::collections::HashSet<&str> =
        active.iter().map(|pr| pr.id.as_str()).collect();

    let mut inbox_tasks: Vec<&TaskRecord> = visible
        .iter()
        .copied()
        .filter(|t| t.project_id.is_none())
        .collect();
    sort_kanban_tasks(&mut inbox_tasks);
    let mut cols = vec![KanbanColumn {
        key: "proj-none".to_string(),
        icon: icons::INBOX,
        title: copy.nav_inbox.to_string(),
        accent: p.muted,
        drop_target: Some("proj:none".to_string()),
        tasks: inbox_tasks,
    }];
    // Uncapped active projects (NO `.take(5)`!)
    for pr in &active {
        let col = pr
            .color
            .as_deref()
            .and_then(Color::from_hex)
            .map_or(p.accent, |c| p.badge_tint(c));
        let mut tasks: Vec<&TaskRecord> = visible
            .iter()
            .copied()
            .filter(|t| t.project_id.as_deref() == Some(pr.id.as_str()))
            .collect();
        sort_kanban_tasks(&mut tasks);
        cols.push(KanbanColumn {
            key: format!("proj-{}", pr.id),
            icon: icons::project_icon_glyph(pr.icon.as_deref()),
            title: pr.name.clone(),
            accent: col,
            drop_target: Some(format!("proj:{}", pr.id)),
            tasks,
        });
    }
    // Archived-project fallback column when tasks belong to archived projects
    let mut archived_tasks: Vec<&TaskRecord> = visible
        .iter()
        .copied()
        .filter(|t| {
            t.project_id
                .as_deref()
                .is_some_and(|pid| !active_ids.contains(pid))
        })
        .collect();
    if !archived_tasks.is_empty() {
        sort_kanban_tasks(&mut archived_tasks);
        cols.push(KanbanColumn {
            key: "proj-archived".to_string(),
            icon: icons::ARCHIVE,
            title: if is_vi {
                "Dự án lưu trữ"
            } else {
                "Archived Projects"
            }
            .to_string(),
            accent: p.muted,
            drop_target: None,
            tasks: archived_tasks,
        });
    }
    cols
}

/// 6-Column Schedule Kanban matching GPUI 1:1:
/// Overdue (NON-droppable + time-aware), Today, Tomorrow, Next 7 Days, Later, Unplanned.
fn build_schedule_columns<'a>(
    state: &'a AppState,
    visible: &[&'a TaskRecord],
) -> Vec<KanbanColumn<'a>> {
    let p = state.palette();
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let tmrw = today + Days::new(1);
    let next7_end = today + Days::new(6);

    let mut overdue = Vec::new();
    let mut today_list = Vec::new();
    let mut tmrw_list = Vec::new();
    let mut next7_list = Vec::new();
    let mut later_list = Vec::new();
    let mut unplanned = Vec::new();

    for &t in visible {
        if !t.completed && is_task_overdue(t, today, now_ms) {
            overdue.push(t);
        } else if let Some(ms) = t.scheduled_date.or(t.due_date) {
            let d = local_ms_to_naive_date(ms);
            if d <= today {
                today_list.push(t);
            } else if d == tmrw {
                tmrw_list.push(t);
            } else if d <= next7_end {
                next7_list.push(t);
            } else {
                later_list.push(t);
            }
        } else {
            unplanned.push(t);
        }
    }
    for list in [
        &mut overdue,
        &mut today_list,
        &mut tmrw_list,
        &mut next7_list,
        &mut later_list,
        &mut unplanned,
    ] {
        sort_kanban_tasks(list);
    }

    vec![
        KanbanColumn {
            key: "sched-overdue".to_string(),
            icon: icons::WARNING,
            title: copy.nav_overdue.to_string(),
            accent: p.danger,
            // Overdue is strictly NON-droppable (1:1 GPUI!)
            drop_target: None,
            tasks: overdue,
        },
        KanbanColumn {
            key: "sched-today".to_string(),
            icon: icons::SUN,
            title: copy.nav_today.to_string(),
            accent: p.accent,
            drop_target: Some("sched:today".to_string()),
            tasks: today_list,
        },
        KanbanColumn {
            key: "sched-tmrw".to_string(),
            icon: icons::SUNRISE,
            title: copy.nav_tomorrow.to_string(),
            accent: p.warning,
            drop_target: Some("sched:tomorrow".to_string()),
            tasks: tmrw_list,
        },
        KanbanColumn {
            key: "sched-next7".to_string(),
            icon: icons::CALENDAR_DAY,
            title: copy.nav_next7.to_string(),
            accent: p.info,
            drop_target: Some("sched:next7".to_string()),
            tasks: next7_list,
        },
        KanbanColumn {
            key: "sched-later".to_string(),
            icon: icons::CALENDAR,
            title: if is_vi { "Sau đó" } else { "Later" }.to_string(),
            accent: p.success,
            drop_target: Some("sched:later".to_string()),
            tasks: later_list,
        },
        KanbanColumn {
            key: "sched-unplanned".to_string(),
            icon: icons::INBOX,
            title: if is_vi {
                "Chưa lên lịch"
            } else {
                "Unplanned"
            }
            .to_string(),
            accent: p.muted,
            drop_target: Some("sched:none".to_string()),
            tasks: unplanned,
        },
    ]
}

fn render_kanban_columns(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    cols: &[KanbanColumn<'_>],
    area: Rect,
    show_add_project_col: bool,
) {
    if cols.is_empty() {
        return;
    }
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let board = area.inset(16.0, 10.0);
    let col_w = 292.0_f32;
    let gap = 12.0_f32;
    let extra = usize::from(show_add_project_col);
    let total_w = count_f32(cols.len() + extra) * (col_w + gap);
    let scroll_x = ui.register_hscroll(widget_id("gkb-hscroll"), board, total_w);
    ui.push_clip(board, 0.0);

    for (idx, col) in cols.iter().enumerate() {
        let col_r = Rect::new(
            board.x + count_f32(idx) * (col_w + gap) - scroll_x,
            board.y,
            col_w,
            board.h,
        );
        if col_r.right() < board.x - 16.0 || col_r.x > board.right() + 16.0 {
            continue;
        }
        let drag_over = col.drop_target.is_some()
            && ui.state.dragging_payload.is_some()
            && col_r.contains(ui.state.pointer);
        ui.out
            .draw
            .fill_rect(col_r, 12.0, if drag_over { p.accent_soft } else { p.well });
        ui.out.draw.stroke_rect(
            col_r,
            12.0,
            1.0,
            if drag_over { p.accent } else { p.hairline },
        );

        let mut inner = col_r.inset(10.0, 10.0);
        let mut hdr = inner.cut_top(28.0);
        ui.out
            .draw
            .icon(hdr.cut_left(18.0), col.icon, 13.5, col.accent);
        let _ = hdr.cut_left(6.0);
        // Pill count badge on right
        let cnt_s = col.tasks.len().to_string();
        let cw = (ui.measure(&cnt_s, 11.0, FontWeight::SemiBold, true) + 14.0).max(24.0);
        let badge_r = hdr.cut_right(cw).center(cw, 20.0);
        ui.out.draw.fill_rect(badge_r, 10.0, col.accent.alpha(0.16));
        ui.out.draw.text(
            badge_r,
            cnt_s,
            TextStyle::new(11.0, FontWeight::SemiBold, col.accent)
                .align(TextAlign::Center)
                .tabular(),
        );
        let _ = hdr.cut_right(6.0);
        ui.out.draw.text(
            hdr,
            &col.title,
            TextStyle::new(13.0, FontWeight::SemiBold, p.text),
        );
        let _ = inner.cut_top(6.0);

        let scroll_id = widget_id(("gkb-col", col.key.as_str()));
        let content_h = count_f32(col.tasks.len()) * 86.0 + 16.0;
        let scroll_y = ui.register_scroll(scroll_id, inner, content_h);
        ui.push_clip(inner, 6.0);
        let mut cy = inner.y - scroll_y;
        for t in &col.tasks {
            cy += render_rich_kanban_card(ui, state, t, inner.x, cy, inner.w, "gkb");
        }
        ui.pop_clip();

        if let Some(dt) = &col.drop_target {
            ui.add_spot(HitSpot {
                id: widget_id(("gkb-drop", col.key.as_str())),
                rect: col_r,
                action: None,
                alt_action: None,
                hover_action: None,
                cursor: CursorKind::Arrow,
                tooltip: None,
                is_text_input: false,
                drag_source: None,
                drop_target: Some(dt.clone()),
                layer: 0,
            });
        }
    }

    if show_add_project_col {
        let tx = board.x + count_f32(cols.len()) * (col_w + gap) - scroll_x;
        let tr = Rect::new(tx, board.y, col_w, 48.0);
        ui.out.draw.fill_rect(tr, 12.0, p.well);
        ui.out.draw.stroke_rect(tr, 12.0, 1.0, p.hairline);
        pill_button(
            ui,
            widget_id("gkb-add-proj"),
            tr.inset(4.0, 4.0),
            Some(icons::ADD),
            copy.new_project,
            ButtonTone::Ghost,
            Action::OpenNewProjectModal,
        );
    }
    ui.pop_clip();
}
