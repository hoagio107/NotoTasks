use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::ui_kit::{
    arke_danger_btn, arke_quiet_btn, arke_standard_btn, window_drag_spacer,
};
use crate::theme::px;
use crate::theme::{FS_DISPLAY_XS, FS_SM, FS_XS, NotoPalette};
use chrono::Local;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div,
};
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::models::TaskRecord;
use notoplus_domain::recurrence::local_ms_to_naive_date;
use notoplus_domain::tasks_ops::trashed_root_tasks;

fn render_archive_header(
    shell: &NotoShell,
    title: &'static str,
    count: usize,
    trailing: Option<AnyElement>,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let collapsed = !shell.is_secondary_sidebar_visible();
    let mut bar = div()
        .w_full()
        .h(px(52.))
        .flex_shrink_0()
        .px(px(20.))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .id("archive-toggle-lists")
                        .size(px(28.))
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.wash()))
                        .on_click(cx.listener(|this, _, _, inner_cx| {
                            this.toggle_secondary_sidebar(inner_cx);
                        }))
                        .child(svg_icon(
                            if collapsed {
                                "icons/layout-sidebar-left-expand.svg"
                            } else {
                                "icons/layout-sidebar-left-collapse.svg"
                            },
                            16.0,
                            p.muted_fg,
                        )),
                )
                .child(
                    div()
                        .text_size(px(FS_DISPLAY_XS))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.heading_fg())
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.muted_fg)
                        .child(count.to_string()),
                ),
        )
        .child(window_drag_spacer());
    if let Some(right) = trailing {
        bar = bar.child(right);
    }
    bar.into_any_element()
}

fn render_trash_row(
    shell: &NotoShell,
    task: TaskRecord,
    idx: usize,
    strings: &notoplus_domain::i18n::DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tid_restore = task.id.clone();
    let tid_purge = task.id.clone();
    let del_label = task.deleted_at.map(|ms| {
        shell
            .prefs
            .date_format
            .format_naive_date(local_ms_to_naive_date(ms))
    });
    div()
        .id(("trash-row", idx))
        .w_full()
        .h(px(44.))
        .flex_shrink_0()
        .px(px(10.))
        .border_b_1()
        .border_color(p.hairline)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .hover(move |s| s.bg(p.wash()))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(10.))
                .child(svg_icon("icons/trash.svg", 14.0, p.muted_fg))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .text_color(p.muted_fg)
                        .line_through()
                        .child(task.title),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .when_some(del_label, |el, lbl| {
                    el.child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.muted_fg)
                            .child(SharedString::from(lbl)),
                    )
                })
                .child(
                    arke_standard_btn(("trash-restore", idx), false, p)
                        .h(px(26.))
                        .px(px(8.))
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            this.restore_trashed_task(&tid_restore, inner_cx);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.foreground)
                                .child(strings.trash_restore_btn),
                        ),
                )
                .child(
                    arke_quiet_btn(("trash-purge", idx), false, p)
                        .h(px(26.))
                        .px(px(8.))
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            this.purge_trashed_task(&tid_purge, inner_cx);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.destructive)
                                .child(strings.trash_delete_forever_btn),
                        ),
                ),
        )
        .into_any_element()
}

pub(crate) fn render_trash_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let trashed = trashed_root_tasks(&shell.snapshot);
    let count = trashed.len();

    let empty_btn = (count > 0).then(|| {
        arke_danger_btn("trash-empty-all", p)
            .on_click(cx.listener(|this, _, _, inner_cx| {
                this.empty_trash_all(inner_cx);
            }))
            .child(
                div()
                    .text_size(px(FS_XS))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(NotoPalette::destructive_fg())
                    .child(strings.trash_empty_all_btn),
            )
            .into_any_element()
    });

    let mut list = div().w_full().flex().flex_col();

    if trashed.is_empty() {
        list = list.child(
            div()
                .py(px(64.))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(10.))
                .child(svg_icon("icons/trash.svg", 32.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.muted_fg)
                        .child(strings.trash_empty_state),
                ),
        );
    } else {
        for (idx, task) in trashed.into_iter().enumerate() {
            list = list.child(render_trash_row(shell, task, idx, strings, p, cx));
        }
    }

    div()
        .size_full()
        .flex()
        .flex_col()
        .child(render_archive_header(
            shell,
            strings.trash_heading,
            count,
            empty_btn,
            p,
            cx,
        ))
        .child(
            div()
                .id("fern-trash-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .px(px(20.))
                .pb(px(24.))
                .child(list),
        )
        .into_any_element()
}

fn render_archive_task_row(
    shell: &NotoShell,
    task: &TaskRecord,
    idx: usize,
    show_wont_do: bool,
    today: chrono::NaiveDate,
    strings: &notoplus_domain::i18n::DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tid_sel = task.id.clone();
    let tid_act = task.id.clone();
    let selected = shell.tasks_ui.selected_task_id.as_deref() == Some(task.id.as_str());
    let ts = task.completed_at.unwrap_or(task.updated_at);
    let date_str = if ts > 0 {
        let day = local_ms_to_naive_date(ts);
        if day == today {
            strings.task_today_btn.to_string()
        } else {
            shell.prefs.date_format.format_short_day_month(day)
        }
    } else {
        String::new()
    };
    div()
        .id(("arch-row", idx))
        .w_full()
        .h(px(42.))
        .flex_shrink_0()
        .px(px(10.))
        .rounded(px(6.))
        .border_b_1()
        .border_color(p.hairline)
        .bg(if selected {
            p.selected
        } else {
            gpui::transparent_black()
        })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .cursor_pointer()
        .hover(move |s| if selected { s } else { s.bg(p.wash()) })
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.select_task(Some(tid_sel.clone()), inner_cx);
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
                        .id(("arch-toggle", idx))
                        .size(px(16.))
                        .rounded(px(4.))
                        .border_1()
                        .border_color(if show_wont_do { p.muted_fg } else { p.primary })
                        .bg(if show_wont_do {
                            gpui::transparent_black()
                        } else {
                            p.primary
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            if show_wont_do {
                                this.toggle_task_cancelled(&tid_act, inner_cx);
                            } else {
                                this.toggle_task_done(&tid_act, inner_cx);
                            }
                        }))
                        .child(svg_icon(
                            if show_wont_do {
                                "icons/x.svg"
                            } else {
                                "icons/check.svg"
                            },
                            10.0,
                            if show_wont_do {
                                p.muted_fg
                            } else {
                                p.primary_fg
                            },
                        )),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .text_color(p.muted_fg)
                        .line_through()
                        .child(task.title.clone()),
                ),
        )
        .when(!date_str.is_empty(), |el| {
            el.child(
                div()
                    .text_size(px(FS_XS))
                    .text_color(p.muted_fg)
                    .child(SharedString::from(date_str)),
            )
        })
        .into_any_element()
}

pub(crate) fn render_completed_or_wontdo_view(
    shell: &NotoShell,
    show_wont_do: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let mut rows: Vec<&TaskRecord> = shell
        .snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.is_trashed()
                && if show_wont_do {
                    t.is_cancelled()
                } else {
                    t.completed && !t.is_cancelled()
                }
        })
        .collect();
    rows.sort_by_key(|t| std::cmp::Reverse(t.completed_at.unwrap_or(t.updated_at)));
    let title = if show_wont_do {
        strings.smart_wont_do
    } else {
        strings.smart_completed
    };

    let mut list = div().w_full().flex().flex_col();

    if rows.is_empty() {
        list = list.child(
            div()
                .py(px(64.))
                .text_center()
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(strings.empty_tasks_preview),
        );
    } else {
        let today = Local::now().date_naive();
        for (idx, task) in rows.iter().enumerate() {
            list = list.child(render_archive_task_row(
                shell,
                task,
                idx,
                show_wont_do,
                today,
                strings,
                p,
                cx,
            ));
        }
    }

    div()
        .size_full()
        .flex()
        .flex_col()
        .child(render_archive_header(shell, title, rows.len(), None, p, cx))
        .child(
            div()
                .id("fern-archive-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .px(px(16.))
                .pb(px(28.))
                .child(list),
        )
        .into_any_element()
}
