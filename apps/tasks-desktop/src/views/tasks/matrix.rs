use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette, priority_color};
use crate::views::tasks::task_row::resolved_tag_color;
use chrono::Local;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, AppContext as _, Context, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Window, div,
};
use notoplus_domain::filters::is_task_overdue;
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for};
use notoplus_domain::models::{Priority, TaskRecord};
use notoplus_domain::recurrence::{has_explicit_time, local_hh_mm, local_ms_to_naive_date};
use notoplus_domain::tasks_ops::{MatrixQuadrant, classify_matrix_quadrant};
use std::collections::BTreeMap;

#[derive(Clone)]
struct DraggedMatrixTaskId(String);

struct DragMatrixGhost {
    label: String,
    p: NotoPalette,
}

impl Render for DragMatrixGhost {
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

fn quadrant_meta(
    q: MatrixQuadrant,
    strings: &DesktopStrings,
    p: NotoPalette,
) -> (&'static str, &'static str, Hsla) {
    match q {
        MatrixQuadrant::UrgentImportant => ("I", strings.matrix_q1_title, p.destructive),
        MatrixQuadrant::NotUrgentImportant => ("II", strings.matrix_q2_title, p.warning()),
        MatrixQuadrant::UrgentNotImportant => ("III", strings.matrix_q3_title, p.info()),
        MatrixQuadrant::NotUrgentNotImportant => ("IV", strings.matrix_q4_title, p.success()),
    }
}

fn render_matrix_row_meta(
    shell: &NotoShell,
    task: &TaskRecord,
    project_label: &str,
    p: NotoPalette,
) -> AnyElement {
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let overdue = is_task_overdue(task, today, now_ms);
    let date_text = task.due_date.or(task.scheduled_date).map(|ms| {
        let day = local_ms_to_naive_date(ms);
        let mut label = if day == today {
            desktop_strings_for(shell.locale).smart_today.to_string()
        } else {
            shell.prefs.date_format.format_short_day_month(day)
        };
        if task.has_time.unwrap_or(false) || has_explicit_time(ms) {
            let (hour, min) = local_hh_mm(ms);
            label = format!("{label} {hour:02}:{min:02}");
        }
        label
    });
    let first_tag = task
        .tags
        .as_deref()
        .and_then(|tags| tags.first())
        .map(|raw| raw.trim().trim_start_matches('#').to_string())
        .filter(|s| !s.is_empty());

    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(6.))
        .when_some(first_tag, |el, clean| {
            let col = resolved_tag_color(shell, &clean);
            el.child(
                div()
                    .h(px(20.))
                    .px(px(7.))
                    .rounded(px(999.))
                    .bg(col.opacity(if p.is_dark { 0.22 } else { 0.13 }))
                    .flex()
                    .items_center()
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(col)
                    .child(clean),
            )
        })
        .child(
            div()
                .max_w(px(86.))
                .truncate()
                .text_size(px(12.5))
                .text_color(p.muted_fg)
                .child(project_label.to_string()),
        )
        .when_some(date_text, |el, dt| {
            el.child(
                div()
                    .text_size(px(12.5))
                    .text_color(if overdue {
                        p.destructive
                    } else {
                        p.readable_accent
                    })
                    .child(dt),
            )
        })
        .into_any_element()
}

fn render_matrix_task_row(
    shell: &NotoShell,
    task: &TaskRecord,
    project_label: &str,
    row_id: SharedString,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tid_sel = task.id.clone();
    let tid_chk = task.id.clone();
    let tid_drag = task.id.clone();
    let drag_title = task.title.clone();
    let selected = shell.tasks_ui.selected_task_id.as_deref() == Some(task.id.as_str());
    let prio = task.priority.unwrap_or(Priority::None);
    let prio_col = priority_color(prio, p);

    div()
        .id(row_id)
        .w_full()
        .min_h(px(38.))
        .px(px(10.))
        .py(px(7.))
        .rounded(px(8.))
        .bg(if selected {
            p.selected
        } else {
            p.elevated_bg()
        })
        .border_1()
        .border_color(if selected { p.ring } else { p.border })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .cursor_pointer()
        .hover(move |s| {
            if selected {
                s
            } else {
                s.border_color(p.line_strong())
            }
        })
        .on_drag(DraggedMatrixTaskId(tid_drag), move |_, _, _, inner_cx| {
            inner_cx.new(|_| DragMatrixGhost {
                label: drag_title.clone(),
                p,
            })
        })
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.select_task(Some(tid_sel.clone()), inner_cx);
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
                        .id(SharedString::from(format!("mx-chk-{}", task.id)))
                        .size(px(15.))
                        .flex_shrink_0()
                        .rounded(px(4.))
                        .bg(if prio == Priority::None {
                            gpui::transparent_black()
                        } else {
                            prio_col.opacity(0.08)
                        })
                        .when(prio != Priority::None, Styled::border_2)
                        .when(prio == Priority::None, Styled::border_1)
                        .border_color(if prio == Priority::None {
                            p.line_strong()
                        } else {
                            prio_col
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            inner_cx.stop_propagation();
                            this.toggle_task_done(&tid_chk, inner_cx);
                        })),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(task.title.clone()),
                ),
        )
        .child(render_matrix_row_meta(shell, task, project_label, p))
        .into_any_element()
}

fn render_quadrant_header(
    roman: &'static str,
    title: &'static str,
    accent: Hsla,
    count: usize,
    p: NotoPalette,
) -> AnyElement {
    div()
        .h(px(24.))
        .px(px(4.))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(7.))
                .child(
                    div()
                        .size(px(20.))
                        .rounded(px(999.))
                        .bg(accent)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(11.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(NotoPalette::destructive_fg())
                        .child(roman),
                )
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(accent)
                        .child(title),
                ),
        )
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(count.to_string()),
        )
        .into_any_element()
}

fn render_quadrant_panel(
    shell: &NotoShell,
    quadrant: MatrixQuadrant,
    tasks: &[&TaskRecord],
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let (roman, title, accent) = quadrant_meta(quadrant, strings, p);
    let mut grouped: BTreeMap<String, Vec<&TaskRecord>> = BTreeMap::new();
    for &t in tasks {
        let proj_name = t
            .project_id
            .as_deref()
            .and_then(|pid| shell.snapshot.projects.iter().find(|pr| pr.id == pid))
            .map_or_else(|| strings.smart_inbox.to_string(), |pr| pr.name.clone());
        grouped.entry(proj_name).or_default().push(t);
    }

    let mut body_stack = div().w_full().flex().flex_col().gap(px(6.));

    if grouped.is_empty() {
        body_stack = body_stack.child(
            div()
                .py(px(32.))
                .text_center()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(strings.matrix_empty_quadrant),
        );
    } else {
        for (g_idx, (proj_name, items)) in grouped.into_iter().enumerate() {
            let mut sec = div().w_full().flex().flex_col().gap(px(5.)).child(
                div()
                    .h(px(26.))
                    .px(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(svg_icon("icons/chevron-down.svg", 11.0, p.muted_fg))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.heading_fg())
                            .child(proj_name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(p.muted_fg)
                            .child(items.len().to_string()),
                    ),
            );
            for (r_idx, task) in items.into_iter().enumerate() {
                sec = sec.child(render_matrix_task_row(
                    shell,
                    task,
                    &proj_name,
                    SharedString::from(format!("mx-{roman}-{g_idx}-{r_idx}")),
                    p,
                    cx,
                ));
            }
            body_stack = body_stack.child(sec);
        }
    }

    let body = div()
        .id(SharedString::from(format!("mx-q-scroll-{roman}")))
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
        .child(body_stack);

    div()
        .id(SharedString::from(format!("mx-quad-{roman}")))
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .p(px(12.))
        .rounded(px(10.))
        .bg(p.lists_bg())
        .border_1()
        .border_color(p.hairline)
        .flex()
        .flex_col()
        .gap(px(8.))
        .on_drop(
            cx.listener(move |this, dragged: &DraggedMatrixTaskId, _, inner_cx| {
                this.move_task_to_matrix_quadrant(&dragged.0, quadrant, inner_cx);
            }),
        )
        .child(render_quadrant_header(roman, title, accent, tasks.len(), p))
        .child(body)
        .into_any_element()
}

/// 2×2 Eisenhower Matrix grid with live drag-and-drop prioritization & rescheduling
/// (embedded inside the unified Kanban view header when Eisenhower mode is toggled on).
pub(crate) fn render_matrix_grid(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let today = Local::now().date_naive();

    let mut q1 = Vec::new();
    let mut q2 = Vec::new();
    let mut q3 = Vec::new();
    let mut q4 = Vec::new();

    for task in &shell.snapshot.tasks {
        if task.parent_id.is_some() || task.completed || task.is_cancelled() || task.is_trashed() {
            continue;
        }
        match classify_matrix_quadrant(task, today) {
            MatrixQuadrant::UrgentImportant => q1.push(task),
            MatrixQuadrant::NotUrgentImportant => q2.push(task),
            MatrixQuadrant::UrgentNotImportant => q3.push(task),
            MatrixQuadrant::NotUrgentNotImportant => q4.push(task),
        }
    }

    div()
        .flex_1()
        .min_h(px(0.))
        .w_full()
        .px(px(20.))
        .pb(px(16.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .flex()
                .gap(px(12.))
                .child(render_quadrant_panel(
                    shell,
                    MatrixQuadrant::UrgentImportant,
                    &q1,
                    strings,
                    p,
                    cx,
                ))
                .child(render_quadrant_panel(
                    shell,
                    MatrixQuadrant::NotUrgentImportant,
                    &q2,
                    strings,
                    p,
                    cx,
                )),
        )
        .child(
            div()
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .flex()
                .gap(px(12.))
                .child(render_quadrant_panel(
                    shell,
                    MatrixQuadrant::UrgentNotImportant,
                    &q3,
                    strings,
                    p,
                    cx,
                ))
                .child(render_quadrant_panel(
                    shell,
                    MatrixQuadrant::NotUrgentNotImportant,
                    &q4,
                    strings,
                    p,
                    cx,
                )),
        )
        .into_any_element()
}
