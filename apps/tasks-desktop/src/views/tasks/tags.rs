use crate::shell::NotoShell;
use crate::shell::sidebar::{heading_text, svg_icon};
use crate::shell::tasks_state::ConfirmModalState;
use crate::shell::ui_kit::{
    arke_icon_btn, arke_standard_btn, count_square_badge, empty_state_hero, tauri_dropdown_shell,
    view_toolbar, with_tooltip,
};
use crate::theme::px;
use crate::theme::{FS_SM, NotoPalette, hsla_from_hex};
use crate::views::tasks::task_row::{deterministic_tag_color, render_task_row};
use crate::views::tasks::timeline::render_fern_list_header;
use crate::views::tasks::toolbar::{
    render_bulk_action_bar, render_task_toolbar, render_task_toolbar_popover,
};
use chrono::Local;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div,
};
use gpui_component::input::Input;
use notoplus_domain::filters::{apply_task_view_filters_and_sort, project_all_root_tasks};
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::LocaleMode;
use notoplus_domain::tasks_analytics::{TagSortOrder, TagSummaryRow, collect_tag_summaries};

fn render_tag_row(
    idx: usize,
    tag: &TagSummaryRow,
    locale: LocaleMode,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tag_name = tag.name.clone();
    let tag_color_hex = tag.color.clone();
    let name_del = tag.name.clone();
    let accent = if tag.color.starts_with('#') {
        hsla_from_hex(&tag.color)
    } else {
        deterministic_tag_color(&tag.name)
    };
    let count_lbl = if locale == LocaleMode::Vi {
        format!("({} việc)", tag.task_count)
    } else if tag.task_count == 1 {
        "(1 task)".to_string()
    } else {
        format!("({} tasks)", tag.task_count)
    };
    let grp = SharedString::from(format!("tag-row-grp-{idx}"));

    div()
        .id(SharedString::from(format!("tag-row-{idx}")))
        .group(grp.clone())
        .w_full()
        .px(px(10.))
        .py(px(10.))
        .rounded(px(8.))
        .border_b_1()
        .border_color(p.border_subtle())
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .hover(move |s| s.bg(p.wash()))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .flex_1()
                .min_w(px(0.))
                .child(
                    div()
                        .size(px(12.))
                        .rounded(px(3.))
                        .bg(accent)
                        .flex_shrink_0(),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.heading_fg())
                        .child(tag.name.clone()),
                )
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.muted_fg)
                        .child(count_lbl),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .opacity(0.0)
                .group_hover(grp, |s| s.opacity(1.0))
                .child(with_tooltip(
                    arke_icon_btn(SharedString::from(format!("tag-ren-{idx}")), 32.0, false, p)
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            this.open_edit_global_tag_modal(
                                Some(&tag_name),
                                &tag_color_hex,
                                inner_cx,
                            );
                        }))
                        .child(svg_icon("icons/pencil.svg", 15.0, p.body_fg())),
                    strings.tag_rename_btn,
                ))
                .child(with_tooltip(
                    arke_icon_btn(SharedString::from(format!("tag-del-{idx}")), 32.0, false, p)
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            this.tasks_ui.confirm_modal =
                                ConfirmModalState::DeleteTag(name_del.clone());
                            inner_cx.notify();
                        }))
                        .child(svg_icon("icons/trash.svg", 15.0, p.destructive)),
                    strings.detail_delete_btn,
                )),
        )
        .into_any_element()
}

/// Exact Tauri `TagsView` sort menu (`w-48` 192px, `p-1` 4px, `rounded-lg` 8px, 4 radio rows).
fn render_tag_sort_dropdown(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.tasks_ui.show_tag_sort_menu {
        return None;
    }
    let cur = shell.tasks_ui.tag_sort;
    let opts = [
        (TagSortOrder::NameAsc, strings.tags_sort_name_asc),
        (TagSortOrder::NameDesc, strings.tags_sort_name_desc),
        (TagSortOrder::CountDesc, strings.tags_sort_count_desc),
        (TagSortOrder::CountAsc, strings.tags_sort_count_asc),
    ];
    let mut menu = tauri_dropdown_shell("tags-sort-menu", 192.0, p)
        .absolute()
        .top(px(48.))
        .right(px(16.));
    for (idx, (order, lbl)) in opts.into_iter().enumerate() {
        let active = cur == order;
        menu = menu.child(
            div()
                .id(SharedString::from(format!("tags-sort-opt-{idx}")))
                .w_full()
                .h(px(30.))
                .px(px(6.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .active(move |s| s.bg(p.wash_strong()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.tag_sort = order;
                    this.tasks_ui.show_tag_sort_menu = false;
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(if active {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if active { p.heading_fg() } else { p.body_fg() })
                        .child(lbl),
                )
                .child(if active {
                    svg_icon("icons/check.svg", 15.0, p.primary)
                } else {
                    div().w(px(15.)).into_any_element()
                }),
        );
    }
    Some(
        div()
            .id("tags-sort-backdrop")
            .absolute()
            .inset_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, c| {
                    this.tasks_ui.show_tag_sort_menu = false;
                    c.notify();
                }),
            )
            .child(menu)
            .into_any_element(),
    )
}

fn render_single_tag_smart_list(
    shell: &NotoShell,
    tag_name: &str,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let hide_done = !shell.prefs.task_view_prefs.show_completed;
    let target_lower = tag_name.trim().trim_start_matches('#').to_lowercase();

    let all_view = project_all_root_tasks(&shell.snapshot, hide_done, today, now_ms, wstrings);
    let matching: Vec<_> = all_view
        .active
        .into_iter()
        .chain(all_view.completed)
        .filter(|r| {
            r.tags
                .iter()
                .any(|t| t.trim().trim_start_matches('#').to_lowercase() == target_lower)
        })
        .collect();
    let filtered = apply_task_view_filters_and_sort(
        matching,
        &shell.tasks_ui.task_search_query,
        &shell.prefs.task_view_prefs,
    );
    let visible_ids: Vec<String> = filtered.iter().map(|r| r.source_task_id.clone()).collect();

    let mut list = div().w_full().flex().flex_col();
    if filtered.is_empty() {
        list = list.child(
            div()
                .py(px(56.))
                .text_center()
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(strings.empty_tasks_preview),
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
            format!("#{tag_name}"),
            None,
            render_task_toolbar(shell, "tagf", p, cx),
            p,
            cx,
        ))
        .child(
            div()
                .id("fern-tag-tasks-scroll")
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
    if let Some(pop) = render_task_toolbar_popover(shell, "tagf", 52.0, p, cx) {
        page = page.child(pop);
    }
    page.into_any_element()
}

pub(crate) fn render_tags_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    if let Some(tag_name) = shell.tasks_ui.selected_tag_filter.as_deref() {
        return render_single_tag_smart_list(shell, tag_name, p, cx);
    }
    let strings = desktop_strings_for(shell.locale);
    let rows = collect_tag_summaries(
        &shell.snapshot,
        &shell.tasks_ui.tag_filter_query,
        shell.tasks_ui.tag_sort,
    );
    let sort_tip = if shell.locale == LocaleMode::Vi {
        "Sắp xếp thẻ"
    } else {
        "Sort Options"
    };

    let header_left = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(svg_icon("icons/tag.svg", 18.0, p.heading_fg()))
        .child(heading_text(strings.task_nav_tags, p))
        .child(count_square_badge(rows.len(), false, p))
        .into_any_element();

    let header_right = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .w(px(192.))
                .child(Input::new(&shell.tasks_ui.tag_search_input).cleanable(true)),
        )
        .child(with_tooltip(
            arke_standard_btn("btn-tags-sort", shell.tasks_ui.show_tag_sort_menu, p)
                .w(px(32.))
                .px_0()
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.tasks_ui.show_tag_sort_menu = !this.tasks_ui.show_tag_sort_menu;
                    inner_cx.notify();
                }))
                .child(svg_icon(
                    "icons/sort-ascending.svg",
                    16.0,
                    if shell.tasks_ui.show_tag_sort_menu {
                        p.primary
                    } else {
                        p.body_fg()
                    },
                )),
            sort_tip,
        ))
        .into_any_element();

    let mut list = div().flex().flex_col();
    if rows.is_empty() {
        list = list.child(empty_state_hero(
            "icons/tag.svg",
            strings.task_nav_tags,
            strings.tags_empty,
            None,
            p,
        ));
    } else {
        for (idx, tag) in rows.iter().enumerate() {
            list = list.child(render_tag_row(idx, tag, shell.locale, strings, p, cx));
        }
    }

    let mut page = div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .child(view_toolbar(header_left, header_right, p))
        .child(
            div()
                .id("tags-list-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .px(px(20.))
                .py(px(16.))
                .pb(px(76.))
                .flex()
                .justify_center()
                .child(div().w_full().max_w(px(520.)).child(list)),
        );
    if let Some(pop) = render_tag_sort_dropdown(shell, strings, p, cx) {
        page = page.child(pop);
    }
    page.into_any_element()
}
