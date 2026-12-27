use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::{
    BoardLayoutMode, InlineSectionQuickAddTarget, TaskContextMenuState,
};
use crate::shell::ui_kit::{
    arke_icon_btn, arke_primary_btn, arke_quiet_btn, arke_segment_item, arke_segmented_track,
    with_tooltip,
};
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette, hsla_from_hex, priority_color};
use crate::views::tasks::task_row::{render_task_row, resolved_tag_color};
use crate::views::tasks::timeline::render_fern_list_header;
use crate::views::tasks::toolbar::{
    render_bulk_action_bar, render_task_toolbar, render_task_toolbar_popover,
};
use chrono::Local;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, AppContext as _, Context, FontWeight, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Window, div,
};
use gpui_component::input::Input;
use notoplus_domain::filters::{
    apply_task_view_filters_and_sort, filter_tasks_for_view, is_task_overdue,
};
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::{
    DateFormatMode, LocaleMode, Priority, ProjectRecord, TaskRecord, WidgetViewMode,
};
use notoplus_domain::recurrence::{has_explicit_time, local_hh_mm, local_ms_to_naive_date};
use notoplus_domain::tasks_ops::sections_for_project;

#[derive(Clone)]
struct DraggedBoardTaskId(String);

struct DragCardGhost {
    label: String,
    p: NotoPalette,
}

impl Render for DragCardGhost {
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

pub(crate) fn project_icon_path(icon: Option<&str>) -> &'static str {
    match icon {
        Some("star") => "icons/star.svg",
        Some("zap") => "icons/zap.svg",
        Some("book") => "icons/book.svg",
        Some("code") => "icons/code.svg",
        Some("inbox") => "icons/inbox.svg",
        Some("calendar") => "icons/calendar.svg",
        Some("flag") => "icons/flag.svg",
        Some("home") => "icons/home.svg",
        Some("briefcase") => "icons/briefcase.svg",
        Some("heart") => "icons/heart.svg",
        Some("target") => "icons/target.svg",
        Some("rocket") => "icons/rocket.svg",
        Some("bulb") => "icons/bulb.svg",
        Some("shopping-cart") => "icons/shopping-cart.svg",
        Some("music") => "icons/music.svg",
        _ => "icons/folder.svg",
    }
}

fn format_card_date(task: &TaskRecord, date_format: DateFormatMode) -> Option<String> {
    let ms = task.scheduled_date.or(task.due_date)?;
    let d = local_ms_to_naive_date(ms);
    let mut s = date_format.format_short_day_month(d);
    if task.has_time.unwrap_or(false) || has_explicit_time(ms) {
        let (h, m) = local_hh_mm(ms);
        s = format!("{s} {h:02}:{m:02}");
    }
    Some(s)
}

fn render_kanban_card_footer(
    shell: &NotoShell,
    task: &TaskRecord,
    p: NotoPalette,
) -> Option<AnyElement> {
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let overdue = is_task_overdue(task, today, now_ms);
    let date_lbl = format_card_date(task, shell.prefs.date_format);

    let mut done = 0usize;
    let mut total = 0usize;
    for c in &shell.snapshot.tasks {
        if c.parent_id.as_deref() == Some(task.id.as_str()) && !c.is_cancelled() && !c.is_trashed()
        {
            total += 1;
            if c.completed {
                done += 1;
            }
        }
    }
    let sub_counts = (total > 0).then(|| format!("{done}/{total}"));
    let tags = task.tags.as_deref().unwrap_or(&[]);
    if date_lbl.is_none() && tags.is_empty() && sub_counts.is_none() {
        return None;
    }

    let mut foot = div()
        .pl(px(23.))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.));
    if let Some(dl) = date_lbl {
        foot = foot.child(
            div()
                .text_size(px(12.5))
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
                    .h(px(21.))
                    .px(px(7.))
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
    Some(foot.into_any_element())
}

fn render_kanban_card(
    shell: &NotoShell,
    task: &TaskRecord,
    idx: usize,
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
        .id(SharedString::from(format!("kb-card-{}-{idx}", task.id)))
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
        .on_drag(DraggedBoardTaskId(tid_drag), move |_, _, _, inner_cx| {
            inner_cx.new(|_| DragCardGhost {
                label: drag_title.clone(),
                p,
            })
        })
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
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(8.))
                .child(
                    div()
                        .id(SharedString::from(format!("kb-chk-{}-{idx}", task.id)))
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
        .children(render_kanban_card_footer(shell, task, p))
        .into_any_element()
}

struct KanbanColumnSpec<'a> {
    project_id: &'a str,
    section_id: Option<&'a str>,
    title: String,
    tasks: &'a [&'a TaskRecord],
    col_idx: usize,
}

fn render_section_col_header(
    shell: &NotoShell,
    spec: &KanbanColumnSpec<'_>,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_renaming = spec.section_id.is_some()
        && shell.tasks_ui.renaming_section_id.as_deref() == spec.section_id;
    let col_idx = spec.col_idx;
    if is_renaming {
        return div()
            .w_full()
            .h(px(34.))
            .px(px(4.))
            .flex()
            .items_center()
            .gap(px(4.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(Input::new(&shell.tasks_ui.rename_section_input)),
            )
            .child(
                arke_primary_btn(SharedString::from(format!("sec-ren-ok-{col_idx}")), p)
                    .w(px(26.))
                    .h(px(26.))
                    .px_0()
                    .on_click(cx.listener(|this, _, _, c| {
                        this.submit_rename_section_from_input(c);
                    }))
                    .child(svg_icon("icons/check.svg", 12.0, p.primary_fg)),
            )
            .into_any_element();
    }

    let sec_for_ren = spec.section_id.map(str::to_string);
    let cur_title_ren = spec.title.clone();
    let sec_for_del = spec.section_id.map(str::to_string);
    div()
        .w_full()
        .h(px(34.))
        .px(px(6.))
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
                .gap(px(6.))
                .child(
                    div()
                        .truncate()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.heading_fg())
                        .child(spec.title.clone()),
                )
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(spec.tasks.len().to_string()),
                ),
        )
        .when(spec.section_id.is_some(), |el| {
            el.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .child(with_tooltip(
                        div()
                            .id(SharedString::from(format!("sec-ren-btn-{col_idx}")))
                            .size(px(22.))
                            .rounded(px(5.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(p.wash()))
                            .on_click(cx.listener(move |this, _, win, c| {
                                if let Some(sid) = sec_for_ren.clone() {
                                    this.tasks_ui.renaming_section_id = Some(sid);
                                    let name = cur_title_ren.clone();
                                    this.tasks_ui.rename_section_input.update(c, |st, ic| {
                                        st.set_value(name, win, ic);
                                        st.focus(win, ic);
                                    });
                                    c.notify();
                                }
                            }))
                            .child(svg_icon("icons/pencil.svg", 12.0, p.muted_fg)),
                        strings.section_rename_action,
                    ))
                    .child(with_tooltip(
                        div()
                            .id(SharedString::from(format!("sec-del-btn-{col_idx}")))
                            .size(px(22.))
                            .rounded(px(5.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(p.destructive_soft()))
                            .on_click(cx.listener(move |this, _, _, c| {
                                if let Some(sid) = sec_for_del.as_deref() {
                                    this.delete_project_section(sid, c);
                                }
                            }))
                            .child(svg_icon("icons/trash.svg", 12.0, p.destructive)),
                        strings.section_delete_action,
                    )),
            )
        })
        .into_any_element()
}

fn render_section_col_footer(
    shell: &NotoShell,
    spec: &KanbanColumnSpec<'_>,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_adding_task = shell
        .tasks_ui
        .inline_section_quick_add
        .as_ref()
        .is_some_and(|target| target.as_option() == spec.section_id);
    let col_idx = spec.col_idx;
    if is_adding_task {
        let add_sec_key = spec.section_id.map(str::to_string);
        let pid_add = spec.project_id.to_string();
        return div()
            .pt(px(6.))
            .flex()
            .items_center()
            .gap(px(4.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(Input::new(&shell.tasks_ui.inline_section_task_input)),
            )
            .child(
                arke_primary_btn(SharedString::from(format!("kb-add-go-{col_idx}")), p)
                    .w(px(28.))
                    .h(px(28.))
                    .px_0()
                    .on_click(cx.listener(move |this, _, win, c| {
                        this.submit_inline_section_task(&pid_add, add_sec_key.clone(), win, c);
                    }))
                    .child(svg_icon("icons/check.svg", 12.0, p.primary_fg)),
            )
            .into_any_element();
    }

    let target_open = InlineSectionQuickAddTarget::from_section(spec.section_id);
    div()
        .id(SharedString::from(format!("kb-add-open-{col_idx}")))
        .mt(px(4.))
        .h(px(32.))
        .px(px(8.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .on_click(cx.listener(move |this, _, win, c| {
            this.tasks_ui.inline_section_quick_add = Some(target_open.clone());
            this.tasks_ui.inline_section_task_input.update(c, |st, ic| {
                st.set_value("", win, ic);
                st.focus(win, ic);
            });
            c.notify();
        }))
        .child(
            div()
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(strings.section_add_task_btn),
        )
        .into_any_element()
}

fn render_kanban_section_column(
    shell: &NotoShell,
    spec: &KanbanColumnSpec<'_>,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let drop_sec = spec.section_id.map(str::to_string);
    let col_idx = spec.col_idx;
    let mut card_stack = div().w_full().flex().flex_col().gap(px(6.));
    for (idx, task) in spec.tasks.iter().enumerate() {
        card_stack = card_stack.child(render_kanban_card(shell, task, idx, p, cx));
    }
    let cards = div()
        .id(SharedString::from(format!("kb-sec-scroll-{col_idx}")))
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
        .child(card_stack);

    div()
        .id(SharedString::from(format!("kb-sec-col-{col_idx}")))
        .w(px(276.))
        .flex_shrink_0()
        .h_full()
        .p(px(8.))
        .rounded(px(10.))
        .bg(p.lists_bg())
        .border_1()
        .border_color(p.hairline)
        .flex()
        .flex_col()
        .gap(px(6.))
        .on_drop(
            cx.listener(move |this, dragged: &DraggedBoardTaskId, _, inner_cx| {
                this.move_task_to_section(&dragged.0, drop_sec.as_deref(), inner_cx);
            }),
        )
        .child(render_section_col_header(shell, spec, strings, p, cx))
        .child(cards)
        .child(render_section_col_footer(shell, spec, strings, p, cx))
        .into_any_element()
}

fn render_new_section_column(
    shell: &NotoShell,
    project_id: &str,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let adding_here = shell.tasks_ui.adding_section_for_project.as_deref() == Some(project_id);
    if adding_here {
        return div()
            .w(px(260.))
            .flex_shrink_0()
            .p(px(10.))
            .rounded(px(10.))
            .bg(p.lists_bg())
            .border_1()
            .border_color(p.ring)
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(Input::new(&shell.tasks_ui.new_section_input))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(6.))
                    .child(
                        arke_quiet_btn("kb-newsec-cancel", false, p)
                            .h(px(28.))
                            .on_click(cx.listener(|this, _, _, c| {
                                this.tasks_ui.adding_section_for_project = None;
                                c.notify();
                            }))
                            .child(
                                div()
                                    .text_size(px(FS_XS))
                                    .text_color(p.muted_fg)
                                    .child(strings.common_cancel_btn),
                            ),
                    )
                    .child(
                        arke_primary_btn("kb-newsec-create", p)
                            .h(px(28.))
                            .on_click(cx.listener(|this, _, win, c| {
                                this.submit_new_section_from_input(win, c);
                            }))
                            .child(
                                div()
                                    .text_size(px(FS_XS))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.primary_fg)
                                    .child(strings.task_quick_add_btn),
                            ),
                    ),
            )
            .into_any_element();
    }

    let pid_new = project_id.to_string();
    div()
        .id("kb-new-section-btn")
        .w(px(240.))
        .flex_shrink_0()
        .h(px(42.))
        .px(px(12.))
        .rounded(px(10.))
        .border_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .on_click(cx.listener(move |this, _, win, c| {
            this.tasks_ui.adding_section_for_project = Some(pid_new.clone());
            this.tasks_ui.new_section_input.update(c, |st, ic| {
                st.set_value("", win, ic);
                st.focus(win, ic);
            });
            c.notify();
        }))
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.muted_fg)
                .child(strings.section_new_btn),
        )
        .into_any_element()
}

fn render_kanban_sections_board(
    shell: &NotoShell,
    project: &ProjectRecord,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let sections = sections_for_project(&shell.snapshot, &project.id);
    let valid_sec_ids: std::collections::HashSet<&str> =
        sections.iter().map(|s| s.id.as_str()).collect();
    let show_done = shell.prefs.task_view_prefs.show_completed;
    let q = shell.tasks_ui.task_search_query.trim().to_lowercase();

    let project_tasks: Vec<&TaskRecord> = shell
        .snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.is_cancelled()
                && !t.is_trashed()
                && t.project_id.as_deref() == Some(project.id.as_str())
                && (show_done || !t.completed)
                && (q.is_empty() || t.title.to_lowercase().contains(&q))
        })
        .collect();

    let unsectioned: Vec<&TaskRecord> = project_tasks
        .iter()
        .copied()
        .filter(|t| {
            t.section_id
                .as_deref()
                .is_none_or(|sid| !valid_sec_ids.contains(sid))
        })
        .collect();

    let mut row = div()
        .id("fern-kanban-hscroll")
        .flex_1()
        .min_h(px(0.))
        .w_full()
        .overflow_x_scroll()
        .px(px(20.))
        .py(px(10.))
        .flex()
        .items_start()
        .gap(px(12.));

    row = row.child(render_kanban_section_column(
        shell,
        &KanbanColumnSpec {
            project_id: &project.id,
            section_id: None,
            title: strings.section_none_label.to_string(),
            tasks: &unsectioned,
            col_idx: 0,
        },
        strings,
        p,
        cx,
    ));

    for (idx, sec) in sections.iter().enumerate() {
        let sec_tasks: Vec<&TaskRecord> = project_tasks
            .iter()
            .copied()
            .filter(|t| t.section_id.as_deref() == Some(sec.id.as_str()))
            .collect();
        row = row.child(render_kanban_section_column(
            shell,
            &KanbanColumnSpec {
                project_id: &project.id,
                section_id: Some(&sec.id),
                title: sec.name.clone(),
                tasks: &sec_tasks,
                col_idx: idx + 1,
            },
            strings,
            p,
            cx,
        ));
    }

    row.child(render_new_section_column(
        shell,
        &project.id,
        strings,
        p,
        cx,
    ))
    .into_any_element()
}

fn render_project_list_mode(
    shell: &NotoShell,
    project: &ProjectRecord,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> (AnyElement, Vec<String>) {
    let wstrings = strings_for(shell.locale);
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let hide_done = !shell.prefs.task_view_prefs.show_completed;
    let view = filter_tasks_for_view(
        &shell.snapshot,
        WidgetViewMode::Project,
        today,
        Some(&project.id),
        hide_done,
        today,
        now_ms,
        wstrings,
    );
    let raw: Vec<_> = view.active.into_iter().chain(view.completed).collect();
    let filtered = apply_task_view_filters_and_sort(
        raw,
        &shell.tasks_ui.task_search_query,
        &shell.prefs.task_view_prefs,
    );
    let visible_ids: Vec<String> = filtered.iter().map(|r| r.source_task_id.clone()).collect();

    let mut list = div().w_full().flex().flex_col();
    if filtered.is_empty() {
        list = list.child(
            div()
                .py(px(56.))
                .text_center()
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(strings.empty_tasks_preview),
        );
    } else {
        for (idx, row) in filtered.iter().enumerate() {
            let selected = shell.tasks_ui.selected_task_id.as_deref() == Some(&row.source_task_id);
            list = list.child(render_task_row(shell, idx, row, selected, p, cx));
        }
    }

    let body = div()
        .flex_1()
        .min_h(px(0.))
        .w_full()
        .flex()
        .flex_col()
        .child(
            div()
                .id("fern-proj-list-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .px(px(16.))
                .pb(px(88.))
                .child(list),
        )
        .into_any_element();
    (body, visible_ids)
}

fn render_board_empty_state(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let create_btn = arke_primary_btn("board-empty-new-proj", p)
        .on_click(cx.listener(|this, _, _, inner_cx| {
            this.open_create_project_modal(inner_cx);
        }))
        .child(svg_icon("icons/plus.svg", 14.0, p.primary_fg))
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.primary_fg)
                .child(strings.board_add_project_btn),
        )
        .into_any_element();

    div()
        .size_full()
        .flex()
        .flex_col()
        .child(render_fern_list_header(
            shell,
            strings.task_nav_board,
            None,
            create_btn,
            p,
            cx,
        ))
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(10.))
                .child(svg_icon("icons/layout-kanban.svg", 34.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.muted_fg)
                        .child(strings.board_select_project_hint),
                ),
        )
        .into_any_element()
}

fn format_project_date_span(project: &ProjectRecord, df: DateFormatMode) -> Option<String> {
    match (project.start_date, project.end_date) {
        (Some(s), Some(e)) => Some(format!(
            "{} – {}",
            df.format_short_day_month(local_ms_to_naive_date(s)),
            df.format_short_day_month(local_ms_to_naive_date(e)),
        )),
        (Some(s), None) => Some(format!(
            "{} →",
            df.format_short_day_month(local_ms_to_naive_date(s))
        )),
        (None, Some(e)) => Some(format!(
            "→ {}",
            df.format_short_day_month(local_ms_to_naive_date(e))
        )),
        (None, None) => None,
    }
}

fn render_project_progress_strip(
    shell: &NotoShell,
    project: &ProjectRecord,
    done: usize,
    total: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let ratio = if total > 0 {
        (f32::from(u16::try_from(done).unwrap_or(0))
            / f32::from(u16::try_from(total).unwrap_or(1)).max(1.0))
        .clamp(0.0, 1.0)
    } else {
        0.0
    };
    let pct = done
        .saturating_mul(100)
        .checked_div(total)
        .unwrap_or(0)
        .min(100);
    let proj_col = project
        .color
        .as_deref()
        .filter(|c| !c.trim().is_empty())
        .map_or(p.primary, hsla_from_hex);
    let fill_col = if total > 0 && done >= total {
        p.success()
    } else {
        proj_col
    };
    let done_label = if shell.locale == LocaleMode::Vi {
        format!("{done}/{total} hoàn thành")
    } else {
        format!("{done}/{total} completed")
    };
    let date_span = format_project_date_span(project, shell.prefs.date_format);
    let pid_dates = project.id.clone();

    div()
        .w_full()
        .px(px(20.))
        .pb(px(12.))
        .border_b_1()
        .border_color(p.hairline)
        .flex()
        .items_center()
        .gap(px(14.))
        .flex_shrink_0()
        .child(
            div()
                .flex_1()
                .h(px(7.))
                .rounded(px(999.))
                .bg(p.foreground.opacity(if p.is_dark { 0.10 } else { 0.08 }))
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .rounded(px(999.))
                        .w(gpui::relative(ratio))
                        .bg(fill_col),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::BOLD)
                        .text_color(if total > 0 { fill_col } else { p.muted_fg })
                        .child(format!("{pct}%")),
                )
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(done_label),
                )
                .child(
                    div()
                        .id("board-proj-dates-pill")
                        .h(px(26.))
                        .px(px(9.))
                        .rounded(px(6.))
                        .bg(p.muted)
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.wash_strong()))
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            this.open_edit_project_modal(&pid_dates, inner_cx);
                        }))
                        .child(svg_icon(
                            "icons/calendar.svg",
                            13.0,
                            if date_span.is_some() {
                                p.readable_accent
                            } else {
                                p.muted_fg
                            },
                        ))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(if date_span.is_some() {
                                    p.body_fg()
                                } else {
                                    p.muted_fg
                                })
                                .child(date_span.unwrap_or_else(|| {
                                    if shell.locale == LocaleMode::Vi {
                                        "Đặt thời gian".to_string()
                                    } else {
                                        "Set dates".to_string()
                                    }
                                })),
                        ),
                ),
        )
        .into_any_element()
}

/// Fern-style Project view: single clean header with `List | Kanban` switcher, Project Progress bar,
/// Custom Sections board, and inline quick add (eliminating the redundant inner project sidebar).
pub(crate) fn render_board_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let active_projects: Vec<&ProjectRecord> = shell
        .snapshot
        .projects
        .iter()
        .filter(|pr| pr.status.as_deref() != Some("archived"))
        .collect();

    let current_proj = shell
        .tasks_ui
        .selected_project_id
        .as_deref()
        .and_then(|pid| shell.snapshot.projects.iter().find(|pr| pr.id == pid))
        .or_else(|| active_projects.first().copied());

    let Some(project) = current_proj else {
        return render_board_empty_state(shell, strings, p, cx);
    };

    let (done, total) = shell.tasks_ui.derived_cache.project_progress(&project.id);
    let is_kanban = shell.tasks_ui.board_layout == BoardLayoutMode::Kanban;
    let pid_menu = project.id.clone();

    let layout_seg = arke_segmented_track(p)
        .child(
            arke_segment_item("board-mode-list", Some("icons/list.svg"), "", !is_kanban, p)
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.prefs.task_view_prefs.kanban_view = false;
                    this.persist_task_view_prefs(inner_cx);
                })),
        )
        .child(
            arke_segment_item(
                "board-mode-kb",
                Some("icons/layout-kanban.svg"),
                "",
                is_kanban,
                p,
            )
            .on_click(cx.listener(|this, _, _, inner_cx| {
                this.prefs.task_view_prefs.kanban_view = true;
                this.persist_task_view_prefs(inner_cx);
            })),
        );

    let edit_tip = if shell.locale == LocaleMode::Vi {
        "Tùy chọn dự án"
    } else {
        "Project options"
    };
    let trailing = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(layout_seg)
        .child(render_task_toolbar(shell, "bd", p, cx))
        .child(with_tooltip(
            arke_icon_btn("board-proj-opts", 30.0, false, p)
                .on_click(
                    cx.listener(move |this, ev: &gpui::ClickEvent, _, inner_cx| {
                        this.tasks_ui.board_ui.project_menu_id = Some(pid_menu.clone());
                        this.tasks_ui.board_ui.project_menu_anchor =
                            Some((f32::from(ev.position().x), f32::from(ev.position().y)));
                        inner_cx.notify();
                    }),
                )
                .child(svg_icon("icons/dots.svg", 16.0, p.body_fg())),
            edit_tip,
        ))
        .into_any_element();

    let (body, visible_ids) = if is_kanban {
        (
            render_kanban_sections_board(shell, project, strings, p, cx),
            Vec::new(),
        )
    } else {
        render_project_list_mode(shell, project, strings, p, cx)
    };

    let mut page = div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .child(render_fern_list_header(
            shell,
            project.name.clone(),
            None,
            trailing,
            p,
            cx,
        ))
        .child(render_project_progress_strip(
            shell, project, done, total, p, cx,
        ))
        .child(body);

    if let Some(bulk) = render_bulk_action_bar(shell, &visible_ids, p, cx) {
        page = page.child(bulk);
    }
    if let Some(pop) = render_task_toolbar_popover(shell, "bd", 52.0, p, cx) {
        page = page.child(pop);
    }
    page.into_any_element()
}
