use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::{ConfirmModalState, ToolbarFilterSub, ToolbarSubMenu};
use crate::shell::ui_kit::{
    arke_icon_btn, arke_quiet_btn, arke_standard_btn, arke_switch_visual, tauri_dropdown_shell,
    tauri_menu_divider, with_tooltip,
};
use crate::theme::px;
use crate::theme::{FS_SM, NotoPalette, elev_dialog, hsla_from_hex, priority_color};
use crate::views::tasks::board::project_icon_path;
use crate::views::tasks::task_row::deterministic_tag_color;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, div,
};
use notoplus_domain::filters::{active_projects, find_tag_color_hex, project_color_hex};
use notoplus_domain::i18n::{DesktopStrings, WidgetStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::{LocaleMode, Priority, TaskSortOption};

fn menu_check_row(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    checked: bool,
    p: NotoPalette,
    on_click: impl Fn(&mut NotoShell, &gpui::ClickEvent, &mut gpui::Window, &mut Context<NotoShell>)
    + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .id(id.into())
        .w_full()
        .h(px(30.))
        .px(px(6.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .active(move |s| s.bg(p.wash_strong()))
        .on_click(cx.listener(on_click))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .text_size(px(FS_SM))
                .font_weight(if checked {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if checked { p.heading_fg() } else { p.body_fg() })
                .child(label.into()),
        )
        .child(if checked {
            svg_icon("icons/check.svg", 15.0, p.primary)
        } else {
            div().w(px(15.)).into_any_element()
        })
        .into_any_element()
}

fn submenu_trigger_row(
    id: impl Into<SharedString>,
    icon: Option<&'static str>,
    label: impl Into<SharedString>,
    active: bool,
    p: NotoPalette,
    on_click: impl Fn(&mut NotoShell, &gpui::ClickEvent, &mut gpui::Window, &mut Context<NotoShell>)
    + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut left = div().flex().items_center().gap(px(8.));
    if let Some(ico) = icon {
        left = left.child(svg_icon(ico, 16.0, p.body_fg()));
    }
    left = left.child(
        div()
            .text_size(px(FS_SM))
            .text_color(p.foreground)
            .child(label.into()),
    );
    div()
        .id(id.into())
        .w_full()
        .h(px(30.))
        .px(px(6.))
        .rounded(px(6.))
        .bg(if active {
            p.wash_strong()
        } else {
            gpui::transparent_black()
        })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .on_click(cx.listener(on_click))
        .child(left)
        .child(svg_icon("icons/chevron-right.svg", 14.0, p.muted_fg))
        .into_any_element()
}

fn sort_label(sort: TaskSortOption, strings: &DesktopStrings) -> &'static str {
    match sort {
        TaskSortOption::Default => strings.sort_default,
        TaskSortOption::TimeAsc => strings.sort_time_asc,
        TaskSortOption::TimeDesc => strings.sort_time_desc,
        TaskSortOption::NameAsc => strings.sort_name_asc,
        TaskSortOption::NameDesc => strings.sort_name_desc,
        TaskSortOption::PriorityDesc => strings.sort_priority_desc,
        TaskSortOption::PriorityAsc => strings.sort_priority_asc,
    }
}

fn append_view_options_scope_items(
    mut menu: gpui::Stateful<gpui::Div>,
    shell: &NotoShell,
    scope_id: &'static str,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> gpui::Stateful<gpui::Div> {
    let vp = &shell.prefs.task_view_prefs;
    let is_vi = shell.locale == LocaleMode::Vi;
    match scope_id {
        "board" => {
            menu = menu.child(menu_check_row(
                "tb-v-kanban",
                strings.board_view_kanban,
                vp.kanban_view,
                p,
                |this, _, _, c| {
                    this.prefs.task_view_prefs.kanban_view =
                        !this.prefs.task_view_prefs.kanban_view;
                    this.persist_task_view_prefs(c);
                },
                cx,
            ));
        }
        "tl" => {
            menu = menu
                .child(tauri_menu_divider(p))
                .child(menu_check_row(
                    "tb-v-lunar",
                    strings.task_lunar_toggle,
                    vp.show_lunar_calendar,
                    p,
                    |this, _, _, c| this.toggle_lunar_mode(c),
                    cx,
                ))
                .child(menu_check_row(
                    "tb-v-grp",
                    strings.toolbar_group_time_block,
                    vp.group_by_time_block,
                    p,
                    |this, _, _, c| {
                        this.prefs.task_view_prefs.group_by_time_block =
                            !this.prefs.task_view_prefs.group_by_time_block;
                        this.persist_task_view_prefs(c);
                    },
                    cx,
                ));
        }
        "rec" => {
            menu =
                menu.child(tauri_menu_divider(p)).child(
                    div()
                        .id("tb-v-rec-grp")
                        .w_full()
                        .h(px(32.))
                        .px(px(6.))
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.wash()))
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.recurring_group_by_status =
                                !this.tasks_ui.recurring_group_by_status;
                            c.notify();
                        }))
                        .child(div().text_size(px(FS_SM)).text_color(p.foreground).child(
                            if is_vi {
                                "Nhóm theo trạng thái"
                            } else {
                                "Group by status"
                            },
                        ))
                        .child(arke_switch_visual(
                            shell.tasks_ui.recurring_group_by_status,
                            p,
                        )),
                );
        }
        _ => {}
    }
    menu
}

fn render_view_options_flyout(
    shell: &NotoShell,
    scope_id: &'static str,
    top_px: f32,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let vp = &shell.prefs.task_view_prefs;
    let mut menu =
        tauri_dropdown_shell(SharedString::from(format!("{scope_id}-sub-view")), 224.0, p)
            .absolute()
            .top(px(top_px))
            .right(px(244.));

    if scope_id != "od" {
        menu = menu.child(menu_check_row(
            "tb-v-done",
            strings.toolbar_show_completed,
            vp.show_completed,
            p,
            |this, _, _, c| this.toggle_completed_visibility(c),
            cx,
        ));
    }
    menu = menu
        .child(menu_check_row(
            "tb-v-sub",
            strings.toolbar_show_subtasks,
            vp.show_subtasks,
            p,
            |this, _, _, c| {
                this.prefs.task_view_prefs.show_subtasks =
                    !this.prefs.task_view_prefs.show_subtasks;
                this.persist_task_view_prefs(c);
            },
            cx,
        ))
        .child(menu_check_row(
            "tb-v-tag",
            strings.toolbar_show_tags,
            vp.show_tags,
            p,
            |this, _, _, c| {
                this.prefs.task_view_prefs.show_tags = !this.prefs.task_view_prefs.show_tags;
                this.persist_task_view_prefs(c);
            },
            cx,
        ))
        .child(menu_check_row(
            "tb-v-desc",
            strings.toolbar_show_descriptions,
            vp.show_descriptions,
            p,
            |this, _, _, c| {
                this.prefs.task_view_prefs.show_descriptions =
                    !this.prefs.task_view_prefs.show_descriptions;
                this.persist_task_view_prefs(c);
            },
            cx,
        ));

    if scope_id != "board" {
        menu = menu.child(menu_check_row(
            "tb-v-proj",
            strings.toolbar_show_projects,
            vp.show_projects,
            p,
            |this, _, _, c| {
                this.prefs.task_view_prefs.show_projects =
                    !this.prefs.task_view_prefs.show_projects;
                this.persist_task_view_prefs(c);
            },
            cx,
        ));
    }
    append_view_options_scope_items(menu, shell, scope_id, strings, p, cx).into_any_element()
}

fn render_sort_by_flyout(
    shell: &NotoShell,
    scope_id: &'static str,
    top_px: f32,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let cur = shell.prefs.task_view_prefs.sort_by;
    let show_time = scope_id == "tl";
    let opts = [
        TaskSortOption::Default,
        TaskSortOption::TimeAsc,
        TaskSortOption::TimeDesc,
        TaskSortOption::NameAsc,
        TaskSortOption::NameDesc,
        TaskSortOption::PriorityDesc,
        TaskSortOption::PriorityAsc,
    ];
    let mut menu =
        tauri_dropdown_shell(SharedString::from(format!("{scope_id}-sub-sort")), 224.0, p)
            .absolute()
            .top(px(top_px))
            .right(px(244.));
    for (idx, opt) in opts.into_iter().enumerate() {
        if !show_time && matches!(opt, TaskSortOption::TimeAsc | TaskSortOption::TimeDesc) {
            continue;
        }
        menu = menu.child(menu_check_row(
            format!("tb-sort-{idx}"),
            sort_label(opt, strings),
            cur == opt,
            p,
            move |this, _, _, c| this.cycle_sort_option(opt, c),
            cx,
        ));
    }
    menu.into_any_element()
}

fn populate_filter_priority_items(
    mut menu: gpui::Stateful<gpui::Div>,
    shell: &NotoShell,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> gpui::Stateful<gpui::Div> {
    let vp = &shell.prefs.task_view_prefs;
    let is_vi = shell.locale == LocaleMode::Vi;
    menu = menu
        .child(menu_check_row(
            "tb-fp-all",
            if is_vi {
                "Tất cả ưu tiên"
            } else {
                "All Priorities"
            },
            vp.filter_priorities.is_empty(),
            p,
            |this, _, _, c| {
                this.prefs.task_view_prefs.filter_priorities.clear();
                this.persist_task_view_prefs(c);
            },
            cx,
        ))
        .child(tauri_menu_divider(p));
    for (idx, (prio, lbl)) in [
        (Priority::None, wstrings.priority_none),
        (Priority::Low, wstrings.priority_low),
        (Priority::Medium, wstrings.priority_medium),
        (Priority::High, wstrings.priority_high),
        (Priority::Urgent, wstrings.priority_urgent),
    ]
    .into_iter()
    .enumerate()
    {
        let active = vp.filter_priorities.contains(&prio);
        let accent = priority_color(prio, p);
        menu = menu.child(
            div()
                .id(SharedString::from(format!("tb-fp-{idx}")))
                .w_full()
                .h(px(30.))
                .px(px(6.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.toggle_filter_priority(prio, c);
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(svg_icon("icons/flag.svg", 15.0, accent))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(lbl),
                        ),
                )
                .child(if active {
                    svg_icon("icons/check.svg", 15.0, p.primary)
                } else {
                    div().w(px(15.)).into_any_element()
                }),
        );
    }
    menu
}

fn populate_filter_tag_items(
    mut menu: gpui::Stateful<gpui::Div>,
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> gpui::Stateful<gpui::Div> {
    let vp = &shell.prefs.task_view_prefs;
    let is_vi = shell.locale == LocaleMode::Vi;
    menu = menu
        .child(menu_check_row(
            "tb-ft-all",
            if is_vi {
                "Tất cả thẻ"
            } else {
                "All Tags"
            },
            vp.filter_tags.is_empty(),
            p,
            |this, _, _, c| {
                this.prefs.task_view_prefs.filter_tags.clear();
                this.persist_task_view_prefs(c);
            },
            cx,
        ))
        .child(tauri_menu_divider(p));
    if shell.snapshot.tags.is_empty() {
        return menu.child(
            div()
                .px(px(8.))
                .py(px(10.))
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(if is_vi {
                    "Không có thẻ nào"
                } else {
                    "No tags found"
                }),
        );
    }
    for (idx, tag) in shell.snapshot.tags.iter().enumerate() {
        let tname = tag.name.clone();
        let active = vp
            .filter_tags
            .iter()
            .any(|t| t.eq_ignore_ascii_case(&tname));
        let accent = find_tag_color_hex(&shell.snapshot, &tname)
            .map_or_else(|| deterministic_tag_color(&tname), hsla_from_hex);
        menu = menu.child(
            div()
                .id(SharedString::from(format!("tb-ft-{idx}")))
                .w_full()
                .h(px(30.))
                .px(px(6.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.toggle_filter_tag(tname.clone(), c);
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(div().size(px(11.)).rounded(px(3.)).bg(accent))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .truncate()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(tag.name.clone()),
                        ),
                )
                .child(if active {
                    svg_icon("icons/check.svg", 15.0, p.primary)
                } else {
                    div().w(px(15.)).into_any_element()
                }),
        );
    }
    menu
}

fn populate_filter_project_items(
    mut menu: gpui::Stateful<gpui::Div>,
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> gpui::Stateful<gpui::Div> {
    let vp = &shell.prefs.task_view_prefs;
    let is_vi = shell.locale == LocaleMode::Vi;
    let projects = active_projects(&shell.snapshot);
    menu = menu
        .child(menu_check_row(
            "tb-fpr-all",
            if is_vi {
                "Tất cả dự án"
            } else {
                "All Projects"
            },
            vp.filter_project_ids.is_empty(),
            p,
            |this, _, _, c| {
                this.prefs.task_view_prefs.filter_project_ids.clear();
                this.persist_task_view_prefs(c);
            },
            cx,
        ))
        .child(tauri_menu_divider(p));
    if projects.is_empty() {
        return menu.child(
            div()
                .px(px(8.))
                .py(px(10.))
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(if is_vi {
                    "Không có dự án nào"
                } else {
                    "No projects found"
                }),
        );
    }
    for (idx, proj) in projects.into_iter().enumerate() {
        let pid = proj.id.clone();
        let active = vp.filter_project_ids.contains(&pid);
        let accent = hsla_from_hex(&project_color_hex(&proj));
        menu = menu.child(
            div()
                .id(SharedString::from(format!("tb-fpr-{idx}")))
                .w_full()
                .h(px(30.))
                .px(px(6.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.toggle_filter_project(pid.clone(), c);
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(svg_icon(
                            project_icon_path(proj.icon.as_deref()),
                            15.0,
                            accent,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .truncate()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(proj.name),
                        ),
                )
                .child(if active {
                    svg_icon("icons/check.svg", 15.0, p.primary)
                } else {
                    div().w(px(15.)).into_any_element()
                }),
        );
    }
    menu
}

fn render_filter_level3_flyout(
    shell: &NotoShell,
    sub: ToolbarFilterSub,
    top_px: f32,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let menu = tauri_dropdown_shell("tb-sub-filter-l3", 196.0, p)
        .absolute()
        .top(px(top_px))
        .right(px(444.))
        .max_h(px(320.))
        .overflow_y_scroll();
    match sub {
        ToolbarFilterSub::Priority => populate_filter_priority_items(menu, shell, wstrings, p, cx),
        ToolbarFilterSub::Tags => populate_filter_tag_items(menu, shell, p, cx),
        ToolbarFilterSub::Project => populate_filter_project_items(menu, shell, p, cx),
    }
    .into_any_element()
}

fn render_filter_by_flyout(
    shell: &NotoShell,
    scope_id: &'static str,
    top_px: f32,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let vp = &shell.prefs.task_view_prefs;
    let is_vi = shell.locale == LocaleMode::Vi;
    let fsub = shell.tasks_ui.toolbar_filter_sub;
    let show_overdue = matches!(scope_id, "tl" | "board");
    let show_project = scope_id != "board";

    let mut menu = tauri_dropdown_shell(
        SharedString::from(format!("{scope_id}-sub-filter")),
        196.0,
        p,
    )
    .absolute()
    .top(px(top_px))
    .right(px(244.));

    if show_overdue {
        menu = menu
            .child(menu_check_row(
                "tb-f-overdue",
                strings.toolbar_overdue_only,
                vp.filter_overdue,
                p,
                |this, _, _, c| {
                    this.prefs.task_view_prefs.filter_overdue =
                        !this.prefs.task_view_prefs.filter_overdue;
                    this.persist_task_view_prefs(c);
                },
                cx,
            ))
            .child(tauri_menu_divider(p));
    }

    menu = menu
        .child(submenu_trigger_row(
            "tb-f-by-prio",
            None,
            if is_vi {
                "Theo ưu tiên"
            } else {
                "By Priority"
            },
            fsub == Some(ToolbarFilterSub::Priority),
            p,
            |this, _, _, c| {
                this.tasks_ui.toolbar_filter_sub =
                    if this.tasks_ui.toolbar_filter_sub == Some(ToolbarFilterSub::Priority) {
                        None
                    } else {
                        Some(ToolbarFilterSub::Priority)
                    };
                c.notify();
            },
            cx,
        ))
        .child(submenu_trigger_row(
            "tb-f-by-tags",
            None,
            if is_vi { "Theo thẻ" } else { "By Tags" },
            fsub == Some(ToolbarFilterSub::Tags),
            p,
            |this, _, _, c| {
                this.tasks_ui.toolbar_filter_sub =
                    if this.tasks_ui.toolbar_filter_sub == Some(ToolbarFilterSub::Tags) {
                        None
                    } else {
                        Some(ToolbarFilterSub::Tags)
                    };
                c.notify();
            },
            cx,
        ));

    if show_project {
        menu = menu.child(submenu_trigger_row(
            "tb-f-by-proj",
            None,
            if is_vi { "Theo dự án" } else { "By Project" },
            fsub == Some(ToolbarFilterSub::Project),
            p,
            |this, _, _, c| {
                this.tasks_ui.toolbar_filter_sub =
                    if this.tasks_ui.toolbar_filter_sub == Some(ToolbarFilterSub::Project) {
                        None
                    } else {
                        Some(ToolbarFilterSub::Project)
                    };
                c.notify();
            },
            cx,
        ));
    }
    menu.into_any_element()
}

/// Tauri `TaskToolbar` trigger: single `32x32` icon-only `⋮` outlined button.
pub(crate) fn render_task_toolbar(
    shell: &NotoShell,
    scope_id: &'static str,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let vp = &shell.prefs.task_view_prefs;
    let active_filters = vp.filter_priorities.len()
        + vp.filter_project_ids.len()
        + vp.filter_tags.len()
        + usize::from(vp.filter_overdue);
    let pop_open = shell.tasks_ui.show_toolbar_popover;
    let has_indicator = active_filters > 0 || shell.tasks_ui.is_selecting_mode;
    let tip = if shell.locale == LocaleMode::Vi {
        "Tuỳ chọn khác"
    } else {
        "More Options"
    };

    with_tooltip(
        arke_standard_btn(
            SharedString::from(format!("{scope_id}-tb-toggle")),
            pop_open,
            p,
        )
        .relative()
        .w(px(32.))
        .px_0()
        .on_click(cx.listener(|this, _, _, c| {
            this.tasks_ui.show_toolbar_popover = !this.tasks_ui.show_toolbar_popover;
            if !this.tasks_ui.show_toolbar_popover {
                this.tasks_ui.toolbar_open_sub = None;
                this.tasks_ui.toolbar_filter_sub = None;
            }
            c.notify();
        }))
        .child(svg_icon(
            "icons/dots-vertical.svg",
            16.0,
            if pop_open || has_indicator {
                p.primary
            } else {
                p.body_fg()
            },
        ))
        .when(has_indicator, |el| {
            el.child(
                div()
                    .absolute()
                    .top(px(5.))
                    .right(px(5.))
                    .size(px(6.))
                    .rounded(px(999.))
                    .bg(p.primary),
            )
        }),
        tip,
    )
    .into_any_element()
}

fn render_toolbar_root_menu(
    shell: &NotoShell,
    scope_id: &'static str,
    top_offset_px: f32,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let select_on = shell.tasks_ui.is_selecting_mode;
    let open_sub = shell.tasks_ui.toolbar_open_sub;
    let select_lbl = if select_on {
        if shell.locale == LocaleMode::Vi {
            "Tắt chọn nhiều"
        } else {
            "Disable Multi-Select"
        }
    } else {
        strings.toolbar_multi_select
    };

    let mut root_menu =
        tauri_dropdown_shell(SharedString::from(format!("{scope_id}-tb-panel")), 224.0, p)
            .absolute()
            .top(px(top_offset_px))
            .right(px(16.));

    if scope_id != "rec" {
        root_menu = root_menu
            .child(
                div()
                    .id(SharedString::from(format!("{scope_id}-tb-select")))
                    .w_full()
                    .h(px(30.))
                    .px(px(6.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.wash()))
                    .on_click(cx.listener(|this, _, _, c| {
                        this.tasks_ui.is_selecting_mode = !this.tasks_ui.is_selecting_mode;
                        if !this.tasks_ui.is_selecting_mode {
                            this.tasks_ui.selected_task_ids.clear();
                            this.tasks_ui.show_bulk_move_popover = false;
                        }
                        this.tasks_ui.show_toolbar_popover = false;
                        this.tasks_ui.toolbar_open_sub = None;
                        this.tasks_ui.toolbar_filter_sub = None;
                        c.notify();
                    }))
                    .child(svg_icon(
                        "icons/square-check.svg",
                        16.0,
                        if select_on { p.primary } else { p.body_fg() },
                    ))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .text_color(p.foreground)
                            .child(select_lbl),
                    ),
            )
            .child(tauri_menu_divider(p));
    }

    root_menu
        .child(submenu_trigger_row(
            format!("{scope_id}-tb-sub-view"),
            Some("icons/adjustments.svg"),
            strings.toolbar_view_options,
            open_sub == Some(ToolbarSubMenu::ViewOptions),
            p,
            |this, _, _, c| {
                this.tasks_ui.toolbar_filter_sub = None;
                this.tasks_ui.toolbar_open_sub =
                    if this.tasks_ui.toolbar_open_sub == Some(ToolbarSubMenu::ViewOptions) {
                        None
                    } else {
                        Some(ToolbarSubMenu::ViewOptions)
                    };
                c.notify();
            },
            cx,
        ))
        .child(submenu_trigger_row(
            format!("{scope_id}-tb-sub-sort"),
            Some("icons/sort-ascending.svg"),
            strings.toolbar_sort_by,
            open_sub == Some(ToolbarSubMenu::SortBy),
            p,
            |this, _, _, c| {
                this.tasks_ui.toolbar_filter_sub = None;
                this.tasks_ui.toolbar_open_sub =
                    if this.tasks_ui.toolbar_open_sub == Some(ToolbarSubMenu::SortBy) {
                        None
                    } else {
                        Some(ToolbarSubMenu::SortBy)
                    };
                c.notify();
            },
            cx,
        ))
        .child(submenu_trigger_row(
            format!("{scope_id}-tb-sub-filter"),
            Some("icons/filter.svg"),
            strings.toolbar_filter_by,
            open_sub == Some(ToolbarSubMenu::FilterBy),
            p,
            |this, _, _, c| {
                this.tasks_ui.toolbar_filter_sub = None;
                this.tasks_ui.toolbar_open_sub =
                    if this.tasks_ui.toolbar_open_sub == Some(ToolbarSubMenu::FilterBy) {
                        None
                    } else {
                        Some(ToolbarSubMenu::FilterBy)
                    };
                c.notify();
            },
            cx,
        ))
        .into_any_element()
}

/// Exact Tauri cascading `TaskToolbar` menu (`224px` root -> `View Options / Sort By / Filter By`
/// side flyouts + 3rd-level filter submenus).
pub(crate) fn render_task_toolbar_popover(
    shell: &NotoShell,
    scope_id: &'static str,
    top_offset_px: f32,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.tasks_ui.show_toolbar_popover {
        return None;
    }
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let open_sub = shell.tasks_ui.toolbar_open_sub;

    let mut backdrop = div()
        .id(SharedString::from(format!("{scope_id}-tb-backdrop")))
        .absolute()
        .inset_0()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, c| {
                this.tasks_ui.show_toolbar_popover = false;
                this.tasks_ui.toolbar_open_sub = None;
                this.tasks_ui.toolbar_filter_sub = None;
                c.notify();
            }),
        )
        .child(render_toolbar_root_menu(
            shell,
            scope_id,
            top_offset_px,
            strings,
            p,
            cx,
        ));

    match open_sub {
        Some(ToolbarSubMenu::ViewOptions) => {
            backdrop = backdrop.child(render_view_options_flyout(
                shell,
                scope_id,
                top_offset_px,
                strings,
                p,
                cx,
            ));
        }
        Some(ToolbarSubMenu::SortBy) => {
            backdrop = backdrop.child(render_sort_by_flyout(
                shell,
                scope_id,
                top_offset_px + 28.0,
                strings,
                p,
                cx,
            ));
        }
        Some(ToolbarSubMenu::FilterBy) => {
            backdrop = backdrop.child(render_filter_by_flyout(
                shell,
                scope_id,
                top_offset_px + 56.0,
                strings,
                p,
                cx,
            ));
            if let Some(fsub) = shell.tasks_ui.toolbar_filter_sub {
                backdrop = backdrop.child(render_filter_level3_flyout(
                    shell,
                    fsub,
                    top_offset_px + 56.0,
                    wstrings,
                    p,
                    cx,
                ));
            }
        }
        None => {}
    }

    Some(backdrop.into_any_element())
}

fn render_bulk_action_buttons(
    all_ids: Vec<String>,
    move_lbl: &'static str,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(
            arke_quiet_btn("bulk-select-all", false, p)
                .on_click(cx.listener(move |this, _, _, c| {
                    for id in &all_ids {
                        this.tasks_ui.selected_task_ids.insert(id.clone());
                    }
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(strings.bulk_select_all),
                ),
        )
        .child(
            arke_quiet_btn("bulk-move-toggle", false, p)
                .on_click(cx.listener(|this, _, w, c| {
                    if this.tasks_ui.selected_task_ids.is_empty() {
                        return;
                    }
                    this.tasks_ui.bulk_move_selected_project_id = None;
                    this.tasks_ui.bulk_move_search_query.clear();
                    this.tasks_ui
                        .bulk_move_search_input
                        .update(c, |s, ic| s.set_value("", w, ic));
                    this.tasks_ui.show_bulk_move_popover = true;
                    c.notify();
                }))
                .child(svg_icon("icons/folder-symlink.svg", 16.0, p.body_fg()))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(move_lbl),
                ),
        )
        .child(
            div()
                .id("bulk-del-req")
                .h(px(32.))
                .px(px(10.))
                .rounded(px(8.))
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.destructive_soft()))
                .on_click(cx.listener(|this, _, _, c| {
                    let n = this.tasks_ui.selected_task_ids.len();
                    if n > 0 {
                        this.tasks_ui.confirm_modal = ConfirmModalState::BulkDeleteTasks(n);
                        c.notify();
                    }
                }))
                .child(svg_icon("icons/trash.svg", 16.0, p.destructive))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.destructive)
                        .child(strings.bulk_delete),
                ),
        )
        .into_any_element()
}

/// Exact Tauri bottom-centered `BulkActionBar` (`Move` -> `MoveTasksToProjectModal`,
/// `Delete` -> `ConfirmModal`).
pub(crate) fn render_bulk_action_bar(
    shell: &NotoShell,
    visible_task_ids: &[String],
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.tasks_ui.is_selecting_mode && shell.tasks_ui.selected_task_ids.is_empty() {
        return None;
    }
    let strings = desktop_strings_for(shell.locale);
    let selected_count = shell.tasks_ui.selected_task_ids.len();
    let all_ids: Vec<String> = visible_task_ids.to_vec();
    let move_lbl = if shell.locale == LocaleMode::Vi {
        "Di chuyển"
    } else {
        "Move"
    };

    let sidebar_w = 62.0 + shell.secondary_sidebar_width();
    let detail_w = if shell.tasks_ui.selected_task_id.is_some() {
        384.0
    } else {
        0.0
    };
    let content_w = (shell.viewport_width - sidebar_w - detail_w).max(380.0);
    let left_px = ((content_w - 380.0) / 2.0).max(16.0);

    let bar = div()
        .id("bulk-action-bar")
        .absolute()
        .bottom(px(28.))
        .left(px(left_px))
        .min_w(px(320.))
        .px(px(16.))
        .py(px(8.))
        .rounded(px(8.))
        .bg(p.popover)
        .border_1()
        .border_color(p.border)
        .shadow(elev_dialog(p))
        .flex()
        .items_center()
        .gap(px(14.))
        .child(
            div()
                .pr(px(14.))
                .border_r_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    arke_icon_btn("bulk-clear", 24.0, false, p)
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.selected_task_ids.clear();
                            this.tasks_ui.is_selecting_mode = false;
                            this.tasks_ui.show_bulk_move_popover = false;
                            c.notify();
                        }))
                        .child(svg_icon("icons/x.svg", 14.0, p.muted_fg)),
                )
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.heading_fg())
                        .child(format!("{selected_count} {}", strings.bulk_selected_suffix)),
                ),
        )
        .child(render_bulk_action_buttons(
            all_ids, move_lbl, strings, p, cx,
        ));

    Some(bar.into_any_element())
}
