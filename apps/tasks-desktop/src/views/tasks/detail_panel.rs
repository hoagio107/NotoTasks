use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::DetailPopoverKind;
use crate::shell::ui_kit::{
    arke_icon_btn, arke_primary_btn, arke_quiet_btn, arke_standard_btn, window_drag_spacer,
    with_tooltip,
};
use crate::theme::px;
use crate::theme::{FS_LG, FS_SM, FS_XS, NotoPalette, hsla_from_hex, priority_color};
use crate::views::tasks::board::project_icon_path;
use crate::views::tasks::detail_popovers::{
    format_duration_badge, format_reminder_chip_label, render_active_detail_popover,
};
use crate::views::tasks::task_row::deterministic_tag_color;
use gpui::{
    AnyElement, AppContext as _, Context, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Window, div,
};
use gpui_component::input::{Input, Textarea};
use notoplus_domain::filters::{find_tag_color_hex, project_color_hex};
use notoplus_domain::i18n::{DesktopStrings, WidgetStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::{DateFormatMode, LocaleMode, Priority, ProjectRecord, TaskRecord};
use notoplus_domain::recurrence::{
    format_repeat_summary, has_explicit_time, local_hh_mm, local_ms_to_naive_date,
};

#[derive(Clone)]
struct DraggedSubtaskId(String);

struct DragSubtaskGhost {
    label: String,
    p: NotoPalette,
}

impl Render for DragSubtaskGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(10.))
            .py(px(4.))
            .rounded(px(6.))
            .bg(self.p.secondary_bg())
            .border_1()
            .border_color(self.p.border)
            .text_size(px(FS_XS))
            .text_color(self.p.foreground)
            .child(self.label.clone())
    }
}

fn format_task_date_label(
    task: &TaskRecord,
    date_format: DateFormatMode,
    locale: LocaleMode,
) -> (String, bool) {
    let Some(start_ms) = task.scheduled_date.or(task.due_date) else {
        let lbl = if locale == LocaleMode::Vi {
            "Chưa đặt ngày"
        } else {
            "No date"
        };
        return (lbl.to_string(), false);
    };
    let start_d = local_ms_to_naive_date(start_ms);
    let mut text = date_format.format_short_day_month(start_d);
    if task.has_time.unwrap_or(false) || has_explicit_time(start_ms) {
        let (h, m) = local_hh_mm(start_ms);
        text = format!("{text} {h:02}:{m:02}");
    }
    if let Some(due_ms) = task.due_date {
        let due_d = local_ms_to_naive_date(due_ms);
        if due_d != start_d {
            text = format!("{text} – {}", date_format.format_short_day_month(due_d));
        }
    }
    (text, true)
}

fn tag_color_for(shell: &NotoShell, clean: &str) -> gpui::Hsla {
    find_tag_color_hex(&shell.snapshot, clean)
        .map_or_else(|| deterministic_tag_color(clean), hsla_from_hex)
}

fn render_subtask_title_or_editor(
    shell: &NotoShell,
    sub: &TaskRecord,
    idx: usize,
    is_editing: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    if is_editing {
        return div()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .items_center()
            .gap(px(4.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .text_size(px(FS_SM))
                    .text_color(p.body_fg())
                    .child(Input::new(&shell.tasks_ui.editing_subtask_input).appearance(false)),
            )
            .child(
                arke_primary_btn(SharedString::from(format!("dp-sub-save-{idx}")), p)
                    .w(px(32.))
                    .px_0()
                    .on_click(cx.listener(|this, _, _, c| this.commit_subtask_rename(c)))
                    .child(svg_icon("icons/check.svg", 13.0, p.primary_fg)),
            )
            .child(
                arke_standard_btn(SharedString::from(format!("dp-sub-cancel-{idx}")), false, p)
                    .w(px(32.))
                    .px_0()
                    .on_click(cx.listener(|this, _, _, c| {
                        this.tasks_ui.editing_subtask_id = None;
                        c.notify();
                    }))
                    .child(svg_icon("icons/x.svg", 13.0, p.muted_fg)),
            )
            .into_any_element();
    }
    let sid_edit = sub.id.clone();
    let mut title = div()
        .id(SharedString::from(format!("dp-sub-lbl-{}-{}", sub.id, idx)))
        .flex_1()
        .min_w(px(0.))
        .text_size(px(FS_SM))
        .text_color(if sub.completed {
            p.muted_fg
        } else {
            p.foreground
        })
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, c| this.begin_subtask_rename(&sid_edit, c)));
    if sub.completed {
        title = title.line_through();
    }
    title.child(sub.title.clone()).into_any_element()
}

fn render_subtask_row_item(
    shell: &NotoShell,
    parent_task_id: &str,
    sub: &TaskRecord,
    idx: usize,
    is_nested: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let sid_chk = sub.id.clone();
    let sid_nest = sub.id.clone();
    let sid_del = sub.id.clone();
    let sid_drag = sub.id.clone();
    let sid_drop = sub.id.clone();
    let pid_drop = parent_task_id.to_string();
    let drag_lbl = sub.title.clone();
    let is_editing = shell.tasks_ui.editing_subtask_id.as_deref() == Some(sub.id.as_str());

    let mut row = div()
        .id(SharedString::from(if is_nested {
            format!("dp-sub2-{}-{idx}", sub.id)
        } else {
            format!("dp-sub-{idx}")
        }))
        .ml(if is_nested { px(20.) } else { px(0.) })
        .px(px(8.))
        .py(px(6.))
        .border_b_1()
        .border_color(p.border_subtle())
        .flex()
        .items_center()
        .gap(px(8.))
        .on_drop(cx.listener(move |this, d: &DraggedSubtaskId, _, c| {
            this.reorder_sibling_tasks(&d.0, &sid_drop, Some(&pid_drop), c);
        }))
        .child(
            div()
                .id(SharedString::from(format!("dp-sub-chk-{}-{}", sub.id, idx)))
                .size(px(16.))
                .rounded(px(4.))
                .bg(if sub.completed {
                    p.primary
                } else {
                    gpui::transparent_black()
                })
                .border_1()
                .border_color(if sub.completed {
                    p.primary
                } else {
                    p.line_strong()
                })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, c| this.toggle_task_done(&sid_chk, c)))
                .child(if sub.completed {
                    svg_icon("icons/check.svg", 10.0, p.primary_fg)
                } else {
                    div().into_any_element()
                }),
        )
        .child(render_subtask_title_or_editor(
            shell, sub, idx, is_editing, p, cx,
        ));

    if !is_nested {
        row = row.child(
            arke_icon_btn(
                SharedString::from(format!("dp-sub-nest-{idx}")),
                24.0,
                false,
                p,
            )
            .on_click(cx.listener(move |this, _, _, c| {
                this.tasks_ui.nested_subtask_parent_id =
                    if this.tasks_ui.nested_subtask_parent_id.as_deref() == Some(&sid_nest) {
                        None
                    } else {
                        Some(sid_nest.clone())
                    };
                c.notify();
            }))
            .child(svg_icon("icons/plus.svg", 12.0, p.muted_fg)),
        );
    }
    row.child(
        arke_icon_btn(
            SharedString::from(format!("dp-sub-del-{}-{}", sub.id, idx)),
            24.0,
            false,
            p,
        )
        .on_click(cx.listener(move |this, _, _, c| this.delete_subtask(&sid_del, c)))
        .child(svg_icon("icons/x.svg", 12.0, p.muted_fg)),
    )
    .child(
        div()
            .id(SharedString::from(format!(
                "dp-sub-drag-{}-{}",
                sub.id, idx
            )))
            .cursor_pointer()
            .on_drag(DraggedSubtaskId(sid_drag), move |_, _, _, inner_cx| {
                inner_cx.new(|_| DragSubtaskGhost {
                    label: drag_lbl.clone(),
                    p,
                })
            })
            .child(svg_icon("icons/grip-vertical.svg", 13.0, p.muted_fg)),
    )
    .into_any_element()
}

fn render_subtasks_section(
    shell: &NotoShell,
    task: &TaskRecord,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut subtasks: Vec<&TaskRecord> = shell
        .snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id.as_deref() == Some(task.id.as_str()) && !t.is_cancelled())
        .collect();
    subtasks.sort_by(|a, b| {
        a.order
            .unwrap_or(f64::INFINITY)
            .partial_cmp(&b.order.unwrap_or(f64::INFINITY))
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut sec = div().flex().flex_col().gap(px(8.)).child(
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(svg_icon("icons/list.svg", 15.0, p.body_fg()))
            .child(
                div()
                    .text_size(px(FS_SM))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.heading_fg())
                    .child(strings.detail_subtasks_label),
            ),
    );

    for (idx, sub) in subtasks.iter().enumerate() {
        sec = sec.child(render_subtask_row_item(
            shell, &task.id, sub, idx, false, p, cx,
        ));
        let mut children_l2: Vec<&TaskRecord> = shell
            .snapshot
            .tasks
            .iter()
            .filter(|t| t.parent_id.as_deref() == Some(sub.id.as_str()) && !t.is_cancelled())
            .collect();
        children_l2.sort_by(|a, b| {
            a.order
                .unwrap_or(f64::INFINITY)
                .partial_cmp(&b.order.unwrap_or(f64::INFINITY))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for (c_idx, sub2) in children_l2.iter().enumerate() {
            sec = sec.child(render_subtask_row_item(
                shell, &sub.id, sub2, c_idx, true, p, cx,
            ));
        }
        if shell.tasks_ui.nested_subtask_parent_id.as_deref() == Some(sub.id.as_str()) {
            sec = sec.child(
                div()
                    .ml(px(20.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(FS_SM))
                            .text_color(p.body_fg())
                            .child(
                                Input::new(&shell.tasks_ui.nested_subtask_input).appearance(false),
                            ),
                    )
                    .child(
                        arke_standard_btn(
                            SharedString::from(format!("dp-nest-add-{idx}")),
                            false,
                            p,
                        )
                        .w(px(32.))
                        .px_0()
                        .on_click(cx.listener(|this, _, w, c| this.submit_nested_subtask(w, c)))
                        .child(svg_icon(
                            "icons/plus.svg",
                            14.0,
                            p.foreground,
                        )),
                    ),
            );
        }
    }

    sec.child(
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(
                div()
                    .flex_1()
                    .text_size(px(FS_SM))
                    .text_color(p.body_fg())
                    .child(Input::new(&shell.tasks_ui.detail_subtask_input).appearance(false)),
            )
            .child(
                arke_standard_btn("dp-add-sub", false, p)
                    .w(px(32.))
                    .px_0()
                    .on_click(cx.listener(|this, _, w, c| this.add_subtask_to_selected(w, c)))
                    .child(svg_icon("icons/plus.svg", 14.0, p.foreground)),
            ),
    )
    .into_any_element()
}

/// Exact Tauri `TaskDetailTagsSection`: clickable tag pills or dashed empty box with `[+ Add tag]`.
fn render_tags_section(
    shell: &NotoShell,
    task: &TaskRecord,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tags = task.tags.as_deref().unwrap_or(&[]);
    let is_vi = shell.locale == LocaleMode::Vi;
    let empty_title = if is_vi {
        "Chưa có thẻ"
    } else {
        "No tags added"
    };
    let add_lbl = if is_vi { "Thêm thẻ" } else { "Add tag" };

    let content: AnyElement = if tags.is_empty() {
        div()
            .w_full()
            .py(px(14.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.border)
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .text_size(px(FS_SM))
                    .text_color(p.muted_fg)
                    .child(empty_title),
            )
            .child(
                arke_standard_btn("dp-open-tags-empty", false, p)
                    .on_click(cx.listener(|this, _, w, c| {
                        this.open_detail_popover(DetailPopoverKind::Tags, w, c);
                    }))
                    .child(svg_icon("icons/plus.svg", 14.0, p.body_fg()))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .text_color(p.foreground)
                            .child(add_lbl),
                    ),
            )
            .into_any_element()
    } else {
        let mut row = div().flex().flex_wrap().items_center().gap(px(6.));
        for (idx, tag) in tags.iter().enumerate() {
            let tag_rm = tag.clone();
            let clean = tag.trim().trim_start_matches('#');
            let accent = tag_color_for(shell, clean);
            row = row.child(
                div()
                    .id(SharedString::from(format!("dp-rm-tag-{idx}")))
                    .px(px(9.))
                    .py(px(3.))
                    .rounded(px(999.))
                    .bg(accent.opacity(if p.is_dark { 0.2 } else { 0.12 }))
                    .border_1()
                    .border_color(accent.opacity(0.35))
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, c| {
                        this.remove_tag_from_selected(&tag_rm, c);
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(accent)
                            .child(format!("#{clean}")),
                    )
                    .child(svg_icon("icons/x.svg", 10.0, accent)),
            );
        }
        row.child(with_tooltip(
            div()
                .id("dp-open-tags-plus")
                .size(px(20.))
                .rounded(px(999.))
                .border_1()
                .border_color(p.primary)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.primary_soft()))
                .on_click(cx.listener(|this, _, w, c| {
                    this.open_detail_popover(DetailPopoverKind::Tags, w, c);
                }))
                .child(svg_icon("icons/plus.svg", 11.0, p.readable_accent)),
            add_lbl,
        ))
        .into_any_element()
    };

    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(svg_icon("icons/tag.svg", 15.0, p.body_fg()))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.heading_fg())
                        .child(strings.task_nav_tags),
                ),
        )
        .child(content)
        .into_any_element()
}

fn render_detail_header_actions(
    active_kind: DetailPopoverKind,
    task: &TaskRecord,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let has_dur = task.duration.is_some();
    let has_rem = task.reminders.as_deref().is_some_and(|r| !r.is_empty());
    let has_alarm = task
        .reminders
        .as_deref()
        .is_some_and(|r| r.iter().any(|rem| rem.is_alarm.unwrap_or(false)));
    let prio = task.priority.unwrap_or(Priority::None);
    let prio_col = if prio == Priority::None {
        p.muted_fg
    } else {
        priority_color(prio, p)
    };
    let dur_tip = task.duration.map_or_else(
        || strings.detail_duration_label.to_string(),
        |d| format_duration_badge(d, strings),
    );
    let rem_tip = match task.reminders.as_deref() {
        Some([first, rest @ ..]) if !rest.is_empty() => {
            format!("{} +{}", format_reminder_chip_label(first), rest.len())
        }
        Some([first]) => format_reminder_chip_label(first),
        _ => strings.detail_reminders_label.to_string(),
    };
    let prio_tip = match prio {
        Priority::None => wstrings.priority_none,
        Priority::Low => wstrings.priority_low,
        Priority::Medium => wstrings.priority_medium,
        Priority::High => wstrings.priority_high,
        Priority::Urgent => wstrings.priority_urgent,
    };

    div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(2.))
        .child(with_tooltip(
            arke_icon_btn(
                "dp-duration",
                32.0,
                active_kind == DetailPopoverKind::Duration,
                p,
            )
            .on_click(cx.listener(|this, _, w, c| {
                this.open_detail_popover(DetailPopoverKind::Duration, w, c);
            }))
            .child(svg_icon(
                "icons/hourglass.svg",
                16.0,
                if has_dur { p.primary } else { p.muted_fg },
            )),
            dur_tip,
        ))
        .child(with_tooltip(
            arke_icon_btn(
                "dp-reminder",
                32.0,
                active_kind == DetailPopoverKind::Reminder,
                p,
            )
            .on_click(cx.listener(|this, _, w, c| {
                this.open_detail_popover(DetailPopoverKind::Reminder, w, c);
            }))
            .child(svg_icon(
                if has_alarm {
                    "icons/alarm.svg"
                } else {
                    "icons/bell.svg"
                },
                16.0,
                if has_alarm {
                    p.warning()
                } else if has_rem {
                    p.primary
                } else {
                    p.muted_fg
                },
            )),
            rem_tip,
        ))
        .child(with_tooltip(
            arke_icon_btn(
                "dp-priority",
                32.0,
                active_kind == DetailPopoverKind::Priority,
                p,
            )
            .on_click(cx.listener(|this, _, w, c| {
                this.open_detail_popover(DetailPopoverKind::Priority, w, c);
            }))
            .child(svg_icon("icons/flag.svg", 16.0, prio_col)),
            prio_tip,
        ))
        .child(
            arke_icon_btn("dp-close", 32.0, false, p)
                .on_click(cx.listener(|this, _, _, c| this.select_task(None, c)))
                .child(svg_icon("icons/x.svg", 16.0, p.muted_fg)),
        )
        .into_any_element()
}

/// Exact Tauri `TaskDetailHeader`: `[Checkbox] [📅 Date]` ... `[⏳] [🔔] [🚩] [×]` (all right buttons icon-only 32x32).
fn render_detail_header(
    shell: &NotoShell,
    task: &TaskRecord,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tid_chk = task.id.clone();
    let active_kind = shell.tasks_ui.detail_popovers.kind;
    let (date_label, has_date) =
        format_task_date_label(task, shell.prefs.date_format, shell.locale);
    let prio = task.priority.unwrap_or(Priority::None);
    let prio_col = priority_color(prio, p);
    let chk_border = if task.completed {
        p.primary
    } else if prio != Priority::None {
        prio_col
    } else {
        p.line_strong()
    };

    div()
        .w_full()
        .h(px(48.))
        .px(px(14.))
        .border_b_1()
        .border_color(p.hairline)
        .flex()
        .items_center()
        .gap(px(8.))
        .flex_shrink_0()
        .child(
            div()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .id("dp-header-chk")
                        .size(px(17.))
                        .flex_shrink_0()
                        .rounded(px(4.))
                        .bg(if task.completed {
                            p.primary
                        } else if prio != Priority::None {
                            prio_col.opacity(0.08)
                        } else {
                            gpui::transparent_black()
                        })
                        .border_1()
                        .border_color(chk_border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, c| {
                            this.toggle_task_done(&tid_chk, c);
                        }))
                        .child(if task.completed {
                            svg_icon("icons/check.svg", 10.0, p.primary_fg)
                        } else {
                            div().into_any_element()
                        }),
                )
                .child(
                    arke_quiet_btn("dp-cal-toggle", active_kind == DetailPopoverKind::Date, p)
                        .on_click(cx.listener(|this, _, w, c| {
                            this.open_detail_popover(DetailPopoverKind::Date, w, c);
                        }))
                        .child(svg_icon(
                            "icons/calendar.svg",
                            15.0,
                            if has_date {
                                p.readable_accent
                            } else {
                                p.muted_fg
                            },
                        ))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(FS_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(if has_date {
                                    p.readable_accent
                                } else {
                                    p.muted_fg
                                })
                                .child(date_label),
                        ),
                ),
        )
        .child(window_drag_spacer())
        .child(render_detail_header_actions(
            active_kind,
            task,
            strings,
            wstrings,
            p,
            cx,
        ))
        .into_any_element()
}

/// Exact Tauri `TaskDetailFooter`: left `[Project pill]`, right `[Repeat icon or pill] [⋯ icon]`.
fn render_detail_footer(
    shell: &NotoShell,
    task: &TaskRecord,
    project: Option<&ProjectRecord>,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let active_kind = shell.tasks_ui.detail_popovers.kind;
    let proj_lbl = project.map_or(strings.sync_target_inbox, |pr| pr.name.as_str());
    let proj_icon = project.map_or("icons/inbox.svg", |pr| {
        project_icon_path(pr.icon.as_deref())
    });
    let proj_accent = project.map_or(p.muted_fg, |pr| hsla_from_hex(&project_color_hex(pr)));

    let repeat_ctrl: AnyElement = if let Some(cfg) = task.repeat_config.as_ref() {
        let summary = format_repeat_summary(cfg, shell.locale);
        arke_quiet_btn("dp-repeat", active_kind == DetailPopoverKind::Repeat, p)
            .on_click(cx.listener(|this, _, w, c| {
                this.open_detail_popover(DetailPopoverKind::Repeat, w, c);
            }))
            .child(svg_icon("icons/repeat.svg", 15.0, p.primary))
            .child(
                div()
                    .text_size(px(FS_XS))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.body_fg())
                    .child(summary),
            )
            .into_any_element()
    } else {
        let rep_tip = if shell.locale == LocaleMode::Vi {
            "Đặt lịch lặp lại"
        } else {
            "Set recurring schedule"
        };
        with_tooltip(
            arke_icon_btn(
                "dp-repeat",
                32.0,
                active_kind == DetailPopoverKind::Repeat,
                p,
            )
            .on_click(cx.listener(|this, _, w, c| {
                this.open_detail_popover(DetailPopoverKind::Repeat, w, c);
            }))
            .child(svg_icon("icons/repeat.svg", 16.0, p.muted_fg)),
            rep_tip,
        )
        .into_any_element()
    };

    let more_tip = if shell.locale == LocaleMode::Vi {
        "Thao tác khác"
    } else {
        "More actions"
    };

    div()
        .w_full()
        .h(px(46.))
        .px(px(14.))
        .border_t_1()
        .border_color(p.hairline)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .flex_shrink_0()
        .child(
            arke_quiet_btn("dp-project", active_kind == DetailPopoverKind::Project, p)
                .bg(if project.is_some() {
                    proj_accent.opacity(if p.is_dark { 0.18 } else { 0.12 })
                } else {
                    p.muted
                })
                .on_click(cx.listener(|this, _, w, c| {
                    this.open_detail_popover(DetailPopoverKind::Project, w, c);
                }))
                .child(svg_icon(proj_icon, 15.0, proj_accent))
                .child(
                    div()
                        .max_w(px(150.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if project.is_some() {
                            p.heading_fg()
                        } else {
                            p.muted_fg
                        })
                        .child(proj_lbl.to_string()),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(repeat_ctrl)
                .child(with_tooltip(
                    arke_icon_btn(
                        "dp-more-menu",
                        32.0,
                        active_kind == DetailPopoverKind::MoreMenu,
                        p,
                    )
                    .on_click(cx.listener(|this, _, w, c| {
                        this.open_detail_popover(DetailPopoverKind::MoreMenu, w, c);
                    }))
                    .child(svg_icon("icons/dots.svg", 17.0, p.muted_fg)),
                    more_tip,
                )),
        )
        .into_any_element()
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
    let project = task
        .project_id
        .as_deref()
        .and_then(|pid| shell.snapshot.projects.iter().find(|pr| pr.id == pid));

    let body = div()
        .id("task-detail-scroll")
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
        .px(px(18.))
        .py(px(16.))
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .text_color(p.heading_fg())
                                .child(
                                    Input::new(&shell.tasks_ui.detail_title_input)
                                        .appearance(false)
                                        .text_size(px(FS_LG)),
                                ),
                        )
                        .child(Textarea::new(&shell.tasks_ui.detail_desc_input).appearance(false)),
                )
                .child(render_subtasks_section(shell, task, strings, p, cx))
                .child(render_tags_section(shell, task, strings, p, cx)),
        );

    let mut panel = div()
        .relative()
        .w(px(384.))
        .h_full()
        .flex_shrink_0()
        .bg(p.canvas_solid())
        .border_l_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .child(render_detail_header(shell, task, strings, wstrings, p, cx))
        .child(body)
        .child(render_detail_footer(shell, task, project, strings, p, cx));

    if let Some(popover) = render_active_detail_popover(shell, task, p, cx) {
        panel = panel.child(popover);
    }
    Some(panel.into_any_element())
}
