use crate::shell::NotoShell;
use crate::shell::sidebar::{heading_text, svg_icon};
use crate::shell::tasks_state::DeleteConfirmState;
use crate::theme::{FS_XS, NotoPalette};
use chrono::Local;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::input::Input;
use notoplus_domain::i18n::{DesktopStrings, WidgetStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::{Priority, RepeatUnit, TaskRecord};

fn priority_chip_row(
    task: &TaskRecord,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tid = task.id.clone();
    let cur = task.priority.unwrap_or(Priority::None);
    let opts = [
        ("dp-p0", Priority::None, wstrings.priority_none),
        ("dp-p1", Priority::Low, wstrings.priority_low),
        ("dp-p2", Priority::Medium, wstrings.priority_medium),
        ("dp-p3", Priority::High, wstrings.priority_high),
        ("dp-p4", Priority::Urgent, wstrings.priority_urgent),
    ];

    div()
        .flex()
        .flex_wrap()
        .gap(px(4.))
        .children(opts.map(|(id, prio, lbl)| {
            let active = cur == prio;
            let t_clone = tid.clone();
            div()
                .id(id)
                .h(px(26.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(if active { p.primary } else { p.muted })
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.set_task_priority(&t_clone, prio, inner_cx);
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(if active { p.primary_fg } else { p.foreground })
                        .child(lbl),
                )
        }))
        .into_any_element()
}

fn render_repeat_and_reminder_chips(
    task: &TaskRecord,
    project_name: &str,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let repeat_lbl = task
        .repeat_config
        .as_ref()
        .map_or(wstrings.repeat_none, |c| match c.repeat_unit {
            RepeatUnit::Day => wstrings.repeat_day,
            RepeatUnit::Week => wstrings.repeat_week,
            RepeatUnit::Month => wstrings.repeat_month,
            RepeatUnit::Year => wstrings.repeat_year,
        });
    let cal_lbl = if task
        .repeat_config
        .as_ref()
        .and_then(|c| c.calendar_type.as_deref())
        == Some("lunar")
    {
        wstrings.calendar_lunar
    } else {
        wstrings.calendar_solar
    };
    let rem_lbl = if task.reminders.as_ref().is_some_and(|r| !r.is_empty()) {
        wstrings.reminder_15m
    } else {
        wstrings.reminder_none
    };

    div()
        .flex()
        .flex_wrap()
        .gap(px(6.))
        .child(
            div()
                .id("dp-project")
                .h(px(26.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(4.))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| this.cycle_selected_task_project(c)))
                .child(svg_icon("icons/folder.svg", 12.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(project_name.to_string()),
                ),
        )
        .child(
            div()
                .id("dp-repeat")
                .h(px(26.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(4.))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| this.cycle_selected_task_repeat(c)))
                .child(svg_icon("icons/repeat.svg", 12.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(repeat_lbl),
                ),
        )
        .child(
            div()
                .id("dp-repeat-cal")
                .h(px(26.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| {
                    this.toggle_selected_task_repeat_calendar(c);
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(cal_lbl),
                ),
        )
        .child(
            div()
                .id("dp-reminder")
                .h(px(26.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(4.))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| this.toggle_selected_task_reminder(c)))
                .child(svg_icon("icons/bell.svg", 12.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(rem_lbl),
                ),
        )
        .into_any_element()
}

fn render_repeat_advanced_row(
    task: &TaskRecord,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let cfg = task.repeat_config.as_ref()?;
    let mut col = div().flex().flex_col().gap(px(6.));
    col = col.child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .child(
                div()
                    .id("dp-repeat-interval")
                    .h(px(24.))
                    .px(px(8.))
                    .rounded(px(6.))
                    .bg(p.card)
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, c| {
                        this.cycle_selected_task_repeat_interval(c);
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.foreground)
                            .child(format!(
                                "{}: {}x",
                                strings.detail_repeat_interval_label, cfg.repeat_interval
                            )),
                    ),
            )
            .child(
                div()
                    .id("dp-repeat-skip-wknd")
                    .h(px(24.))
                    .px(px(8.))
                    .rounded(px(6.))
                    .bg(if cfg.skip_weekends.unwrap_or(false) {
                        p.primary
                    } else {
                        p.card
                    })
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, c| {
                        this.toggle_selected_task_skip_weekends(c);
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(if cfg.skip_weekends.unwrap_or(false) {
                                p.primary_fg
                            } else {
                                p.foreground
                            })
                            .child(strings.detail_repeat_skip_weekends),
                    ),
            ),
    );

    if cfg.repeat_unit == RepeatUnit::Week {
        let weekdays = [
            (1_i32, wstrings.weekday_mon),
            (2_i32, wstrings.weekday_tue),
            (3_i32, wstrings.weekday_wed),
            (4_i32, wstrings.weekday_thu),
            (5_i32, wstrings.weekday_fri),
            (6_i32, wstrings.weekday_sat),
            (0_i32, wstrings.weekday_sun),
        ];
        let selected_days = cfg.selected_week_days.as_deref().unwrap_or(&[]);
        col = col.child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(4.))
                .children(weekdays.into_iter().map(|(day_val, lbl)| {
                    let active = selected_days.contains(&day_val);
                    div()
                        .id(SharedString::from(format!("dp-wd-{day_val}")))
                        .px(px(6.))
                        .h(px(22.))
                        .rounded(px(4.))
                        .bg(if active { p.primary } else { p.card })
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, c| {
                            this.toggle_selected_task_weekday(day_val, c);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(if active { p.primary_fg } else { p.foreground })
                                .child(lbl),
                        )
                })),
        );
    }

    Some(col.into_any_element())
}

fn render_detail_calendar_popover(
    shell: &NotoShell,
    task: &TaskRecord,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.tasks_ui.show_detail_calendar_popover {
        return None;
    }
    let today = Local::now().date_naive();
    let selected = task
        .scheduled_date
        .or(task.due_date)
        .map_or(today, notoplus_domain::recurrence::local_ms_to_naive_date);
    let cells = notoplus_domain::tasks_analytics::build_month_grid(
        &shell.snapshot,
        selected,
        selected,
        today,
        wstrings,
    );
    let task_id = task.id.clone();

    let mut grid = div()
        .id("dp-cal-popover")
        .p(px(8.))
        .rounded(px(8.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(4.));

    for (w_idx, week) in cells.chunks(7).enumerate() {
        let mut row = div().flex().gap(px(3.));
        for (d_idx, cell) in week.iter().enumerate() {
            let date = cell.date;
            let tid = task_id.clone();
            row = row.child(
                div()
                    .id(SharedString::from(format!("dp-cal-d-{w_idx}-{d_idx}")))
                    .flex_1()
                    .py(px(4.))
                    .rounded(px(4.))
                    .bg(if cell.is_selected {
                        p.primary
                    } else if cell.is_current_month {
                        p.card
                    } else {
                        p.bg
                    })
                    .flex()
                    .flex_col()
                    .items_center()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, c| {
                        this.reschedule_task(&tid, Some(date), c);
                        this.tasks_ui.show_detail_calendar_popover = false;
                        c.notify();
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(if cell.is_selected {
                                p.primary_fg
                            } else if cell.is_current_month {
                                p.foreground
                            } else {
                                p.muted_fg
                            })
                            .child(cell.solar_day.to_string()),
                    ),
            );
        }
        grid = grid.child(row);
    }
    Some(grid.into_any_element())
}

fn render_meta_controls(
    shell: &NotoShell,
    task: &TaskRecord,
    project_name: &str,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tid_today = task.id.clone();
    let tid_clear = task.id.clone();

    let mut col = div().flex().flex_col().gap(px(8.)).child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .child(
                div()
                    .id("dp-today")
                    .h(px(26.))
                    .px(px(8.))
                    .rounded(px(6.))
                    .bg(p.muted)
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, c| {
                        this.reschedule_task(&tid_today, Some(Local::now().date_naive()), c);
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.foreground)
                            .child(strings.task_today_btn),
                    ),
            )
            .child(
                div()
                    .id("dp-clear-date")
                    .h(px(26.))
                    .px(px(8.))
                    .rounded(px(6.))
                    .bg(p.card)
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, c| {
                        this.reschedule_task(&tid_clear, None, c);
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.muted_fg)
                            .child(strings.task_clear_date_btn),
                    ),
            )
            .child(
                div()
                    .id("dp-cal-toggle")
                    .h(px(26.))
                    .px(px(8.))
                    .rounded(px(6.))
                    .bg(if shell.tasks_ui.show_detail_calendar_popover {
                        p.selected
                    } else {
                        p.card
                    })
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, c| {
                        this.tasks_ui.show_detail_calendar_popover =
                            !this.tasks_ui.show_detail_calendar_popover;
                        c.notify();
                    }))
                    .child(svg_icon("icons/calendar.svg", 12.0, p.foreground))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.foreground)
                            .child(strings.detail_calendar_picker_btn),
                    ),
            ),
    );

    if let Some(popover) = render_detail_calendar_popover(shell, task, wstrings, p, cx) {
        col = col.child(popover);
    }
    col = col.child(priority_chip_row(task, wstrings, p, cx)).child(
        render_repeat_and_reminder_chips(task, project_name, wstrings, p, cx),
    );
    if let Some(adv) = render_repeat_advanced_row(task, strings, wstrings, p, cx) {
        col = col.child(adv);
    }
    col.into_any_element()
}

fn render_detail_tags_chips(
    task: &TaskRecord,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut row = div().flex().flex_wrap().gap(px(4.));
    for (idx, tag) in task.tags.iter().flatten().enumerate() {
        let tag_rm = tag.clone();
        row = row.child(
            div()
                .id(SharedString::from(format!("dp-rm-tag-{idx}")))
                .px(px(8.))
                .py(px(3.))
                .rounded(px(999.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(4.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.remove_tag_from_selected(&tag_rm, c);
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(format!("#{tag}")),
                )
                .child(svg_icon("icons/x.svg", 10.0, p.muted_fg)),
        );
    }
    row.into_any_element()
}

fn render_subtasks_and_tags_section(
    shell: &NotoShell,
    task: &TaskRecord,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let subtasks: Vec<&TaskRecord> = shell
        .snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id.as_deref() == Some(task.id.as_str()) && !t.is_cancelled())
        .collect();

    let mut box_el = div().flex().flex_col().gap(px(6.)).child(
        div()
            .text_size(px(FS_XS))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(p.muted_fg)
            .child(format!(
                "{} ({})",
                strings.detail_subtasks_label,
                subtasks.len()
            )),
    );

    for (idx, sub) in subtasks.iter().enumerate() {
        let sid = sub.id.clone();
        box_el = box_el.child(
            div()
                .id(SharedString::from(format!("dp-sub-{idx}")))
                .px(px(8.))
                .py(px(6.))
                .rounded(px(6.))
                .bg(p.muted)
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, c| this.toggle_task_done(&sid, c)))
                .child(svg_icon(
                    if sub.completed {
                        "icons/check.svg"
                    } else {
                        "icons/minus.svg"
                    },
                    12.0,
                    p.foreground,
                ))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(sub.title.clone()),
                ),
        );
    }

    box_el = box_el
        .child(
            div()
                .flex()
                .gap(px(6.))
                .child(
                    div()
                        .flex_1()
                        .child(Input::new(&shell.tasks_ui.detail_subtask_input)),
                )
                .child(
                    div()
                        .id("dp-add-sub")
                        .size(px(30.))
                        .rounded(px(6.))
                        .bg(p.muted)
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, w, c| this.add_subtask_to_selected(w, c)))
                        .child(svg_icon("icons/plus.svg", 13.0, p.foreground)),
                ),
        )
        .child(render_detail_tags_chips(task, p, cx))
        .child(
            div()
                .flex()
                .gap(px(6.))
                .child(
                    div()
                        .flex_1()
                        .child(Input::new(&shell.tasks_ui.detail_tag_input)),
                )
                .child(
                    div()
                        .id("dp-add-tag")
                        .h(px(30.))
                        .px(px(8.))
                        .rounded(px(6.))
                        .bg(p.muted)
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, w, c| this.add_tag_to_selected(w, c)))
                        .child(svg_icon("icons/tag.svg", 13.0, p.foreground)),
                ),
        );

    box_el.into_any_element()
}

fn render_detail_actions_footer(
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .gap(px(6.))
        .child(
            div()
                .id("dp-save")
                .h(px(30.))
                .px(px(12.))
                .rounded(px(6.))
                .bg(p.primary)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| this.save_selected_task_details(c)))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(p.primary_fg)
                        .child(strings.detail_save_btn),
                ),
        )
        .child(
            div()
                .id("dp-dup")
                .h(px(30.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| this.duplicate_selected_task(c)))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(strings.detail_duplicate_btn),
                ),
        )
        .child(
            div()
                .id("dp-toast-test")
                .h(px(30.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(4.))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| this.send_selected_task_toast(c)))
                .child(svg_icon("icons/bell.svg", 12.0, p.foreground))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(strings.detail_toast_test_btn),
                ),
        )
        .child(
            div()
                .id("dp-delete")
                .h(px(30.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| this.request_delete_selected_task(c)))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(strings.detail_delete_btn),
                ),
        )
        .into_any_element()
}

fn render_delete_confirm_bar(
    is_recurring: bool,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut bar = div()
        .p(px(10.))
        .rounded(px(8.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_wrap()
        .gap(px(6.))
        .child(
            div()
                .id("dp-del-single")
                .h(px(26.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(p.primary)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| this.confirm_delete_task(false, c)))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.primary_fg)
                        .child(strings.detail_delete_single),
                ),
        );
    if is_recurring {
        bar = bar.child(
            div()
                .id("dp-del-series")
                .h(px(26.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| this.confirm_delete_task(true, c)))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(strings.detail_delete_series),
                ),
        );
    }
    bar.into_any_element()
}

pub(crate) fn render_task_detail_panel(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let task_id = shell.tasks_ui.selected_task_id.as_deref()?;
    let task = shell.snapshot.tasks.iter().find(|t| t.id == task_id)?;
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let project_name = task
        .project_id
        .as_deref()
        .and_then(|pid| shell.snapshot.projects.iter().find(|pr| pr.id == pid))
        .map_or(strings.sync_target_inbox, |pr| pr.name.as_str());

    let mut panel = div()
        .id("task-detail-scroll")
        .w(px(300.))
        .h_full()
        .flex_shrink_0()
        .overflow_y_scroll()
        .p(px(16.))
        .bg(p.card)
        .border_l_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(heading_text(strings.detail_heading, p))
                .child(
                    div()
                        .id("dp-close")
                        .size(px(26.))
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.hover))
                        .on_click(cx.listener(|this, _, _, c| this.select_task(None, c)))
                        .child(svg_icon("icons/x.svg", 14.0, p.muted_fg)),
                ),
        )
        .child(Input::new(&shell.tasks_ui.detail_title_input))
        .child(Input::new(&shell.tasks_ui.detail_desc_input))
        .child(
            div()
                .flex()
                .gap(px(6.))
                .child(
                    div()
                        .flex_1()
                        .child(Input::new(&shell.tasks_ui.detail_date_input)),
                )
                .child(
                    div()
                        .w(px(90.))
                        .child(Input::new(&shell.tasks_ui.detail_time_input)),
                ),
        )
        .child(render_meta_controls(
            shell,
            task,
            project_name,
            strings,
            wstrings,
            p,
            cx,
        ))
        .child(render_subtasks_and_tags_section(
            shell, task, strings, p, cx,
        ))
        .child(render_detail_actions_footer(strings, p, cx));

    if let &DeleteConfirmState::Pending { is_recurring, .. } = &shell.tasks_ui.delete_confirm {
        panel = panel.child(render_delete_confirm_bar(is_recurring, strings, p, cx));
    }

    Some(panel.into_any_element())
}
