use crate::shell::NotoShell;
use crate::shell::sidebar::{TaskSubTab, svg_icon};
use crate::shell::ui_kit::{window_drag_spacer, with_tooltip};
use crate::theme::px;
use crate::theme::{FS_DISPLAY_XS, FS_SM, FS_XS, NotoPalette};
use crate::views::tasks::task_row::render_task_row;
use crate::views::tasks::toolbar::{
    render_bulk_action_bar, render_task_toolbar, render_task_toolbar_popover,
};
use chrono::{Datelike, Days, Local, NaiveDate, Weekday};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div,
};
use notoplus_domain::filters::{
    ProjectedTaskRow, apply_task_view_filters_and_sort, filter_tasks_for_view,
    project_all_root_tasks,
};
use notoplus_domain::i18n::{DesktopStrings, WidgetStrings, desktop_strings_for, strings_for};
use notoplus_domain::lunar::format_lunar_badge;
use notoplus_domain::models::{LocaleMode, WidgetViewMode};
use notoplus_domain::recurrence::local_ms_to_naive_date;

/// Minimalist 52px Fern list header: optional collapse sidebar button + Bold View Title + compact toolbar icons.
pub(crate) fn render_fern_list_header(
    shell: &NotoShell,
    title: impl Into<SharedString>,
    subtitle: Option<String>,
    trailing: AnyElement,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let has_sidebar = shell.section_has_secondary_sidebar();
    let collapsed = !shell.is_secondary_sidebar_visible();
    let tip = if shell.locale == LocaleMode::Vi {
        if collapsed {
            "Mở danh sách (Ctrl+B)"
        } else {
            "Ẩn danh sách (Ctrl+B)"
        }
    } else if collapsed {
        "Show lists panel (Ctrl+B)"
    } else {
        "Hide lists panel (Ctrl+B)"
    };

    div()
        .w_full()
        .h(px(52.))
        .px(px(20.))
        .flex()
        .items_center()
        .gap(px(12.))
        .flex_shrink_0()
        .child(
            div()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(10.))
                .when(has_sidebar, |el| {
                    el.child(with_tooltip(
                        div()
                            .id("fern-hdr-toggle-lists")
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
                        tip,
                    ))
                })
                .child(
                    div()
                        .truncate()
                        .text_size(px(FS_DISPLAY_XS))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.heading_fg())
                        .child(title.into()),
                )
                .when_some(subtitle, |el, sub| {
                    el.child(
                        div()
                            .truncate()
                            .text_size(px(FS_XS))
                            .text_color(p.muted_fg)
                            .child(SharedString::from(sub)),
                    )
                }),
        )
        .child(window_drag_spacer())
        .child(trailing)
        .into_any_element()
}

fn format_day_heading(
    date: NaiveDate,
    today: NaiveDate,
    show_lunar: bool,
    locale: LocaleMode,
    date_format: notoplus_domain::models::DateFormatMode,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
) -> String {
    let wd = match date.weekday() {
        Weekday::Mon => wstrings.weekday_mon,
        Weekday::Tue => wstrings.weekday_tue,
        Weekday::Wed => wstrings.weekday_wed,
        Weekday::Thu => wstrings.weekday_thu,
        Weekday::Fri => wstrings.weekday_fri,
        Weekday::Sat => wstrings.weekday_sat,
        Weekday::Sun => wstrings.weekday_sun,
    };
    let solar = date_format.format_short_day_month(date);
    let base = if date == today {
        format!("{}, {solar}", strings.smart_today)
    } else if date == today + Days::new(1) {
        format!("{}, {solar}", strings.smart_tomorrow)
    } else {
        format!("{wd}, {solar}")
    };
    if show_lunar {
        let lunar = format_lunar_badge(date);
        if locale == LocaleMode::Vi {
            format!("{base} · {lunar} ÂL")
        } else {
            format!("{base} · Lunar {lunar}")
        }
    } else {
        base
    }
}

struct CollapsibleGroupSpec<'a> {
    group_key: &'a str,
    label: SharedString,
    rows: &'a [ProjectedTaskRow],
    idx_base: usize,
    danger_title: bool,
    right_action: Option<AnyElement>,
}

fn render_collapsible_group(
    shell: &NotoShell,
    spec: CollapsibleGroupSpec<'_>,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let collapsed = shell
        .tasks_ui
        .collapsed_smart_groups
        .contains(spec.group_key);
    let key_owned = spec.group_key.to_string();
    let count = spec.rows.len();

    let mut header = div()
        .w_full()
        .h(px(32.))
        .px(px(6.))
        .mt(px(8.))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .id(SharedString::from(format!(
                    "fern-grp-hdr-{}",
                    spec.group_key
                )))
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    if !this.tasks_ui.collapsed_smart_groups.remove(&key_owned) {
                        this.tasks_ui
                            .collapsed_smart_groups
                            .insert(key_owned.clone());
                    }
                    inner_cx.notify();
                }))
                .child(svg_icon(
                    if collapsed {
                        "icons/chevron-right.svg"
                    } else {
                        "icons/chevron-down.svg"
                    },
                    12.0,
                    if spec.danger_title {
                        p.destructive
                    } else {
                        p.muted_fg
                    },
                ))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if spec.danger_title {
                            p.destructive
                        } else {
                            p.heading_fg()
                        })
                        .child(spec.label),
                )
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(if spec.danger_title {
                            p.destructive.opacity(0.8)
                        } else {
                            p.muted_fg
                        })
                        .child(count.to_string()),
                ),
        );
    if let Some(act) = spec.right_action {
        header = header.child(act);
    }

    let mut block = div().w_full().flex().flex_col().child(header);
    if !collapsed {
        for (i, row) in spec.rows.iter().enumerate() {
            let selected = shell.tasks_ui.selected_task_id.as_deref() == Some(&row.source_task_id);
            block = block.child(render_task_row(
                shell,
                spec.idx_base + i,
                row,
                selected,
                p,
                cx,
            ));
        }
    }
    block.into_any_element()
}

fn time_block_bucket(row: &ProjectedTaskRow) -> usize {
    match row.hour_of_day {
        Some(h) if h < 12 => 0,
        Some(h) if h < 18 => 1,
        Some(_) => 2,
        None => 3,
    }
}

fn render_active_day_groups(
    shell: &NotoShell,
    target_date: NaiveDate,
    today: NaiveDate,
    active: &[ProjectedTaskRow],
    running_idx: &mut usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Vec<AnyElement> {
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let vp = &shell.prefs.task_view_prefs;
    let mut out = Vec::new();
    if vp.group_by_time_block {
        let block_labels = if shell.locale == LocaleMode::Vi {
            ["Buổi sáng", "Buổi chiều", "Buổi tối", "Cả ngày"]
        } else {
            ["Morning", "Afternoon", "Evening", "All day"]
        };
        for (b_idx, lbl) in block_labels.iter().enumerate() {
            let rows_in_block: Vec<ProjectedTaskRow> = active
                .iter()
                .filter(|r| time_block_bucket(r) == b_idx)
                .cloned()
                .collect();
            if !rows_in_block.is_empty() {
                let gkey = format!("tb-{b_idx}");
                out.push(render_collapsible_group(
                    shell,
                    CollapsibleGroupSpec {
                        group_key: &gkey,
                        label: SharedString::from(*lbl),
                        rows: &rows_in_block,
                        idx_base: *running_idx,
                        danger_title: false,
                        right_action: None,
                    },
                    p,
                    cx,
                ));
                *running_idx += rows_in_block.len() + 1;
            }
        }
    } else {
        let day_lbl = format_day_heading(
            target_date,
            today,
            vp.show_lunar_calendar,
            shell.locale,
            shell.prefs.date_format,
            strings,
            wstrings,
        );
        out.push(render_collapsible_group(
            shell,
            CollapsibleGroupSpec {
                group_key: "today-main",
                label: SharedString::from(day_lbl),
                rows: active,
                idx_base: *running_idx,
                danger_title: false,
                right_action: None,
            },
            p,
            cx,
        ));
        *running_idx += active.len() + 1;
    }
    out
}

fn render_today_or_tomorrow_body(
    shell: &NotoShell,
    target_date: NaiveDate,
    is_today: bool,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> (AnyElement, Vec<String>) {
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let vp = &shell.prefs.task_view_prefs;
    let hide_done = !vp.show_completed;

    let day_view = filter_tasks_for_view(
        &shell.snapshot,
        WidgetViewMode::Timeline,
        target_date,
        None,
        hide_done,
        today,
        now_ms,
        wstrings,
    );
    let active =
        apply_task_view_filters_and_sort(day_view.active, &shell.tasks_ui.task_search_query, vp);
    let completed =
        apply_task_view_filters_and_sort(day_view.completed, &shell.tasks_ui.task_search_query, vp);

    let overdue_rows = if is_today {
        let ov = filter_tasks_for_view(
            &shell.snapshot,
            WidgetViewMode::Overdue,
            today,
            None,
            true,
            today,
            now_ms,
            wstrings,
        );
        apply_task_view_filters_and_sort(ov.active, &shell.tasks_ui.task_search_query, vp)
    } else {
        Vec::new()
    };

    let mut visible_ids: Vec<String> = overdue_rows
        .iter()
        .chain(active.iter())
        .chain(completed.iter())
        .map(|r| r.source_task_id.clone())
        .collect();
    visible_ids.dedup();

    let mut list = div().w_full().flex().flex_col();
    let mut running_idx = 0usize;

    if is_today
        && let Some(habits_strip) = crate::views::habits::render_today_habits_strip(shell, p, cx)
    {
        list = list.child(habits_strip);
    }

    if !overdue_rows.is_empty() {
        let postpone_btn = div()
            .id("today-postpone-overdue")
            .px(px(6.))
            .py(px(2.))
            .rounded(px(5.))
            .cursor_pointer()
            .hover(move |s| s.bg(p.wash()))
            .on_click(cx.listener(|this, _, _, inner_cx| {
                this.reschedule_all_overdue_to_today(inner_cx);
            }))
            .text_size(px(FS_XS))
            .font_weight(FontWeight::MEDIUM)
            .text_color(p.readable_accent)
            .child(strings.overdue_reschedule_today)
            .into_any_element();
        list = list.child(render_collapsible_group(
            shell,
            CollapsibleGroupSpec {
                group_key: "today-overdue",
                label: SharedString::from(strings.task_nav_overdue),
                rows: &overdue_rows,
                idx_base: running_idx,
                danger_title: true,
                right_action: Some(postpone_btn),
            },
            p,
            cx,
        ));
        running_idx += overdue_rows.len() + 1;
    }

    if active.is_empty() && overdue_rows.is_empty() && completed.is_empty() {
        list = list.child(render_empty_day_placeholder(strings.empty_tasks_preview, p));
    } else if !active.is_empty() {
        list = list.children(render_active_day_groups(
            shell,
            target_date,
            today,
            &active,
            &mut running_idx,
            p,
            cx,
        ));
    }

    if !completed.is_empty() {
        list = list.child(render_collapsible_group(
            shell,
            CollapsibleGroupSpec {
                group_key: "today-done",
                label: SharedString::from(strings.smart_completed),
                rows: &completed,
                idx_base: running_idx,
                danger_title: false,
                right_action: None,
            },
            p,
            cx,
        ));
    }

    (list.into_any_element(), visible_ids)
}

fn render_empty_day_placeholder(label: &'static str, p: NotoPalette) -> AnyElement {
    div()
        .py(px(56.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.))
        .child(svg_icon("icons/checks.svg", 28.0, p.muted_fg))
        .child(
            div()
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(label),
        )
        .into_any_element()
}

fn render_next_7_days_body(
    shell: &NotoShell,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> (AnyElement, Vec<String>) {
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let vp = &shell.prefs.task_view_prefs;
    let hide_done = !vp.show_completed;

    let mut list = div().w_full().flex().flex_col();
    let mut visible_ids = Vec::new();
    let mut running_idx = 0usize;

    let ov = filter_tasks_for_view(
        &shell.snapshot,
        WidgetViewMode::Overdue,
        today,
        None,
        true,
        today,
        now_ms,
        wstrings,
    );
    let overdue_rows =
        apply_task_view_filters_and_sort(ov.active, &shell.tasks_ui.task_search_query, vp);
    if !overdue_rows.is_empty() {
        visible_ids.extend(overdue_rows.iter().map(|r| r.source_task_id.clone()));
        list = list.child(render_collapsible_group(
            shell,
            CollapsibleGroupSpec {
                group_key: "n7-overdue",
                label: SharedString::from(strings.task_nav_overdue),
                rows: &overdue_rows,
                idx_base: running_idx,
                danger_title: true,
                right_action: None,
            },
            p,
            cx,
        ));
        running_idx += overdue_rows.len() + 1;
    }

    for offset in 0..7_u64 {
        let day = today + Days::new(offset);
        let day_view = filter_tasks_for_view(
            &shell.snapshot,
            WidgetViewMode::Timeline,
            day,
            None,
            hide_done,
            today,
            now_ms,
            wstrings,
        );
        let mut combined = day_view.active;
        combined.extend(day_view.completed);
        let rows =
            apply_task_view_filters_and_sort(combined, &shell.tasks_ui.task_search_query, vp);
        if rows.is_empty() && offset > 1 {
            continue;
        }
        visible_ids.extend(rows.iter().map(|r| r.source_task_id.clone()));
        let heading = format_day_heading(
            day,
            today,
            vp.show_lunar_calendar,
            shell.locale,
            shell.prefs.date_format,
            strings,
            wstrings,
        );
        let gkey = format!("n7-day-{offset}");
        list = list.child(render_collapsible_group(
            shell,
            CollapsibleGroupSpec {
                group_key: &gkey,
                label: SharedString::from(heading),
                rows: &rows,
                idx_base: running_idx,
                danger_title: false,
                right_action: None,
            },
            p,
            cx,
        ));
        running_idx += rows.len() + 1;
    }
    visible_ids.dedup();
    (list.into_any_element(), visible_ids)
}

fn render_all_tasks_body(
    shell: &NotoShell,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> (AnyElement, Vec<String>) {
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let vp = &shell.prefs.task_view_prefs;
    let hide_done = !vp.show_completed;

    let all_view = project_all_root_tasks(&shell.snapshot, hide_done, today, now_ms, wstrings);
    let active =
        apply_task_view_filters_and_sort(all_view.active, &shell.tasks_ui.task_search_query, vp);
    let completed =
        apply_task_view_filters_and_sort(all_view.completed, &shell.tasks_ui.task_search_query, vp);

    let mut overdue = Vec::new();
    let mut scheduled = Vec::new();
    let mut unscheduled = Vec::new();
    for r in active {
        if r.is_overdue() {
            overdue.push(r);
        } else if r.sort_time_ms == i64::MAX {
            unscheduled.push(r);
        } else {
            scheduled.push(r);
        }
    }

    let visible_ids: Vec<String> = overdue
        .iter()
        .chain(scheduled.iter())
        .chain(unscheduled.iter())
        .chain(completed.iter())
        .map(|r| r.source_task_id.clone())
        .collect();

    let mut list = div().w_full().flex().flex_col();
    let mut idx = 0usize;
    if !overdue.is_empty() {
        list = list.child(render_collapsible_group(
            shell,
            CollapsibleGroupSpec {
                group_key: "all-overdue",
                label: SharedString::from(strings.task_nav_overdue),
                rows: &overdue,
                idx_base: idx,
                danger_title: true,
                right_action: None,
            },
            p,
            cx,
        ));
        idx += overdue.len() + 1;
    }
    if !scheduled.is_empty() {
        let lbl = if shell.locale == LocaleMode::Vi {
            "Đã lên lịch"
        } else {
            "Scheduled"
        };
        list = list.child(render_collapsible_group(
            shell,
            CollapsibleGroupSpec {
                group_key: "all-scheduled",
                label: SharedString::from(lbl),
                rows: &scheduled,
                idx_base: idx,
                danger_title: false,
                right_action: None,
            },
            p,
            cx,
        ));
        idx += scheduled.len() + 1;
    }
    if !unscheduled.is_empty() {
        list = list.child(render_collapsible_group(
            shell,
            CollapsibleGroupSpec {
                group_key: "all-inbox",
                label: SharedString::from(strings.smart_inbox),
                rows: &unscheduled,
                idx_base: idx,
                danger_title: false,
                right_action: None,
            },
            p,
            cx,
        ));
        idx += unscheduled.len() + 1;
    }
    if !completed.is_empty() {
        list = list.child(render_collapsible_group(
            shell,
            CollapsibleGroupSpec {
                group_key: "all-done",
                label: SharedString::from(strings.smart_completed),
                rows: &completed,
                idx_base: idx,
                danger_title: false,
                right_action: None,
            },
            p,
            cx,
        ));
    }
    if visible_ids.is_empty() {
        list = list.child(
            div()
                .py(px(56.))
                .text_center()
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(strings.empty_tasks_preview),
        );
    }
    (list.into_any_element(), visible_ids)
}

fn resolve_selected_day_header(
    shell: &NotoShell,
    date: NaiveDate,
    today: NaiveDate,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
) -> (SharedString, Option<String>) {
    let show_lunar = shell.prefs.task_view_prefs.show_lunar_calendar;
    let tomorrow = today + Days::new(1);
    if date == today || date == tomorrow {
        let title = if date == today {
            strings.smart_today
        } else {
            strings.smart_tomorrow
        };
        let sub = format_day_heading(
            date,
            today,
            show_lunar,
            shell.locale,
            shell.prefs.date_format,
            strings,
            wstrings,
        );
        return (SharedString::from(title), Some(sub));
    }
    let solar_title = format_day_heading(
        date,
        today,
        false,
        shell.locale,
        shell.prefs.date_format,
        strings,
        wstrings,
    );
    let lunar_sub = show_lunar.then(|| {
        let lunar = format_lunar_badge(date);
        if shell.locale == LocaleMode::Vi {
            format!("{lunar} ÂL")
        } else {
            format!("Lunar {lunar}")
        }
    });
    (SharedString::from(solar_title), lunar_sub)
}

/// Renders Fern's Smart Lists (`Today` / selected calendar day, `Tomorrow`, `Next 7 Days`, `All`)
/// with minimalist header, collapsible groups, and crisp 40px rows.
pub(crate) fn render_timeline_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let today = Local::now().date_naive();
    let tomorrow = today + Days::new(1);
    let show_lunar = shell.prefs.task_view_prefs.show_lunar_calendar;

    let (title, subtitle, (body_el, visible_ids)): (
        SharedString,
        Option<String>,
        (AnyElement, Vec<String>),
    ) = match shell.task_tab {
        TaskSubTab::Tomorrow => {
            let sub = format_day_heading(
                tomorrow,
                today,
                show_lunar,
                shell.locale,
                shell.prefs.date_format,
                strings,
                wstrings,
            );
            (
                SharedString::from(strings.smart_tomorrow),
                Some(sub),
                render_today_or_tomorrow_body(shell, tomorrow, false, strings, wstrings, p, cx),
            )
        }
        TaskSubTab::Next7Days => (
            SharedString::from(strings.smart_next_7_days),
            None,
            render_next_7_days_body(shell, strings, wstrings, p, cx),
        ),
        TaskSubTab::All => (
            SharedString::from(strings.smart_all),
            None,
            render_all_tasks_body(shell, strings, wstrings, p, cx),
        ),
        _ => {
            let date = shell.tasks_ui.selected_date;
            let _ = local_ms_to_naive_date(0);
            let (day_title, day_sub) =
                resolve_selected_day_header(shell, date, today, strings, wstrings);
            (
                day_title,
                day_sub,
                render_today_or_tomorrow_body(shell, date, date == today, strings, wstrings, p, cx),
            )
        }
    };

    let mut page = div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .child(render_fern_list_header(
            shell,
            title,
            subtitle,
            render_task_toolbar(shell, "tl", p, cx),
            p,
            cx,
        ))
        .child(
            div()
                .id("fern-smart-list-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .px(px(16.))
                .pb(px(88.))
                .child(body_el),
        );

    if let Some(bulk) = render_bulk_action_bar(shell, &visible_ids, p, cx) {
        page = page.child(bulk);
    }
    if let Some(pop) = render_task_toolbar_popover(shell, "tl", 52.0, p, cx) {
        page = page.child(pop);
    }
    page.into_any_element()
}
