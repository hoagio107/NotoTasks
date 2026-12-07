use crate::shell::NotoShell;
use crate::shell::sidebar::{heading_text, pill_chip, svg_icon};
use crate::shell::tasks_state::BoardLayoutMode;
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use crate::views::tasks::quick_add::render_quick_add_bar;
use crate::views::tasks::task_row::priority_label;
use gpui::{
    AnyElement, AppContext as _, Context, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::input::Input;
use notoplus_domain::i18n::{DesktopStrings, WidgetStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::{Priority, ProjectRecord, TaskRecord};
use notoplus_domain::tasks_analytics::{KanbanColumnGroup, build_kanban_columns};

#[derive(Clone)]
struct DraggedTaskId(String);

fn priority_column_title(priority: Priority, wstrings: &WidgetStrings) -> &'static str {
    match priority {
        Priority::Urgent => wstrings.priority_urgent,
        Priority::High => wstrings.priority_high,
        Priority::Medium => wstrings.priority_medium,
        Priority::Low => wstrings.priority_low,
        Priority::None => wstrings.priority_none,
    }
}

fn render_archived_project_row(
    idx: usize,
    proj: &ProjectRecord,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let pid_rest = proj.id.clone();
    let pid_del = proj.id.clone();
    div()
        .px(px(10.))
        .py(px(6.))
        .rounded(px(8.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(proj.name.clone()),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(
                    div()
                        .id(SharedString::from(format!("board-unarch-{idx}")))
                        .px(px(6.))
                        .py(px(2.))
                        .rounded(px(4.))
                        .bg(p.card)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            this.toggle_project_archive(&pid_rest, inner_cx);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.foreground)
                                .child(strings.board_unarchive_btn),
                        ),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("board-del-proj-{idx}")))
                        .size(px(22.))
                        .rounded(px(4.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            this.delete_project(&pid_del, inner_cx);
                        }))
                        .child(svg_icon("icons/trash.svg", 12.0, p.muted_fg)),
                ),
        )
        .into_any_element()
}

fn render_project_sidebar(
    projects: &[ProjectRecord],
    selected_id: Option<&str>,
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let active_list: Vec<&ProjectRecord> = projects
        .iter()
        .filter(|pr| pr.status.as_deref() != Some("archived"))
        .collect();
    let archived_list: Vec<&ProjectRecord> = projects
        .iter()
        .filter(|pr| pr.status.as_deref() == Some("archived"))
        .collect();

    let mut panel = div()
        .w(px(195.))
        .h_full()
        .flex_shrink_0()
        .pr(px(12.))
        .border_r_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .flex_1()
                        .child(Input::new(&shell.tasks_ui.new_project_input)),
                )
                .child(
                    div()
                        .id("btn-board-add-proj")
                        .size(px(30.))
                        .rounded(px(6.))
                        .bg(p.primary)
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, w, c| this.create_project_from_input(w, c)))
                        .child(svg_icon("icons/plus.svg", 14.0, p.primary_fg)),
                ),
        )
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(strings.board_active_projects),
        );

    for (idx, proj) in active_list.iter().enumerate() {
        let pid = proj.id.clone();
        let pid_drop = proj.id.clone();
        let pid_arch = proj.id.clone();
        let is_sel = selected_id == Some(proj.id.as_str());
        panel = panel.child(
            div()
                .id(SharedString::from(format!("board-proj-{idx}")))
                .px(px(10.))
                .py(px(7.))
                .rounded(px(8.))
                .bg(if is_sel { p.selected } else { p.card })
                .border_1()
                .border_color(if is_sel { p.ring } else { p.border })
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.tasks_ui.selected_project_id = Some(pid.clone());
                    inner_cx.notify();
                }))
                .on_drop(
                    cx.listener(move |this, dragged: &DraggedTaskId, _, inner_cx| {
                        this.assign_task_project(&dragged.0, Some(pid_drop.clone()), inner_cx);
                    }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(svg_icon("icons/folder.svg", 14.0, p.muted_fg))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(proj.name.clone()),
                        ),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("board-arch-{idx}")))
                        .size(px(22.))
                        .rounded(px(4.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(move |s| s.bg(p.hover))
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            inner_cx.stop_propagation();
                            this.toggle_project_archive(&pid_arch, inner_cx);
                        }))
                        .child(svg_icon("icons/archive.svg", 12.0, p.muted_fg)),
                ),
        );
    }

    if !archived_list.is_empty() {
        panel = panel.child(
            div()
                .pt(px(8.))
                .text_size(px(FS_XS))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(strings.board_archived_projects),
        );
        for (idx, proj) in archived_list.iter().enumerate() {
            panel = panel.child(render_archived_project_row(idx, proj, strings, p, cx));
        }
    }

    panel.into_any_element()
}

fn render_kanban_card(
    col_idx: usize,
    card_idx: usize,
    task: &TaskRecord,
    selected_id: Option<&str>,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tid_select = task.id.clone();
    let tid_done = task.id.clone();
    let tid_drag = task.id.clone();
    let drag_title = task.title.clone();
    let is_sel = selected_id == Some(task.id.as_str());
    let (prio_tag, prio_color) = priority_label(task.priority.unwrap_or(Priority::None), p);

    div()
        .id(SharedString::from(format!("kb-card-{col_idx}-{card_idx}")))
        .w_full()
        .p(px(10.))
        .rounded(px(8.))
        .bg(if is_sel { p.selected } else { p.card })
        .border_1()
        .border_color(if is_sel { p.ring } else { p.border })
        .flex()
        .flex_col()
        .gap(px(6.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.hover))
        .on_drag(DraggedTaskId(tid_drag), move |d, _, _, inner_cx| {
            inner_cx.new(|_| DragGhostPreview {
                label: drag_title.clone(),
                task_id: d.0.clone(),
                p,
            })
        })
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.select_task(Some(tid_select.clone()), inner_cx);
        }))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(6.))
                .child(
                    div()
                        .id(SharedString::from(format!("kb-chk-{col_idx}-{card_idx}")))
                        .size(px(16.))
                        .flex_shrink_0()
                        .mt(px(2.))
                        .rounded(px(4.))
                        .bg(if task.completed { p.primary } else { p.muted })
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            inner_cx.stop_propagation();
                            this.toggle_task_done(&tid_done, inner_cx);
                        }))
                        .child(if task.completed {
                            svg_icon("icons/check.svg", 10.0, p.primary_fg)
                        } else {
                            div().into_any_element()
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
                        .child(task.title.clone()),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(if prio_tag.is_empty() {
                    div().into_any_element()
                } else {
                    div()
                        .text_size(px(FS_XS))
                        .text_color(prio_color)
                        .child(prio_tag)
                        .into_any_element()
                }),
        )
        .into_any_element()
}

struct DragGhostPreview {
    label: String,
    #[expect(dead_code, reason = "Identifies dragged task payload during GPUI drag")]
    task_id: String,
    p: NotoPalette,
}

impl gpui::Render for DragGhostPreview {
    fn render(&mut self, _w: &mut gpui::Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(10.))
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

fn render_kanban_column(
    col_idx: usize,
    col: &KanbanColumnGroup,
    selected_id: Option<&str>,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let target_prio = col.priority;
    let title = priority_column_title(col.priority, wstrings);
    let mut column_el = div()
        .id(SharedString::from(format!("kb-col-{col_idx}")))
        .w(px(210.))
        .flex_shrink_0()
        .p(px(10.))
        .rounded(px(10.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(8.))
        .on_drop(
            cx.listener(move |this, dragged: &DraggedTaskId, _, inner_cx| {
                this.set_task_priority(&dragged.0, target_prio, inner_cx);
            }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(p.foreground)
                        .child(title),
                )
                .child(pill_chip(col.tasks.len().to_string(), p)),
        );

    for (card_idx, task) in col.tasks.iter().enumerate() {
        column_el = column_el.child(render_kanban_card(
            col_idx,
            card_idx,
            task,
            selected_id,
            p,
            cx,
        ));
    }
    column_el.into_any_element()
}

fn sort_order_label(order: notoplus_domain::tasks_analytics::BoardSortOrder) -> &'static str {
    match order {
        notoplus_domain::tasks_analytics::BoardSortOrder::PriorityDesc => "Priority ↓",
        notoplus_domain::tasks_analytics::BoardSortOrder::PriorityAsc => "Priority ↑",
        notoplus_domain::tasks_analytics::BoardSortOrder::TimeAsc => "Time ↑",
        notoplus_domain::tasks_analytics::BoardSortOrder::NameAsc => "Name A-Z",
    }
}

fn render_board_project_header(
    proj_name: String,
    shell: &NotoShell,
    is_kanban: bool,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let sort_lbl = sort_order_label(shell.tasks_ui.board_sort);
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(heading_text(proj_name, p))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .w(px(190.))
                        .child(Input::new(&shell.tasks_ui.board_filter_input).cleanable(true)),
                )
                .child(
                    div()
                        .id("btn-board-sort-cycle")
                        .h(px(28.))
                        .px(px(10.))
                        .rounded(px(6.))
                        .bg(p.card)
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.hover))
                        .on_click(cx.listener(|this, _, _, inner_cx| {
                            use notoplus_domain::tasks_analytics::BoardSortOrder;
                            this.tasks_ui.board_sort = match this.tasks_ui.board_sort {
                                BoardSortOrder::PriorityDesc => BoardSortOrder::PriorityAsc,
                                BoardSortOrder::PriorityAsc => BoardSortOrder::TimeAsc,
                                BoardSortOrder::TimeAsc => BoardSortOrder::NameAsc,
                                BoardSortOrder::NameAsc => BoardSortOrder::PriorityDesc,
                            };
                            inner_cx.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.foreground)
                                .child(format!("{}: {sort_lbl}", strings.board_sort_label)),
                        ),
                )
                .child(
                    div()
                        .id("btn-board-layout-toggle")
                        .h(px(28.))
                        .px(px(10.))
                        .rounded(px(6.))
                        .bg(p.card)
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, inner_cx| {
                            this.tasks_ui.board_layout = match this.tasks_ui.board_layout {
                                BoardLayoutMode::Kanban => BoardLayoutMode::List,
                                BoardLayoutMode::List => BoardLayoutMode::Kanban,
                            };
                            inner_cx.notify();
                        }))
                        .child(svg_icon(
                            if is_kanban {
                                "icons/list.svg"
                            } else {
                                "icons/layout-kanban.svg"
                            },
                            13.0,
                            p.foreground,
                        ))
                        .child(div().text_size(px(FS_XS)).text_color(p.foreground).child(
                            if is_kanban {
                                strings.board_view_list
                            } else {
                                strings.board_view_kanban
                            },
                        )),
                ),
        )
        .into_any_element()
}

pub(crate) fn render_board_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let effective_proj_id = shell.tasks_ui.selected_project_id.clone().or_else(|| {
        shell
            .snapshot
            .projects
            .iter()
            .find(|pr| pr.status.as_deref() != Some("archived"))
            .map(|pr| pr.id.clone())
    });

    let proj_sidebar = render_project_sidebar(
        &shell.snapshot.projects,
        effective_proj_id.as_deref(),
        shell,
        strings,
        p,
        cx,
    );

    let right_body = if let Some(pid) = effective_proj_id {
        let proj_name = shell
            .snapshot
            .projects
            .iter()
            .find(|pr| pr.id == pid)
            .map_or_else(|| strings.task_nav_board.to_string(), |pr| pr.name.clone());
        let cols = build_kanban_columns(
            &shell.snapshot,
            &pid,
            &shell.tasks_ui.board_filter_query,
            true,
            shell.tasks_ui.board_sort,
        );
        let is_kanban = shell.tasks_ui.board_layout == BoardLayoutMode::Kanban;
        let sel = shell.tasks_ui.selected_task_id.as_deref();

        let board_content: AnyElement = if is_kanban {
            div()
                .flex()
                .flex_wrap()
                .gap(px(10.))
                .children(
                    cols.iter()
                        .enumerate()
                        .map(|(idx, col)| render_kanban_column(idx, col, sel, wstrings, p, cx)),
                )
                .into_any_element()
        } else {
            let mut list = div().flex().flex_col().gap(px(6.));
            for (c_idx, col) in cols.iter().enumerate() {
                for (t_idx, t) in col.tasks.iter().enumerate() {
                    list = list.child(render_kanban_card(c_idx, t_idx, t, sel, p, cx));
                }
            }
            list.into_any_element()
        };

        div()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(render_board_project_header(
                proj_name, shell, is_kanban, strings, p, cx,
            ))
            .child(render_quick_add_bar(shell, Some(pid), strings, p, cx))
            .child(board_content)
            .into_any_element()
    } else {
        div()
            .flex_1()
            .p(px(24.))
            .rounded(px(10.))
            .bg(p.card)
            .border_1()
            .border_color(p.border)
            .text_size(px(FS_SM))
            .text_color(p.muted_fg)
            .child(strings.board_select_project_hint)
            .into_any_element()
    };

    div()
        .w_full()
        .flex()
        .gap(px(16.))
        .child(proj_sidebar)
        .child(right_body)
        .into_any_element()
}
