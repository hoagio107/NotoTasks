use crate::shell::NotoShell;
use crate::shell::sidebar::{heading_text, svg_icon};
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use crate::views::tasks::task_row::render_task_row;
use chrono::{Days, Local};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use notoplus_domain::i18n::{desktop_strings_for, strings_for};
use notoplus_domain::models::WidgetViewMode;

pub(crate) fn render_overdue_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let view = notoplus_domain::filters::filter_tasks_for_view(
        &shell.snapshot,
        WidgetViewMode::Overdue,
        today,
        None,
        true,
        today,
        now_ms,
        wstrings,
    );

    let mut list = div().flex().flex_col().gap(px(8.));
    if view.active.is_empty() {
        list = list.child(
            div()
                .p(px(18.))
                .rounded(px(10.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(strings.empty_tasks_preview),
        );
    } else {
        for (idx, row) in view.active.iter().enumerate() {
            let tid_today = row.source_task_id.clone();
            let tid_tmrw = row.source_task_id.clone();
            let selected = shell.tasks_ui.selected_task_id.as_deref() == Some(&row.source_task_id);
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(render_task_row(idx, row, selected, strings, p, cx)),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("od-today-{idx}")))
                            .flex_shrink_0()
                            .h(px(30.))
                            .px(px(10.))
                            .rounded(px(8.))
                            .bg(p.muted)
                            .border_1()
                            .border_color(p.border)
                            .flex()
                            .items_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(p.hover))
                            .on_click(cx.listener(move |this, _, _, inner_cx| {
                                this.reschedule_task(
                                    &tid_today,
                                    Some(Local::now().date_naive()),
                                    inner_cx,
                                );
                            }))
                            .child(
                                div()
                                    .text_size(px(FS_XS))
                                    .text_color(p.foreground)
                                    .child(strings.overdue_reschedule_today),
                            ),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("od-tmrw-{idx}")))
                            .flex_shrink_0()
                            .h(px(30.))
                            .px(px(10.))
                            .rounded(px(8.))
                            .bg(p.card)
                            .border_1()
                            .border_color(p.border)
                            .flex()
                            .items_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(p.hover))
                            .on_click(cx.listener(move |this, _, _, inner_cx| {
                                this.reschedule_task(
                                    &tid_tmrw,
                                    Some(Local::now().date_naive() + Days::new(1)),
                                    inner_cx,
                                );
                            }))
                            .child(
                                div()
                                    .text_size(px(FS_XS))
                                    .text_color(p.muted_fg)
                                    .child(strings.overdue_reschedule_tomorrow),
                            ),
                    ),
            );
        }
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(svg_icon("icons/alert-circle.svg", 18.0, p.foreground))
                .child(heading_text(
                    format!("{} ({})", strings.task_nav_overdue, view.active.len()),
                    p,
                )),
        )
        .child(list)
        .into_any_element()
}
