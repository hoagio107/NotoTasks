use crate::theme::px;
pub(crate) mod board;
pub(crate) mod calendar;
pub(crate) mod calendar_hover;
pub(crate) mod calendar_picker;
pub(crate) mod context_menu;
pub(crate) mod detail_panel;
pub(crate) mod detail_popovers;
pub(crate) mod focus;
pub(crate) mod gantt;
pub(crate) mod kanban;
pub(crate) mod matrix;
pub(crate) mod modals;
pub(crate) mod overdue;
pub(crate) mod projects_panel;
pub(crate) mod quick_add;
pub(crate) mod recurring;
pub(crate) mod repeat_popover;
pub(crate) mod search_modal;
pub(crate) mod sidebar_calendar;
pub(crate) mod statistics;
pub(crate) mod tags;
pub(crate) mod task_row;
pub(crate) mod timeline;
pub(crate) mod toolbar;
pub(crate) mod trash;
pub(crate) mod unplanned;

use crate::shell::NotoShell;
use crate::shell::sidebar::{NavSection, TaskSubTab, svg_icon};
use crate::shell::ui_kit::with_tooltip;
use crate::theme::{FS_SM, FS_XS, NotoPalette, hsla_from_hex};
use board::render_board_view;
use calendar::render_calendar_view;
use chrono::{Days, Local};
use detail_panel::render_task_detail_panel;
use focus::render_focus_view;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div,
};
use kanban::render_kanban_view;
use notoplus_domain::filters::task_appears_on_date;
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for};
use notoplus_domain::tasks_analytics::collect_tag_summaries;
use notoplus_domain::tasks_ops::trashed_root_tasks;
use notoplus_platform::launch_widget_app;
use overdue::render_overdue_view;
use projects_panel::render_projects_panel;
use recurring::render_recurring_view;
use sidebar_calendar::render_sidebar_mini_calendar;
use statistics::render_statistics_view;
use tags::render_tags_view;
use timeline::render_timeline_view;
use trash::{render_completed_or_wontdo_view, render_trash_view};
use unplanned::render_unplanned_view;

struct SmartListCounts {
    today: usize,
    tomorrow: usize,
    next_7_days: usize,
    inbox: usize,
    all_open: usize,
    overdue: usize,
    completed: usize,
    wont_do: usize,
    trash: usize,
}

fn compute_smart_list_counts(shell: &NotoShell, overdue_count: i32) -> SmartListCounts {
    let today = Local::now().date_naive();
    let tomorrow = today + Days::new(1);
    let mut c = SmartListCounts {
        today: 0,
        tomorrow: 0,
        next_7_days: 0,
        inbox: 0,
        all_open: 0,
        overdue: usize::try_from(overdue_count.max(0)).unwrap_or(0),
        completed: 0,
        wont_do: 0,
        trash: trashed_root_tasks(&shell.snapshot).len(),
    };
    for task in &shell.snapshot.tasks {
        if task.parent_id.is_some() || task.is_trashed() {
            continue;
        }
        if task.is_cancelled() {
            c.wont_do += 1;
            continue;
        }
        if task.completed {
            c.completed += 1;
            continue;
        }
        c.all_open += 1;
        if task.due_date.is_none() && task.scheduled_date.is_none() {
            c.inbox += 1;
        }
        if task_appears_on_date(task, today) {
            c.today += 1;
        }
        if task_appears_on_date(task, tomorrow) {
            c.tomorrow += 1;
        }
        if (0..7_u64).any(|d| task_appears_on_date(task, today + Days::new(d))) {
            c.next_7_days += 1;
        }
    }
    c
}

fn switch_task_tab(this: &mut NotoShell, tab: TaskSubTab, cx: &mut Context<NotoShell>) {
    this.settings_modal_open = false;
    this.active_section = NavSection::Tasks;
    this.select_task(None, cx);
    this.task_tab = tab;
    if tab == TaskSubTab::Today {
        let today = Local::now().date_naive();
        this.tasks_ui.selected_date = today;
        this.tasks_ui.sidebar_cal_anchor_month = today;
    } else if tab == TaskSubTab::Tomorrow {
        let tomorrow = Local::now().date_naive() + Days::new(1);
        this.tasks_ui.selected_date = tomorrow;
        this.tasks_ui.sidebar_cal_anchor_month = tomorrow;
    }
    this.tasks_ui.show_toolbar_popover = false;
    this.tasks_ui.show_tag_sort_menu = false;
    this.tasks_ui.show_bulk_move_popover = false;
    this.tasks_ui.board_ui.project_menu_id = None;
    this.tasks_ui.show_date_jump_popover = false;
    this.refresh_view_cache();
    cx.notify();
}

#[derive(Clone, Copy)]
struct ListsNavRowSpec {
    id: &'static str,
    icon: &'static str,
    label: &'static str,
    count: usize,
    danger_count: bool,
    active: bool,
    target: TaskSubTab,
}

fn render_lists_nav_row(
    spec: ListsNavRowSpec,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let icon_col = if spec.danger_count && spec.count > 0 {
        p.destructive
    } else if spec.active {
        p.readable_accent
    } else {
        p.muted_fg
    };
    let active = spec.active;
    let target = spec.target;

    div()
        .id(spec.id)
        .w_full()
        .h(px(36.))
        .px(px(10.))
        .rounded(px(7.))
        .bg(if active {
            p.lists_active_bg()
        } else {
            gpui::transparent_black()
        })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .cursor_pointer()
        .hover(move |s| if active { s } else { s.bg(p.wash()) })
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            if target == TaskSubTab::TagFilter {
                this.tasks_ui.selected_tag_filter = None;
            }
            switch_task_tab(this, target, inner_cx);
        }))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(9.))
                .child(svg_icon(spec.icon, 16.0, icon_col))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .font_weight(if active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if active { p.heading_fg() } else { p.body_fg() })
                        .child(spec.label),
                ),
        )
        .when(spec.count > 0, |el| {
            el.child(
                div()
                    .text_size(px(FS_XS))
                    .font_weight(if spec.danger_count {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(if spec.danger_count {
                        p.destructive
                    } else {
                        p.muted_fg
                    })
                    .child(spec.count.to_string()),
            )
        })
        .into_any_element()
}

fn render_lists_tag_row(
    shell: &NotoShell,
    tag: notoplus_domain::tasks_analytics::TagSummaryRow,
    idx: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tname = tag.name.clone();
    let is_sel = shell.task_tab == TaskSubTab::TagFilter
        && shell
            .tasks_ui
            .selected_tag_filter
            .as_deref()
            .is_some_and(|s| s.eq_ignore_ascii_case(&tag.name));
    let col = if tag.color.starts_with('#') {
        hsla_from_hex(&tag.color)
    } else {
        p.muted_fg
    };
    div()
        .id(("lists-tag", idx))
        .w_full()
        .h(px(34.))
        .px(px(10.))
        .rounded(px(7.))
        .bg(if is_sel {
            p.lists_active_bg()
        } else {
            gpui::transparent_black()
        })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .cursor_pointer()
        .hover(move |s| if is_sel { s } else { s.bg(p.wash()) })
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.tasks_ui.selected_tag_filter = Some(tname.clone());
            switch_task_tab(this, TaskSubTab::TagFilter, inner_cx);
        }))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(svg_icon("icons/tag.svg", 15.0, col))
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
                        .child(tag.name),
                ),
        )
        .when(tag.task_count > 0, |el| {
            el.child(
                div()
                    .text_size(px(FS_XS))
                    .text_color(p.muted_fg)
                    .child(tag.task_count.to_string()),
            )
        })
        .into_any_element()
}

fn render_lists_tags_section(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let collapsed = shell.tasks_ui.lists_tags_collapsed;
    let tags = collect_tag_summaries(
        &shell.snapshot,
        "",
        notoplus_domain::tasks_analytics::TagSortOrder::NameAsc,
    );

    let header = div()
        .w_full()
        .h(px(28.))
        .px(px(8.))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .id("lists-toggle-tags")
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(4.))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.tasks_ui.lists_tags_collapsed = !this.tasks_ui.lists_tags_collapsed;
                    inner_cx.notify();
                }))
                .child(svg_icon(
                    if collapsed {
                        "icons/chevron-right.svg"
                    } else {
                        "icons/chevron-down.svg"
                    },
                    12.0,
                    p.muted_fg,
                ))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.muted_fg)
                        .child(strings.sidebar_tags),
                ),
        )
        .child(with_tooltip(
            div()
                .id("lists-manage-tags")
                .size(px(22.))
                .rounded(px(5.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.tasks_ui.selected_tag_filter = None;
                    switch_task_tab(this, TaskSubTab::TagFilter, inner_cx);
                }))
                .child(svg_icon("icons/plus.svg", 13.0, p.muted_fg)),
            strings.task_nav_tags,
        ));

    let mut section = div().w_full().flex().flex_col().gap(px(1.)).child(header);
    if !collapsed {
        for (idx, tag) in tags.into_iter().take(16).enumerate() {
            section = section.child(render_lists_tag_row(shell, tag, idx, p, cx));
        }
    }
    section.into_any_element()
}

fn render_smart_lists_group(
    shell: &NotoShell,
    counts: &SmartListCounts,
    is_open: bool,
    tab: TaskSubTab,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_tablet = shell.is_tablet_viewport();
    let mut group = div().w_full().flex().flex_col().gap(px(1.));

    if is_tablet {
        let date_rows = [
            (
                "sl-today",
                "icons/sun.svg",
                strings.smart_today,
                counts.today,
                false,
                TaskSubTab::Today,
            ),
            (
                "sl-tomorrow",
                "icons/sunrise.svg",
                strings.smart_tomorrow,
                counts.tomorrow,
                false,
                TaskSubTab::Tomorrow,
            ),
            (
                "sl-next7",
                "icons/calendar-plus-7.svg",
                strings.smart_next_7_days,
                counts.next_7_days,
                false,
                TaskSubTab::Next7Days,
            ),
        ];
        for (id, icon, label, count, danger_count, target) in date_rows {
            group = group.child(render_lists_nav_row(
                ListsNavRowSpec {
                    id,
                    icon,
                    label,
                    count,
                    danger_count,
                    active: is_open && tab == target,
                    target,
                },
                p,
                cx,
            ));
        }
    } else {
        group = group
            .child(render_sidebar_mini_calendar(shell, p, cx))
            .child(div().my(px(4.)).h(px(1.)).w_full().bg(p.hairline));
    }

    let core_rows = [
        (
            "sl-inbox",
            "icons/inbox.svg",
            strings.smart_inbox,
            counts.inbox,
            false,
            TaskSubTab::Inbox,
        ),
        (
            "sl-all",
            "icons/list.svg",
            strings.smart_all,
            counts.all_open,
            false,
            TaskSubTab::All,
        ),
        (
            "sl-overdue",
            "icons/alert-circle.svg",
            strings.task_nav_overdue,
            counts.overdue,
            true,
            TaskSubTab::Overdue,
        ),
    ];
    for (id, icon, label, count, danger_count, target) in core_rows {
        group = group.child(render_lists_nav_row(
            ListsNavRowSpec {
                id,
                icon,
                label,
                count,
                danger_count,
                active: is_open && tab == target,
                target,
            },
            p,
            cx,
        ));
    }
    group.into_any_element()
}

fn render_archive_lists_group(
    counts: &SmartListCounts,
    is_open: bool,
    tab: TaskSubTab,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let rows = [
        (
            "sl-completed",
            "icons/checks.svg",
            strings.smart_completed,
            counts.completed,
            TaskSubTab::Completed,
        ),
        (
            "sl-wontdo",
            "icons/circle-x.svg",
            strings.smart_wont_do,
            counts.wont_do,
            TaskSubTab::WontDo,
        ),
        (
            "sl-trash",
            "icons/trash.svg",
            strings.smart_trash,
            counts.trash,
            TaskSubTab::Trash,
        ),
    ];
    let mut group = div().w_full().flex().flex_col().gap(px(1.));
    for (id, icon, label, count, target) in rows {
        group = group.child(render_lists_nav_row(
            ListsNavRowSpec {
                id,
                icon,
                label,
                count,
                danger_count: false,
                active: is_open && tab == target,
                target,
            },
            p,
            cx,
        ));
    }
    group.into_any_element()
}

/// Column 2 for `NavSection::Tasks`: Desktop shows an embedded Solar+Lunar Mini Calendar
/// above core lists; viewports <= tablet breakpoint switch to auto-collapsed compact smart lists.
fn render_fern_lists_panel(
    shell: &NotoShell,
    strings: &DesktopStrings,
    overdue_count: i32,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.is_secondary_sidebar_visible() {
        return None;
    }
    let counts = compute_smart_list_counts(shell, overdue_count);
    let width = shell.secondary_sidebar_width();
    let tab = shell.task_tab;
    let is_open = !shell.settings_modal_open;

    let widget_row = div()
        .id("lists-open-widget")
        .w_full()
        .h(px(30.))
        .px(px(10.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .gap(px(8.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .on_click(cx.listener(|this, _, _, inner_cx| {
            this.sync_widget_manifest_now();
            if let Err(err) = launch_widget_app() {
                this.set_status_error(err.to_string());
                inner_cx.notify();
            }
        }))
        .child(svg_icon("icons/external-link.svg", 14.0, p.muted_fg))
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(strings.action_open_widget),
        );

    Some(
        div()
            .id("fern-lists-panel")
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
                    .window_control_area(gpui::WindowControlArea::Drag),
            )
            .child(
                div()
                    .id("fern-lists-scroll")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .px(px(8.))
                    .pb(px(6.))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(render_smart_lists_group(
                                shell, &counts, is_open, tab, strings, p, cx,
                            ))
                            .child(div().my(px(4.)).h(px(1.)).w_full().bg(p.hairline))
                            .child(render_lists_tags_section(shell, strings, p, cx))
                            .child(div().my(px(4.)).h(px(1.)).w_full().bg(p.hairline))
                            .child(render_archive_lists_group(
                                &counts, is_open, tab, strings, p, cx,
                            )),
                    ),
            )
            .child(
                div()
                    .px(px(8.))
                    .py(px(6.))
                    .border_t_1()
                    .border_color(p.hairline)
                    .child(widget_row),
            )
            .into_any_element(),
    )
}

fn render_tasks_subtab_content(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    match shell.task_tab {
        TaskSubTab::Today | TaskSubTab::Tomorrow | TaskSubTab::Next7Days | TaskSubTab::All => {
            render_timeline_view(shell, p, cx)
        }
        TaskSubTab::Inbox => render_unplanned_view(shell, p, cx),
        TaskSubTab::Overdue => render_overdue_view(shell, p, cx),
        TaskSubTab::TagFilter => render_tags_view(shell, p, cx),
        TaskSubTab::Completed => render_completed_or_wontdo_view(shell, false, p, cx),
        TaskSubTab::WontDo => render_completed_or_wontdo_view(shell, true, p, cx),
        TaskSubTab::Trash => render_trash_view(shell, p, cx),
    }
}

/// Renders Columns 2 & 3 (Responsive Secondary Panel + Main View + Seamless Right Detail Panel).
pub(crate) fn render_tasks_workspace(
    shell: &NotoShell,
    _today_count: i32,
    _inbox_count: i32,
    overdue_count: i32,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);

    let secondary_panel = match shell.active_section {
        NavSection::Tasks => render_fern_lists_panel(shell, strings, overdue_count, p, cx),
        NavSection::Projects => render_projects_panel(shell, p, cx),
        _ => None,
    };

    let main_view: AnyElement = match shell.active_section {
        NavSection::Tasks => render_tasks_subtab_content(shell, p, cx),
        NavSection::Projects => render_board_view(shell, p, cx),
        NavSection::Recurring => render_recurring_view(shell, p, cx),
        NavSection::Calendar => render_calendar_view(shell, p, cx),
        NavSection::Focus => render_focus_view(shell, p, cx),
        NavSection::Kanban => render_kanban_view(shell, p, cx),
        NavSection::Habits => crate::views::habits::render_habits_view(shell, p, cx),
        NavSection::Statistics => render_statistics_view(shell, p, cx),
    };

    let detail_allowed = matches!(
        shell.active_section,
        NavSection::Tasks
            | NavSection::Projects
            | NavSection::Recurring
            | NavSection::Calendar
            | NavSection::Kanban
    );
    let detail_panel = if detail_allowed {
        render_task_detail_panel(shell, p, cx)
    } else {
        None
    };

    div()
        .id(SharedString::from("fern-workspace-columns"))
        .flex_1()
        .min_w(px(0.))
        .min_h(px(0.))
        .h_full()
        .overflow_hidden()
        .bg(p.paper())
        .flex()
        .children(secondary_panel)
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .min_h(px(0.))
                .h_full()
                .overflow_hidden()
                .flex()
                .flex_col()
                .child(main_view),
        )
        .children(detail_panel)
        .into_any_element()
}
