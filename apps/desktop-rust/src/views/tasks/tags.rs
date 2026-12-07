use crate::shell::NotoShell;
use crate::shell::sidebar::{heading_text, pill_chip, svg_icon};
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::input::Input;
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::tasks_analytics::{TagSortOrder, collect_tag_summaries};

fn render_tag_card(
    idx: usize,
    tag_name: &str,
    task_count: usize,
    shell: &NotoShell,
    strings: &notoplus_domain::i18n::DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let name_del = tag_name.to_string();
    let name_edit = tag_name.to_string();
    let is_editing = shell.tasks_ui.renaming_tag.as_deref() == Some(tag_name);

    let title_area: AnyElement = if is_editing {
        div()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .items_center()
            .gap(px(4.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(Input::new(&shell.tasks_ui.tag_rename_input)),
            )
            .child(
                div()
                    .id(SharedString::from(format!("tag-save-{idx}")))
                    .size(px(22.))
                    .flex_shrink_0()
                    .rounded(px(4.))
                    .bg(p.primary)
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, inner_cx| {
                        this.commit_inline_tag_rename(inner_cx);
                    }))
                    .child(svg_icon("icons/check.svg", 11.0, p.primary_fg)),
            )
            .into_any_element()
    } else {
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .flex_1()
            .min_w(px(0.))
            .child(svg_icon("icons/tag.svg", 14.0, p.muted_fg))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .text_size(px(FS_SM))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(p.foreground)
                    .child(format!("#{tag_name}")),
            )
            .into_any_element()
    };

    div()
        .w(px(240.))
        .p(px(12.))
        .rounded(px(10.))
        .bg(p.card)
        .border_1()
        .border_color(if is_editing { p.ring } else { p.border })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(title_area)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(pill_chip(task_count.to_string(), p))
                .child(
                    div()
                        .id(SharedString::from(format!("tag-ren-{idx}")))
                        .px(px(6.))
                        .h(px(22.))
                        .rounded(px(4.))
                        .bg(p.muted)
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.hover))
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            this.start_inline_tag_rename(&name_edit, inner_cx);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.foreground)
                                .child(strings.tag_rename_btn),
                        ),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("tag-del-{idx}")))
                        .size(px(24.))
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.hover))
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            this.delete_global_tag(&name_del, inner_cx);
                        }))
                        .child(svg_icon("icons/trash.svg", 13.0, p.muted_fg)),
                ),
        )
        .into_any_element()
}

fn render_tags_toolbar(
    shell: &NotoShell,
    row_count: usize,
    strings: &notoplus_domain::i18n::DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(svg_icon("icons/tag.svg", 18.0, p.foreground))
                        .child(heading_text(
                            format!("{} ({row_count})", strings.task_nav_tags),
                            p,
                        )),
                )
                .child(
                    div()
                        .id("btn-tags-sort")
                        .h(px(28.))
                        .px(px(10.))
                        .rounded(px(6.))
                        .bg(p.card)
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, inner_cx| {
                            this.tasks_ui.tag_sort = match this.tasks_ui.tag_sort {
                                TagSortOrder::NameAsc => TagSortOrder::CountDesc,
                                TagSortOrder::CountDesc => TagSortOrder::NameDesc,
                                TagSortOrder::NameDesc => TagSortOrder::CountAsc,
                                TagSortOrder::CountAsc => TagSortOrder::NameAsc,
                            };
                            inner_cx.notify();
                        }))
                        .child(div().text_size(px(FS_XS)).text_color(p.foreground).child(
                            match shell.tasks_ui.tag_sort {
                                TagSortOrder::NameAsc => strings.tags_sort_name_asc,
                                TagSortOrder::NameDesc => strings.tags_sort_name_desc,
                                TagSortOrder::CountDesc => strings.tags_sort_count_desc,
                                TagSortOrder::CountAsc => strings.tags_sort_count_asc,
                            },
                        )),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .w(px(240.))
                        .child(Input::new(&shell.tasks_ui.tag_search_input)),
                )
                .child(
                    div()
                        .w(px(220.))
                        .child(Input::new(&shell.tasks_ui.new_tag_input)),
                )
                .child(
                    div()
                        .id("btn-tags-add")
                        .h(px(32.))
                        .px(px(12.))
                        .rounded(px(8.))
                        .bg(p.primary)
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, w, c| this.create_tag_from_input(w, c)))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(p.primary_fg)
                                .child(strings.tags_add_btn),
                        ),
                ),
        )
        .into_any_element()
}

pub(crate) fn render_tags_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let rows = collect_tag_summaries(
        &shell.snapshot,
        &shell.tasks_ui.tag_filter_query,
        shell.tasks_ui.tag_sort,
    );

    let mut grid = div().flex().flex_wrap().gap(px(8.));
    if rows.is_empty() {
        grid = grid.child(
            div()
                .w_full()
                .p(px(18.))
                .rounded(px(10.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(strings.tags_empty),
        );
    } else {
        for (idx, tag) in rows.iter().enumerate() {
            grid = grid.child(render_tag_card(
                idx,
                &tag.name,
                tag.task_count,
                shell,
                strings,
                p,
                cx,
            ));
        }
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(render_tags_toolbar(shell, rows.len(), strings, p, cx))
        .child(grid)
        .into_any_element()
}
