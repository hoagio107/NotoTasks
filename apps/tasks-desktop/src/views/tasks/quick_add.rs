use crate::shell::NotoShell;
use crate::shell::sidebar::{NavSection, svg_icon};
use crate::shell::tasks_state::{
    DatePopoverSubView, DurationUnit, QuickAddSubPopover, QuickAddSubtaskDraft,
};
use crate::shell::ui_kit::{
    arke_icon_btn, arke_primary_btn, arke_segment_item, arke_segmented_track, arke_standard_btn,
    tauri_checkbox_visual, tauri_dropdown_shell, tauri_menu_divider, tauri_popover_shell,
    with_tooltip,
};
use crate::theme::px;
use crate::theme::{FS_LG, FS_SM, FS_XS, NotoPalette, hsla_from_hex, priority_color};
use crate::views::tasks::board::project_icon_path;
use crate::views::tasks::calendar_picker::{
    TauriCalendarSpec, TimePickerCallbacks, month_short_label, render_tauri_calendar_inline,
    render_tauri_date_shortcuts_row, render_tauri_time_subview,
};
use crate::views::tasks::detail_popovers::format_duration_badge;
use crate::views::tasks::repeat_popover::{
    base_repeat_config, ordinal_suffix_en, preset_matches_daily, preset_matches_monthly,
    preset_matches_weekdays, preset_matches_weekly, preset_matches_yearly, weekday_long_name,
};
use crate::views::tasks::task_row::deterministic_tag_color;
use chrono::{Datelike as _, Days, Local};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, BoxShadow, Context, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, div, point,
};
use gpui_component::input::{Input, Textarea};
use gpui_component::switch::Switch;
use notoplus_domain::filters::{active_projects, find_tag_color_hex, project_color_hex};
use notoplus_domain::i18n::{DesktopStrings, WidgetStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::{LocaleMode, Priority, RepeatUnit, RepeatYearEachRow};
use notoplus_domain::nlp_parser::{KnownProjectRef, parse_natural_task_command};
use notoplus_domain::recurrence::{
    local_hh_mm, local_ms_to_naive_date, naive_date_to_local_midnight_ms,
};
use std::rc::Rc;

fn toggle_sub(this: &mut NotoShell, target: QuickAddSubPopover, cx: &mut Context<NotoShell>) {
    let qr = &mut this.tasks_ui.quick_add_rich;
    if qr.active_sub_popover == Some(target) {
        qr.active_sub_popover = None;
    } else {
        if target == QuickAddSubPopover::Schedule {
            qr.date_sub_view = DatePopoverSubView::Date;
            qr.cal_anchor_month = qr.date_val.unwrap_or(this.tasks_ui.selected_date);
        } else if target == QuickAddSubPopover::Time {
            qr.time_selecting_minutes = false;
        }
        qr.active_sub_popover = Some(target);
    }
    cx.notify();
}

struct PropButtonSpec {
    id: &'static str,
    icon: &'static str,
    active_label: Option<String>,
    tooltip: SharedString,
    is_open: bool,
    clear_id: Option<&'static str>,
}

type ClearClickFn =
    Box<dyn Fn(&mut NotoShell, &gpui::ClickEvent, &mut gpui::Window, &mut Context<NotoShell>)>;

/// Exact Tauri `TaskAddPropertiesBar` button: `36×36` borderless `bg(muted)` when unset;
/// `h(36)` filled primary `icon + label` when set, with optional hover-revealed inline clear `×`.
fn prop_button(
    spec: PropButtonSpec,
    p: NotoPalette,
    on_click: impl Fn(&mut NotoShell, &gpui::ClickEvent, &mut gpui::Window, &mut Context<NotoShell>)
    + 'static,
    on_clear: Option<ClearClickFn>,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    if let Some(lbl) = spec.active_label {
        let mut pill = div()
            .id(spec.id)
            .group(SharedString::from(format!("grp-{}", spec.id)))
            .h(px(36.))
            .px(px(12.))
            .rounded(px(8.))
            .bg(p.primary)
            .flex()
            .items_center()
            .gap(px(6.))
            .cursor_pointer()
            .hover(move |s| s.bg(p.primary_hover()))
            .active(move |s| s.bg(p.primary_pressed()))
            .on_click(cx.listener(on_click))
            .child(svg_icon(spec.icon, 16.0, p.primary_fg))
            .child(
                div()
                    .text_size(px(FS_SM))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.primary_fg)
                    .child(lbl),
            );
        if let (Some(cid), Some(clear_cb)) = (spec.clear_id, on_clear) {
            let grp = SharedString::from(format!("grp-{}", spec.id));
            pill = pill.child(
                div()
                    .id(cid)
                    .size(px(18.))
                    .rounded(px(999.))
                    .bg(p.primary_fg.opacity(0.18))
                    .opacity(0.0)
                    .group_hover(grp, |s| s.opacity(1.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
                    .on_click(cx.listener(move |this, ev, w, c| {
                        c.stop_propagation();
                        clear_cb(this, ev, w, c);
                    }))
                    .child(svg_icon("icons/x.svg", 11.0, p.primary_fg)),
            );
        }
        return pill.into_any_element();
    }

    let is_open = spec.is_open;
    let btn = div()
        .id(spec.id)
        .size(px(36.))
        .rounded(px(8.))
        .bg(if is_open { p.primary_soft() } else { p.muted })
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash_strong()))
        .active(move |s| s.bg(p.wash_strong()))
        .on_click(cx.listener(on_click))
        .child(svg_icon(
            spec.icon,
            18.0,
            if is_open { p.primary } else { p.body_fg() },
        ));
    with_tooltip(btn, spec.tooltip).into_any_element()
}

fn render_quick_add_token_hints(
    shell: &NotoShell,
    q_text: &str,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let last_token = q_text.split_whitespace().last().unwrap_or("");
    if let Some(th) = last_token.strip_prefix('#').map(str::to_lowercase) {
        let mut sug = div().flex().flex_wrap().gap(px(4.));
        for (idx, tag) in shell
            .snapshot
            .tags
            .iter()
            .filter(|t| th.is_empty() || t.name.to_lowercase().contains(&th))
            .take(5)
            .enumerate()
        {
            let name = tag.name.clone();
            let display_name = name.clone();
            let base = q_text
                .rsplit_once('#')
                .map_or("", |(prefix, _)| prefix)
                .to_string();
            sug = sug.child(
                arke_standard_btn(SharedString::from(format!("qa-tag-hint-{idx}")), false, p)
                    .on_click(cx.listener(move |this, _, w, c| {
                        let next = format!("{base}#{name} ");
                        this.tasks_ui
                            .quick_add_input
                            .update(c, |s, ic| s.set_value(next, w, ic));
                        c.notify();
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.foreground)
                            .child(format!("#{display_name}")),
                    ),
            );
        }
        return Some(sug.into_any_element());
    }
    if let Some(ph) = last_token.strip_prefix('@').map(str::to_lowercase) {
        let mut sug = div().flex().flex_wrap().gap(px(4.));
        for (idx, proj) in shell
            .snapshot
            .projects
            .iter()
            .filter(|pr| pr.status.as_deref() != Some("archived"))
            .filter(|pr| ph.is_empty() || pr.name.to_lowercase().contains(&ph))
            .take(5)
            .enumerate()
        {
            let pid = proj.id.clone();
            let pname = proj.name.clone();
            let base = q_text
                .rsplit_once('@')
                .map_or("", |(prefix, _)| prefix)
                .trim_end()
                .to_string();
            sug = sug.child(
                arke_standard_btn(SharedString::from(format!("qa-proj-hint-{idx}")), false, p)
                    .on_click(cx.listener(move |this, _, w, c| {
                        this.tasks_ui.quick_add_rich.project_id = Some(pid.clone());
                        this.tasks_ui
                            .quick_add_input
                            .update(c, |s, ic| s.set_value(base.clone(), w, ic));
                        c.notify();
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.foreground)
                            .child(format!("@{pname}")),
                    ),
            );
        }
        return Some(sug.into_any_element());
    }
    None
}

fn render_nlp_preview_chips(
    shell: &NotoShell,
    q_text: &str,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
) -> Option<AnyElement> {
    if !shell.prefs.nlp_quick_add_enabled || q_text.trim().is_empty() {
        return None;
    }
    let known: Vec<KnownProjectRef> = shell
        .snapshot
        .projects
        .iter()
        .filter(|pr| pr.status.as_deref() != Some("archived"))
        .map(|pr| KnownProjectRef {
            id: pr.id.clone(),
            name: pr.name.clone(),
        })
        .collect();
    let parsed = parse_natural_task_command(q_text, Local::now().timestamp_millis(), &known);
    let mut chips: Vec<AnyElement> = Vec::new();
    let chip_pill = |label: String, accent: gpui::Hsla| {
        div()
            .px(px(7.))
            .py(px(2.))
            .rounded(px(999.))
            .bg(accent.opacity(if p.is_dark { 0.22 } else { 0.12 }))
            .border_1()
            .border_color(accent.opacity(0.38))
            .text_size(px(FS_XS))
            .font_weight(FontWeight::MEDIUM)
            .text_color(accent)
            .child(label)
            .into_any_element()
    };

    if let Some(ms) = parsed.scheduled_date {
        let d = local_ms_to_naive_date(ms);
        let label = if parsed.has_time {
            let (h, m) = local_hh_mm(ms);
            format!("{:02}/{:02} {h:02}:{m:02}", d.day(), d.month())
        } else {
            format!("{:02}/{:02}", d.day(), d.month())
        };
        chips.push(chip_pill(label, p.info()));
    }
    if parsed.priority != Priority::None {
        let pl = match parsed.priority {
            Priority::None => wstrings.priority_none,
            Priority::Low => wstrings.priority_low,
            Priority::Medium => wstrings.priority_medium,
            Priority::High => wstrings.priority_high,
            Priority::Urgent => wstrings.priority_urgent,
        };
        chips.push(chip_pill(
            pl.to_string(),
            priority_color(parsed.priority, p),
        ));
    }
    if let Some(ref pname) = parsed.project_name {
        let lbl = if parsed.is_new_project {
            format!("{} {pname}", strings.nlp_new_project_prefix)
        } else {
            format!("@{pname}")
        };
        chips.push(chip_pill(lbl, p.primary));
    }
    if parsed.repeat_config.is_some() {
        chips.push(chip_pill(
            wstrings.detail_repeat_label.to_string(),
            p.info(),
        ));
    }
    if !parsed.reminders.is_empty() {
        chips.push(chip_pill(
            format!(
                "{} ({})",
                strings.detail_reminders_label,
                parsed.reminders.len()
            ),
            p.warning(),
        ));
    }
    for tag in &parsed.tags {
        chips.push(chip_pill(format!("#{tag}"), p.muted_fg));
    }
    if chips.is_empty() {
        return None;
    }
    Some(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(5.))
            .children(chips)
            .into_any_element(),
    )
}

fn format_quick_add_date_label(shell: &NotoShell, strings: &DesktopStrings) -> Option<String> {
    let qr = &shell.tasks_ui.quick_add_rich;
    let start = qr.date_val?;
    let today = Local::now().date_naive();
    let tomorrow = today + Days::new(1);
    let base = if start == today {
        strings.task_today_btn.to_string()
    } else if start == tomorrow {
        strings.task_tomorrow_btn.to_string()
    } else {
        shell.prefs.date_format.format_short_day_month(start)
    };
    if qr.multi_day
        && let Some(end) = qr.due_date_val
        && end > start
    {
        return Some(format!(
            "{base} - {}",
            shell.prefs.date_format.format_short_day_month(end)
        ));
    }
    Some(base)
}

fn render_qa_repeat_toggle_btn(
    has_repeat: bool,
    is_open: bool,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    with_tooltip(
        div()
            .id("rqa-btn-rep")
            .size(px(36.))
            .rounded(px(8.))
            .bg(if has_repeat {
                p.primary
            } else if is_open {
                p.primary_soft()
            } else {
                p.muted
            })
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(move |s| {
                if has_repeat {
                    s.bg(p.primary_hover())
                } else {
                    s.bg(p.wash_strong())
                }
            })
            .on_click(cx.listener(|this, _, _, c| toggle_sub(this, QuickAddSubPopover::Repeat, c)))
            .child(svg_icon(
                "icons/repeat.svg",
                18.0,
                if has_repeat {
                    p.primary_fg
                } else if is_open {
                    p.primary
                } else {
                    p.body_fg()
                },
            )),
        wstrings.detail_repeat_label,
    )
    .into_any_element()
}

fn render_properties_bar_tail(
    shell: &NotoShell,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let qr = &shell.tasks_ui.quick_add_rich;
    let sub_open = qr.active_sub_popover;
    let rem_active =
        (!qr.reminder_offsets.is_empty()).then(|| qr.reminder_offsets.len().to_string());
    let tags_active = (!qr.tags.is_empty()).then(|| qr.tags.len().to_string());
    let subs_active = (!qr.subtask_items.is_empty()).then(|| qr.subtask_items.len().to_string());
    let has_repeat = qr.repeat_config.is_some();
    let nlp_on = shell.prefs.nlp_quick_add_enabled;

    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .child(prop_button(
            PropButtonSpec {
                id: "rqa-btn-rem",
                icon: if qr.reminder_is_alarm {
                    "icons/alarm.svg"
                } else {
                    "icons/bell.svg"
                },
                active_label: rem_active,
                tooltip: if qr.reminder_is_alarm {
                    strings.detail_reminder_alarm.into()
                } else {
                    strings.detail_reminders_label.into()
                },
                is_open: sub_open == Some(QuickAddSubPopover::Reminder),
                clear_id: None,
            },
            p,
            |this, _, _, c| toggle_sub(this, QuickAddSubPopover::Reminder, c),
            None,
            cx,
        ))
        .child(prop_button(
            PropButtonSpec {
                id: "rqa-btn-tags",
                icon: "icons/tag.svg",
                active_label: tags_active,
                tooltip: strings.task_nav_tags.into(),
                is_open: sub_open == Some(QuickAddSubPopover::Tags),
                clear_id: None,
            },
            p,
            |this, _, _, c| toggle_sub(this, QuickAddSubPopover::Tags, c),
            None,
            cx,
        ))
        .child(render_qa_repeat_toggle_btn(
            has_repeat,
            sub_open == Some(QuickAddSubPopover::Repeat),
            wstrings,
            p,
            cx,
        ))
        .child(prop_button(
            PropButtonSpec {
                id: "rqa-btn-subs",
                icon: "icons/list.svg",
                active_label: subs_active,
                tooltip: strings.detail_subtasks_label.into(),
                is_open: qr.show_subtasks_area,
                clear_id: None,
            },
            p,
            |this, _, _, c| {
                this.tasks_ui.quick_add_rich.show_subtasks_area =
                    !this.tasks_ui.quick_add_rich.show_subtasks_area;
                c.notify();
            },
            None,
            cx,
        ))
        .child(with_tooltip(
            div()
                .id("rqa-btn-nlp")
                .size(px(36.))
                .rounded(px(8.))
                .bg(if nlp_on { p.primary_soft() } else { p.muted })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash_strong()))
                .on_click(cx.listener(|this, _, _, c| {
                    this.prefs.nlp_quick_add_enabled = !this.prefs.nlp_quick_add_enabled;
                    this.persist_prefs_async(c);
                    c.notify();
                }))
                .child(svg_icon(
                    "icons/zap.svg",
                    17.0,
                    if nlp_on { p.primary } else { p.muted_fg },
                )),
            strings.nlp_toggle_label,
        ))
        .into_any_element()
}

fn render_properties_bar(
    shell: &NotoShell,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let qr = &shell.tasks_ui.quick_add_rich;
    let sub_open = qr.active_sub_popover;
    let is_vi = shell.locale == LocaleMode::Vi;
    let sched_active = format_quick_add_date_label(shell, strings);
    let time_active = qr.time_hhmm.map(|(h, m)| format!("{h:02}:{m:02}"));
    let dur_active = qr.duration_mins.map(|m| format_duration_badge(m, strings));
    let prio_active = match shell.tasks_ui.quick_add_priority {
        Priority::None => None,
        Priority::Low => Some(wstrings.priority_low.to_string()),
        Priority::Medium => Some(wstrings.priority_medium.to_string()),
        Priority::High => Some(wstrings.priority_high.to_string()),
        Priority::Urgent => Some(wstrings.priority_urgent.to_string()),
    };

    let mut bar = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .child(prop_button(
            PropButtonSpec {
                id: "rqa-btn-date",
                icon: "icons/calendar.svg",
                active_label: sched_active.clone(),
                tooltip: wstrings.detail_date_label.into(),
                is_open: sub_open == Some(QuickAddSubPopover::Schedule),
                clear_id: Some("rqa-clear-date"),
            },
            p,
            |this, _, _, c| toggle_sub(this, QuickAddSubPopover::Schedule, c),
            Some(Box::new(|this, _, _, c| {
                this.tasks_ui.quick_add_rich.date_val = None;
                this.tasks_ui.quick_add_rich.due_date_val = None;
                this.tasks_ui.quick_add_rich.multi_day = false;
                this.tasks_ui.quick_add_rich.time_hhmm = None;
                c.notify();
            })),
            cx,
        ));

    if sched_active.is_some() {
        bar = bar.child(prop_button(
            PropButtonSpec {
                id: "rqa-btn-time",
                icon: "icons/clock.svg",
                active_label: time_active,
                tooltip: if is_vi { "Giờ" } else { "Time" }.into(),
                is_open: sub_open == Some(QuickAddSubPopover::Time),
                clear_id: Some("rqa-clear-time"),
            },
            p,
            |this, _, _, c| toggle_sub(this, QuickAddSubPopover::Time, c),
            Some(Box::new(|this, _, _, c| {
                this.tasks_ui.quick_add_rich.time_hhmm = None;
                c.notify();
            })),
            cx,
        ));
    }

    bar.child(prop_button(
        PropButtonSpec {
            id: "rqa-btn-dur",
            icon: "icons/hourglass.svg",
            active_label: dur_active,
            tooltip: strings.detail_duration_label.into(),
            is_open: sub_open == Some(QuickAddSubPopover::Duration),
            clear_id: None,
        },
        p,
        |this, _, _, c| toggle_sub(this, QuickAddSubPopover::Duration, c),
        None,
        cx,
    ))
    .child(prop_button(
        PropButtonSpec {
            id: "rqa-btn-prio",
            icon: "icons/flag.svg",
            active_label: prio_active,
            tooltip: wstrings.detail_priority_label.into(),
            is_open: sub_open == Some(QuickAddSubPopover::Priority),
            clear_id: None,
        },
        p,
        |this, _, _, c| toggle_sub(this, QuickAddSubPopover::Priority, c),
        None,
        cx,
    ))
    .child(render_properties_bar_tail(shell, strings, wstrings, p, cx))
    .into_any_element()
}

fn render_qa_schedule_popover(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let qr = &shell.tasks_ui.quick_add_rich;
    let is_vi = shell.locale == LocaleMode::Vi;
    let show_lunar = shell.prefs.task_view_prefs.show_lunar_calendar;

    let shortcuts = render_tauri_date_shortcuts_row(
        "qa-cal",
        shell.locale,
        p,
        |this, target, c| {
            let q = &mut this.tasks_ui.quick_add_rich;
            q.date_val = Some(target);
            q.due_date_val = q.multi_day.then_some(target);
            q.cal_anchor_month = target;
            q.date_sub_view = DatePopoverSubView::Date;
            c.notify();
        },
        cx,
    );

    let spec = TauriCalendarSpec {
        id_prefix: "qa-cal",
        anchor_month: qr.cal_anchor_month,
        selected_start: qr.date_val,
        selected_end: qr.multi_day.then_some(qr.due_date_val).flatten(),
        sub_view: qr.date_sub_view,
        show_lunar,
        locale: shell.locale,
    };

    let calendar = render_tauri_calendar_inline(
        &spec,
        p,
        |this, date, c| {
            let q = &mut this.tasks_ui.quick_add_rich;
            if q.multi_day {
                match (q.date_val, q.due_date_val) {
                    (Some(s), Some(e)) if e > s => {
                        q.date_val = Some(date);
                        q.due_date_val = Some(date);
                    }
                    (Some(s), _) => {
                        if date >= s {
                            q.due_date_val = Some(date);
                        } else {
                            q.date_val = Some(date);
                            q.due_date_val = Some(s);
                        }
                    }
                    (None, _) => {
                        q.date_val = Some(date);
                        q.due_date_val = Some(date);
                    }
                }
            } else {
                q.date_val = Some(date);
                q.due_date_val = None;
            }
            c.notify();
        },
        |this, next_anchor, next_view, c| {
            this.tasks_ui.quick_add_rich.cal_anchor_month = next_anchor;
            this.tasks_ui.quick_add_rich.date_sub_view = next_view;
            c.notify();
        },
        cx,
    );

    let multiday = div()
        .id("qa-cal-multiday")
        .pt(px(6.))
        .flex()
        .items_center()
        .gap(px(8.))
        .cursor_pointer()
        .on_click(cx.listener(|this, _, _, c| {
            let q = &mut this.tasks_ui.quick_add_rich;
            q.multi_day = !q.multi_day;
            if q.multi_day && q.due_date_val.is_none() {
                q.due_date_val = q.date_val;
            } else if !q.multi_day {
                q.due_date_val = None;
            }
            c.notify();
        }))
        .child(tauri_checkbox_visual(qr.multi_day, p))
        .child(
            div()
                .text_size(px(FS_SM))
                .text_color(p.foreground)
                .child(strings.detail_date_multiday),
        );

    let footer = render_qa_schedule_footer(is_vi, p, cx);

    tauri_popover_shell("qa-sub-schedule", 340.0, p)
        .p(px(14.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(shortcuts)
        .child(calendar)
        .child(multiday)
        .child(footer)
        .into_any_element()
}

fn render_qa_schedule_footer(
    is_vi: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .mt(px(10.))
        .pt(px(10.))
        .border_t_1()
        .border_color(p.border)
        .flex()
        .gap(px(8.))
        .child(
            arke_standard_btn("qa-cal-clear", false, p)
                .flex_1()
                .on_click(cx.listener(|this, _, _, c| {
                    let q = &mut this.tasks_ui.quick_add_rich;
                    q.date_val = None;
                    q.due_date_val = None;
                    q.multi_day = false;
                    q.time_hhmm = None;
                    q.active_sub_popover = None;
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(if is_vi { "Xoá" } else { "Clear" }),
                ),
        )
        .child(
            arke_primary_btn("qa-cal-done", p)
                .flex_1()
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.quick_add_rich.active_sub_popover = None;
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.primary_fg)
                        .child(if is_vi { "Xong" } else { "Done" }),
                ),
        )
        .into_any_element()
}

fn render_qa_time_popover(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let qr = &shell.tasks_ui.quick_add_rich;
    let body = render_tauri_time_subview(
        "qa-tm",
        qr.time_hhmm,
        qr.time_selecting_minutes,
        shell.locale,
        p,
        TimePickerCallbacks {
            back: Box::new(|this, c| {
                this.tasks_ui.quick_add_rich.active_sub_popover = None;
                c.notify();
            }),
            set_mode: Rc::new(Box::new(|this, min_mode, c| {
                this.tasks_ui.quick_add_rich.time_selecting_minutes = min_mode;
                c.notify();
            })),
            set_time: Rc::new(Box::new(|this, hhmm, next_min_mode, c| {
                this.tasks_ui.quick_add_rich.time_hhmm = Some(hhmm);
                this.tasks_ui.quick_add_rich.time_selecting_minutes = next_min_mode;
                c.notify();
            })),
            clear: Box::new(|this, c| {
                this.tasks_ui.quick_add_rich.time_hhmm = None;
                this.tasks_ui.quick_add_rich.active_sub_popover = None;
                c.notify();
            }),
            done: Box::new(|this, c| {
                if this.tasks_ui.quick_add_rich.time_hhmm.is_none() {
                    this.tasks_ui.quick_add_rich.time_hhmm = Some((9, 0));
                }
                this.tasks_ui.quick_add_rich.active_sub_popover = None;
                c.notify();
            }),
        },
        cx,
    );
    tauri_popover_shell("qa-sub-time", 300.0, p)
        .p(px(14.))
        .child(body)
        .into_any_element()
}

fn render_qa_duration_presets(
    current: Option<i64>,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let presets: [(&str, i64); 7] = [
        ("5m", 5),
        ("10m", 10),
        ("15m", 15),
        ("30m", 30),
        ("1h", 60),
        ("2h", 120),
        ("4h", 240),
    ];
    let mut grid = div().flex().flex_col().gap(px(6.));
    for (r_idx, chunk) in presets.chunks(4).enumerate() {
        let mut r = div().flex().gap(px(6.));
        for (c_idx, &(lbl, mins)) in chunk.iter().enumerate() {
            let active = current == Some(mins);
            r = r.child(
                div()
                    .id(SharedString::from(format!("qa-dur-p-{r_idx}-{c_idx}")))
                    .flex_1()
                    .h(px(32.))
                    .rounded(px(6.))
                    .bg(if active { p.primary } else { p.muted })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| if active { s } else { s.bg(p.wash_strong()) })
                    .on_click(cx.listener(move |this, _, _, c| {
                        this.tasks_ui.quick_add_rich.duration_mins = Some(mins);
                        this.tasks_ui.quick_add_rich.active_sub_popover = None;
                        c.notify();
                    }))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active { p.primary_fg } else { p.foreground })
                            .child(lbl),
                    ),
            );
        }
        if chunk.len() < 4 {
            r = r.child(div().flex_1());
        }
        grid = grid.child(r);
    }
    grid.into_any_element()
}

fn render_qa_duration_popover(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let qr = &shell.tasks_ui.quick_add_rich;
    let is_vi = shell.locale == LocaleMode::Vi;
    let grid = render_qa_duration_presets(qr.duration_mins, p, cx);

    let units = [
        ("m", DurationUnit::Min),
        ("h", DurationUnit::Hour),
        ("d", DurationUnit::Day),
        ("w", DurationUnit::Week),
    ];
    let mut track = arke_segmented_track(p);
    for (idx, (lbl, u)) in units.into_iter().enumerate() {
        let active = qr.duration_unit == u;
        track = track.child(
            arke_segment_item(
                SharedString::from(format!("qa-dur-u-{idx}")),
                None,
                lbl,
                active,
                p,
            )
            .on_click(cx.listener(move |this, _, _, c| {
                this.tasks_ui.quick_add_rich.duration_unit = u;
                c.notify();
            })),
        );
    }

    tauri_popover_shell("qa-sub-duration", 320.0, p)
        .p(px(12.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(grid)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(div().flex_1().child(Input::new(&qr.duration_input)))
                .child(track),
        )
        .child(
            div()
                .pt(px(8.))
                .border_t_1()
                .border_color(p.border)
                .flex()
                .gap(px(8.))
                .child(
                    arke_standard_btn("qa-dur-clear", false, p)
                        .flex_1()
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.quick_add_rich.duration_mins = None;
                            this.tasks_ui.quick_add_rich.active_sub_popover = None;
                            c.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(if is_vi { "Xoá" } else { "Clear" }),
                        ),
                )
                .child(
                    arke_primary_btn("qa-dur-apply", p)
                        .flex_1()
                        .on_click(cx.listener(|this, _, _, c| {
                            this.apply_quick_add_custom_duration(c);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.primary_fg)
                                .child(if is_vi { "Áp dụng" } else { "Apply" }),
                        ),
                ),
        )
        .into_any_element()
}

fn render_qa_priority_popover(
    shell: &NotoShell,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let cur = shell.tasks_ui.quick_add_priority;
    let items = [
        (Priority::Urgent, wstrings.priority_urgent),
        (Priority::High, wstrings.priority_high),
        (Priority::Medium, wstrings.priority_medium),
        (Priority::Low, wstrings.priority_low),
        (Priority::None, wstrings.priority_none),
    ];
    let mut menu = tauri_dropdown_shell("qa-sub-priority", 192.0, p);
    for (idx, (pr, lbl)) in items.into_iter().enumerate() {
        let active = cur == pr;
        let accent = priority_color(pr, p);
        menu = menu.child(
            div()
                .id(SharedString::from(format!("qa-prio-{idx}")))
                .w_full()
                .h(px(32.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(if active {
                    p.wash_strong()
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.quick_add_priority = pr;
                    this.tasks_ui.quick_add_rich.active_sub_popover = None;
                    c.notify();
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
                .when(active, |el| {
                    el.child(svg_icon("icons/check.svg", 14.0, p.primary))
                }),
        );
    }
    menu.into_any_element()
}

fn qa_reminder_presets(has_time: bool, is_vi: bool) -> &'static [(&'static str, i64)] {
    if has_time {
        if is_vi {
            &[
                ("Đúng giờ", 0),
                ("Trước 5 phút", -5),
                ("Trước 15 phút", -15),
                ("Trước 30 phút", -30),
                ("Trước 1 giờ", -60),
                ("Trước 1 ngày", -1440),
            ]
        } else {
            &[
                ("On time", 0),
                ("5 minutes early", -5),
                ("15 minutes early", -15),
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
            ("Trước 1 tuần (09:00)", -9540),
        ]
    } else {
        &[
            ("On the day (09:00)", 540),
            ("1 day early (09:00)", -900),
            ("2 days early (09:00)", -2340),
            ("1 week early (09:00)", -9540),
        ]
    }
}

fn render_qa_reminder_mode_row(
    is_alarm: bool,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .px(px(6.))
        .py(px(4.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.))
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
                        "qa-rem-mode-notif",
                        Some("icons/bell.svg"),
                        strings.detail_reminder_notification,
                        !is_alarm,
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, c| {
                        this.tasks_ui.quick_add_rich.reminder_is_alarm = false;
                        c.notify();
                    })),
                )
                .child(
                    arke_segment_item(
                        "qa-rem-mode-alarm",
                        Some("icons/alarm.svg"),
                        strings.detail_reminder_alarm,
                        is_alarm,
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, c| {
                        this.tasks_ui.quick_add_rich.reminder_is_alarm = true;
                        c.notify();
                    })),
                ),
        )
        .into_any_element()
}

fn render_qa_reminder_popover(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let qr = &shell.tasks_ui.quick_add_rich;
    let is_vi = shell.locale == LocaleMode::Vi;
    let presets = qa_reminder_presets(qr.time_hhmm.is_some(), is_vi);

    let mut menu = tauri_dropdown_shell("qa-sub-reminder", 288.0, p).p(px(8.));
    for (idx, &(lbl, off)) in presets.iter().enumerate() {
        let active = qr.reminder_offsets.contains(&off);
        menu = menu.child(
            div()
                .id(SharedString::from(format!("qa-rem-{idx}")))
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
                    let list = &mut this.tasks_ui.quick_add_rich.reminder_offsets;
                    if let Some(pos) = list.iter().position(|&v| v == off) {
                        list.remove(pos);
                    } else {
                        list.push(off);
                    }
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(lbl),
                )
                .when(active, |el| {
                    el.child(svg_icon("icons/check.svg", 14.0, p.primary))
                }),
        );
    }

    let strings = desktop_strings_for(shell.locale);
    menu = menu
        .child(tauri_menu_divider(p))
        .child(render_qa_reminder_mode_row(
            qr.reminder_is_alarm,
            strings,
            p,
            cx,
        ))
        .child(
            div()
                .px(px(8.))
                .py(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(if is_vi {
                            "Nhắc liên tục"
                        } else {
                            "Constant Reminder"
                        }),
                )
                .child(
                    Switch::new("qa-rem-constant")
                        .checked(qr.reminder_constant)
                        .on_click(cx.listener(|this, checked: &bool, _, c| {
                            this.tasks_ui.quick_add_rich.reminder_constant = *checked;
                            c.notify();
                        })),
                ),
        );

    if !qr.reminder_offsets.is_empty() {
        menu = menu.child(tauri_menu_divider(p)).child(
            div()
                .id("qa-rem-clear")
                .w_full()
                .h(px(30.))
                .px(px(8.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.destructive_soft()))
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.quick_add_rich.reminder_offsets.clear();
                    this.tasks_ui.quick_add_rich.reminder_constant = false;
                    this.tasks_ui.quick_add_rich.reminder_is_alarm = false;
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.destructive)
                        .child(if is_vi {
                            "Xoá nhắc hẹn"
                        } else {
                            "Clear reminders"
                        }),
                ),
        );
    }
    menu.into_any_element()
}

fn render_qa_tags_popover(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let qr = &shell.tasks_ui.quick_add_rich;
    let is_vi = shell.locale == LocaleMode::Vi;
    let q_raw = qr
        .tag_input
        .read(cx)
        .value()
        .trim()
        .trim_start_matches('#')
        .to_string();
    let q_low = q_raw.to_lowercase();

    let mut all_names: Vec<String> = shell.snapshot.tags.iter().map(|t| t.name.clone()).collect();
    for t in &qr.tags {
        if !all_names.iter().any(|x| x.eq_ignore_ascii_case(t)) {
            all_names.push(t.clone());
        }
    }
    all_names.sort_by_key(|n| n.to_lowercase());

    let mut list = div()
        .id("qa-tags-list")
        .max_h(px(210.))
        .overflow_y_scroll()
        .p(px(4.))
        .flex()
        .flex_col()
        .gap(px(2.));

    let exact_match = all_names.iter().any(|n| n.eq_ignore_ascii_case(&q_raw));
    for (idx, name) in all_names
        .iter()
        .filter(|n| q_low.is_empty() || n.to_lowercase().contains(&q_low))
        .enumerate()
    {
        let selected = qr.tags.iter().any(|t| t.eq_ignore_ascii_case(name));
        let col = find_tag_color_hex(&shell.snapshot, name)
            .map_or_else(|| deterministic_tag_color(name), hsla_from_hex);
        let target = name.clone();
        list = list.child(
            div()
                .id(SharedString::from(format!("qa-tag-row-{idx}")))
                .w_full()
                .h(px(32.))
                .px(px(8.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    let tags = &mut this.tasks_ui.quick_add_rich.tags;
                    if let Some(pos) = tags.iter().position(|x| x.eq_ignore_ascii_case(&target)) {
                        tags.remove(pos);
                    } else {
                        tags.push(target.clone());
                    }
                    c.notify();
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(div().size(px(12.)).rounded(px(3.)).bg(col).flex_shrink_0())
                        .child(
                            div()
                                .truncate()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(name.clone()),
                        ),
                )
                .when(selected, |el| {
                    el.child(svg_icon("icons/check.svg", 14.0, p.primary))
                }),
        );
    }

    if !q_raw.is_empty() && !exact_match {
        list = list.child(render_qa_tag_create_row(&q_raw, is_vi, p, cx));
    }

    tauri_popover_shell("qa-sub-tags", 256.0, p)
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(8.))
                .py(px(6.))
                .border_b_1()
                .border_color(p.border)
                .child(Input::new(&qr.tag_input).appearance(false)),
        )
        .child(list)
        .into_any_element()
}

fn render_qa_tag_create_row(
    q_raw: &str,
    is_vi: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let create_name = q_raw.to_string();
    div()
        .id("qa-tag-create-inline")
        .w_full()
        .h(px(32.))
        .px(px(8.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .on_click(cx.listener(move |this, _, w, c| {
            this.tasks_ui.quick_add_rich.tags.push(create_name.clone());
            this.tasks_ui
                .quick_add_rich
                .tag_input
                .update(c, |s, ic| s.set_value("", w, ic));
            c.notify();
        }))
        .child(svg_icon("icons/plus.svg", 14.0, p.primary))
        .child(
            div()
                .truncate()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.primary)
                .child(if is_vi {
                    format!("Tạo \"#{q_raw}\"")
                } else {
                    format!("Create \"#{q_raw}\"")
                }),
        )
        .into_any_element()
}

fn build_qa_repeat_presets(
    anchor_d: chrono::NaiveDate,
    cfg_opt: Option<&notoplus_domain::models::RepeatConfig>,
    locale: LocaleMode,
) -> [(
    &'static str,
    String,
    bool,
    Option<notoplus_domain::models::RepeatConfig>,
); 6] {
    let is_vi = locale == LocaleMode::Vi;
    let anchor_ms = Some(naive_date_to_local_midnight_ms(anchor_d));
    let wd_sun0 = i32::try_from(anchor_d.weekday().num_days_from_sunday()).unwrap_or(1);
    let day_num = anchor_d.day();
    let day_i32 = i32::try_from(day_num).unwrap_or(1);
    let month_i32 = i32::try_from(anchor_d.month()).unwrap_or(1);

    [
        (
            "none",
            if is_vi { "Không lặp" } else { "No repeat" }.to_string(),
            cfg_opt.is_none(),
            None,
        ),
        (
            "daily",
            if is_vi { "Hàng ngày" } else { "Daily" }.to_string(),
            preset_matches_daily(cfg_opt),
            Some(base_repeat_config(RepeatUnit::Day, anchor_ms)),
        ),
        (
            "weekly",
            if is_vi {
                format!("Hàng tuần ({})", weekday_long_name(wd_sun0, locale))
            } else {
                format!("Weekly ({})", weekday_long_name(wd_sun0, locale))
            },
            preset_matches_weekly(cfg_opt, wd_sun0),
            Some({
                let mut c = base_repeat_config(RepeatUnit::Week, anchor_ms);
                c.selected_week_days = Some(vec![wd_sun0]);
                c
            }),
        ),
        (
            "monthly",
            if is_vi {
                format!("Hàng tháng (Ngày {day_num})")
            } else {
                format!("Monthly ({day_num}{})", ordinal_suffix_en(day_num))
            },
            preset_matches_monthly(cfg_opt, day_i32),
            Some({
                let mut c = base_repeat_config(RepeatUnit::Month, anchor_ms);
                c.selected_month_days = Some(vec![day_i32]);
                c
            }),
        ),
        (
            "yearly",
            if is_vi {
                format!(
                    "Hàng năm ({day_num} {})",
                    month_short_label(anchor_d.month(), locale)
                )
            } else {
                format!(
                    "Yearly ({} {day_num})",
                    month_short_label(anchor_d.month(), locale)
                )
            },
            preset_matches_yearly(cfg_opt),
            Some({
                let mut c = base_repeat_config(RepeatUnit::Year, anchor_ms);
                c.year_each_rows = Some(vec![RepeatYearEachRow {
                    id: uuid::Uuid::new_v4().to_string(),
                    month: month_i32,
                    days: vec![day_i32],
                    extra: std::collections::BTreeMap::new(),
                }]);
                c
            }),
        ),
        (
            "wkdays",
            if is_vi {
                "Ngày trong tuần (T2–T6)"
            } else {
                "Every weekday (Mon–Fri)"
            }
            .to_string(),
            preset_matches_weekdays(cfg_opt),
            Some({
                let mut c = base_repeat_config(RepeatUnit::Day, anchor_ms);
                c.skip_weekends = Some(true);
                c
            }),
        ),
    ]
}

fn render_qa_repeat_popover(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let qr = &shell.tasks_ui.quick_add_rich;
    let anchor_d = qr.date_val.unwrap_or_else(|| Local::now().date_naive());
    let presets = build_qa_repeat_presets(anchor_d, qr.repeat_config.as_ref(), shell.locale);

    let mut menu = tauri_dropdown_shell("qa-sub-repeat", 268.0, p);
    for (key, lbl, active, next_cfg) in presets {
        menu = menu.child(
            div()
                .id(SharedString::from(format!("qa-rep-{key}")))
                .w_full()
                .h(px(32.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(if active {
                    p.wash_strong()
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui
                        .quick_add_rich
                        .repeat_config
                        .clone_from(&next_cfg);
                    this.tasks_ui.quick_add_rich.active_sub_popover = None;
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(lbl),
                )
                .when(active, |el| {
                    el.child(svg_icon("icons/check.svg", 14.0, p.primary))
                }),
        );
    }
    menu.into_any_element()
}

fn render_qa_project_popover(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let qr = &shell.tasks_ui.quick_add_rich;
    let is_vi = shell.locale == LocaleMode::Vi;
    let q_low = qr.project_search_query.trim().to_lowercase();
    let mut projs = active_projects(&shell.snapshot);
    projs.sort_by_key(|pr| pr.name.to_lowercase());

    let mut list = div()
        .id("qa-proj-list")
        .max_h(px(220.))
        .overflow_y_scroll()
        .p(px(4.))
        .flex()
        .flex_col()
        .gap(px(2.));

    let no_proj_lbl = if is_vi {
        "Không có dự án"
    } else {
        "No Project"
    };
    if q_low.is_empty() || no_proj_lbl.to_lowercase().contains(&q_low) {
        let active = qr.project_id.is_none();
        list = list.child(
            div()
                .id("qa-proj-none")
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
                    this.tasks_ui.quick_add_rich.project_id = None;
                    this.tasks_ui.quick_add_rich.active_sub_popover = None;
                    c.notify();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(svg_icon("icons/inbox.svg", 15.0, p.muted_fg))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(no_proj_lbl),
                        ),
                )
                .when(active, |el| {
                    el.child(svg_icon("icons/check.svg", 14.0, p.primary))
                }),
        );
    }

    for (idx, proj) in projs
        .into_iter()
        .filter(|pr| q_low.is_empty() || pr.name.to_lowercase().contains(&q_low))
        .enumerate()
    {
        let pid = proj.id.clone();
        let active = qr.project_id.as_deref() == Some(proj.id.as_str());
        let accent = hsla_from_hex(&project_color_hex(&proj));
        let ico = project_icon_path(proj.icon.as_deref());
        list = list.child(
            div()
                .id(SharedString::from(format!("qa-proj-{idx}")))
                .w_full()
                .h(px(32.))
                .px(px(8.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.quick_add_rich.project_id = Some(pid.clone());
                    this.tasks_ui.quick_add_rich.active_sub_popover = None;
                    c.notify();
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(svg_icon(ico, 15.0, accent))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(proj.name),
                        ),
                )
                .when(active, |el| {
                    el.child(svg_icon("icons/check.svg", 14.0, p.primary))
                }),
        );
    }

    tauri_popover_shell("qa-sub-project", 256.0, p)
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(8.))
                .py(px(6.))
                .border_b_1()
                .border_color(p.border)
                .child(Input::new(&qr.project_search_input).appearance(false)),
        )
        .child(list)
        .into_any_element()
}

/// Renders the active `QuickAdd` sub-popover floating strictly ABOVE the `QuickAdd` card (zero layout shift).
fn render_floating_sub_popover(
    shell: &NotoShell,
    card_w: f32,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let sub = shell.tasks_ui.quick_add_rich.active_sub_popover?;
    let (content, pop_w, left_hint): (AnyElement, f32, f32) = match sub {
        QuickAddSubPopover::Schedule => (
            render_qa_schedule_popover(shell, strings, p, cx),
            340.0,
            12.0,
        ),
        QuickAddSubPopover::Time => (render_qa_time_popover(shell, p, cx), 300.0, 56.0),
        QuickAddSubPopover::Duration => (render_qa_duration_popover(shell, p, cx), 320.0, 100.0),
        QuickAddSubPopover::Priority => (
            render_qa_priority_popover(shell, wstrings, p, cx),
            192.0,
            148.0,
        ),
        QuickAddSubPopover::Reminder => (render_qa_reminder_popover(shell, p, cx), 288.0, 184.0),
        QuickAddSubPopover::Tags => (render_qa_tags_popover(shell, p, cx), 256.0, 224.0),
        QuickAddSubPopover::Repeat => (render_qa_repeat_popover(shell, p, cx), 268.0, 260.0),
        QuickAddSubPopover::Project => (render_qa_project_popover(shell, p, cx), 256.0, 12.0),
    };
    let left_px = left_hint.min((card_w - pop_w - 8.0).max(0.0));
    Some(
        div()
            .id("rqa-floating-sub-wrap")
            .absolute()
            .bottom(gpui::relative(1.0))
            .left(px(left_px))
            .mb(px(8.))
            .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
            .child(content)
            .into_any_element(),
    )
}

fn render_draft_subtask_actions(
    item_id: &str,
    idx: usize,
    is_nested: bool,
    is_vi: bool,
    grp: SharedString,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let id_nest = item_id.to_string();
    let id_rm = item_id.to_string();
    let mut actions = div()
        .flex()
        .items_center()
        .gap(px(2.))
        .opacity(0.0)
        .group_hover(grp, |s| s.opacity(1.0));
    if !is_nested {
        actions = actions.child(with_tooltip(
            arke_icon_btn(
                SharedString::from(format!("rqa-sub-nest-{idx}")),
                24.0,
                false,
                p,
            )
            .on_click(cx.listener(move |this, _, _, c| {
                this.tasks_ui.quick_add_rich.nested_subtask_parent = Some(id_nest.clone());
                c.notify();
            }))
            .child(svg_icon("icons/plus.svg", 12.0, p.muted_fg)),
            if is_vi {
                "Thêm việc con cấp 2"
            } else {
                "Add nested subtask"
            },
        ));
    }
    actions
        .child(
            arke_icon_btn(
                SharedString::from(format!("rqa-sub-rm-{idx}-{}", usize::from(is_nested))),
                24.0,
                false,
                p,
            )
            .on_click(cx.listener(move |this, _, _, c| {
                this.tasks_ui
                    .quick_add_rich
                    .subtask_items
                    .retain(|x| x.id != id_rm && x.parent_id.as_deref() != Some(id_rm.as_str()));
                if this
                    .tasks_ui
                    .quick_add_rich
                    .nested_subtask_parent
                    .as_deref()
                    == Some(id_rm.as_str())
                {
                    this.tasks_ui.quick_add_rich.nested_subtask_parent = None;
                }
                c.notify();
            }))
            .child(svg_icon("icons/x.svg", 12.0, p.muted_fg)),
        )
        .into_any_element()
}

fn render_draft_subtask_row(
    item: &QuickAddSubtaskDraft,
    idx: usize,
    is_nested: bool,
    is_vi: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let id_toggle = item.id.clone();
    let grp = SharedString::from(format!("rqa-sub-g-{idx}-{}", usize::from(is_nested)));
    let done = item.completed;

    div()
        .id(SharedString::from(format!(
            "rqa-sub-row-{idx}-{}",
            usize::from(is_nested)
        )))
        .group(grp.clone())
        .when(is_nested, |el| el.ml(px(28.)))
        .px(px(6.))
        .py(px(4.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .hover(move |s| s.bg(p.wash()))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .id(SharedString::from(format!(
                            "rqa-sub-chk-{idx}-{}",
                            usize::from(is_nested)
                        )))
                        .size(px(16.))
                        .rounded(px(999.))
                        .border_1()
                        .border_color(if done { p.primary } else { p.line_strong() })
                        .bg(if done {
                            p.primary
                        } else {
                            gpui::transparent_black()
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .flex_shrink_0()
                        .on_click(cx.listener(move |this, _, _, c| {
                            if let Some(st) = this
                                .tasks_ui
                                .quick_add_rich
                                .subtask_items
                                .iter_mut()
                                .find(|x| x.id == id_toggle)
                            {
                                st.completed = !st.completed;
                                c.notify();
                            }
                        }))
                        .when(done, |el| {
                            el.child(svg_icon("icons/check.svg", 10.0, p.primary_fg))
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .text_color(if done { p.muted_fg } else { p.foreground })
                        .when(done, gpui::Styled::line_through)
                        .child(item.title.clone()),
                ),
        )
        .child(render_draft_subtask_actions(
            &item.id, idx, is_nested, is_vi, grp, p, cx,
        ))
        .into_any_element()
}

fn render_subtasks_area(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let qr = &shell.tasks_ui.quick_add_rich;
    if !qr.show_subtasks_area && qr.subtask_items.is_empty() {
        return None;
    }
    let is_vi = shell.locale == LocaleMode::Vi;
    let mut col = div()
        .py(px(6.))
        .border_t_1()
        .border_color(p.border_subtle())
        .flex()
        .flex_col()
        .gap(px(2.));

    let mut row_idx = 0_usize;
    for top in qr.subtask_items.iter().filter(|s| s.parent_id.is_none()) {
        col = col.child(render_draft_subtask_row(top, row_idx, false, is_vi, p, cx));
        row_idx += 1;
        for child in qr
            .subtask_items
            .iter()
            .filter(|s| s.parent_id.as_deref() == Some(top.id.as_str()))
        {
            col = col.child(render_draft_subtask_row(child, row_idx, true, is_vi, p, cx));
            row_idx += 1;
        }
    }

    if let Some(ref pid) = qr.nested_subtask_parent
        && let Some(parent_title) = qr
            .subtask_items
            .iter()
            .find(|s| &s.id == pid)
            .map(|s| s.title.as_str())
    {
        col = col.child(
            div()
                .px(px(6.))
                .py(px(2.))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.primary)
                        .child(if is_vi {
                            format!("Thêm việc con cho: {parent_title}")
                        } else {
                            format!("Adding nested under: {parent_title}")
                        }),
                )
                .child(
                    arke_icon_btn("rqa-sub-nest-clear", 20.0, false, p)
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.quick_add_rich.nested_subtask_parent = None;
                            c.notify();
                        }))
                        .child(svg_icon("icons/x.svg", 11.0, p.muted_fg)),
                ),
        );
    }

    col = col.child(
        div()
            .mt(px(4.))
            .flex()
            .items_center()
            .gap(px(6.))
            .child(
                div()
                    .flex_1()
                    .text_size(px(FS_SM))
                    .text_color(p.body_fg())
                    .child(Input::new(&qr.subtask_input).appearance(false)),
            )
            .child(
                arke_standard_btn("rqa-sub-add-btn", false, p)
                    .on_click(cx.listener(|this, _, w, c| {
                        this.push_quick_add_subtask_draft(w, c);
                    }))
                    .child(svg_icon("icons/plus.svg", 14.0, p.body_fg()))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .text_color(p.foreground)
                            .child(if is_vi { "Thêm" } else { "Add" }),
                    ),
            ),
    );
    Some(col.into_any_element())
}

/// Exact Tauri `TaskAddFooter`: left outlined `h(36)` Project button, right `Clear` (destructive) | `Cancel` | `Add task`.
fn render_quick_add_footer(
    shell: &NotoShell,
    has_title: bool,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let qr = &shell.tasks_ui.quick_add_rich;
    let is_vi = shell.locale == LocaleMode::Vi;
    let selected_proj = qr
        .project_id
        .as_deref()
        .and_then(|pid| shell.snapshot.projects.iter().find(|pr| pr.id == pid));
    let no_proj_lbl = if is_vi {
        "Không có dự án"
    } else {
        "No Project"
    };
    let proj_lbl = selected_proj.map_or(no_proj_lbl, |pr| pr.name.as_str());
    let proj_icon = selected_proj.map_or("icons/inbox.svg", |pr| {
        project_icon_path(pr.icon.as_deref())
    });
    let proj_accent = selected_proj.map_or(p.muted_fg, |pr| hsla_from_hex(&project_color_hex(pr)));

    div()
        .mt(px(4.))
        .pt(px(12.))
        .border_t_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(
            arke_standard_btn(
                "rqa-footer-proj",
                qr.active_sub_popover == Some(QuickAddSubPopover::Project),
                p,
            )
            .h(px(36.))
            .px(px(12.))
            .on_click(cx.listener(|this, _, _, c| toggle_sub(this, QuickAddSubPopover::Project, c)))
            .child(svg_icon(proj_icon, 16.0, proj_accent))
            .child(
                div()
                    .max_w(px(160.))
                    .truncate()
                    .text_size(px(FS_SM))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.foreground)
                    .child(proj_lbl.to_string()),
            ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .id("rqa-clear")
                        .h(px(36.))
                        .px(px(12.))
                        .rounded(px(8.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.destructive_soft()))
                        .on_click(cx.listener(|this, _, w, c| {
                            this.reset_rich_quick_add_state(w, c);
                            this.tasks_ui.quick_add_rich.modal_open = true;
                            c.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.destructive)
                                .child(if is_vi { "Xoá trắng" } else { "Clear" }),
                        ),
                )
                .child(
                    arke_standard_btn("rqa-cancel", false, p)
                        .h(px(36.))
                        .px(px(14.))
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.quick_add_rich.modal_open = false;
                            this.tasks_ui.quick_add_rich.active_sub_popover = None;
                            c.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(strings.auth_cancel),
                        ),
                )
                .child(
                    arke_primary_btn("rqa-submit", p)
                        .h(px(36.))
                        .px(px(14.))
                        .when(!has_title, |el| el.opacity(0.45))
                        .on_click(cx.listener(|this, _, w, c| this.submit_rich_quick_add(w, c)))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.primary_fg)
                                .child(strings.task_quick_add_btn),
                        ),
                ),
        )
        .into_any_element()
}

fn floating_fab_right_px(shell: &NotoShell) -> f32 {
    let detail_allowed = matches!(
        shell.active_section,
        NavSection::Tasks
            | NavSection::Projects
            | NavSection::Recurring
            | NavSection::Calendar
            | NavSection::Kanban
    );
    if detail_allowed && shell.tasks_ui.selected_task_id.is_some() && shell.viewport_width > 1060.0
    {
        408.0
    } else {
        24.0
    }
}

/// Floating circular `(+)` action button anchored at bottom-right of the active workspace,
/// toggling the floating New Task popover directly above it.
pub(crate) fn render_floating_quick_add_fab(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if shell.settings_modal_open
        || shell.tasks_ui.search_modal_open
        || shell.active_section == NavSection::Habits
    {
        return None;
    }
    let is_open = shell.tasks_ui.quick_add_rich.modal_open;
    if !is_open && !shell.tasks_ui.selected_task_ids.is_empty() {
        return None;
    }
    let right_px = floating_fab_right_px(shell);
    let is_vi = shell.locale == LocaleMode::Vi;
    let tip = match (is_open, is_vi) {
        (true, true) => "Đóng (Esc)",
        (true, false) => "Close (Esc)",
        (false, true) => "Thêm công việc mới (Ctrl+N)",
        (false, false) => "New task (Ctrl+N)",
    };

    let fab = div()
        .id("floating-quick-add-fab")
        .size(px(48.))
        .rounded(px(999.))
        .bg(p.primary)
        .border_1()
        .border_color(p.primary_fg.opacity(0.16))
        .shadow(vec![BoxShadow {
            color: gpui::black().opacity(if p.is_dark { 0.42 } else { 0.18 }),
            offset: point(px(0.), px(4.)),
            blur_radius: px(8.),
            spread_radius: px(0.),
            inset: false,
        }])
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(p.primary_hover()))
        .active(move |s| s.bg(p.primary_pressed()))
        .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
        .on_click(cx.listener(move |this, _, w, c| {
            c.stop_propagation();
            if this.tasks_ui.quick_add_rich.modal_open {
                this.tasks_ui.quick_add_rich.modal_open = false;
                this.tasks_ui.quick_add_rich.active_sub_popover = None;
                c.notify();
            } else {
                this.open_quick_add_popover(w, c);
            }
        }))
        .child(svg_icon(
            if is_open {
                "icons/x.svg"
            } else {
                "icons/plus.svg"
            },
            if is_open { 20.0 } else { 22.0 },
            p.primary_fg,
        ));

    Some(
        div()
            .absolute()
            .bottom(px(24.))
            .right(px(right_px))
            .child(with_tooltip(fab, tip))
            .into_any_element(),
    )
}

/// Exact Tauri `TaskFloatingAddButton` floating popover (`640px`, bottom-right above FAB, no dark veil).
pub(crate) fn render_rich_quick_add_modal_overlay(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.tasks_ui.quick_add_rich.modal_open {
        return None;
    }
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let qr = &shell.tasks_ui.quick_add_rich;
    let q_text = shell.tasks_ui.quick_add_input.read(cx).value().to_string();
    let has_title = !q_text.trim().is_empty();

    let card_w = (shell.viewport_width - 32.0).clamp(320.0, 640.0);
    let right_px = floating_fab_right_px(shell);

    let mut card = tauri_popover_shell("rich-quick-add-modal-card", card_w, p)
        .p(px(16.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
        .child(
            div()
                .text_size(px(FS_LG))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(Input::new(&shell.tasks_ui.quick_add_input).appearance(false)),
        );

    if let Some(hints) = render_quick_add_token_hints(shell, &q_text, p, cx) {
        card = card.child(hints);
    }
    if let Some(preview) = render_nlp_preview_chips(shell, &q_text, strings, wstrings, p) {
        card = card.child(preview);
    }

    card = card.child(
        div()
            .text_size(px(FS_SM))
            .text_color(p.body_fg())
            .child(Textarea::new(&qr.desc_textarea).appearance(false)),
    );
    if let Some(subs) = render_subtasks_area(shell, p, cx) {
        card = card.child(subs);
    }
    card = card
        .child(render_properties_bar(shell, strings, wstrings, p, cx))
        .child(render_quick_add_footer(shell, has_title, strings, p, cx));

    let mut anchor_wrap = div()
        .absolute()
        .bottom(px(84.))
        .right(px(right_px))
        .child(card);
    if let Some(sub_pop) = render_floating_sub_popover(shell, card_w, strings, wstrings, p, cx) {
        anchor_wrap = anchor_wrap.child(sub_pop);
    }

    Some(
        div()
            .id("rich-quick-add-backdrop")
            .absolute()
            .inset_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, c| {
                    if this.tasks_ui.quick_add_rich.active_sub_popover.is_some() {
                        this.tasks_ui.quick_add_rich.active_sub_popover = None;
                    } else {
                        this.tasks_ui.quick_add_rich.modal_open = false;
                    }
                    c.notify();
                }),
            )
            .child(anchor_wrap)
            .into_any_element(),
    )
}
