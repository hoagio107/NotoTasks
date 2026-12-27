use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::theme::px;
use crate::theme::{FS_SM, NotoPalette};
use crate::views::tasks::task_row::render_task_row;
use crate::views::tasks::timeline::render_fern_list_header;
use crate::views::tasks::toolbar::{
    render_bulk_action_bar, render_task_toolbar, render_task_toolbar_popover,
};
use chrono::Local;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div,
};
use notoplus_domain::filters::apply_task_view_filters_and_sort;
use notoplus_domain::i18n::{desktop_strings_for, strings_for};
use notoplus_domain::models::WidgetViewMode;

pub(crate) fn render_unplanned_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let hide_done = !shell.prefs.task_view_prefs.show_completed;
    let view = notoplus_domain::filters::filter_tasks_for_view(
        &shell.snapshot,
        WidgetViewMode::Inbox,
        today,
        None,
        hide_done,
        today,
        now_ms,
        wstrings,
    );
    let raw_rows: Vec<_> = view.active.into_iter().chain(view.completed).collect();
    let filtered = apply_task_view_filters_and_sort(
        raw_rows,
        &shell.tasks_ui.task_search_query,
        &shell.prefs.task_view_prefs,
    );
    let visible_ids: Vec<String> = filtered.iter().map(|r| r.source_task_id.clone()).collect();

    let mut list = div().w_full().flex().flex_col();
    if filtered.is_empty() {
        list = list.child(
            div()
                .py(px(56.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.))
                .child(svg_icon("icons/inbox.svg", 28.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.muted_fg)
                        .child(strings.empty_tasks_preview),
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
            strings.smart_inbox,
            None,
            render_task_toolbar(shell, "unp", p, cx),
            p,
            cx,
        ))
        .child(
            div()
                .id("unplanned-list-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .px(px(16.))
                .pb(px(88.))
                .child(list),
        );
    if let Some(bulk) = render_bulk_action_bar(shell, &visible_ids, p, cx) {
        page = page.child(bulk);
    }
    if let Some(pop) = render_task_toolbar_popover(shell, "unp", 52.0, p, cx) {
        page = page.child(pop);
    }
    page.into_any_element()
}
