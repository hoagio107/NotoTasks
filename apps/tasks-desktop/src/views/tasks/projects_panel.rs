use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::ui_kit::{arke_segment_item, arke_segmented_track, with_tooltip};
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette, hsla_from_hex};
use crate::views::tasks::board::project_icon_path;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _,
    WindowControlArea, div,
};
use gpui_component::input::Input;
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for};
use notoplus_domain::models::{LocaleMode, ProjectRecord};

fn open_task_count_for_project(shell: &NotoShell, project_id: &str) -> usize {
    shell
        .snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.completed
                && !t.is_cancelled()
                && !t.is_trashed()
                && t.project_id.as_deref() == Some(project_id)
        })
        .count()
}

fn filtered_projects_for_panel(shell: &NotoShell) -> Vec<&ProjectRecord> {
    let show_archived = shell.tasks_ui.board_ui.show_archived;
    let query = shell
        .tasks_ui
        .board_ui
        .project_search_query
        .trim()
        .to_lowercase();
    let mut list: Vec<&ProjectRecord> = shell
        .snapshot
        .projects
        .iter()
        .filter(|pr| {
            let is_archived = pr.status.as_deref() == Some("archived");
            is_archived == show_archived
        })
        .filter(|pr| query.is_empty() || pr.name.to_lowercase().contains(&query))
        .collect();
    list.sort_by(|a, b| {
        a.order
            .unwrap_or(f64::INFINITY)
            .total_cmp(&b.order.unwrap_or(f64::INFINITY))
            .then_with(|| a.name.cmp(&b.name))
    });
    list
}

pub(crate) fn render_project_mini_progress(
    done: usize,
    total: usize,
    indent_px: f32,
    accent: gpui::Hsla,
    p: NotoPalette,
) -> Option<AnyElement> {
    if total == 0 {
        return None;
    }
    let ratio = (f32::from(u16::try_from(done).unwrap_or(0))
        / f32::from(u16::try_from(total).unwrap_or(1)).max(1.0))
    .clamp(0.0, 1.0);
    let pct = (done.saturating_mul(100) / total).min(100);
    let is_complete = done >= total;
    let fill_col = if is_complete { p.success() } else { accent };
    let track_bg = p.foreground.opacity(if p.is_dark { 0.10 } else { 0.08 });

    Some(
        div()
            .w_full()
            .pl(px(indent_px))
            .pr(px(4.))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .flex_1()
                    .h(px(4.))
                    .rounded(px(999.))
                    .bg(track_bg)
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
                    .text_size(px(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if is_complete { p.success() } else { p.muted_fg })
                    .child(format!("{pct}%")),
            )
            .into_any_element(),
    )
}

fn render_project_panel_row(
    shell: &NotoShell,
    proj: &ProjectRecord,
    idx: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let pid_sel = proj.id.clone();
    let pid_menu = proj.id.clone();
    let pid_rclick = proj.id.clone();
    let is_sel = shell.tasks_ui.selected_project_id.as_deref() == Some(proj.id.as_str());
    let icon_col = proj
        .color
        .as_deref()
        .filter(|c| !c.trim().is_empty())
        .map_or(p.primary, hsla_from_hex);
    let (done, total) = shell.tasks_ui.derived_cache.project_progress(&proj.id);
    let open_cnt = open_task_count_for_project(shell, &proj.id);
    let progress_row = render_project_mini_progress(done, total, 24.0, icon_col, p);

    let top_row = div()
        .w_full()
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
                .gap(px(9.))
                .child(svg_icon(
                    project_icon_path(proj.icon.as_deref()),
                    15.0,
                    icon_col,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .font_weight(if is_sel {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if is_sel { p.heading_fg() } else { p.body_fg() })
                        .child(proj.name.clone()),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .when(open_cnt > 0, |el| {
                    el.child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.muted_fg)
                            .child(open_cnt.to_string()),
                    )
                })
                .child(
                    div()
                        .id(("proj-panel-dots", idx))
                        .size(px(22.))
                        .rounded(px(5.))
                        .opacity(0.0)
                        .group_hover("proj-row", |s| s.opacity(1.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.wash_strong()))
                        .on_click(
                            cx.listener(move |this, ev: &gpui::ClickEvent, _, inner_cx| {
                                inner_cx.stop_propagation();
                                this.tasks_ui.board_ui.project_menu_id = Some(pid_menu.clone());
                                this.tasks_ui.board_ui.project_menu_anchor =
                                    Some((f32::from(ev.position().x), f32::from(ev.position().y)));
                                inner_cx.notify();
                            }),
                        )
                        .child(svg_icon("icons/dots.svg", 13.0, p.muted_fg)),
                ),
        );

    div()
        .id(("proj-panel-row", idx))
        .group("proj-row")
        .w_full()
        .px(px(10.))
        .py(px(7.))
        .rounded(px(8.))
        .bg(if is_sel {
            p.lists_active_bg()
        } else {
            gpui::transparent_black()
        })
        .flex()
        .flex_col()
        .gap(px(5.))
        .cursor_pointer()
        .hover(move |s| if is_sel { s } else { s.bg(p.wash()) })
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, ev: &gpui::MouseDownEvent, _, inner_cx| {
                inner_cx.stop_propagation();
                this.tasks_ui.board_ui.project_menu_id = Some(pid_rclick.clone());
                this.tasks_ui.board_ui.project_menu_anchor =
                    Some((f32::from(ev.position.x), f32::from(ev.position.y)));
                inner_cx.notify();
            }),
        )
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.select_task(None, inner_cx);
            this.tasks_ui.selected_project_id = Some(pid_sel.clone());
            this.tasks_ui.board_ui.project_menu_id = None;
            this.refresh_view_cache();
            inner_cx.notify();
        }))
        .child(top_row)
        .children(progress_row)
        .into_any_element()
}

fn render_projects_panel_header(
    strings: &DesktopStrings,
    total_active: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let add_tip = strings.board_add_project_btn;
    div()
        .w_full()
        .h(px(36.))
        .px(px(12.))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.heading_fg())
                        .child(strings.rail_projects),
                )
                .when(total_active > 0, |el| {
                    el.child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.muted_fg)
                            .child(total_active.to_string()),
                    )
                }),
        )
        .child(with_tooltip(
            div()
                .id("proj-panel-add-btn")
                .size(px(26.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.open_create_project_modal(inner_cx);
                }))
                .child(svg_icon("icons/plus.svg", 15.0, p.body_fg())),
            add_tip,
        ))
        .into_any_element()
}

fn render_projects_search_and_tabs(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let show_archived = shell.tasks_ui.board_ui.show_archived;
    let has_query = !shell
        .tasks_ui
        .board_ui
        .project_search_query
        .trim()
        .is_empty();
    let active_lbl = if shell.locale == LocaleMode::Vi {
        "Đang chạy"
    } else {
        "Active"
    };

    let search_box = div()
        .w_full()
        .h(px(30.))
        .px(px(8.))
        .rounded(px(7.))
        .bg(p.wash())
        .flex()
        .items_center()
        .gap(px(6.))
        .child(svg_icon("icons/search.svg", 13.0, p.muted_fg))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .child(Input::new(&shell.tasks_ui.board_ui.project_search_input).appearance(false)),
        )
        .when(has_query, |el| {
            el.child(
                div()
                    .id("proj-panel-clear-search")
                    .size(px(18.))
                    .rounded(px(4.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.wash_strong()))
                    .on_click(cx.listener(|this, _, win, inner_cx| {
                        this.tasks_ui.board_ui.project_search_query.clear();
                        let inp = this.tasks_ui.board_ui.project_search_input.clone();
                        inp.update(inner_cx, |s, c| s.set_value("", win, c));
                        inner_cx.notify();
                    }))
                    .child(svg_icon("icons/x.svg", 11.0, p.muted_fg)),
            )
        });

    let tabs = arke_segmented_track(p)
        .w_full()
        .child(
            arke_segment_item("proj-panel-tab-active", None, active_lbl, !show_archived, p)
                .flex_1()
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.tasks_ui.board_ui.show_archived = false;
                    let first_active = this
                        .snapshot
                        .projects
                        .iter()
                        .find(|pr| pr.status.as_deref() != Some("archived"))
                        .map(|pr| pr.id.clone());
                    if first_active.is_some() {
                        this.tasks_ui.selected_project_id = first_active;
                    }
                    inner_cx.notify();
                })),
        )
        .child(
            arke_segment_item(
                "proj-panel-tab-archived",
                None,
                strings.board_archived_projects,
                show_archived,
                p,
            )
            .flex_1()
            .on_click(cx.listener(|this, _, _, inner_cx| {
                this.tasks_ui.board_ui.show_archived = true;
                let first_arch = this
                    .snapshot
                    .projects
                    .iter()
                    .find(|pr| pr.status.as_deref() == Some("archived"))
                    .map(|pr| pr.id.clone());
                if first_arch.is_some() {
                    this.tasks_ui.selected_project_id = first_arch;
                }
                inner_cx.notify();
            })),
        );

    div()
        .w_full()
        .px(px(10.))
        .pb(px(8.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(search_box)
        .child(tabs)
        .into_any_element()
}

/// Column 2 for `NavSection::Projects`: dedicated Projects sidebar with search, Active/Archived
/// filter, project list with icons/counts/context menu, and quick project creation.
pub(crate) fn render_projects_panel(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.is_secondary_sidebar_visible() {
        return None;
    }
    let strings = desktop_strings_for(shell.locale);
    let width = shell.secondary_sidebar_width();
    let active_count = shell
        .snapshot
        .projects
        .iter()
        .filter(|pr| pr.status.as_deref() != Some("archived"))
        .count();
    let projects = filtered_projects_for_panel(shell);

    let mut list_col = div().w_full().flex().flex_col().gap(px(2.));
    if projects.is_empty() {
        let empty_msg = if shell.tasks_ui.board_ui.show_archived {
            strings.board_archived_projects
        } else {
            strings.empty_tasks_preview
        };
        list_col = list_col.child(
            div()
                .py(px(28.))
                .px(px(12.))
                .text_center()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(SharedString::from(empty_msg)),
        );
    } else {
        for (idx, proj) in projects.into_iter().enumerate() {
            list_col = list_col.child(render_project_panel_row(shell, proj, idx, p, cx));
        }
    }

    Some(
        div()
            .id("fern-projects-panel")
            .flex_none()
            .w(px(width))
            .h_full()
            .bg(p.lists_bg())
            .border_r_1()
            .border_color(p.border)
            .flex()
            .flex_col()
            .child(
                div()
                    .w_full()
                    .h(px(10.))
                    .flex_shrink_0()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(render_projects_panel_header(strings, active_count, p, cx))
            .child(render_projects_search_and_tabs(shell, strings, p, cx))
            .child(
                div()
                    .id("fern-projects-scroll")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .px(px(8.))
                    .pb(px(12.))
                    .child(list_col),
            )
            .into_any_element(),
    )
}
