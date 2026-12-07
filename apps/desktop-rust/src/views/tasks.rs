pub(crate) mod board;
pub(crate) mod detail_panel;
pub(crate) mod overdue;
pub(crate) mod quick_add;
pub(crate) mod recurring;
pub(crate) mod statistics;
pub(crate) mod tags;
pub(crate) mod task_row;
pub(crate) mod timeline;
pub(crate) mod unplanned;

use crate::shell::NotoShell;
use crate::shell::sidebar::{TaskSubTab, pill_chip, svg_icon};
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use board::render_board_view;
use detail_panel::render_task_detail_panel;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for};
use notoplus_platform::launch_widget_app;
use overdue::render_overdue_view;
use recurring::render_recurring_view;
use statistics::render_statistics_view;
use tags::render_tags_view;
use timeline::render_timeline_view;
use unplanned::render_unplanned_view;

fn task_subnav_row(
    id: &'static str,
    icon: &'static str,
    label: &'static str,
    count: Option<i32>,
    active: bool,
    target_tab: TaskSubTab,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut row = div()
        .id(id)
        .w_full()
        .h(px(32.))
        .px(px(10.))
        .rounded(px(8.))
        .bg(if active {
            p.selected
        } else {
            gpui::transparent_black()
        })
        .border_2()
        .border_color(if active {
            p.ring
        } else {
            gpui::transparent_black()
        })
        .flex()
        .items_center()
        .justify_between()
        .cursor_pointer()
        .hover(move |s| s.bg(p.hover))
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.task_tab = target_tab;
            this.tasks_ui.selected_task_id = None;
            this.refresh_view_cache();
            inner_cx.notify();
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(svg_icon(
                    icon,
                    15.0,
                    if active { p.foreground } else { p.muted_fg },
                ))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(if active {
                            gpui::FontWeight::SEMIBOLD
                        } else {
                            gpui::FontWeight::MEDIUM
                        })
                        .text_color(if active { p.foreground } else { p.muted_fg })
                        .child(label),
                ),
        );

    if let Some(c) = count.filter(|&n| n > 0) {
        row = row.child(pill_chip(c.to_string(), p));
    }
    row.into_any_element()
}

fn render_tasks_secondary_footer(
    strings: &DesktopStrings,
    active_tab: TaskSubTab,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let workspace = [
        (
            "ts-tags",
            "icons/tag.svg",
            strings.task_nav_tags,
            TaskSubTab::Tags,
        ),
        (
            "ts-recurring",
            "icons/repeat.svg",
            strings.task_nav_recurring,
            TaskSubTab::Recurring,
        ),
        (
            "ts-stats",
            "icons/chart-pie.svg",
            strings.task_nav_statistics,
            TaskSubTab::Statistics,
        ),
    ];

    div()
        .pt(px(8.))
        .border_t_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .px(px(10.))
                .text_size(px(FS_XS))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(strings.workspace_label),
        )
        .children(workspace.map(|(id, icon, lbl, tab)| {
            task_subnav_row(id, icon, lbl, None, active_tab == tab, tab, p, cx)
        }))
        .child(
            div()
                .id("ts-open-widget")
                .w_full()
                .h(px(32.))
                .px(px(10.))
                .rounded(px(8.))
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(|_, _, _, inner_cx| {
                    inner_cx
                        .spawn(async move |this, async_cx| {
                            let res = async_cx
                                .background_executor()
                                .spawn(async move { launch_widget_app() })
                                .await;
                            if let Err(err) = res {
                                let _ = this.update(async_cx, |sh, c| {
                                    sh.status_note = Some(err.to_string());
                                    c.notify();
                                });
                            }
                        })
                        .detach();
                }))
                .child(svg_icon("icons/external-link.svg", 15.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.muted_fg)
                        .child(strings.task_nav_widget),
                ),
        )
        .into_any_element()
}

fn render_tasks_secondary_sidebar(
    strings: &DesktopStrings,
    active_tab: TaskSubTab,
    today_count: i32,
    inbox_count: i32,
    overdue_count: i32,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let primary = [
        (
            "ts-timeline",
            "icons/timeline.svg",
            strings.task_nav_timeline,
            Some(today_count),
            TaskSubTab::Timeline,
        ),
        (
            "ts-board",
            "icons/layout-kanban.svg",
            strings.task_nav_board,
            None,
            TaskSubTab::Board,
        ),
        (
            "ts-unplanned",
            "icons/inbox.svg",
            strings.task_nav_unplanned,
            Some(inbox_count),
            TaskSubTab::Unplanned,
        ),
        (
            "ts-overdue",
            "icons/alert-circle.svg",
            strings.task_nav_overdue,
            Some(overdue_count),
            TaskSubTab::Overdue,
        ),
    ];

    div()
        .w(px(190.))
        .h_full()
        .flex_shrink_0()
        .p(px(10.))
        .bg(p.bg)
        .border_r_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .justify_between()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .px(px(10.))
                        .py(px(4.))
                        .text_size(px(FS_SM))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(p.foreground)
                        .child(strings.nav_tasks),
                )
                .children(primary.map(|(id, icon, lbl, count, tab)| {
                    task_subnav_row(id, icon, lbl, count, active_tab == tab, tab, p, cx)
                })),
        )
        .child(render_tasks_secondary_footer(strings, active_tab, p, cx))
        .into_any_element()
}

pub(crate) fn render_tasks_workspace(
    shell: &NotoShell,
    today_count: i32,
    inbox_count: i32,
    overdue_count: i32,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let sec_sidebar = render_tasks_secondary_sidebar(
        strings,
        shell.task_tab,
        today_count,
        inbox_count,
        overdue_count,
        p,
        cx,
    );

    let center: AnyElement = match shell.task_tab {
        TaskSubTab::Timeline => render_timeline_view(shell, p, cx),
        TaskSubTab::Board => render_board_view(shell, p, cx),
        TaskSubTab::Unplanned => render_unplanned_view(shell, p, cx),
        TaskSubTab::Overdue => render_overdue_view(shell, p, cx),
        TaskSubTab::Recurring => render_recurring_view(shell, p, cx),
        TaskSubTab::Tags => render_tags_view(shell, p, cx),
        TaskSubTab::Statistics => render_statistics_view(shell, p, cx),
    };

    let mut root = div()
        .id(SharedString::from("tasks-ws-shell"))
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .overflow_hidden()
        .flex()
        .child(sec_sidebar)
        .child(
            div()
                .id("tasks-center-scroll")
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .overflow_y_scroll()
                .p(px(16.))
                .child(center),
        );

    if let Some(detail) = render_task_detail_panel(shell, p, cx) {
        root = root.child(detail);
    }

    root.into_any_element()
}
