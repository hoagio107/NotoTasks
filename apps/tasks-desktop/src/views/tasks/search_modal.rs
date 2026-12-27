use crate::shell::NotoShell;
use crate::shell::sidebar::{NavSection, TaskSubTab, svg_icon};
use crate::shell::ui_kit::{tauri_dialog_backdrop, tauri_dialog_card};
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette, hsla_from_hex, priority_color};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div,
};
use gpui_component::input::Input;
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for};
use notoplus_domain::models::{Priority, ProjectRecord, TaskRecord};

fn render_search_project_row(
    proj: &ProjectRecord,
    idx: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let pid = proj.id.clone();
    let dot = proj
        .color
        .as_deref()
        .filter(|c| !c.trim().is_empty())
        .map_or(p.primary, hsla_from_hex);
    div()
        .id(("search-proj", idx))
        .h(px(36.))
        .px(px(14.))
        .flex()
        .items_center()
        .gap(px(10.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.tasks_ui.search_modal_open = false;
            this.jump_to_project_board(&pid, inner_cx);
        }))
        .child(div().size(px(8.)).rounded(px(999.)).bg(dot))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .text_size(px(FS_SM))
                .text_color(p.heading_fg())
                .child(proj.name.clone()),
        )
        .into_any_element()
}

fn render_search_task_row(
    shell: &NotoShell,
    task: &TaskRecord,
    idx: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tid = task.id.clone();
    let prio_col = priority_color(task.priority.unwrap_or(Priority::None), p);
    let proj_name = task
        .project_id
        .as_deref()
        .and_then(|pid| shell.snapshot.projects.iter().find(|pr| pr.id == pid))
        .map(|pr| pr.name.clone());

    div()
        .id(("search-task", idx))
        .h(px(42.))
        .px(px(14.))
        .border_b_1()
        .border_color(p.hairline)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.tasks_ui.search_modal_open = false;
            this.active_section = NavSection::Tasks;
            this.task_tab = TaskSubTab::All;
            this.select_task(Some(tid.clone()), inner_cx);
        }))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .size(px(14.))
                        .rounded(px(4.))
                        .border_1()
                        .border_color(if task.completed { p.primary } else { prio_col })
                        .bg(if task.completed {
                            p.primary
                        } else {
                            gpui::transparent_black()
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(task.completed, |el| {
                            el.child(svg_icon("icons/check.svg", 9.0, p.primary_fg))
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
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
        .when_some(proj_name, |el, pname| {
            el.child(
                div()
                    .text_size(px(FS_XS))
                    .text_color(p.muted_fg)
                    .child(SharedString::from(pname)),
            )
        })
        .into_any_element()
}

fn render_search_results_body(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let q = shell.tasks_ui.task_search_query.trim().to_lowercase();
    let matching_tasks: Vec<&TaskRecord> = shell
        .snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.is_trashed()
                && !t.is_cancelled()
                && (q.is_empty()
                    || t.title.to_lowercase().contains(&q)
                    || t.description
                        .as_deref()
                        .is_some_and(|d| d.to_lowercase().contains(&q)))
        })
        .take(18)
        .collect();
    let matching_projects: Vec<&ProjectRecord> = shell
        .snapshot
        .projects
        .iter()
        .filter(|pr| {
            pr.status.as_deref() != Some("archived")
                && (q.is_empty() || pr.name.to_lowercase().contains(&q))
        })
        .take(6)
        .collect();

    let mut body = div().w_full().py(px(6.)).flex().flex_col();

    if !matching_projects.is_empty() {
        body = body.child(
            div()
                .px(px(14.))
                .py(px(4.))
                .text_size(px(12.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(strings.sidebar_section_projects),
        );
        for (idx, proj) in matching_projects.iter().enumerate() {
            body = body.child(render_search_project_row(proj, idx, p, cx));
        }
    }

    body = body.child(
        div()
            .px(px(14.))
            .pt(px(8.))
            .pb(px(4.))
            .text_size(px(12.5))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.muted_fg)
            .child(strings.cmd_palette_tasks),
    );

    if matching_tasks.is_empty() {
        body = body.child(
            div()
                .px(px(16.))
                .py(px(28.))
                .text_center()
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(strings.cmd_palette_empty),
        );
    } else {
        for (idx, task) in matching_tasks.iter().enumerate() {
            body = body.child(render_search_task_row(shell, task, idx, p, cx));
        }
    }
    div()
        .id("fern-search-results")
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
        .child(body)
        .into_any_element()
}

/// Centered `Ctrl+K` Search / Command Palette modal inspired by Fern's Search modal.
pub(crate) fn render_search_modal_overlay(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.tasks_ui.search_modal_open {
        return None;
    }
    let strings = desktop_strings_for(shell.locale);
    let modal_w = (shell.viewport_width - 32.0).clamp(320.0, 580.0);
    let modal_h = (shell.viewport_height - 96.0).clamp(220.0, 520.0);
    let card = tauri_dialog_card("fern-search-modal", modal_w, p)
        .h(px(modal_h))
        .child(
            div()
                .h(px(48.))
                .px(px(14.))
                .border_b_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(10.))
                .child(svg_icon("icons/search.svg", 16.0, p.muted_fg))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(Input::new(&shell.tasks_ui.task_search_input).appearance(false)),
                )
                .child(
                    div()
                        .id("fern-search-close")
                        .size(px(26.))
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.wash()))
                        .on_click(cx.listener(|this, _, _, inner_cx| {
                            this.tasks_ui.search_modal_open = false;
                            inner_cx.notify();
                        }))
                        .child(svg_icon("icons/x.svg", 14.0, p.muted_fg)),
                ),
        )
        .child(render_search_results_body(shell, strings, p, cx));

    Some(
        tauri_dialog_backdrop("fern-search-backdrop", p)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, inner_cx| {
                    this.tasks_ui.search_modal_open = false;
                    inner_cx.notify();
                }),
            )
            .child(card)
            .into_any_element(),
    )
}
