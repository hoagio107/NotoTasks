use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::HabitFreqKind;
use crate::shell::ui_kit::{
    arke_danger_btn, arke_icon_btn, arke_primary_btn, arke_quiet_btn, arke_segment_item,
    arke_segmented_track, arke_standard_btn, arke_switch_visual, tauri_dialog_backdrop,
    tauri_dialog_card, tauri_dialog_footer, tauri_dialog_header,
};
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette, hsla_from_hex};
use crate::views::habits::habit_icon_asset;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, div,
};
use gpui_component::input::Input;
use notoplus_domain::i18n::{DesktopStrings, WidgetStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::{HabitGoalType, HabitTimeOfDay, LocaleMode};

const HABIT_COLORS: [&str; 10] = [
    "#4772FA", "#10B981", "#F59E0B", "#EF4444", "#8B5CF6", "#EC4899", "#06B6D4", "#22C55E",
    "#F97316", "#64748B",
];

const HABIT_ICONS: [&str; 10] = [
    "flame", "heart", "book", "sun", "moon", "target", "rocket", "star", "zap", "bulb",
];

fn field_label(text: &'static str, p: NotoPalette) -> AnyElement {
    div()
        .text_size(px(FS_XS))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.muted_fg)
        .child(text)
        .into_any_element()
}

fn render_color_and_icon_row(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let h = &shell.tasks_ui.habits_ui;
    let accent = hsla_from_hex(&h.editor_color);

    let mut colors_row = div().flex().items_center().gap(px(6.));
    for (idx, hex) in HABIT_COLORS.iter().enumerate() {
        let active = h.editor_color.eq_ignore_ascii_case(hex);
        let picked = (*hex).to_string();
        colors_row = colors_row.child(
            div()
                .id(("hab-ed-col", idx))
                .size(px(22.))
                .rounded(px(999.))
                .bg(hsla_from_hex(hex))
                .border_2()
                .border_color(if active {
                    p.foreground
                } else {
                    gpui::transparent_black()
                })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.habits_ui.editor_color.clone_from(&picked);
                    c.notify();
                })),
        );
    }

    let mut icons_row = div().flex().items_center().gap(px(4.));
    for (idx, ico) in HABIT_ICONS.iter().enumerate() {
        let active = h.editor_icon == *ico;
        let picked = (*ico).to_string();
        icons_row = icons_row.child(
            div()
                .id(("hab-ed-ico", idx))
                .size(px(28.))
                .rounded(px(6.))
                .bg(if active {
                    accent.opacity(0.16)
                } else {
                    gpui::transparent_black()
                })
                .border_1()
                .border_color(if active {
                    accent
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.habits_ui.editor_icon.clone_from(&picked);
                    c.notify();
                }))
                .child(svg_icon(
                    habit_icon_asset(ico),
                    15.0,
                    if active { accent } else { p.muted_fg },
                )),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(colors_row)
        .child(icons_row)
        .into_any_element()
}

fn render_specific_days_picker(
    selected: &[u8],
    ws: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let days = [
        (1_u8, ws.weekday_mon),
        (2, ws.weekday_tue),
        (3, ws.weekday_wed),
        (4, ws.weekday_thu),
        (5, ws.weekday_fri),
        (6, ws.weekday_sat),
        (0, ws.weekday_sun),
    ];
    let mut row = div().flex().items_center().gap(px(6.));
    for (d_num, lbl) in days {
        let active = selected.contains(&d_num);
        row = row.child(
            div()
                .id(("hab-spec-d", usize::from(d_num)))
                .flex_1()
                .h(px(30.))
                .rounded(px(6.))
                .bg(if active { p.primary } else { p.muted })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, c| {
                    let list = &mut this.tasks_ui.habits_ui.editor_specific_days;
                    if let Some(pos) = list.iter().position(|&v| v == d_num) {
                        if list.len() > 1 {
                            list.remove(pos);
                        }
                    } else {
                        list.push(d_num);
                        list.sort_unstable();
                    }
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
    row.into_any_element()
}

fn render_weekly_target_picker(
    target: u8,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut row = div().flex().items_center().gap(px(6.));
    for n in 1..=7_u8 {
        let active = target == n;
        row = row.child(
            div()
                .id(("hab-wk-t", usize::from(n)))
                .flex_1()
                .h(px(30.))
                .rounded(px(6.))
                .bg(if active { p.primary } else { p.muted })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.habits_ui.editor_weekly_target = n;
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if active { p.primary_fg } else { p.body_fg() })
                        .child(format!("{n}")),
                ),
        );
    }
    row.into_any_element()
}

fn render_frequency_section(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let h = &shell.tasks_ui.habits_ui;
    let ws = strings_for(shell.locale);
    let freq_track = arke_segmented_track(p)
        .child(
            arke_segment_item(
                "hab-fr-daily",
                None,
                strings.habits_freq_daily,
                h.editor_freq_kind == HabitFreqKind::Daily,
                p,
            )
            .flex_1()
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.habits_ui.editor_freq_kind = HabitFreqKind::Daily;
                c.notify();
            })),
        )
        .child(
            arke_segment_item(
                "hab-fr-spec",
                None,
                strings.habits_freq_specific,
                h.editor_freq_kind == HabitFreqKind::SpecificDays,
                p,
            )
            .flex_1()
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.habits_ui.editor_freq_kind = HabitFreqKind::SpecificDays;
                c.notify();
            })),
        )
        .child(
            arke_segment_item(
                "hab-fr-week",
                None,
                strings.habits_freq_weekly,
                h.editor_freq_kind == HabitFreqKind::TimesPerWeek,
                p,
            )
            .flex_1()
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.habits_ui.editor_freq_kind = HabitFreqKind::TimesPerWeek;
                c.notify();
            })),
        );

    let mut box_el = div().flex().flex_col().gap(px(8.)).child(freq_track);
    if h.editor_freq_kind == HabitFreqKind::SpecificDays {
        box_el = box_el.child(render_specific_days_picker(
            &h.editor_specific_days,
            ws,
            p,
            cx,
        ));
    } else if h.editor_freq_kind == HabitFreqKind::TimesPerWeek {
        box_el = box_el.child(render_weekly_target_picker(h.editor_weekly_target, p, cx));
    }
    box_el.into_any_element()
}

fn render_goal_and_tod_sections(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> (AnyElement, AnyElement) {
    let h = &shell.tasks_ui.habits_ui;
    let is_vi = shell.locale == LocaleMode::Vi;
    let goal_track = arke_segmented_track(p)
        .child(
            arke_segment_item(
                "hab-goal-chk",
                Some("icons/check.svg"),
                strings.habits_goal_check,
                h.editor_goal_type == HabitGoalType::Check,
                p,
            )
            .flex_1()
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.habits_ui.editor_goal_type = HabitGoalType::Check;
                c.notify();
            })),
        )
        .child(
            arke_segment_item(
                "hab-goal-cnt",
                Some("icons/plus.svg"),
                strings.habits_goal_count,
                h.editor_goal_type == HabitGoalType::Count,
                p,
            )
            .flex_1()
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.habits_ui.editor_goal_type = HabitGoalType::Count;
                c.notify();
            })),
        );

    let goal_el = div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(field_label(if is_vi { "Mục tiêu" } else { "Goal" }, p))
        .child(goal_track)
        .when(h.editor_goal_type == HabitGoalType::Count, |el| {
            el.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(div().w(px(100.)).child(Input::new(&h.target_input)))
                    .child(div().flex_1().child(Input::new(&h.unit_input))),
            )
        })
        .into_any_element();

    let tods = [
        (HabitTimeOfDay::Anytime, strings.habits_time_anytime),
        (HabitTimeOfDay::Morning, strings.habits_time_morning),
        (HabitTimeOfDay::Afternoon, strings.habits_time_afternoon),
        (HabitTimeOfDay::Evening, strings.habits_time_evening),
    ];
    let mut tod_row = div().flex().items_center().gap(px(6.));
    for (idx, (tod, lbl)) in tods.into_iter().enumerate() {
        let active = h.editor_time_of_day == tod;
        tod_row = tod_row.child(
            arke_standard_btn(("hab-tod", idx), active, p)
                .flex_1()
                .h(px(28.))
                .px(px(6.))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.habits_ui.editor_time_of_day = tod;
                    c.notify();
                }))
                .child(
                    div()
                        .truncate()
                        .text_size(px(FS_XS))
                        .text_color(if active {
                            p.readable_accent
                        } else {
                            p.body_fg()
                        })
                        .child(lbl),
                ),
        );
    }
    let tod_el = div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(field_label(
            if is_vi {
                "Khung giờ trong ngày"
            } else {
                "Time of day"
            },
            p,
        ))
        .child(tod_row)
        .into_any_element();

    (goal_el, tod_el)
}

fn render_reminder_section(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let h = &shell.tasks_ui.habits_ui;
    let enabled = h.editor_reminder_enabled;
    let is_alarm = h.editor_reminder_is_alarm;

    let toggle_row = div()
        .id("hab-ed-rem-toggle")
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .cursor_pointer()
        .on_click(cx.listener(|this, _, _, c| {
            this.tasks_ui.habits_ui.editor_reminder_enabled =
                !this.tasks_ui.habits_ui.editor_reminder_enabled;
            c.notify();
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(svg_icon(
                    if is_alarm && enabled {
                        "icons/alarm.svg"
                    } else {
                        "icons/bell.svg"
                    },
                    15.0,
                    if enabled { p.primary } else { p.muted_fg },
                ))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.body_fg())
                        .child(strings.habits_reminder_label),
                ),
        )
        .child(arke_switch_visual(enabled, p));

    let mut box_el = div().flex().flex_col().gap(px(8.)).child(toggle_row);
    if enabled {
        let mode_track = arke_segmented_track(p)
            .child(
                arke_segment_item(
                    "hab-rem-notif",
                    Some("icons/bell.svg"),
                    strings.detail_reminder_notification,
                    !is_alarm,
                    p,
                )
                .flex_1()
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.habits_ui.editor_reminder_is_alarm = false;
                    c.notify();
                })),
            )
            .child(
                arke_segment_item(
                    "hab-rem-alarm",
                    Some("icons/alarm.svg"),
                    strings.detail_reminder_alarm,
                    is_alarm,
                    p,
                )
                .flex_1()
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.habits_ui.editor_reminder_is_alarm = true;
                    c.notify();
                })),
            );
        box_el = box_el.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(div().w(px(110.)).child(Input::new(&h.reminder_time_input)))
                .child(div().flex_1().child(mode_track)),
        );
    }
    box_el.into_any_element()
}

/// Renders the Create / Edit Habit modal overlay.
pub(crate) fn render_habit_editor_modal_overlay(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.tasks_ui.habits_ui.editor_open {
        return None;
    }
    let strings = desktop_strings_for(shell.locale);
    let ws = strings_for(shell.locale);
    let h = &shell.tasks_ui.habits_ui;
    let title = if h.editing_habit_id.is_some() {
        strings.habits_edit_title
    } else {
        strings.habits_new_btn
    };
    let is_vi = shell.locale == LocaleMode::Vi;

    let close_btn = arke_icon_btn("hab-ed-close", 28.0, false, p)
        .on_click(cx.listener(|this, _, _, c| {
            this.tasks_ui.habits_ui.editor_open = false;
            c.notify();
        }))
        .child(svg_icon("icons/x.svg", 15.0, p.muted_fg))
        .into_any_element();

    let (goal_el, tod_el) = render_goal_and_tod_sections(shell, strings, p, cx);
    let body = div()
        .id("hab-ed-scroll")
        .flex_1()
        .overflow_y_scroll()
        .px(px(16.))
        .pb(px(16.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(Input::new(&h.name_input))
                .child(Input::new(&h.desc_input)),
        )
        .child(render_color_and_icon_row(shell, p, cx))
        .child(goal_el)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(field_label(if is_vi { "Tần suất" } else { "Frequency" }, p))
                .child(render_frequency_section(shell, strings, p, cx)),
        )
        .child(tod_el)
        .child(render_reminder_section(shell, strings, p, cx));

    let footer_right = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            arke_quiet_btn("hab-ed-cancel", false, p)
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.habits_ui.editor_open = false;
                    c.notify();
                }))
                .child(div().text_color(p.body_fg()).child(ws.cancel)),
        )
        .child(
            arke_primary_btn("hab-ed-submit", p)
                .on_click(cx.listener(|this, _, w, c| this.submit_habit_editor(w, c)))
                .child(ws.detail_save),
        )
        .into_any_element();

    let card = tauri_dialog_card("habit-editor-card", 480.0, p)
        .child(tauri_dialog_header(
            title,
            None,
            Some(("icons/flame.svg", hsla_from_hex(&h.editor_color))),
            Some(close_btn),
            p,
        ))
        .child(body)
        .child(tauri_dialog_footer(None, footer_right, p));

    Some(
        tauri_dialog_backdrop("habit-editor-backdrop", p)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, c| {
                    this.tasks_ui.habits_ui.editor_open = false;
                    c.notify();
                }),
            )
            .child(card)
            .into_any_element(),
    )
}

/// Renders the confirmation modal before permanently deleting a habit.
pub(crate) fn render_habit_delete_confirm_overlay(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let hid = shell.tasks_ui.habits_ui.confirm_delete_habit_id.clone()?;
    let strings = desktop_strings_for(shell.locale);
    let ws = strings_for(shell.locale);
    let habit_name = shell
        .snapshot
        .habits
        .iter()
        .find(|h| h.id == hid)
        .map_or_else(|| strings.habits_title.to_string(), |h| h.name.clone());

    let footer = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            arke_quiet_btn("hab-del-cancel", false, p)
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.habits_ui.confirm_delete_habit_id = None;
                    c.notify();
                }))
                .child(div().text_color(p.body_fg()).child(ws.cancel)),
        )
        .child(
            arke_danger_btn("hab-del-confirm", p)
                .on_click(cx.listener(move |this, _, _, c| this.confirm_delete_habit(&hid, c)))
                .child(ws.detail_delete),
        )
        .into_any_element();

    let card = tauri_dialog_card("habit-delete-card", 400.0, p)
        .child(tauri_dialog_header(
            habit_name,
            Some(strings.habits_delete_confirm_desc.into()),
            Some(("icons/trash.svg", p.destructive)),
            None,
            p,
        ))
        .child(tauri_dialog_footer(None, footer, p));

    Some(
        tauri_dialog_backdrop("habit-delete-backdrop", p)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, c| {
                    this.tasks_ui.habits_ui.confirm_delete_habit_id = None;
                    c.notify();
                }),
            )
            .child(card)
            .into_any_element(),
    )
}
