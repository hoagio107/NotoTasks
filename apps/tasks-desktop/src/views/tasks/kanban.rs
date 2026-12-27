use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::{GlobalKanbanMode, TaskContextMenuState};
use crate::shell::ui_kit::{
    arke_icon_btn, arke_segment_item, arke_segmented_track, window_drag_spacer, with_tooltip,
};
use crate::theme::px;
use crate::theme::{FS_DISPLAY_XS, FS_SM, FS_XS, NotoPalette, hsla_from_hex, priority_color};
use crate::views::tasks::board::project_icon_path;
use crate::views::tasks::matrix::render_matrix_grid;
use crate::views::tasks::task_row::resolved_tag_color;
use chrono::{Days, Local, NaiveDate};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, AppContext as _, Context, FontWeight, Hsla, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Window,
    div,
};
use notoplus_domain::filters::is_task_overdue;
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::{DateFormatMode, Priority, ProjectRecord, TaskRecord};
use notoplus_domain::recurrence::{has_explicit_time, local_hh_mm, local_ms_to_naive_date};

#[derive(Clone)]
struct DraggedGlobalKanbanTask(String);

struct DragKanbanGhost {
    label: String,
    p: NotoPalette,
}

impl Render for DragKanbanGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(12.))
            .py(px(6.))
            .rounded(px(8.))
            .bg(self.p.popover)
            .border_1()
            .border_color(self.p.ring)
            .text_size(px(FS_XS))
            .text_color(self.p.foreground)
            .child(self.label.clone())
    }
}

#[derive(Clone)]
enum KanbanDropAction {
    None,
    AssignProject(Option<String>),
    SetPriority(Priority),
    Reschedule(Option<NaiveDate>),
}

struct KanbanColumnDef<'a> {
    col_id: String,
    icon: &'static str,
    accent: Hsla,
    title: String,
    tasks: Vec<&'a TaskRecord>,
    drop_action: KanbanDropAction,
}

fn format_kanban_date(task: &TaskRecord, date_format: DateFormatMode) -> Option<String> {
    let ms = task.scheduled_date.or(task.due_date)?;
    let d = local_ms_to_naive_date(ms);
    let mut s = date_format.format_short_day_month(d);
    if task.has_time.unwrap_or(false) || has_explicit_time(ms) {
        let (h, m) = local_hh_mm(ms);
        s = format!("{s} {h:02}:{m:02}");
    }
    Some(s)
}

fn subtask_progress_label(shell: &NotoShell, task_id: &str) -> Option<String> {
    let mut done = 0usize;
    let mut total = 0usize;
    for c in &shell.snapshot.tasks {
        if c.parent_id.as_deref() == Some(task_id) && !c.is_cancelled() && !c.is_trashed() {
            total += 1;
            if c.completed {
                done += 1;
            }
        }
    }
    (total > 0).then(|| format!("{done}/{total}"))
}

fn render_kanban_card_meta(
    shell: &NotoShell,
    task: &TaskRecord,
    show_project: bool,
    p: NotoPalette,
) -> Option<AnyElement> {
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let overdue = is_task_overdue(task, today, now_ms);
    let date_lbl = format_kanban_date(task, shell.prefs.date_format);
    let sub_counts = subtask_progress_label(shell, &task.id);
    let proj_info = show_project.then(|| {
        task.project_id.as_deref().and_then(|pid| {
            shell
                .snapshot
                .projects
                .iter()
                .find(|pr| pr.id == pid)
                .map(|pr| {
                    let col = pr
                        .color
                        .as_deref()
                        .filter(|c| !c.trim().is_empty())
                        .map_or(p.primary, hsla_from_hex);
                    (pr.name.clone(), col)
                })
        })
    });
    let proj_badge = proj_info.flatten();
    let tags = task.tags.as_deref().unwrap_or(&[]);

    if date_lbl.is_none() && sub_counts.is_none() && proj_badge.is_none() && tags.is_empty() {
        return None;
    }

    let mut foot = div()
        .pl(px(23.))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.));

    if let Some((pname, pcol)) = proj_badge {
        foot = foot.child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(div().size(px(6.)).rounded(px(999.)).bg(pcol))
                .child(
                    div()
                        .max_w(px(96.))
                        .truncate()
                        .text_size(px(12.))
                        .text_color(p.muted_fg)
                        .child(pname),
                ),
        );
    }
    if let Some(dl) = date_lbl {
        foot = foot.child(
            div()
                .text_size(px(12.))
                .text_color(if task.completed {
                    p.muted_fg
                } else if overdue {
                    p.destructive
                } else {
                    p.readable_accent
                })
                .child(dl),
        );
    }
    if let Some(sc) = sub_counts {
        foot = foot.child(
            div()
                .flex()
                .items_center()
                .gap(px(3.))
                .child(svg_icon("icons/list.svg", 12.0, p.muted_fg))
                .child(div().text_size(px(12.)).text_color(p.muted_fg).child(sc)),
        );
    }
    for raw_tag in tags.iter().take(2) {
        let clean = raw_tag.trim().trim_start_matches('#');
        if !clean.is_empty() {
            let col = resolved_tag_color(shell, clean);
            foot = foot.child(
                div()
                    .h(px(20.))
                    .px(px(6.))
                    .rounded(px(999.))
                    .bg(col.opacity(if p.is_dark { 0.22 } else { 0.13 }))
                    .flex()
                    .items_center()
                    .text_size(px(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(col)
                    .child(clean.to_string()),
            );
        }
    }
    Some(foot.into_any_element())
}

fn render_global_kanban_card(
    shell: &NotoShell,
    task: &TaskRecord,
    card_key: &SharedString,
    show_project: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tid_sel = task.id.clone();
    let tid_chk = task.id.clone();
    let tid_ctx = task.id.clone();
    let tid_drag = task.id.clone();
    let drag_title = task.title.clone();
    let selected = shell.tasks_ui.selected_task_id.as_deref() == Some(task.id.as_str());
    let prio = task.priority.unwrap_or(Priority::None);
    let prio_col = priority_color(prio, p);

    div()
        .id(card_key.clone())
        .w_full()
        .p(px(10.))
        .rounded(px(8.))
        .bg(if selected {
            p.selected
        } else {
            p.elevated_bg()
        })
        .border_1()
        .border_color(if selected { p.ring } else { p.border })
        .cursor_pointer()
        .hover(move |s| {
            if selected {
                s
            } else {
                s.border_color(p.line_strong())
            }
        })
        .on_drag(
            DraggedGlobalKanbanTask(tid_drag),
            move |_, _, _, inner_cx| {
                inner_cx.new(|_| DragKanbanGhost {
                    label: drag_title.clone(),
                    p,
                })
            },
        )
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, ev: &gpui::MouseDownEvent, _, c| {
                c.stop_propagation();
                this.tasks_ui.context_menu = Some(TaskContextMenuState {
                    task_id: tid_ctx.clone(),
                    anchor_x: f32::from(ev.position.x),
                    anchor_y: f32::from(ev.position.y),
                    active_sub: None,
                    draft_tags: Vec::new(),
                });
                c.notify();
            }),
        )
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.select_task(Some(tid_sel.clone()), inner_cx);
        }))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(8.))
                .child(
                    div()
                        .id(SharedString::from(format!("gkb-chk-{card_key}")))
                        .mt(px(2.))
                        .size(px(15.))
                        .flex_shrink_0()
                        .rounded(px(4.))
                        .bg(if task.completed {
                            p.primary
                        } else if prio == Priority::None {
                            gpui::transparent_black()
                        } else {
                            prio_col.opacity(0.08)
                        })
                        .when(!task.completed && prio != Priority::None, Styled::border_2)
                        .when(task.completed || prio == Priority::None, Styled::border_1)
                        .border_color(if task.completed {
                            p.primary
                        } else if prio == Priority::None {
                            p.line_strong()
                        } else {
                            prio_col
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, c| {
                            c.stop_propagation();
                            this.toggle_task_done(&tid_chk, c);
                        }))
                        .when(task.completed, |el| {
                            el.child(svg_icon("icons/check.svg", 9.0, p.primary_fg))
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(FS_SM))
                        .text_color(if task.completed {
                            p.muted_fg
                        } else {
                            p.foreground
                        })
                        .when(task.completed, Styled::line_through)
                        .child(task.title.clone()),
                ),
        )
        .children(render_kanban_card_meta(shell, task, show_project, p))
        .into_any_element()
}

fn render_kanban_column(
    shell: &NotoShell,
    col: KanbanColumnDef<'_>,
    show_project_on_cards: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut cards = div().w_full().flex().flex_col().gap(px(7.));
    for (idx, task) in col.tasks.iter().enumerate() {
        let key = SharedString::from(format!("gkb-{}-{idx}-{}", col.col_id, task.id));
        cards = cards.child(render_global_kanban_card(
            shell,
            task,
            &key,
            show_project_on_cards,
            p,
            cx,
        ));
    }

    let header = div()
        .w_full()
        .h(px(30.))
        .px(px(4.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(7.))
                .child(svg_icon(col.icon, 15.0, col.accent))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.heading_fg())
                        .child(col.title),
                ),
        )
        .child(
            div()
                .px(px(6.))
                .py(px(1.))
                .rounded(px(999.))
                .bg(p.wash())
                .text_size(px(FS_XS))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.muted_fg)
                .child(col.tasks.len().to_string()),
        );

    let scroll = div()
        .id(SharedString::from(format!("gkb-scroll-{}", col.col_id)))
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
        .pb(px(12.))
        .child(cards);

    let mut container = div()
        .id(SharedString::from(format!("gkb-col-{}", col.col_id)))
        .flex_none()
        .w(px(292.))
        .h_full()
        .p(px(10.))
        .rounded(px(10.))
        .bg(p.lists_bg())
        .border_1()
        .border_color(p.hairline)
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(header)
        .child(scroll);

    let action = col.drop_action;
    if !matches!(action, KanbanDropAction::None) {
        container = container
            .drag_over::<DraggedGlobalKanbanTask>(move |style, _, _, _| {
                style.border_color(p.ring).bg(p.selected)
            })
            .on_drop(cx.listener(
                move |this, dragged: &DraggedGlobalKanbanTask, _, inner_cx| match &action {
                    KanbanDropAction::None => {}
                    KanbanDropAction::AssignProject(pid) => {
                        this.assign_task_project(&dragged.0, pid.clone(), inner_cx);
                    }
                    KanbanDropAction::SetPriority(prio) => {
                        this.set_task_priority(&dragged.0, *prio, inner_cx);
                    }
                    KanbanDropAction::Reschedule(date) => {
                        this.reschedule_task_on_board(&dragged.0, *date, inner_cx);
                    }
                },
            ));
    }

    container.into_any_element()
}

fn build_project_columns<'a>(
    shell: &'a NotoShell,
    tasks: &[&'a TaskRecord],
    strings: &DesktopStrings,
    p: NotoPalette,
) -> Vec<KanbanColumnDef<'a>> {
    let mut active_projects: Vec<&ProjectRecord> = shell
        .snapshot
        .projects
        .iter()
        .filter(|pr| pr.status.as_deref() != Some("archived"))
        .collect();
    active_projects.sort_by(|a, b| {
        a.order
            .unwrap_or(f64::INFINITY)
            .total_cmp(&b.order.unwrap_or(f64::INFINITY))
            .then_with(|| a.name.cmp(&b.name))
    });
    let active_ids: std::collections::HashSet<&str> =
        active_projects.iter().map(|pr| pr.id.as_str()).collect();

    let mut cols = Vec::with_capacity(active_projects.len() + 1);
    let inbox_tasks: Vec<&TaskRecord> = tasks
        .iter()
        .copied()
        .filter(|t| {
            t.project_id
                .as_deref()
                .is_none_or(|pid| !active_ids.contains(pid))
        })
        .collect();
    cols.push(KanbanColumnDef {
        col_id: "inbox".to_string(),
        icon: "icons/inbox.svg",
        accent: p.muted_fg,
        title: strings.smart_inbox.to_string(),
        tasks: inbox_tasks,
        drop_action: KanbanDropAction::AssignProject(None),
    });

    for proj in active_projects {
        let col = proj
            .color
            .as_deref()
            .filter(|c| !c.trim().is_empty())
            .map_or(p.primary, hsla_from_hex);
        let ptasks: Vec<&TaskRecord> = tasks
            .iter()
            .copied()
            .filter(|t| t.project_id.as_deref() == Some(proj.id.as_str()))
            .collect();
        cols.push(KanbanColumnDef {
            col_id: format!("proj-{}", proj.id),
            icon: project_icon_path(proj.icon.as_deref()),
            accent: col,
            title: proj.name.clone(),
            tasks: ptasks,
            drop_action: KanbanDropAction::AssignProject(Some(proj.id.clone())),
        });
    }
    cols
}

fn build_priority_columns<'a>(
    tasks: &[&'a TaskRecord],
    wstrings: &notoplus_domain::i18n::WidgetStrings,
    p: NotoPalette,
) -> Vec<KanbanColumnDef<'a>> {
    let tiers = [
        ("urgent", Priority::Urgent, wstrings.priority_urgent),
        ("high", Priority::High, wstrings.priority_high),
        ("medium", Priority::Medium, wstrings.priority_medium),
        ("low", Priority::Low, wstrings.priority_low),
        ("none", Priority::None, wstrings.priority_none),
    ];
    tiers
        .into_iter()
        .map(|(key, prio, label)| {
            let items: Vec<&TaskRecord> = tasks
                .iter()
                .copied()
                .filter(|t| t.priority.unwrap_or(Priority::None) == prio)
                .collect();
            KanbanColumnDef {
                col_id: format!("prio-{key}"),
                icon: "icons/flag.svg",
                accent: priority_color(prio, p),
                title: label.to_string(),
                tasks: items,
                drop_action: KanbanDropAction::SetPriority(prio),
            }
        })
        .collect()
}

fn build_schedule_columns<'a>(
    tasks: &[&'a TaskRecord],
    strings: &DesktopStrings,
    p: NotoPalette,
) -> Vec<KanbanColumnDef<'a>> {
    let now = Local::now();
    let today = now.date_naive();
    let tomorrow = today + Days::new(1);
    let week_end = today + Days::new(6);
    let now_ms = now.timestamp_millis();

    let mut overdue = Vec::new();
    let mut today_list = Vec::new();
    let mut tomorrow_list = Vec::new();
    let mut next7_list = Vec::new();
    let mut later_list = Vec::new();
    let mut unplanned = Vec::new();

    for &t in tasks {
        if !t.completed && is_task_overdue(t, today, now_ms) {
            overdue.push(t);
            continue;
        }
        let Some(ms) = t.scheduled_date.or(t.due_date) else {
            unplanned.push(t);
            continue;
        };
        let d = local_ms_to_naive_date(ms);
        if d <= today {
            today_list.push(t);
        } else if d == tomorrow {
            tomorrow_list.push(t);
        } else if d <= week_end {
            next7_list.push(t);
        } else {
            later_list.push(t);
        }
    }

    vec![
        KanbanColumnDef {
            col_id: "sched-overdue".to_string(),
            icon: "icons/alert-circle.svg",
            accent: p.destructive,
            title: strings.task_nav_overdue.to_string(),
            tasks: overdue,
            drop_action: KanbanDropAction::None,
        },
        KanbanColumnDef {
            col_id: "sched-today".to_string(),
            icon: "icons/sun.svg",
            accent: p.primary,
            title: strings.smart_today.to_string(),
            tasks: today_list,
            drop_action: KanbanDropAction::Reschedule(Some(today)),
        },
        KanbanColumnDef {
            col_id: "sched-tomorrow".to_string(),
            icon: "icons/sunrise.svg",
            accent: p.info(),
            title: strings.smart_tomorrow.to_string(),
            tasks: tomorrow_list,
            drop_action: KanbanDropAction::Reschedule(Some(tomorrow)),
        },
        KanbanColumnDef {
            col_id: "sched-next7".to_string(),
            icon: "icons/calendar-plus-7.svg",
            accent: p.warning(),
            title: strings.smart_next_7_days.to_string(),
            tasks: next7_list,
            drop_action: KanbanDropAction::Reschedule(Some(today + Days::new(2))),
        },
        KanbanColumnDef {
            col_id: "sched-later".to_string(),
            icon: "icons/calendar.svg",
            accent: p.muted_fg,
            title: strings.kanban_col_later.to_string(),
            tasks: later_list,
            drop_action: KanbanDropAction::Reschedule(Some(today + Days::new(7))),
        },
        KanbanColumnDef {
            col_id: "sched-inbox".to_string(),
            icon: "icons/inbox.svg",
            accent: p.muted_fg,
            title: strings.task_nav_unplanned.to_string(),
            tasks: unplanned,
            drop_action: KanbanDropAction::Reschedule(None),
        },
    ]
}

fn render_kanban_header(
    shell: &NotoShell,
    strings: &DesktopStrings,
    total_count: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mode = shell.tasks_ui.global_kanban_mode;
    let show_done = shell.prefs.task_view_prefs.show_completed;
    let title = if mode == GlobalKanbanMode::Eisenhower {
        strings.matrix_title
    } else {
        strings.rail_kanban
    };

    let mode_switcher = arke_segmented_track(p)
        .child(
            arke_segment_item(
                "gkb-mode-proj",
                Some("icons/folder.svg"),
                strings.kanban_group_project,
                mode == GlobalKanbanMode::ByProject,
                p,
            )
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.global_kanban_mode = GlobalKanbanMode::ByProject;
                c.notify();
            })),
        )
        .child(
            arke_segment_item(
                "gkb-mode-prio",
                Some("icons/flag.svg"),
                strings.kanban_group_priority,
                mode == GlobalKanbanMode::ByPriority,
                p,
            )
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.global_kanban_mode = GlobalKanbanMode::ByPriority;
                c.notify();
            })),
        )
        .child(
            arke_segment_item(
                "gkb-mode-sched",
                Some("icons/calendar.svg"),
                strings.kanban_group_schedule,
                mode == GlobalKanbanMode::BySchedule,
                p,
            )
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.global_kanban_mode = GlobalKanbanMode::BySchedule;
                c.notify();
            })),
        )
        .child(
            arke_segment_item(
                "gkb-mode-eisen",
                Some("icons/layout-grid.svg"),
                strings.kanban_group_eisenhower,
                mode == GlobalKanbanMode::Eisenhower,
                p,
            )
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.global_kanban_mode = GlobalKanbanMode::Eisenhower;
                c.notify();
            })),
        );

    let done_tip = strings.toolbar_show_completed;

    div()
        .w_full()
        .h(px(52.))
        .px(px(20.))
        .flex()
        .items_center()
        .gap(px(12.))
        .flex_shrink_0()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(FS_DISPLAY_XS))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.heading_fg())
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(total_count.to_string()),
                ),
        )
        .child(window_drag_spacer())
        .child(mode_switcher)
        .when(mode != GlobalKanbanMode::Eisenhower, |el| {
            el.child(with_tooltip(
                arke_icon_btn("gkb-toggle-done", 30.0, show_done, p)
                    .on_click(cx.listener(|this, _, _, c| {
                        this.toggle_completed_visibility(c);
                    }))
                    .child(svg_icon(
                        "icons/checks.svg",
                        15.0,
                        if show_done { p.primary } else { p.body_fg() },
                    )),
                done_tip,
            ))
        })
        .child(with_tooltip(
            arke_icon_btn("gkb-quick-add", 30.0, false, p)
                .on_click(cx.listener(|this, _, w, c| {
                    this.open_quick_add_popover(w, c);
                }))
                .child(svg_icon("icons/plus.svg", 16.0, p.body_fg())),
            strings.task_quick_add_btn,
        ))
        .into_any_element()
}

/// Top-level Global Kanban view with instant grouping switcher (By Project / By Priority /
/// By Schedule) plus an integrated Eisenhower Matrix toggle.
pub(crate) fn render_kanban_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let mode = shell.tasks_ui.global_kanban_mode;
    let show_done = shell.prefs.task_view_prefs.show_completed;

    let mut visible_tasks: Vec<&TaskRecord> = shell
        .snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.is_cancelled()
                && !t.is_trashed()
                && (mode != GlobalKanbanMode::Eisenhower && show_done || !t.completed)
        })
        .collect();
    visible_tasks.sort_by(|a, b| {
        a.completed
            .cmp(&b.completed)
            .then_with(|| {
                b.priority
                    .unwrap_or(Priority::None)
                    .weight()
                    .cmp(&a.priority.unwrap_or(Priority::None).weight())
            })
            .then_with(|| a.created_at.cmp(&b.created_at))
    });

    let total_count = visible_tasks.len();
    let header = render_kanban_header(shell, strings, total_count, p, cx);

    let body: AnyElement = if mode == GlobalKanbanMode::Eisenhower {
        render_matrix_grid(shell, p, cx)
    } else {
        let cols = match mode {
            GlobalKanbanMode::ByProject => build_project_columns(shell, &visible_tasks, strings, p),
            GlobalKanbanMode::ByPriority => build_priority_columns(&visible_tasks, wstrings, p),
            GlobalKanbanMode::BySchedule => build_schedule_columns(&visible_tasks, strings, p),
            GlobalKanbanMode::Eisenhower => Vec::new(),
        };
        let show_proj = mode != GlobalKanbanMode::ByProject;
        let mut hscroll = div()
            .id("global-kanban-hscroll")
            .flex_1()
            .min_h(px(0.))
            .w_full()
            .overflow_x_scroll()
            .px(px(20.))
            .pb(px(16.))
            .flex()
            .items_start()
            .gap(px(12.));
        for col in cols {
            hscroll = hscroll.child(render_kanban_column(shell, col, show_proj, p, cx));
        }
        if mode == GlobalKanbanMode::ByProject {
            hscroll = hscroll.child(
                div()
                    .id("gkb-add-project-col")
                    .flex_none()
                    .w(px(240.))
                    .h(px(46.))
                    .px(px(14.))
                    .rounded(px(10.))
                    .border_1()
                    .border_dashed()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.wash()))
                    .on_click(cx.listener(|this, _, _, inner_cx| {
                        this.open_create_project_modal(inner_cx);
                    }))
                    .child(svg_icon("icons/plus.svg", 15.0, p.muted_fg))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.muted_fg)
                            .child(strings.board_add_project_btn),
                    ),
            );
        }
        hscroll.into_any_element()
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .child(header)
        .child(body)
        .into_any_element()
}
