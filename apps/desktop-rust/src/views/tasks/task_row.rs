use crate::shell::NotoShell;
use crate::shell::sidebar::{pill_chip, svg_icon};
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use notoplus_domain::filters::ProjectedTaskRow;
use notoplus_domain::i18n::DesktopStrings;
use notoplus_domain::models::Priority;

pub(crate) fn priority_label(priority: Priority, p: NotoPalette) -> (&'static str, gpui::Hsla) {
    match priority {
        Priority::Urgent => ("P4", p.foreground),
        Priority::High => ("P3", p.foreground),
        Priority::Medium => ("P2", p.muted_fg),
        Priority::Low => ("P1", p.muted_fg),
        Priority::None => ("", p.muted_fg),
    }
}

fn render_task_row_meta(
    row: &ProjectedTaskRow,
    strings: &DesktopStrings,
    p: NotoPalette,
) -> Option<AnyElement> {
    let (prio_tag, prio_color) = priority_label(row.priority, p);
    let mut meta_badges = div()
        .pl(px(30.))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(4.));
    let mut has_meta = false;
    if !row.project_name.is_empty() {
        has_meta = true;
        meta_badges = meta_badges.child(pill_chip(row.project_name.clone(), p));
    }
    if !row.subtask_summary.is_empty() {
        has_meta = true;
        meta_badges = meta_badges.child(pill_chip(row.subtask_summary.clone(), p));
    }
    if row.has_repeat {
        has_meta = true;
        meta_badges = meta_badges.child(svg_icon("icons/repeat.svg", 13.0, p.muted_fg));
    }
    if row.has_reminder {
        has_meta = true;
        meta_badges = meta_badges.child(svg_icon("icons/bell.svg", 13.0, p.muted_fg));
    }
    if !prio_tag.is_empty() {
        has_meta = true;
        meta_badges = meta_badges.child(
            div()
                .flex()
                .items_center()
                .gap(px(2.))
                .child(svg_icon("icons/flag.svg", 12.0, prio_color))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(prio_color)
                        .child(prio_tag),
                ),
        );
    }
    if !row.date_label.is_empty() || !row.time_label.is_empty() {
        has_meta = true;
        let time_txt = if row.time_label.is_empty() {
            row.date_label.clone()
        } else if row.date_label.is_empty() {
            row.time_label.clone()
        } else {
            format!("{} {}", row.date_label, row.time_label)
        };
        meta_badges = meta_badges.child(pill_chip(time_txt, p));
    }
    if row.is_overdue() && !row.completed {
        has_meta = true;
        meta_badges = meta_badges.child(pill_chip(strings.task_nav_overdue, p));
    }
    has_meta.then(|| meta_badges.into_any_element())
}

pub(crate) fn render_task_row(
    idx: usize,
    row: &ProjectedTaskRow,
    is_selected: bool,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let source_id_check = row.source_task_id.clone();
    let source_id_select = row.source_task_id.clone();
    let check_bg = if row.completed { p.primary } else { p.card };
    let check_icon_color = if row.completed {
        p.primary_fg
    } else {
        p.muted_fg
    };

    let mut card = div()
        .id(SharedString::from(format!("task-row-{idx}")))
        .w_full()
        .px(px(12.))
        .py(px(10.))
        .rounded(px(10.))
        .bg(if is_selected { p.selected } else { p.card })
        .border_1()
        .border_color(if is_selected { p.ring } else { p.border })
        .flex()
        .flex_col()
        .gap(px(6.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.hover))
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.select_task(Some(source_id_select.clone()), inner_cx);
        }))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .id(SharedString::from(format!("task-check-{idx}")))
                        .size(px(20.))
                        .flex_shrink_0()
                        .rounded(px(6.))
                        .bg(check_bg)
                        .border_1()
                        .border_color(if row.completed { p.primary } else { p.border })
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            inner_cx.stop_propagation();
                            this.toggle_task_done(&source_id_check, inner_cx);
                        }))
                        .child(if row.completed {
                            svg_icon("icons/check.svg", 12.0, check_icon_color)
                        } else {
                            div().into_any_element()
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(FS_SM))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(if row.completed {
                            p.muted_fg
                        } else {
                            p.foreground
                        })
                        .child(row.title.clone()),
                ),
        );
    if let Some(meta) = render_task_row_meta(row, strings, p) {
        card = card.child(meta);
    }
    card.into_any_element()
}
