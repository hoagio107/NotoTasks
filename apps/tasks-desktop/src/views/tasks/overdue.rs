use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::ui_kit::arke_standard_btn;
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use crate::views::tasks::task_row::render_task_row;
use crate::views::tasks::timeline::render_fern_list_header;
use crate::views::tasks::toolbar::{
    render_bulk_action_bar, render_task_toolbar, render_task_toolbar_popover,
};
use chrono::Local;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div,
};
use notoplus_domain::filters::apply_task_view_filters_and_sort;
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
    let filtered = apply_task_view_filters_and_sort(
        view.active,
        &shell.tasks_ui.task_search_query,
        &shell.prefs.task_view_prefs,
    );
    let visible_ids: Vec<String> = filtered.iter().map(|r| r.source_task_id.clone()).collect();

    let mut header_right = div().flex().items_center().gap(px(6.));
    if !filtered.is_empty() {
        header_right = header_right.child(
            arke_standard_btn("od-resched-all", false, p)
                .h(px(28.))
                .px(px(10.))
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.reschedule_all_overdue_to_today(inner_cx);
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.readable_accent)
                        .child(strings.overdue_reschedule_all_today),
                ),
        );
    }
    header_right = header_right.child(render_task_toolbar(shell, "od", p, cx));

    let mut list = div().w_full().flex().flex_col();
    if filtered.is_empty() {
        list = list.child(
            div()
                .py(px(64.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.))
                .child(svg_icon("icons/checks.svg", 30.0, p.success()))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.heading_fg())
                        .child(strings.overdue_empty_title),
                )
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(strings.overdue_empty_subtitle),
                ),
        );
    } else {
        for (idx, row) in filtered.iter().enumerate() {
            let selected = shell.tasks_ui.selected_task_id.as_deref() == Some(&row.source_task_id);
            list = list.child(render_task_row(shell, idx, row, selected, p, cx));
        }
    }

    let mut page = div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .child(render_fern_list_header(
            shell,
            strings.task_nav_overdue,
            (!filtered.is_empty()).then(|| filtered.len().to_string()),
            header_right.into_any_element(),
            p,
            cx,
        ))
        .child(
            div()
                .id("overdue-list-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .px(px(16.))
                .pb(px(28.))
                .child(list),
        );
    if let Some(bulk) = render_bulk_action_bar(shell, &visible_ids, p, cx) {
        page = page.child(bulk);
    }
    if let Some(pop) = render_task_toolbar_popover(shell, "od", 52.0, p, cx) {
        page = page.child(pop);
    }
    page.into_any_element()
}
