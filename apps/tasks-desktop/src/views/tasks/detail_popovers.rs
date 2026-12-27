use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::{
    DatePopoverSubView, DetailPopoverKind, DurationUnit, PickerSubView, ProjectSubPicker,
    ReminderSubView,
};
use crate::shell::ui_kit::{
    arke_primary_btn, arke_quiet_btn, arke_segment_item, arke_segmented_track, arke_standard_btn,
    arke_switch_visual, tauri_checkbox_visual, tauri_dropdown_shell, tauri_menu_divider,
    tauri_popover_shell,
};
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette, hsla_from_hex, priority_color};
use crate::views::tasks::board::project_icon_path;
use crate::views::tasks::calendar_picker::{
    TauriCalendarSpec, TimePickerCallbacks, render_tauri_calendar_inline,
    render_tauri_date_shortcuts_row, render_tauri_time_subview,
};
use crate::views::tasks::modals::{
    render_tauri_color_picker_panel, render_tauri_icon_picker_panel,
};
use crate::views::tasks::repeat_popover::render_repeat_popover;
use crate::views::tasks::task_row::deterministic_tag_color;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, div,
};
use gpui_component::input::Input;
use notoplus_domain::filters::{active_projects, find_tag_color_hex, project_color_hex};
use notoplus_domain::i18n::{DesktopStrings, WidgetStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::{LocaleMode, Priority, ReminderMode, ReminderRecord, TaskRecord};
use notoplus_domain::recurrence::has_explicit_time;
use std::rc::Rc;

pub(crate) fn format_duration_badge(minutes: i64, strings: &DesktopStrings) -> String {
    if minutes >= 1440 && minutes % 1440 == 0 {
        let d = minutes / 1440;
        return format!("{d} {}", strings.detail_dur_days_suffix);
    }
    if minutes >= 60 && minutes % 60 == 0 {
        return format!("{}h", minutes / 60);
    }
    if minutes > 60 {
        return format!("{}h {}m", minutes / 60, minutes % 60);
    }
    format!("{minutes}m")
}

pub(crate) fn format_reminder_chip_label(rem: &ReminderRecord) -> String {
    if let Some(ReminderMode::Relative) = rem.reminder_mode {
        match rem.offset_minutes {
            Some(0) => "0m".to_string(),
            Some(-60) => "-1h".to_string(),
            Some(-1440) => "-1d".to_string(),
            Some(-900) => "-1d 09:00".to_string(),
            Some(off) if off < 0 && off % 1440 == 0 => format!("{}d", off / 1440),
            Some(off) if off < 0 && off % 60 == 0 => format!("{}h", off / 60),
            Some(off) if off > 0 => format!("{:02}:{:02}", off / 60, off % 60),
            Some(off) => format!("{off}m"),
            None => "-15m".to_string(),
        }
    } else {
        let (h, m) = notoplus_domain::recurrence::local_hh_mm(rem.time);
        format!("{h:02}:{m:02}")
    }
}

fn render_date_time_subview(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let dp = &shell.tasks_ui.detail_popovers;
    let cbs = TimePickerCallbacks {
        back: Box::new(|this, c| {
            this.tasks_ui.detail_popovers.date_sub_view = DatePopoverSubView::Date;
            c.notify();
        }),
        set_mode: Rc::new(Box::new(|this, sel_min, c| {
            this.tasks_ui.detail_popovers.time_selecting_minutes = sel_min;
            c.notify();
        })),
        set_time: Rc::new(Box::new(|this, hm, advance_min, c| {
            this.tasks_ui.detail_popovers.draft_time_hhmm = Some(hm);
            if advance_min {
                this.tasks_ui.detail_popovers.time_selecting_minutes = true;
            }
            c.notify();
        })),
        clear: Box::new(|this, c| {
            this.tasks_ui.detail_popovers.draft_time_hhmm = None;
            this.tasks_ui.detail_popovers.date_sub_view = DatePopoverSubView::Date;
            c.notify();
        }),
        done: Box::new(|this, c| {
            if this.tasks_ui.detail_popovers.draft_time_hhmm.is_none() {
                this.tasks_ui.detail_popovers.draft_time_hhmm = Some((9, 0));
            }
            this.tasks_ui.detail_popovers.date_sub_view = DatePopoverSubView::Date;
            c.notify();
        }),
    };
    div()
        .p(px(12.))
        .child(render_tauri_time_subview(
            "dp-dt",
            dp.draft_time_hhmm,
            dp.time_selecting_minutes,
            shell.locale,
            p,
            cbs,
            cx,
        ))
        .into_any_element()
}

fn render_date_time_row_and_footer(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let dp = &shell.tasks_ui.detail_popovers;
    let is_vi = shell.locale == LocaleMode::Vi;
    let time_active = dp.draft_time_hhmm.is_some();
    let time_lbl = dp.draft_time_hhmm.map_or_else(
        || if is_vi { "Giờ" } else { "Time" }.to_string(),
        |(h, m)| format!("{h:02}:{m:02}"),
    );
    let time_row = div()
        .pt(px(8.))
        .mt(px(4.))
        .border_t_1()
        .border_color(p.border)
        .child(
            div()
                .id("dp-cal-time-row")
                .w_full()
                .h(px(36.))
                .px(px(10.))
                .rounded(px(8.))
                .bg(if time_active {
                    p.primary_soft()
                } else {
                    gpui::transparent_black()
                })
                .border_1()
                .border_color(if time_active {
                    p.primary_ring()
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| if time_active { s } else { s.bg(p.wash()) })
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.detail_popovers.date_sub_view = DatePopoverSubView::Time;
                    this.tasks_ui.detail_popovers.time_selecting_minutes = false;
                    c.notify();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(svg_icon(
                            "icons/clock.svg",
                            16.0,
                            if time_active { p.primary } else { p.muted_fg },
                        ))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(if time_active {
                                    FontWeight::MEDIUM
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(if time_active {
                                    p.heading_fg()
                                } else {
                                    p.body_fg()
                                })
                                .child(time_lbl),
                        ),
                )
                .child(if time_active {
                    div().into_any_element()
                } else {
                    svg_icon("icons/chevron-right.svg", 15.0, p.muted_fg)
                }),
        );

    let footer = div()
        .pt(px(8.))
        .flex()
        .items_center()
        .justify_end()
        .gap(px(8.))
        .child(
            arke_standard_btn("dp-dt-clear", false, p)
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.detail_popovers.draft_start_date = None;
                    this.tasks_ui.detail_popovers.draft_due_date = None;
                    this.tasks_ui.detail_popovers.draft_time_hhmm = None;
                    this.tasks_ui.detail_popovers.multi_day_mode = false;
                    this.commit_detail_date_popover(c);
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(strings.bulk_clear),
                ),
        )
        .child(
            arke_primary_btn("dp-dt-ok", p)
                .on_click(cx.listener(|this, _, _, c| this.commit_detail_date_popover(c)))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.primary_fg)
                        .child("OK"),
                ),
        );

    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(time_row)
        .child(footer)
        .into_any_element()
}

fn render_date_sub_header(
    show_lunar: bool,
    is_vi: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(if is_vi { "Ngày" } else { "Date" }),
        )
        .child(
            div()
                .id("dp-cal-lunar-toggle")
                .size(px(24.))
                .rounded(px(999.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.detail_popovers.cal_show_lunar =
                        !this.tasks_ui.detail_popovers.cal_show_lunar;
                    c.notify();
                }))
                .child(svg_icon(
                    if show_lunar {
                        "icons/moon.svg"
                    } else {
                        "icons/sun.svg"
                    },
                    14.0,
                    if show_lunar { p.primary } else { p.muted_fg },
                )),
        )
        .into_any_element()
}

fn render_date_time_popover(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let dp = &shell.tasks_ui.detail_popovers;
    let is_vi = shell.locale == LocaleMode::Vi;
    if dp.date_sub_view == DatePopoverSubView::Time {
        return render_date_time_subview(shell, p, cx);
    }

    let shortcuts = render_tauri_date_shortcuts_row(
        "dp-dt",
        shell.locale,
        p,
        |this, target, c| {
            let dpm = &mut this.tasks_ui.detail_popovers;
            dpm.draft_start_date = Some(target);
            if !dpm.multi_day_mode || dpm.draft_due_date.is_some_and(|e| e < target) {
                dpm.draft_due_date = if dpm.multi_day_mode {
                    Some(target)
                } else {
                    None
                };
            }
            dpm.cal_anchor_month = target;
            c.notify();
        },
        cx,
    );

    let cal_spec = TauriCalendarSpec {
        id_prefix: "dp-cal",
        anchor_month: dp.cal_anchor_month,
        selected_start: dp.draft_start_date,
        selected_end: dp.multi_day_mode.then_some(dp.draft_due_date).flatten(),
        sub_view: dp.date_sub_view,
        show_lunar: dp.cal_show_lunar,
        locale: shell.locale,
    };

    let calendar = render_tauri_calendar_inline(
        &cal_spec,
        p,
        |this, date, c| {
            let dpm = &mut this.tasks_ui.detail_popovers;
            if dpm.multi_day_mode {
                match (dpm.draft_start_date, dpm.draft_due_date) {
                    (Some(s), Some(e)) if e > s => {
                        dpm.draft_start_date = Some(date);
                        dpm.draft_due_date = Some(date);
                    }
                    (Some(s), _) => {
                        if date >= s {
                            dpm.draft_due_date = Some(date);
                        } else {
                            dpm.draft_start_date = Some(date);
                            dpm.draft_due_date = Some(s);
                        }
                    }
                    (None, _) => {
                        dpm.draft_start_date = Some(date);
                        dpm.draft_due_date = Some(date);
                    }
                }
            } else {
                dpm.draft_start_date = Some(date);
                dpm.draft_due_date = None;
            }
            c.notify();
        },
        |this, next_anchor, next_view, c| {
            this.tasks_ui.detail_popovers.cal_anchor_month = next_anchor;
            this.tasks_ui.detail_popovers.date_sub_view = next_view;
            c.notify();
        },
        cx,
    );

    let multiday_row = div()
        .id("dp-cal-multiday")
        .pt(px(4.))
        .flex()
        .items_center()
        .gap(px(8.))
        .cursor_pointer()
        .on_click(cx.listener(|this, _, _, c| {
            let dpm = &mut this.tasks_ui.detail_popovers;
            dpm.multi_day_mode = !dpm.multi_day_mode;
            if dpm.multi_day_mode && dpm.draft_due_date.is_none() {
                dpm.draft_due_date = dpm.draft_start_date;
            } else if !dpm.multi_day_mode {
                dpm.draft_due_date = None;
            }
            c.notify();
        }))
        .child(tauri_checkbox_visual(dp.multi_day_mode, p))
        .child(
            div()
                .text_size(px(FS_SM))
                .text_color(p.foreground)
                .child(strings.detail_date_multiday),
        );

    div()
        .p(px(12.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(shortcuts)
        .child(render_date_sub_header(dp.cal_show_lunar, is_vi, p, cx))
        .child(calendar)
        .child(multiday_row)
        .child(render_date_time_row_and_footer(shell, strings, p, cx))
        .into_any_element()
}

fn render_duration_preset_grid(
    total_mins: i64,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let presets: [(&str, &str, i64, &str, DurationUnit); 7] = [
        ("15", "15m", 15, "15", DurationUnit::Min),
        ("30", "30m", 30, "30", DurationUnit::Min),
        ("45", "45m", 45, "45", DurationUnit::Min),
        ("60", "1h", 60, "1", DurationUnit::Hour),
        ("75", "1h 15m", 75, "75", DurationUnit::Min),
        ("90", "1h 30m", 90, "90", DurationUnit::Min),
        ("120", "2h", 120, "2", DurationUnit::Hour),
    ];

    let mut grid = div().flex().flex_col().gap(px(6.));
    for chunk in presets.chunks(4) {
        let mut r = div().flex().gap(px(6.));
        for &(id_s, lbl, mins, inp_val, unit) in chunk {
            let active = total_mins == mins;
            let val_s = inp_val.to_string();
            r = r.child(
                div()
                    .id(SharedString::from(format!("dp-dur-p-{id_s}")))
                    .flex_1()
                    .h(px(32.))
                    .rounded(px(6.))
                    .bg(if active {
                        p.primary
                    } else {
                        gpui::transparent_black()
                    })
                    .border_1()
                    .border_color(if active { p.primary } else { p.border })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| if active { s } else { s.bg(p.wash()) })
                    .on_click(cx.listener(move |this, _, w, c| {
                        this.tasks_ui.detail_popovers.draft_duration_mins = Some(mins);
                        this.tasks_ui.detail_popovers.draft_duration_unit = unit;
                        this.tasks_ui
                            .detail_popovers
                            .duration_input
                            .update(c, |s, ic| s.set_value(val_s.clone(), w, ic));
                        c.notify();
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active { p.primary_fg } else { p.body_fg() })
                            .child(lbl),
                    ),
            );
        }
        for _ in chunk.len()..4 {
            r = r.child(div().flex_1());
        }
        grid = grid.child(r);
    }
    grid.into_any_element()
}

fn render_duration_unit_row(
    current: DurationUnit,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let units = [
        ("m", "M", DurationUnit::Min),
        ("h", "H", DurationUnit::Hour),
        ("d", "D", DurationUnit::Day),
        ("w", "W", DurationUnit::Week),
    ];
    let mut unit_row = div().flex().items_center().gap(px(4.));
    for (uid, lbl, u) in units {
        let active = current == u;
        unit_row = unit_row.child(
            div()
                .id(SharedString::from(format!("dp-dur-u-{uid}")))
                .h(px(32.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(if active {
                    p.primary
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| if active { s } else { s.bg(p.wash()) })
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.detail_popovers.draft_duration_unit = u;
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(if active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(if active { p.primary_fg } else { p.body_fg() })
                        .child(lbl),
                ),
        );
    }
    unit_row.into_any_element()
}

/// Exact Tauri `TaskDurationPopover` (`320px`, 4-col 7-preset grid, custom input + `M/H/D/W`,
/// `"Equivalent to N mins"`, `Clear / Done` footer).
fn render_duration_popover(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let dp = &shell.tasks_ui.detail_popovers;
    let is_vi = shell.locale == LocaleMode::Vi;
    let raw_val = dp.duration_input.read(cx).value().trim().to_string();
    let parsed_num = raw_val.parse::<i64>().ok().filter(|&v| v > 0);
    let total_mins = parsed_num
        .map(|n| n.saturating_mul(dp.draft_duration_unit.multiplier_minutes()))
        .or(dp.draft_duration_mins)
        .unwrap_or(0);
    let equiv_text = if is_vi {
        format!("Tương đương {total_mins} phút")
    } else {
        format!("Equivalent to {total_mins} mins")
    };

    div()
        .p(px(12.))
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.muted_fg)
                        .child(if is_vi {
                            "Chọn nhanh"
                        } else {
                            "Quick Select"
                        }),
                )
                .child(render_duration_preset_grid(total_mins, p, cx)),
        )
        .child(div().w_full().h(px(1.)).bg(p.border))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.muted_fg)
                        .child(if is_vi {
                            "Thời lượng tuỳ chỉnh"
                        } else {
                            "Custom Duration"
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(div().flex_1().child(Input::new(&dp.duration_input)))
                        .child(render_duration_unit_row(dp.draft_duration_unit, p, cx)),
                )
                .child(
                    div()
                        .text_center()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.muted_fg)
                        .child(equiv_text),
                ),
        )
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(8.))
                .child(
                    arke_standard_btn("dp-dur-clear", false, p)
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.detail_popovers.draft_duration_mins = None;
                            this.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
                            this.set_selected_task_duration(None, c);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(strings.bulk_clear),
                        ),
                )
                .child(
                    arke_primary_btn("dp-dur-done", p)
                        .on_click(cx.listener(|this, _, _, c| {
                            this.commit_detail_duration_popover(c);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.primary_fg)
                                .child(if is_vi { "Xong" } else { "Done" }),
                        ),
                ),
        )
        .into_any_element()
}

fn render_reminder_custom_unit_seg(
    unit: DurationUnit,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    arke_segmented_track(p)
        .w_full()
        .child(
            arke_segment_item(
                "rem-cu-m",
                None,
                strings.detail_dur_unit_min,
                unit == DurationUnit::Min,
                p,
            )
            .flex_1()
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.detail_popovers.custom_rem_unit = DurationUnit::Min;
                c.notify();
            })),
        )
        .child(
            arke_segment_item(
                "rem-cu-h",
                None,
                strings.detail_dur_unit_hour,
                unit == DurationUnit::Hour,
                p,
            )
            .flex_1()
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.detail_popovers.custom_rem_unit = DurationUnit::Hour;
                c.notify();
            })),
        )
        .child(
            arke_segment_item(
                "rem-cu-d",
                None,
                strings.detail_dur_unit_day,
                unit == DurationUnit::Day,
                p,
            )
            .flex_1()
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.detail_popovers.custom_rem_unit = DurationUnit::Day;
                c.notify();
            })),
        )
        .child(
            arke_segment_item(
                "rem-cu-w",
                None,
                strings.detail_dur_unit_week,
                unit == DurationUnit::Week,
                p,
            )
            .flex_1()
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.detail_popovers.custom_rem_unit = DurationUnit::Week;
                c.notify();
            })),
        )
        .into_any_element()
}

fn render_reminder_custom_form(
    shell: &NotoShell,
    has_time: bool,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let dp = &shell.tasks_ui.detail_popovers;
    let is_vi = shell.locale == LocaleMode::Vi;
    let unit = dp.custom_rem_unit;
    let val_num = dp
        .reminder_offset_input
        .read(cx)
        .value()
        .trim()
        .parse::<i64>()
        .unwrap_or(15);
    let clock_val = dp.reminder_clock_input.read(cx).value().trim().to_string();
    let unit_word = match unit {
        DurationUnit::Min => strings.detail_dur_unit_min,
        DurationUnit::Hour => strings.detail_dur_unit_hour,
        DurationUnit::Day => strings.detail_dur_unit_day,
        DurationUnit::Week => strings.detail_dur_unit_week,
    };
    let preview_line = if is_vi {
        format!("Nhắc trước {val_num} {unit_word}")
    } else {
        format!("{val_num} {unit_word}(s) ahead")
    };
    let show_clock = !has_time && matches!(unit, DurationUnit::Day | DurationUnit::Week);

    let mut form = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(render_reminder_custom_unit_seg(unit, strings, p, cx))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(if is_vi {
                            format!("{unit_word} trước")
                        } else {
                            format!("{unit_word}s in advance")
                        }),
                )
                .child(
                    div()
                        .w(px(96.))
                        .child(Input::new(&dp.reminder_offset_input)),
                ),
        );

    if show_clock {
        form = form.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(if is_vi { "Nhắc lúc" } else { "Remind me at" }),
                )
                .child(div().w(px(96.)).child(Input::new(&dp.reminder_clock_input))),
        );
    }

    form.child(
        div()
            .p(px(10.))
            .rounded(px(8.))
            .bg(p.muted)
            .border_1()
            .border_color(p.border)
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .text_size(px(FS_XS))
                    .text_color(p.muted_fg)
                    .child(preview_line),
            )
            .child(
                div()
                    .text_size(px(FS_SM))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.heading_fg())
                    .child(if show_clock {
                        if is_vi {
                            format!("Báo nhắc lúc {clock_val}")
                        } else {
                            format!("Remind at {clock_val}")
                        }
                    } else if is_vi {
                        "Áp dụng theo thời gian công việc".to_string()
                    } else {
                        "Anchored to task time".to_string()
                    }),
            ),
    )
    .into_any_element()
}

fn render_reminder_custom_subview(
    shell: &NotoShell,
    has_time: bool,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    div()
        .p(px(10.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .id("dp-rem-back")
                .px(px(6.))
                .py(px(6.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.detail_popovers.reminder_sub_view = ReminderSubView::Main;
                    c.notify();
                }))
                .child(svg_icon("icons/chevron-left.svg", 16.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.heading_fg())
                        .child(if is_vi { "Quay lại" } else { "Back" }),
                ),
        )
        .child(render_reminder_custom_form(shell, has_time, strings, p, cx))
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(8.))
                .child(
                    arke_standard_btn("dp-rem-c-cancel", false, p)
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.detail_popovers.reminder_sub_view = ReminderSubView::Main;
                            c.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(strings.common_cancel_btn),
                        ),
                )
                .child(
                    arke_primary_btn("dp-rem-c-save", p)
                        .on_click(cx.listener(|this, _, _, c| this.add_draft_custom_reminder(c)))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.primary_fg)
                                .child(strings.detail_save_btn),
                        ),
                ),
        )
        .into_any_element()
}

fn detail_reminder_presets(has_time: bool, is_vi: bool) -> &'static [(&'static str, i64)] {
    if has_time {
        if is_vi {
            &[
                ("Đúng giờ", 0),
                ("Trước 5 phút", -5),
                ("Trước 30 phút", -30),
                ("Trước 1 giờ", -60),
                ("Trước 1 ngày", -1440),
            ]
        } else {
            &[
                ("On time", 0),
                ("5 minutes early", -5),
                ("30 minutes early", -30),
                ("1 hour early", -60),
                ("1 day early", -1440),
            ]
        }
    } else if is_vi {
        &[
            ("Trong ngày (09:00)", 540),
            ("Trước 1 ngày (09:00)", -900),
            ("Trước 2 ngày (09:00)", -2340),
            ("Trước 3 ngày (09:00)", -3780),
            ("Trước 1 tuần (09:00)", -10_080),
        ]
    } else {
        &[
            ("On the day (09:00)", 540),
            ("1 day early (09:00)", -900),
            ("2 days early (09:00)", -2340),
            ("3 days early (09:00)", -3780),
            ("1 week early (09:00)", -10_080),
        ]
    }
}

fn render_reminder_preset_list(
    shell: &NotoShell,
    has_time: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let dp = &shell.tasks_ui.detail_popovers;
    let is_vi = shell.locale == LocaleMode::Vi;
    let presets = detail_reminder_presets(has_time, is_vi);

    let mut list = div()
        .id("dp-rem-list-scroll")
        .max_h(px(256.))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(2.));

    for (idx, &(lbl, offset)) in presets.iter().enumerate() {
        let active = dp.draft_reminders.iter().any(|r| {
            r.reminder_mode == Some(ReminderMode::Relative) && r.offset_minutes == Some(offset)
        });
        list = list.child(
            div()
                .id(SharedString::from(format!("dp-rem-pre-{idx}")))
                .w_full()
                .h(px(32.))
                .px(px(8.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.toggle_draft_reminder_preset(offset, c);
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(lbl),
                )
                .child(if active {
                    svg_icon("icons/check.svg", 16.0, p.primary)
                } else {
                    div().w(px(16.)).into_any_element()
                }),
        );
    }

    for (c_idx, rem) in dp.draft_reminders.iter().enumerate() {
        if presets
            .iter()
            .any(|(_, off)| rem.offset_minutes == Some(*off))
        {
            continue;
        }
        let rid = rem.id.clone();
        let lbl = format!(
            "{}: {}",
            if is_vi { "Tuỳ chỉnh" } else { "Custom" },
            format_reminder_chip_label(rem)
        );
        list = list.child(
            div()
                .id(SharedString::from(format!("dp-rem-cust-{c_idx}")))
                .w_full()
                .h(px(32.))
                .px(px(8.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui
                        .detail_popovers
                        .draft_reminders
                        .retain(|r| r.id != rid);
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(lbl),
                )
                .child(svg_icon("icons/check.svg", 16.0, p.primary)),
        );
    }

    list.child(
        div()
            .id("dp-rem-open-custom")
            .w_full()
            .h(px(32.))
            .px(px(8.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_between()
            .cursor_pointer()
            .hover(move |s| s.bg(p.wash()))
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.detail_popovers.reminder_sub_view = ReminderSubView::Custom;
                c.notify();
            }))
            .child(
                div()
                    .text_size(px(FS_SM))
                    .text_color(p.foreground)
                    .child(if is_vi { "Tuỳ chỉnh..." } else { "Custom" }),
            )
            .child(svg_icon("icons/chevron-right.svg", 15.0, p.muted_fg)),
    )
    .into_any_element()
}

/// Exact Tauri `TaskReminderPopover` (`288px`, vertical checkmark preset list, `Custom` sub-view,
/// `Constant Reminder` Switch, `Cancel / Save` footer).
fn render_reminder_popover(
    shell: &NotoShell,
    task: &TaskRecord,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let dp = &shell.tasks_ui.detail_popovers;
    let has_time = task.has_time.unwrap_or(false)
        || task
            .scheduled_date
            .or(task.due_date)
            .is_some_and(has_explicit_time);
    if dp.reminder_sub_view == ReminderSubView::Custom {
        return render_reminder_custom_subview(shell, has_time, strings, p, cx);
    }

    let mode_row = div()
        .px(px(4.))
        .py(px(2.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(FS_SM))
                .text_color(p.foreground)
                .child(strings.detail_reminder_mode_label),
        )
        .child(
            arke_segmented_track(p)
                .child(
                    arke_segment_item(
                        "dp-rem-mode-notif",
                        Some("icons/bell.svg"),
                        strings.detail_reminder_notification,
                        !dp.reminder_is_alarm,
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, c| {
                        this.tasks_ui.detail_popovers.reminder_is_alarm = false;
                        c.notify();
                    })),
                )
                .child(
                    arke_segment_item(
                        "dp-rem-mode-alarm",
                        Some("icons/alarm.svg"),
                        strings.detail_reminder_alarm,
                        dp.reminder_is_alarm,
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, c| {
                        this.tasks_ui.detail_popovers.reminder_is_alarm = true;
                        c.notify();
                    })),
                ),
        );

    let const_row = div()
        .id("dp-rem-const-row")
        .px(px(8.))
        .py(px(6.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_between()
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .on_click(cx.listener(|this, _, _, c| {
            this.tasks_ui.detail_popovers.reminder_constant =
                !this.tasks_ui.detail_popovers.reminder_constant;
            c.notify();
        }))
        .child(
            div()
                .text_size(px(FS_SM))
                .text_color(p.foreground)
                .child(strings.detail_reminder_constant),
        )
        .child(arke_switch_visual(dp.reminder_constant, p));

    div()
        .p(px(10.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(render_reminder_preset_list(shell, has_time, p, cx))
        .child(div().w_full().h(px(1.)).bg(p.border))
        .child(mode_row)
        .child(const_row)
        .child(
            div()
                .pt(px(2.))
                .flex()
                .justify_end()
                .gap(px(8.))
                .child(
                    arke_standard_btn("dp-rem-cancel", false, p)
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
                            c.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(strings.common_cancel_btn),
                        ),
                )
                .child(
                    arke_primary_btn("dp-rem-save", p)
                        .on_click(cx.listener(|this, _, _, c| {
                            this.commit_detail_reminders_popover(c);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.primary_fg)
                                .child(strings.detail_save_btn),
                        ),
                ),
        )
        .into_any_element()
}

fn render_project_create_inputs_row(
    shell: &NotoShell,
    cur_ico: &str,
    cur_col: &str,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let dp = &shell.tasks_ui.detail_popovers;
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .id("dp-pc-ico-btn")
                .size(px(34.))
                .flex_none()
                .rounded(px(6.))
                .bg(p.muted)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash_strong()))
                .on_click(cx.listener(|this, _, _, c| {
                    let dpm = &mut this.tasks_ui.detail_popovers;
                    dpm.project_create_sub_picker =
                        if dpm.project_create_sub_picker == Some(ProjectSubPicker::Icon) {
                            None
                        } else {
                            Some(ProjectSubPicker::Icon)
                        };
                    c.notify();
                }))
                .child(svg_icon(
                    project_icon_path(Some(cur_ico)),
                    18.0,
                    hsla_from_hex(cur_col),
                )),
        )
        .child(
            div()
                .id("dp-pc-col-btn")
                .size(px(34.))
                .flex_none()
                .rounded(px(6.))
                .bg(p.muted)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash_strong()))
                .on_click(cx.listener(|this, _, _, c| {
                    let dpm = &mut this.tasks_ui.detail_popovers;
                    dpm.project_create_sub_picker =
                        if dpm.project_create_sub_picker == Some(ProjectSubPicker::Color) {
                            None
                        } else {
                            Some(ProjectSubPicker::Color)
                        };
                    c.notify();
                }))
                .child(
                    div()
                        .size(px(20.))
                        .rounded(px(4.))
                        .bg(hsla_from_hex(cur_col)),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .child(Input::new(&dp.quick_project_input)),
        )
        .into_any_element()
}

fn render_project_create_subview(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let dp = &shell.tasks_ui.detail_popovers;
    let is_vi = shell.locale == LocaleMode::Vi;
    let cur_ico = dp.project_create_icon.as_str();
    let cur_col = dp.project_create_color.as_str();
    let sub = dp.project_create_sub_picker;

    let mut panel = div()
        .p(px(12.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(if is_vi {
                    "Tạo dự án"
                } else {
                    "Create Project"
                }),
        )
        .child(render_project_create_inputs_row(
            shell, cur_ico, cur_col, p, cx,
        ));

    match sub {
        Some(ProjectSubPicker::Icon) => {
            panel = panel.child(render_tauri_icon_picker_panel(
                "dp-pc",
                cur_ico,
                cur_col,
                p,
                |this, ico, c| {
                    this.tasks_ui.detail_popovers.project_create_icon = ico;
                    this.tasks_ui.detail_popovers.project_create_sub_picker = None;
                    c.notify();
                },
                cx,
            ));
        }
        Some(ProjectSubPicker::Color) => {
            panel = panel.child(render_tauri_color_picker_panel(
                "dp-pc",
                cur_col,
                shell.locale,
                p,
                |this, hex, c| {
                    this.tasks_ui.detail_popovers.project_create_color = hex;
                    this.tasks_ui.detail_popovers.project_create_sub_picker = None;
                    c.notify();
                },
                cx,
            ));
        }
        Some(ProjectSubPicker::StartDate | ProjectSubPicker::EndDate) | None => {}
    }

    panel
        .child(
            div()
                .pt(px(8.))
                .border_t_1()
                .border_color(p.border)
                .flex()
                .gap(px(8.))
                .child(
                    arke_standard_btn("dp-pc-cancel", false, p)
                        .flex_1()
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.detail_popovers.project_sub_view = PickerSubView::List;
                            this.tasks_ui.detail_popovers.project_create_sub_picker = None;
                            c.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(strings.common_cancel_btn),
                        ),
                )
                .child(
                    arke_primary_btn("dp-pc-create", p)
                        .flex_1()
                        .on_click(cx.listener(|this, _, w, c| {
                            this.commit_detail_create_project_inline(w, c);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.primary_fg)
                                .child(if is_vi { "Tạo" } else { "Create" }),
                        ),
                ),
        )
        .into_any_element()
}

fn render_project_inbox_row(
    tid_inbox: String,
    none_sel: bool,
    is_vi: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .id("dp-proj-inbox")
        .w_full()
        .h(px(32.))
        .px(px(8.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_between()
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .on_click(cx.listener(move |this, _, _, c| {
            this.assign_task_project(&tid_inbox, None, c);
            this.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(svg_icon("icons/inbox.svg", 16.0, p.body_fg()))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(if none_sel {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(p.foreground)
                        .child(if is_vi {
                            "Không có dự án"
                        } else {
                            "No Project"
                        }),
                ),
        )
        .child(if none_sel {
            svg_icon("icons/check.svg", 15.0, p.primary)
        } else {
            div().w(px(15.)).into_any_element()
        })
        .into_any_element()
}

fn render_project_picker_tail(
    raw_query: &str,
    has_exact: bool,
    shown: usize,
    is_vi: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !raw_query.is_empty() && !has_exact {
        let seed_name = raw_query.to_string();
        let create_lbl = if is_vi {
            format!("Tạo dự án \"{raw_query}\"")
        } else {
            format!("Create Project \"{raw_query}\"")
        };
        return Some(
            div()
                .id("dp-proj-create-trigger")
                .w_full()
                .h(px(32.))
                .px(px(8.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, w, c| {
                    this.tasks_ui.detail_popovers.project_sub_view = PickerSubView::Create;
                    this.tasks_ui
                        .detail_popovers
                        .quick_project_input
                        .update(c, |s, ic| s.set_value(seed_name.clone(), w, ic));
                    c.notify();
                }))
                .child(svg_icon("icons/plus.svg", 15.0, p.primary))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.primary)
                        .child(create_lbl),
                )
                .into_any_element(),
        );
    }
    if shown == 0 && !raw_query.is_empty() {
        return Some(
            div()
                .py(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(if is_vi {
                    "Không tìm thấy dự án."
                } else {
                    "No projects found."
                })
                .into_any_element(),
        );
    }
    None
}

fn render_project_picker_rows(
    shell: &NotoShell,
    task: &TaskRecord,
    raw_query: &str,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let query = raw_query.to_lowercase();

    let mut projects = active_projects(&shell.snapshot);
    projects.sort_by_key(|a| a.name.to_lowercase());
    let has_exact = !query.is_empty()
        && projects
            .iter()
            .any(|pr| pr.name.trim().eq_ignore_ascii_case(raw_query));

    let mut list = div()
        .id("dp-proj-list")
        .max_h(px(240.))
        .overflow_y_scroll()
        .p(px(6.))
        .flex()
        .flex_col()
        .gap(px(2.));

    if query.is_empty() {
        list = list.child(render_project_inbox_row(
            task.id.clone(),
            task.project_id.is_none(),
            is_vi,
            p,
            cx,
        ));
    }

    let mut shown = 0_usize;
    for (idx, proj) in projects.into_iter().enumerate() {
        if !query.is_empty() && !proj.name.to_lowercase().contains(&query) {
            continue;
        }
        shown += 1;
        let tid = task.id.clone();
        let pid = proj.id.clone();
        let active = task.project_id.as_deref() == Some(proj.id.as_str());
        let accent = hsla_from_hex(&project_color_hex(&proj));
        list = list.child(
            div()
                .id(SharedString::from(format!("dp-proj-item-{idx}")))
                .w_full()
                .h(px(32.))
                .px(px(8.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.assign_task_project(&tid, Some(pid.clone()), c);
                    this.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(svg_icon(
                            project_icon_path(proj.icon.as_deref()),
                            16.0,
                            accent,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .truncate()
                                .text_size(px(FS_SM))
                                .font_weight(if active {
                                    FontWeight::MEDIUM
                                } else {
                                    FontWeight::NORMAL
                                })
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

    if let Some(tail) = render_project_picker_tail(raw_query, has_exact, shown, is_vi, p, cx) {
        list = list.child(tail);
    }
    list.into_any_element()
}

/// Exact Tauri `TaskProjectPopover` (`256px` flush `p-0`, search header, `max-h-60`, alphabetical
/// iconized project rows, contextual `Create Project "{query}"` -> inline `'create'` form).
fn render_project_picker_popover(
    shell: &NotoShell,
    task: &TaskRecord,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let dp = &shell.tasks_ui.detail_popovers;
    if dp.project_sub_view == PickerSubView::Create {
        return render_project_create_subview(shell, strings, p, cx);
    }
    let raw_query = dp.project_search_query.trim();
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(10.))
                .py(px(6.))
                .border_b_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(8.))
                .child(svg_icon("icons/search.svg", 15.0, p.muted_fg))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(Input::new(&dp.project_search_input).appearance(false)),
                ),
        )
        .child(render_project_picker_rows(shell, task, raw_query, p, cx))
        .into_any_element()
}

/// Exact Tauri `TaskPriorityPopover` (`192px`, `p-1` 4px, 5 distinct colored flags, instant click).
fn render_priority_popover(
    task: &TaskRecord,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tid = task.id.clone();
    let cur = task.priority.unwrap_or(Priority::None);
    let opts = [
        (Priority::None, wstrings.priority_none),
        (Priority::Low, wstrings.priority_low),
        (Priority::Medium, wstrings.priority_medium),
        (Priority::High, wstrings.priority_high),
        (Priority::Urgent, wstrings.priority_urgent),
    ];
    let mut list = tauri_dropdown_shell("dp-priority-popover", 192.0, p).gap(px(4.));
    for (idx, (prio, lbl)) in opts.into_iter().enumerate() {
        let t_clone = tid.clone();
        let active = cur == prio;
        let accent = priority_color(prio, p);
        list = list.child(
            div()
                .id(SharedString::from(format!("dp-p-{idx}")))
                .w_full()
                .h(px(30.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(if active {
                    p.wash_strong()
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.set_task_priority(&t_clone, prio, c);
                    this.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
                }))
                .child(svg_icon("icons/flag.svg", 16.0, accent))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.heading_fg())
                        .child(lbl),
                ),
        );
    }
    list.into_any_element()
}

fn render_tags_create_subview(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let dp = &shell.tasks_ui.detail_popovers;
    let is_vi = shell.locale == LocaleMode::Vi;
    let cur_col = dp.tag_create_color.as_str();

    let mut panel = div()
        .p(px(12.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(if is_vi {
                    "Tạo thẻ mới"
                } else {
                    "Create Tag"
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .id("dp-tc-col-btn")
                        .size(px(34.))
                        .flex_none()
                        .rounded(px(6.))
                        .bg(p.muted)
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.wash_strong()))
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.detail_popovers.tag_create_color_open =
                                !this.tasks_ui.detail_popovers.tag_create_color_open;
                            c.notify();
                        }))
                        .child(
                            div()
                                .size(px(20.))
                                .rounded(px(4.))
                                .bg(hsla_from_hex(cur_col)),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(Input::new(&shell.tasks_ui.detail_tag_input)),
                ),
        );

    if dp.tag_create_color_open {
        panel = panel.child(render_tauri_color_picker_panel(
            "dp-tc",
            cur_col,
            shell.locale,
            p,
            |this, hex, c| {
                this.tasks_ui.detail_popovers.tag_create_color = hex;
                this.tasks_ui.detail_popovers.tag_create_color_open = false;
                c.notify();
            },
            cx,
        ));
    }

    panel
        .child(
            div()
                .pt(px(8.))
                .border_t_1()
                .border_color(p.border)
                .flex()
                .gap(px(8.))
                .child(
                    arke_standard_btn("dp-tc-cancel", false, p)
                        .flex_1()
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.detail_popovers.tags_sub_view = PickerSubView::List;
                            this.tasks_ui.detail_popovers.tag_create_color_open = false;
                            c.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(strings.common_cancel_btn),
                        ),
                )
                .child(
                    arke_primary_btn("dp-tc-create", p)
                        .flex_1()
                        .on_click(cx.listener(|this, _, w, c| {
                            this.commit_detail_create_tag_inline(w, c);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.primary_fg)
                                .child(if is_vi { "Tạo" } else { "Create" }),
                        ),
                ),
        )
        .into_any_element()
}

fn render_tags_picker_tail(
    raw_q: &str,
    exact_exists: bool,
    shown: usize,
    is_vi: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !raw_q.is_empty() && !exact_exists {
        let lbl = if is_vi {
            format!("Tạo thẻ \"{raw_q}\"")
        } else {
            format!("Create tag \"{raw_q}\"")
        };
        return Some(
            div()
                .id("dp-tag-create-trigger")
                .w_full()
                .h(px(30.))
                .px(px(8.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.detail_popovers.tags_sub_view = PickerSubView::Create;
                    c.notify();
                }))
                .child(svg_icon("icons/plus.svg", 15.0, p.primary))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.primary)
                        .child(lbl),
                )
                .into_any_element(),
        );
    }
    if shown == 0 {
        return Some(
            div()
                .py(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(if is_vi {
                    "Không tìm thấy thẻ nào."
                } else {
                    "No tags found."
                })
                .into_any_element(),
        );
    }
    None
}

fn render_tags_picker_rows(
    shell: &NotoShell,
    raw_q: &str,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let dp = &shell.tasks_ui.detail_popovers;
    let is_vi = shell.locale == LocaleMode::Vi;
    let cur_query = raw_q.to_lowercase();

    let mut all_tags: Vec<_> = shell.snapshot.tags.iter().collect();
    all_tags.sort_by_key(|a| a.name.to_lowercase());
    let exact_exists = !cur_query.is_empty()
        && all_tags.iter().any(|t| {
            t.name
                .trim()
                .trim_start_matches('#')
                .eq_ignore_ascii_case(raw_q)
        });

    let mut list = div()
        .id("dp-tags-pop-list")
        .max_h(px(240.))
        .overflow_y_scroll()
        .p(px(4.))
        .flex()
        .flex_col()
        .gap(px(2.));

    let mut shown = 0_usize;
    for (idx, tag) in all_tags.into_iter().enumerate() {
        let clean = tag.name.trim().trim_start_matches('#');
        if clean.is_empty() || (!cur_query.is_empty() && !clean.to_lowercase().contains(&cur_query))
        {
            continue;
        }
        shown += 1;
        let is_on = dp.draft_tags.iter().any(|t| t.eq_ignore_ascii_case(clean));
        let tag_str = clean.to_string();
        let accent = find_tag_color_hex(&shell.snapshot, clean)
            .map_or_else(|| deterministic_tag_color(clean), hsla_from_hex);
        list = list.child(
            div()
                .id(SharedString::from(format!("dp-tag-row-{idx}")))
                .w_full()
                .h(px(30.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(if is_on {
                    p.wash()
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash_strong()))
                .on_click(cx.listener(move |this, _, _, c| {
                    let list_mut = &mut this.tasks_ui.detail_popovers.draft_tags;
                    if let Some(pos) = list_mut
                        .iter()
                        .position(|t| t.eq_ignore_ascii_case(&tag_str))
                    {
                        list_mut.remove(pos);
                    } else {
                        list_mut.push(tag_str.clone());
                    }
                    c.notify();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(div().size(px(12.)).rounded(px(3.)).bg(accent))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(if is_on {
                                    FontWeight::MEDIUM
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(p.foreground)
                                .child(clean.to_string()),
                        ),
                )
                .child(if is_on {
                    svg_icon("icons/check.svg", 15.0, p.primary)
                } else {
                    div().w(px(15.)).into_any_element()
                }),
        );
    }

    if let Some(tail) = render_tags_picker_tail(raw_q, exact_exists, shown, is_vi, p, cx) {
        list = list.child(tail);
    }
    list.into_any_element()
}

/// Exact Tauri `TaskTagsPopover` (`256px` flush `p-0`, search header, `max-h-60`, `12x12` color
/// squares, alphabetical sort, contextual `Create tag "{query}"`, muted `Cancel / Save Tags` footer).
fn render_tags_popover(
    shell: &NotoShell,
    task: &TaskRecord,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let dp = &shell.tasks_ui.detail_popovers;
    if dp.tags_sub_view == PickerSubView::Create {
        return render_tags_create_subview(shell, strings, p, cx);
    }

    let is_vi = shell.locale == LocaleMode::Vi;
    let raw_q = shell
        .tasks_ui
        .detail_tag_input
        .read(cx)
        .value()
        .trim()
        .trim_start_matches('#')
        .to_string();
    let tid = task.id.clone();

    div()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(10.))
                .py(px(6.))
                .border_b_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(8.))
                .child(svg_icon("icons/search.svg", 15.0, p.muted_fg))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(Input::new(&shell.tasks_ui.detail_tag_input).appearance(false)),
                ),
        )
        .child(render_tags_picker_rows(shell, &raw_q, p, cx))
        .child(
            div()
                .p(px(8.))
                .border_t_1()
                .border_color(p.border)
                .bg(p.muted)
                .flex()
                .gap(px(8.))
                .child(
                    arke_standard_btn("dp-tags-cancel", false, p)
                        .flex_1()
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
                            c.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(strings.common_cancel_btn),
                        ),
                )
                .child(
                    arke_primary_btn("dp-tags-save", p)
                        .flex_1()
                        .on_click(cx.listener(move |this, _, _, c| {
                            let next_tags = this.tasks_ui.detail_popovers.draft_tags.clone();
                            this.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
                            this.set_task_tags(&tid, next_tags, c);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.primary_fg)
                                .child(if is_vi { "Lưu thẻ" } else { "Save Tags" }),
                        ),
                ),
        )
        .into_any_element()
}

/// Exact Tauri `TaskDetailFooter` `⋯` dropdown (`224px`, `p-1` 4px, `Tags >`, `Duplicate`,
/// `Won't Do / Restore`, full-bleed divider, `Delete Task`).
fn render_more_menu_popover(
    task: &TaskRecord,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tid_wont = task.id.clone();
    let is_wont_do = task.is_cancelled();
    tauri_dropdown_shell("dp-more-popover", 224.0, p)
        .child(
            arke_quiet_btn("dp-more-tags", false, p)
                .w_full()
                .h(px(30.))
                .px(px(6.))
                .justify_between()
                .on_click(cx.listener(|this, _, w, c| {
                    this.open_detail_popover(DetailPopoverKind::Tags, w, c);
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(svg_icon("icons/tag.svg", 16.0, p.body_fg()))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(strings.task_nav_tags),
                        ),
                )
                .child(svg_icon("icons/chevron-right.svg", 14.0, p.muted_fg)),
        )
        .child(
            arke_quiet_btn("dp-more-dup", false, p)
                .w_full()
                .h(px(30.))
                .px(px(6.))
                .justify_start()
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
                    this.duplicate_selected_task(c);
                }))
                .child(svg_icon("icons/copy.svg", 16.0, p.body_fg()))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(strings.detail_duplicate_btn),
                ),
        )
        .child(
            arke_quiet_btn("dp-more-wont", false, p)
                .w_full()
                .h(px(30.))
                .px(px(6.))
                .justify_start()
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
                    this.toggle_task_cancelled(&tid_wont, c);
                }))
                .child(svg_icon("icons/circle-x.svg", 16.0, p.body_fg()))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(if is_wont_do {
                            strings.detail_restore_btn
                        } else {
                            strings.detail_wont_do_btn
                        }),
                ),
        )
        .child(tauri_menu_divider(p))
        .child(
            arke_quiet_btn("dp-more-del", false, p)
                .w_full()
                .h(px(30.))
                .px(px(6.))
                .justify_start()
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
                    this.request_delete_selected_task(c);
                }))
                .child(svg_icon("icons/trash.svg", 16.0, p.destructive))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.destructive)
                        .child(strings.detail_delete_btn),
                ),
        )
        .into_any_element()
}

/// Single-surface floating detail popovers (exact Tauri widths & trigger-aligned anchors,
/// ZERO nested `secondary_bg` double-boxes).
pub(crate) fn render_active_detail_popover(
    shell: &NotoShell,
    task: &TaskRecord,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let kind = shell.tasks_ui.detail_popovers.kind;
    let positioned = match kind {
        DetailPopoverKind::None | DetailPopoverKind::RepeatEditScope => return None,
        DetailPopoverKind::Date => tauri_popover_shell("dp-float-date", 340.0, p)
            .absolute()
            .top(px(50.))
            .left(px(12.))
            .max_h(px(520.))
            .overflow_y_scroll()
            .child(render_date_time_popover(shell, strings, p, cx))
            .into_any_element(),
        DetailPopoverKind::Duration => tauri_popover_shell("dp-float-dur", 320.0, p)
            .absolute()
            .top(px(50.))
            .right(px(12.))
            .child(render_duration_popover(shell, strings, p, cx))
            .into_any_element(),
        DetailPopoverKind::Reminder => tauri_popover_shell("dp-float-rem", 288.0, p)
            .absolute()
            .top(px(50.))
            .right(px(12.))
            .child(render_reminder_popover(shell, task, strings, p, cx))
            .into_any_element(),
        DetailPopoverKind::Priority => div()
            .absolute()
            .top(px(50.))
            .right(px(12.))
            .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
            .child(render_priority_popover(task, wstrings, p, cx))
            .into_any_element(),
        DetailPopoverKind::Project => tauri_popover_shell("dp-float-project", 256.0, p)
            .absolute()
            .bottom(px(54.))
            .left(px(12.))
            .overflow_hidden()
            .child(render_project_picker_popover(shell, task, strings, p, cx))
            .into_any_element(),
        DetailPopoverKind::Repeat => tauri_popover_shell("dp-float-repeat", 340.0, p)
            .absolute()
            .bottom(px(54.))
            .right(px(12.))
            .max_h(px(500.))
            .overflow_y_scroll()
            .child(render_repeat_popover(shell, task, p, cx))
            .into_any_element(),
        DetailPopoverKind::Tags => tauri_popover_shell("dp-float-tags", 256.0, p)
            .absolute()
            .bottom(px(54.))
            .right(px(12.))
            .overflow_hidden()
            .child(render_tags_popover(shell, task, strings, p, cx))
            .into_any_element(),
        DetailPopoverKind::MoreMenu => div()
            .absolute()
            .bottom(px(54.))
            .right(px(12.))
            .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
            .child(render_more_menu_popover(task, strings, p, cx))
            .into_any_element(),
    };

    Some(
        div()
            .id("dp-popover-backdrop")
            .absolute()
            .inset_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, c| {
                    this.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
                    c.notify();
                }),
            )
            .child(positioned)
            .into_any_element(),
    )
}
