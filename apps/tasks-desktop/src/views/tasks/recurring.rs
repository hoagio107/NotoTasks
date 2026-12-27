use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::TaskContextMenuState;
use crate::shell::ui_kit::{count_square_badge, empty_state_hero, tinted_badge};
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette, priority_color};
use crate::views::tasks::timeline::render_fern_list_header;
use crate::views::tasks::toolbar::{render_task_toolbar, render_task_toolbar_popover};
use chrono::{Local, NaiveDate};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div,
};
use notoplus_domain::filters::is_task_overdue;
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for};
use notoplus_domain::models::{
    DateFormatMode, Priority, TaskRecord, TaskSortOption, TaskViewPrefs,
};
use notoplus_domain::recurrence::{
    format_repeat_summary, has_explicit_time, local_hh_mm, local_ms_to_naive_date,
};
use notoplus_domain::tasks_analytics::{
    RecurringSeriesSnapshot, collect_recurring_series_snapshot, partition_recurring_tasks,
};

fn matches_recurring_filters(task: &TaskRecord, query: &str, vp: &TaskViewPrefs) -> bool {
    let q = query.trim().to_lowercase();
    if !q.is_empty() && !task.title.to_lowercase().contains(&q) {
        return false;
    }
    let prio = task.priority.unwrap_or(Priority::None);
    if !vp.filter_priorities.is_empty() && !vp.filter_priorities.contains(&prio) {
        return false;
    }
    if !vp.filter_project_ids.is_empty()
        && !task
            .project_id
            .as_ref()
            .is_some_and(|pid| vp.filter_project_ids.contains(pid))
    {
        return false;
    }
    if !vp.filter_tags.is_empty() {
        let task_tags = task.tags.as_deref().unwrap_or(&[]);
        let hit = vp.filter_tags.iter().any(|ft| {
            let clean = ft.trim().trim_start_matches('#').to_lowercase();
            task_tags
                .iter()
                .any(|rt| rt.trim().trim_start_matches('#').to_lowercase() == clean)
        });
        if !hit {
            return false;
        }
    }
    true
}

fn sort_recurring_items(items: &mut [TaskRecord], sort_by: TaskSortOption) {
    match sort_by {
        TaskSortOption::Default => {}
        TaskSortOption::TimeAsc => {
            items.sort_by_key(|t| t.scheduled_date.or(t.due_date).unwrap_or(i64::MAX));
        }
        TaskSortOption::TimeDesc => items.sort_by_key(|t| {
            std::cmp::Reverse(t.scheduled_date.or(t.due_date).unwrap_or(i64::MIN))
        }),
        TaskSortOption::NameAsc => items.sort_by_key(|t| t.title.to_lowercase()),
        TaskSortOption::NameDesc => {
            items.sort_by_key(|t| std::cmp::Reverse(t.title.to_lowercase()));
        }
        TaskSortOption::PriorityDesc => {
            items.sort_by_key(|t| std::cmp::Reverse(t.priority.unwrap_or(Priority::None).weight()));
        }
        TaskSortOption::PriorityAsc => {
            items.sort_by_key(|t| t.priority.unwrap_or(Priority::None).weight());
        }
    }
}

fn format_occurrence_date(
    task: &TaskRecord,
    today: NaiveDate,
    date_format: DateFormatMode,
    strings: &DesktopStrings,
) -> Option<String> {
    let ms = task.due_date.or(task.scheduled_date)?;
    let day = local_ms_to_naive_date(ms);
    let mut label = if day == today {
        strings.smart_today.to_string()
    } else {
        date_format.format_naive_date(day)
    };
    if task.has_time.unwrap_or(false) || has_explicit_time(ms) {
        let (hour, min) = local_hh_mm(ms);
        label = format!("{label} {hour:02}:{min:02}");
    }
    Some(label)
}

fn format_series_progress_badge(task: &TaskRecord, series: &RecurringSeriesSnapshot) -> String {
    if let Some(limit) = task
        .repeat_config
        .as_ref()
        .and_then(|cfg| cfg.end_occurrences)
    {
        format!("{}/{limit}", series.completed_count)
    } else if series.completed_count > 0 {
        format!("✓ {}", series.completed_count)
    } else {
        format!("{}×", series.total_spawned_count)
    }
}

fn render_upcoming_child_row(
    head: &TaskRecord,
    date: NaiveDate,
    row_id: SharedString,
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let head_id = head.id.clone();
    let virtual_id = format!("virtual:{}:{}", head.id, date.format("%Y-%m-%d"));
    let mut date_lbl = shell.prefs.date_format.format_naive_date(date);
    if let Some(ms) = head.due_date.or(head.scheduled_date)
        && (head.has_time.unwrap_or(false) || has_explicit_time(ms))
    {
        let (hour, min) = local_hh_mm(ms);
        date_lbl = format!("{date_lbl} {hour:02}:{min:02}");
    }

    div()
        .id(row_id)
        .w_full()
        .h(px(36.))
        .flex_shrink_0()
        .px(px(10.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.select_task(Some(head_id.clone()), inner_cx);
        }))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .id(SharedString::from(format!("rec-vchk-{virtual_id}")))
                        .size(px(15.))
                        .flex_shrink_0()
                        .rounded(px(4.))
                        .border_1()
                        .border_color(p.line_strong())
                        .cursor_pointer()
                        .hover(move |s| s.border_color(p.primary))
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            inner_cx.stop_propagation();
                            this.toggle_task_done(&virtual_id, inner_cx);
                        })),
                )
                .child(svg_icon("icons/calendar.svg", 13.0, p.muted_fg))
                .child(
                    div()
                        .truncate()
                        .text_size(px(FS_XS))
                        .text_color(p.body_fg())
                        .child(date_lbl),
                ),
        )
        .child(tinted_badge(strings.recurring_upcoming_badge, p.info(), p))
        .into_any_element()
}

fn render_concrete_child_row(
    child: &TaskRecord,
    is_head: bool,
    row_id: SharedString,
    shell: &NotoShell,
    today: NaiveDate,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let cid_sel = child.id.clone();
    let cid_chk = child.id.clone();
    let is_sel = shell.tasks_ui.selected_task_id.as_deref() == Some(child.id.as_str());
    let now_ms = Local::now().timestamp_millis();
    let overdue = is_task_overdue(child, today, now_ms);
    let date_lbl = format_occurrence_date(child, today, shell.prefs.date_format, strings)
        .unwrap_or_else(|| child.title.clone());

    let (status_lbl, status_col) = if child.is_cancelled() {
        (strings.smart_wont_do, p.muted_fg)
    } else if child.completed {
        (strings.recurring_done_badge, p.success())
    } else if overdue {
        (strings.task_nav_overdue, p.destructive)
    } else if is_head {
        (strings.recurring_current_badge, p.readable_accent)
    } else {
        (strings.recurring_upcoming_badge, p.info())
    };

    div()
        .id(row_id)
        .w_full()
        .h(px(36.))
        .flex_shrink_0()
        .px(px(10.))
        .rounded(px(6.))
        .bg(if is_sel {
            p.selected
        } else {
            gpui::transparent_black()
        })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .cursor_pointer()
        .hover(move |s| if is_sel { s } else { s.bg(p.wash()) })
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.select_task(Some(cid_sel.clone()), inner_cx);
        }))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .id(SharedString::from(format!("rec-cchk-{}", child.id)))
                        .size(px(15.))
                        .flex_shrink_0()
                        .rounded(px(4.))
                        .border_1()
                        .border_color(if child.completed {
                            p.primary
                        } else {
                            p.line_strong()
                        })
                        .bg(if child.completed {
                            p.primary
                        } else {
                            gpui::transparent_black()
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            inner_cx.stop_propagation();
                            this.toggle_task_done(&cid_chk, inner_cx);
                        }))
                        .when(child.completed, |el| {
                            el.child(svg_icon("icons/check.svg", 9.0, p.primary_fg))
                        }),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(FS_XS))
                        .font_weight(if is_head && !child.completed {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if child.completed || child.is_cancelled() {
                            p.muted_fg
                        } else {
                            p.foreground
                        })
                        .when(
                            child.completed || child.is_cancelled(),
                            Styled::line_through,
                        )
                        .child(date_lbl),
                ),
        )
        .child(tinted_badge(status_lbl, status_col, p))
        .into_any_element()
}

fn render_series_children_drawer(
    head: &TaskRecord,
    series: &RecurringSeriesSnapshot,
    prefix: &'static str,
    idx: usize,
    shell: &NotoShell,
    today: NaiveDate,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let mut tree = div()
        .w_full()
        .pl(px(28.))
        .pr(px(8.))
        .pb(px(8.))
        .flex()
        .flex_col();

    let mut inner = div()
        .w_full()
        .pl(px(10.))
        .border_l_2()
        .border_color(p.hairline)
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .px(px(10.))
                .py(px(4.))
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(format!(
                    "{} ({})",
                    strings.recurring_occurrences_label,
                    series.concrete_occurrences.len() + series.upcoming_dates.len()
                )),
        );

    for (u_idx, &up_date) in series.upcoming_dates.iter().enumerate() {
        inner = inner.child(render_upcoming_child_row(
            head,
            up_date,
            SharedString::from(format!("{prefix}-{idx}-up-{u_idx}")),
            shell,
            strings,
            p,
            cx,
        ));
    }

    for (c_idx, child) in series.concrete_occurrences.iter().enumerate() {
        inner = inner.child(render_concrete_child_row(
            child,
            child.id == head.id,
            SharedString::from(format!("{prefix}-{idx}-ch-{c_idx}")),
            shell,
            today,
            p,
            cx,
        ));
    }

    tree = tree.child(inner);
    tree.into_any_element()
}

fn render_recurring_head_right(
    shell: &NotoShell,
    task: &TaskRecord,
    series: &RecurringSeriesSnapshot,
    today: NaiveDate,
    strings: &DesktopStrings,
    p: NotoPalette,
) -> AnyElement {
    let now_ms = Local::now().timestamp_millis();
    let overdue = is_task_overdue(task, today, now_ms);
    let rule_text = task
        .repeat_config
        .as_ref()
        .map_or_else(String::new, |cfg| format_repeat_summary(cfg, shell.locale));
    let next_date_text = format_occurrence_date(task, today, shell.prefs.date_format, strings);
    let progress_text = format_series_progress_badge(task, series);

    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .px(px(6.))
                .py(px(2.))
                .rounded(px(5.))
                .bg(p.muted)
                .text_size(px(12.))
                .text_color(p.muted_fg)
                .child(progress_text),
        )
        .when_some(next_date_text, |el, dl| {
            el.child(
                div()
                    .text_size(px(FS_XS))
                    .text_color(if task.completed {
                        p.muted_fg
                    } else if overdue {
                        p.destructive
                    } else {
                        p.readable_accent
                    })
                    .child(dl),
            )
        })
        .child(tinted_badge(rule_text, p.info(), p))
        .into_any_element()
}

fn render_recurring_head_left(
    prefix: &'static str,
    idx: usize,
    task: &TaskRecord,
    series_id: &str,
    is_expanded: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let sid_toggle = series_id.to_string();
    let tid_chk = task.id.clone();
    let prio = task.priority.unwrap_or(Priority::None);
    let prio_col = priority_color(prio, p);

    div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .id(SharedString::from(format!("{prefix}-exp-{idx}")))
                .size(px(22.))
                .flex_shrink_0()
                .rounded(px(5.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash_strong()))
                .on_click(cx.listener(move |this, _, _, c| {
                    c.stop_propagation();
                    if !this.tasks_ui.expanded_recurring_series.remove(&sid_toggle) {
                        this.tasks_ui
                            .expanded_recurring_series
                            .insert(sid_toggle.clone());
                    }
                    c.notify();
                }))
                .child(svg_icon(
                    if is_expanded {
                        "icons/chevron-down.svg"
                    } else {
                        "icons/chevron-right.svg"
                    },
                    13.0,
                    p.muted_fg,
                )),
        )
        .child(
            div()
                .id(SharedString::from(format!("{prefix}-chk-{idx}")))
                .size(px(16.))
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
                    el.child(svg_icon("icons/check.svg", 10.0, p.primary_fg))
                }),
        )
        .child(svg_icon("icons/repeat.svg", 14.0, p.readable_accent))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if task.completed {
                    p.muted_fg
                } else {
                    p.foreground
                })
                .when(task.completed, Styled::line_through)
                .child(task.title.clone()),
        )
        .into_any_element()
}

fn render_recurring_series_item(
    shell: &NotoShell,
    prefix: &'static str,
    idx: usize,
    task: &TaskRecord,
    today: NaiveDate,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let series = collect_recurring_series_snapshot(&shell.snapshot, task, today, 3);
    let is_expanded = shell
        .tasks_ui
        .expanded_recurring_series
        .contains(&series.series_id);
    let tid_sel = task.id.clone();
    let tid_ctx = task.id.clone();
    let is_sel = shell.tasks_ui.selected_task_id.as_deref() == Some(task.id.as_str());

    let head_row = div()
        .id(SharedString::from(format!("{prefix}-{idx}")))
        .w_full()
        .h(px(44.))
        .flex_shrink_0()
        .px(px(10.))
        .rounded(px(6.))
        .bg(if is_sel {
            p.selected
        } else {
            gpui::transparent_black()
        })
        .border_b_1()
        .border_color(if is_sel || is_expanded {
            gpui::transparent_black()
        } else {
            p.hairline
        })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .cursor_pointer()
        .hover(move |s| if is_sel { s } else { s.bg(p.wash()) })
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
        .child(render_recurring_head_left(
            prefix,
            idx,
            task,
            &series.series_id,
            is_expanded,
            p,
            cx,
        ))
        .child(render_recurring_head_right(
            shell, task, &series, today, strings, p,
        ));

    let mut wrapper = div()
        .w_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .child(head_row);
    if is_expanded {
        wrapper = wrapper.child(render_series_children_drawer(
            task, &series, prefix, idx, shell, today, p, cx,
        ));
    }
    wrapper.into_any_element()
}

fn render_recurring_list(
    shell: &NotoShell,
    prefix: &'static str,
    items: &[TaskRecord],
    today: NaiveDate,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut col = div().w_full().flex().flex_col();
    for (idx, t) in items.iter().enumerate() {
        col = col.child(render_recurring_series_item(
            shell, prefix, idx, t, today, p, cx,
        ));
    }
    col.into_any_element()
}

fn render_recurring_grouped_body(
    shell: &NotoShell,
    active: &[TaskRecord],
    ended: &[TaskRecord],
    today: NaiveDate,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut sections = div().w_full().flex().flex_col().gap(px(14.));
    if !active.is_empty() {
        sections = sections
            .child(
                div()
                    .px(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.heading_fg())
                            .child(strings.recurring_active_heading),
                    )
                    .child(count_square_badge(active.len(), false, p)),
            )
            .child(render_recurring_list(
                shell, "rec-act", active, today, p, cx,
            ));
    }
    if !ended.is_empty() {
        sections = sections
            .child(
                div()
                    .pt(px(6.))
                    .px(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.muted_fg)
                            .child(strings.recurring_ended_heading),
                    )
                    .child(count_square_badge(ended.len(), false, p)),
            )
            .child(render_recurring_list(shell, "rec-end", ended, today, p, cx));
    }
    sections.into_any_element()
}

pub(crate) fn render_recurring_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let today = Local::now().date_naive();
    let overview = partition_recurring_tasks(&shell.snapshot);
    let q = &shell.tasks_ui.task_search_query;
    let vp = &shell.prefs.task_view_prefs;
    let mut active: Vec<TaskRecord> = overview
        .active
        .into_iter()
        .filter(|t| matches_recurring_filters(t, q, vp))
        .collect();
    let mut ended: Vec<TaskRecord> = if vp.show_completed {
        overview
            .ended
            .into_iter()
            .filter(|t| matches_recurring_filters(t, q, vp))
            .collect()
    } else {
        Vec::new()
    };
    sort_recurring_items(&mut active, vp.sort_by);
    sort_recurring_items(&mut ended, vp.sort_by);

    let total = active.len() + ended.len();
    let trailing = render_task_toolbar(shell, "rec", p, cx);

    let body: AnyElement = if total == 0 {
        empty_state_hero(
            "icons/repeat.svg",
            strings.task_nav_recurring,
            strings.empty_tasks_preview,
            None,
            p,
        )
    } else if shell.tasks_ui.recurring_group_by_status {
        render_recurring_grouped_body(shell, &active, &ended, today, strings, p, cx)
    } else {
        let mut flat = active;
        flat.extend(ended);
        render_recurring_list(shell, "rec-flat", &flat, today, p, cx)
    };

    let mut page = div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .child(render_fern_list_header(
            shell,
            strings.task_nav_recurring,
            Some(total.to_string()),
            trailing,
            p,
            cx,
        ))
        .child(
            div()
                .id("recurring-list-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .px(px(16.))
                .py(px(8.))
                .pb(px(48.))
                .child(body),
        );
    if let Some(pop) = render_task_toolbar_popover(shell, "rec", 52.0, p, cx) {
        page = page.child(pop);
    }
    page.into_any_element()
}
