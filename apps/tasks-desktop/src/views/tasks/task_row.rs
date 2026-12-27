use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::TaskContextMenuState;
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette, hsla_from_hex, priority_color};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, AppContext as _, Context, FontWeight, Hsla, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Window,
    div,
};
use notoplus_domain::filters::ProjectedTaskRow;
use notoplus_domain::models::{Priority, TaskRecord};

#[derive(Clone)]
struct DraggedTimelineTaskId(String);

struct DragTaskRowGhost {
    label: String,
    p: NotoPalette,
}

impl Render for DragTaskRowGhost {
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

const TAG_SWATCH_PALETTE: [&str; 6] = [
    "#3B82F6", "#10B981", "#F59E0B", "#EC4899", "#8B5CF6", "#06B6D4",
];

#[must_use]
pub(crate) fn deterministic_tag_color(tag: &str) -> Hsla {
    let hash: usize = tag.bytes().fold(0_usize, |acc, b| {
        acc.wrapping_mul(31).wrapping_add(usize::from(b))
    });
    hsla_from_hex(TAG_SWATCH_PALETTE[hash % TAG_SWATCH_PALETTE.len()])
}

pub(crate) fn resolved_tag_color(shell: &NotoShell, clean: &str) -> Hsla {
    let key = clean.trim().trim_start_matches('#').to_lowercase();
    shell
        .tasks_ui
        .derived_cache
        .tag_colors
        .get(&key)
        .copied()
        .unwrap_or_else(|| deterministic_tag_color(clean))
}

fn render_inline_expanded_subtasks(
    shell: &NotoShell,
    task_id: &str,
    row_idx: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.prefs.task_view_prefs.show_subtasks
        || !shell.tasks_ui.expanded_task_subtasks.contains(task_id)
    {
        return None;
    }
    let mut children: Vec<&TaskRecord> = shell
        .snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id.as_deref() == Some(task_id) && !t.is_cancelled() && !t.is_trashed())
        .collect();
    if children.is_empty() {
        return None;
    }
    children.sort_by(|a, b| {
        a.order
            .unwrap_or(f64::INFINITY)
            .total_cmp(&b.order.unwrap_or(f64::INFINITY))
    });

    let mut list = div()
        .pl(px(34.))
        .pr(px(10.))
        .pb(px(6.))
        .flex()
        .flex_col()
        .gap(px(4.));
    for (s_idx, sub) in children.into_iter().enumerate() {
        let sid = sub.id.clone();
        let mut lbl = div()
            .flex_1()
            .min_w(px(0.))
            .truncate()
            .text_size(px(FS_XS))
            .text_color(if sub.completed {
                p.muted_fg
            } else {
                p.body_fg()
            });
        if sub.completed {
            lbl = lbl.line_through();
        }
        list = list.child(
            div()
                .id(SharedString::from(format!("row-in-sub-{row_idx}-{s_idx}")))
                .h(px(26.))
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, c| {
                    c.stop_propagation();
                    this.toggle_task_done(&sid, c);
                }))
                .child(
                    div()
                        .size(px(13.))
                        .rounded(px(3.))
                        .bg(if sub.completed {
                            p.primary
                        } else {
                            gpui::transparent_black()
                        })
                        .border_1()
                        .border_color(if sub.completed {
                            p.primary
                        } else {
                            p.line_strong()
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(sub.completed, |el| {
                            el.child(svg_icon("icons/check.svg", 8.0, p.primary_fg))
                        }),
                )
                .child(lbl.child(sub.title.clone())),
        );
    }
    Some(list.into_any_element())
}

fn render_row_subtask_chip(
    shell: &NotoShell,
    idx: usize,
    row: &ProjectedTaskRow,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let sid_exp = row.source_task_id.clone();
    let is_exp = shell
        .tasks_ui
        .expanded_task_subtasks
        .contains(&row.source_task_id);
    div()
        .id(SharedString::from(format!("task-sub-exp-{idx}")))
        .h(px(20.))
        .px(px(5.))
        .rounded(px(4.))
        .bg(if is_exp {
            p.selected
        } else {
            gpui::transparent_black()
        })
        .flex()
        .items_center()
        .gap(px(3.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .on_click(cx.listener(move |this, _, _, c| {
            c.stop_propagation();
            if !this.tasks_ui.expanded_task_subtasks.remove(&sid_exp) {
                this.tasks_ui.expanded_task_subtasks.insert(sid_exp.clone());
            }
            c.notify();
        }))
        .child(svg_icon(
            if is_exp {
                "icons/chevron-down.svg"
            } else {
                "icons/list.svg"
            },
            11.0,
            p.muted_fg,
        ))
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(row.subtask_summary.clone()),
        )
        .into_any_element()
}

fn render_fern_row_meta_right(
    shell: &NotoShell,
    idx: usize,
    row: &ProjectedTaskRow,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let vp = &shell.prefs.task_view_prefs;
    let mut trail = div().flex_none().flex().items_center().gap(px(7.));

    if vp.show_tags {
        for tag in row.tags.iter().take(2) {
            let clean = tag.trim().trim_start_matches('#');
            if !clean.is_empty() {
                let col = resolved_tag_color(shell, clean);
                trail = trail.child(
                    div()
                        .h(px(22.))
                        .px(px(8.))
                        .rounded(px(999.))
                        .bg(col.opacity(if p.is_dark { 0.22 } else { 0.13 }))
                        .flex()
                        .items_center()
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(col)
                        .child(clean.to_string()),
                );
            }
        }
    }

    if vp.show_subtasks && !row.subtask_summary.is_empty() {
        trail = trail.child(render_row_subtask_chip(shell, idx, row, p, cx));
    }

    if vp.show_projects && !row.project_name.is_empty() {
        let proj_label = div()
            .max_w(px(110.))
            .truncate()
            .text_size(px(FS_XS))
            .text_color(p.muted_fg)
            .child(row.project_name.clone());
        if let Some(pid) = row.project_id.clone() {
            trail = trail.child(
                div()
                    .id(SharedString::from(format!("task-proj-{idx}")))
                    .cursor_pointer()
                    .hover(move |s| s.text_color(p.foreground))
                    .on_click(cx.listener(move |this, _, _, inner_cx| {
                        inner_cx.stop_propagation();
                        this.jump_to_project_board(&pid, inner_cx);
                    }))
                    .child(proj_label),
            );
        } else {
            trail = trail.child(proj_label);
        }
    }

    if row.has_repeat {
        trail = trail.child(svg_icon("icons/repeat.svg", 12.0, p.muted_fg));
    }
    if row.has_reminder {
        if row.has_alarm {
            trail = trail.child(svg_icon("icons/alarm.svg", 12.0, p.warning()));
        } else {
            trail = trail.child(svg_icon("icons/bell.svg", 12.0, p.muted_fg));
        }
    }

    let due_text = match (row.date_label.is_empty(), row.time_label.is_empty()) {
        (true, true) => String::new(),
        (false, true) => row.date_label.clone(),
        (true, false) => row.time_label.clone(),
        (false, false) => format!("{} {}", row.date_label, row.time_label),
    };
    if !due_text.is_empty() {
        let due_col = if row.completed {
            p.muted_fg
        } else if row.is_overdue() {
            p.destructive
        } else {
            p.readable_accent
        };
        trail = trail.child(
            div()
                .text_size(px(FS_XS))
                .font_weight(if row.is_overdue() && !row.completed {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(due_col)
                .child(due_text),
        );
    }

    trail.into_any_element()
}

fn render_fern_checkbox(
    shell: &NotoShell,
    idx: usize,
    row: &ProjectedTaskRow,
    bulk_selected: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let source_id_bulk = row.source_task_id.clone();
    let toggle_id = if row.is_virtual() {
        row.id.clone()
    } else {
        row.source_task_id.clone()
    };
    let completed = row.completed;
    let prio_col = priority_color(row.priority, p);
    let border_col = if completed {
        p.primary
    } else if row.priority != Priority::None {
        prio_col
    } else {
        p.line_strong()
    };

    let mut checks = div().flex_none().flex().items_center().gap(px(8.));
    if shell.tasks_ui.is_selecting_mode && !row.is_virtual() {
        checks = checks.child(
            div()
                .id(SharedString::from(format!("task-bulk-chk-{idx}")))
                .size(px(15.))
                .rounded(px(4.))
                .bg(if bulk_selected {
                    p.primary
                } else {
                    gpui::transparent_black()
                })
                .border_1()
                .border_color(if bulk_selected {
                    p.primary
                } else {
                    p.line_strong()
                })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, c| {
                    c.stop_propagation();
                    this.toggle_bulk_task_selection(&source_id_bulk, c);
                }))
                .when(bulk_selected, |el| {
                    el.child(svg_icon("icons/check.svg", 9.0, p.primary_fg))
                }),
        );
    }

    let chk = div()
        .id(SharedString::from(format!("task-check-{idx}")))
        .size(px(16.))
        .rounded(px(4.))
        .bg(if completed {
            p.primary
        } else if row.priority != Priority::None {
            prio_col.opacity(0.08)
        } else {
            gpui::transparent_black()
        })
        .when(
            !completed && row.priority != Priority::None,
            Styled::border_2,
        )
        .when(
            completed || row.priority == Priority::None,
            Styled::border_1,
        )
        .border_color(border_col)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            inner_cx.stop_propagation();
            this.toggle_task_done(&toggle_id, inner_cx);
        }))
        .when(completed, |el| {
            el.child(svg_icon("icons/check.svg", 10.0, p.primary_fg))
        });

    checks.child(chk).into_any_element()
}

fn render_task_main_line(
    shell: &NotoShell,
    idx: usize,
    row: &ProjectedTaskRow,
    bulk_selected: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .w_full()
        .h(px(42.))
        .px(px(10.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(10.))
                .child(render_fern_checkbox(shell, idx, row, bulk_selected, p, cx))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .text_color(if row.completed {
                            p.muted_fg
                        } else {
                            p.foreground
                        })
                        .when(row.completed, Styled::line_through)
                        .child(row.title.clone()),
                ),
        )
        .child(render_fern_row_meta_right(shell, idx, row, p, cx))
        .into_any_element()
}

pub(crate) fn render_task_row(
    shell: &NotoShell,
    idx: usize,
    row: &ProjectedTaskRow,
    is_selected: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_virtual = row.is_virtual();
    let allow_drag = !is_virtual
        && shell.prefs.task_view_prefs.sort_by == notoplus_domain::models::TaskSortOption::Default;
    let action_id_ctx = if is_virtual {
        row.id.clone()
    } else {
        row.source_task_id.clone()
    };
    let source_id_select = row.source_task_id.clone();
    let source_id_drag = row.source_task_id.clone();
    let source_id_drop = row.source_task_id.clone();
    let drag_title = row.title.clone();
    let bulk_selected = shell
        .tasks_ui
        .selected_task_ids
        .contains(&row.source_task_id);
    let active_bg = bulk_selected || is_selected;

    let inline_subs = render_inline_expanded_subtasks(shell, &row.source_task_id, idx, p, cx);
    let desc_preview = (shell.prefs.task_view_prefs.show_descriptions && inline_subs.is_none())
        .then_some(row.description.as_deref())
        .flatten()
        .map(|desc| {
            div()
                .pl(px(36.))
                .pr(px(12.))
                .pb(px(6.))
                .mt(px(-4.))
                .truncate()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(desc.lines().next().unwrap_or_default().to_string())
        });

    let mut wrapper = div()
        .id(SharedString::from(format!("task-row-{idx}")))
        .w_full()
        .rounded(px(6.))
        .bg(if active_bg {
            p.selected
        } else {
            gpui::transparent_black()
        })
        .border_b_1()
        .border_color(if active_bg {
            gpui::transparent_black()
        } else {
            p.hairline
        })
        .flex()
        .flex_col()
        .cursor_pointer()
        .hover(move |s| if active_bg { s } else { s.bg(p.wash()) })
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, ev: &gpui::MouseDownEvent, _, c| {
                c.stop_propagation();
                this.tasks_ui.context_menu = Some(TaskContextMenuState {
                    task_id: action_id_ctx.clone(),
                    anchor_x: f32::from(ev.position.x),
                    anchor_y: f32::from(ev.position.y),
                    active_sub: None,
                    draft_tags: Vec::new(),
                });
                c.notify();
            }),
        )
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            if this.tasks_ui.is_selecting_mode {
                this.toggle_bulk_task_selection(&source_id_select, inner_cx);
            } else {
                this.select_task(Some(source_id_select.clone()), inner_cx);
            }
        }))
        .child(render_task_main_line(shell, idx, row, bulk_selected, p, cx))
        .children(desc_preview)
        .children(inline_subs);

    if allow_drag {
        wrapper = wrapper
            .on_drag(
                DraggedTimelineTaskId(source_id_drag),
                move |_, _, _, inner_cx| {
                    inner_cx.new(|_| DragTaskRowGhost {
                        label: drag_title.clone(),
                        p,
                    })
                },
            )
            .on_drop(
                cx.listener(move |this, dragged: &DraggedTimelineTaskId, _, c| {
                    this.reorder_sibling_tasks(&dragged.0, &source_id_drop, None, c);
                }),
            );
    }
    wrapper.into_any_element()
}
