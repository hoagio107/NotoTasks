pub(crate) mod detail_panel;
pub(crate) mod editor_modal;

use crate::shell::NotoShell;
use crate::shell::sidebar::{NavSection, svg_icon};
use crate::shell::ui_kit::{
    arke_icon_btn, arke_primary_btn, arke_quiet_btn, arke_standard_btn, orbi_progress_bar,
    with_tooltip,
};
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette, hsla_from_hex};
use crate::views::habits::detail_panel::render_habit_detail_panel;
use crate::views::tasks::timeline::render_fern_list_header;
use chrono::{Datelike as _, Days, Local, NaiveDate, Weekday};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, Hsla, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, div,
};
use notoplus_domain::habits_ops::{HabitDayRow, list_habits_for_date};
use notoplus_domain::i18n::{DesktopStrings, WidgetStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::{HabitGoalType, HabitTimeOfDay, LocaleMode};

pub(crate) fn habit_icon_asset(icon: &str) -> &'static str {
    match icon {
        "heart" => "icons/heart.svg",
        "book" => "icons/book.svg",
        "sun" => "icons/sun.svg",
        "moon" => "icons/moon.svg",
        "target" => "icons/target.svg",
        "rocket" => "icons/rocket.svg",
        "star" => "icons/star.svg",
        "zap" => "icons/zap.svg",
        "bulb" => "icons/bulb.svg",
        "music" => "icons/music.svg",
        "clock" => "icons/clock.svg",
        _ => "icons/flame.svg",
    }
}

fn time_of_day_label(tod: HabitTimeOfDay, s: &DesktopStrings) -> &'static str {
    match tod {
        HabitTimeOfDay::Morning => s.habits_time_morning,
        HabitTimeOfDay::Afternoon => s.habits_time_afternoon,
        HabitTimeOfDay::Evening => s.habits_time_evening,
        HabitTimeOfDay::Anytime => s.habits_time_anytime,
    }
}

fn weekday_short_label(wd: Weekday, ws: &WidgetStrings) -> &'static str {
    match wd {
        Weekday::Mon => ws.weekday_mon,
        Weekday::Tue => ws.weekday_tue,
        Weekday::Wed => ws.weekday_wed,
        Weekday::Thu => ws.weekday_thu,
        Weekday::Fri => ws.weekday_fri,
        Weekday::Sat => ws.weekday_sat,
        Weekday::Sun => ws.weekday_sun,
    }
}

fn render_week_day_cell(
    day: NaiveDate,
    offset: u64,
    sel_date: NaiveDate,
    today: NaiveDate,
    ws: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_sel = day == sel_date;
    let is_today = day == today;
    div()
        .id(("hab-wk-day", usize::try_from(offset).unwrap_or(0)))
        .flex_1()
        .py(px(6.))
        .rounded(px(8.))
        .bg(if is_sel {
            p.primary
        } else if is_today {
            p.primary_soft()
        } else {
            gpui::transparent_black()
        })
        .border_1()
        .border_color(if is_sel {
            p.primary
        } else if is_today {
            p.primary_ring()
        } else {
            gpui::transparent_black()
        })
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.))
        .cursor_pointer()
        .hover(move |s| if is_sel { s } else { s.bg(p.wash()) })
        .on_click(cx.listener(move |this, _, w, c| this.set_habit_selected_date(day, w, c)))
        .child(
            div()
                .text_size(px(11.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if is_sel { p.primary_fg } else { p.muted_fg })
                .child(weekday_short_label(day.weekday(), ws)),
        )
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(if is_sel || is_today {
                    FontWeight::BOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if is_sel {
                    p.primary_fg
                } else if is_today {
                    p.readable_accent
                } else {
                    p.heading_fg()
                })
                .child(format!("{}", day.day())),
        )
        .into_any_element()
}

fn render_week_selector_strip(
    shell: &NotoShell,
    today: NaiveDate,
    ws: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let sel_date = shell.tasks_ui.habits_ui.selected_date;
    let monday_offset = u64::from(sel_date.weekday().num_days_from_monday());
    let week_start = sel_date
        .checked_sub_days(Days::new(monday_offset))
        .unwrap_or(sel_date);

    let mut days_row = div().flex_1().flex().items_center().gap(px(6.));
    for offset in 0..7_u64 {
        let day = week_start + Days::new(offset);
        days_row = days_row.child(render_week_day_cell(
            day, offset, sel_date, today, ws, p, cx,
        ));
    }

    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            arke_icon_btn("hab-wk-prev", 30.0, false, p)
                .on_click(cx.listener(|this, _, w, c| this.shift_habit_week(false, w, c)))
                .child(svg_icon("icons/chevron-left.svg", 15.0, p.muted_fg)),
        )
        .child(days_row)
        .child(
            arke_icon_btn("hab-wk-next", 30.0, false, p)
                .on_click(cx.listener(|this, _, w, c| this.shift_habit_week(true, w, c)))
                .child(svg_icon("icons/chevron-right.svg", 15.0, p.muted_fg)),
        )
        .when(sel_date != today, |el| {
            el.child(
                arke_standard_btn("hab-wk-today", false, p)
                    .h(px(30.))
                    .px(px(10.))
                    .on_click(cx.listener(move |this, _, w, c| {
                        this.set_habit_selected_date(today, w, c);
                    }))
                    .child(div().text_color(p.body_fg()).child(ws.today)),
            )
        })
        .into_any_element()
}

fn render_habit_progress_controls(
    row: &HabitDayRow,
    date: NaiveDate,
    accent: Hsla,
    idx: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let hid = row.habit.id.clone();
    if row.habit.goal_type == HabitGoalType::Count {
        let hid_dec = hid.clone();
        let label = if row.habit.unit.trim().is_empty() {
            format!("{}/{}", row.value, row.target.max(1))
        } else {
            format!(
                "{}/{} {}",
                row.value,
                row.target.max(1),
                row.habit.unit.trim()
            )
        };
        return div()
            .flex()
            .items_center()
            .gap(px(4.))
            .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
            .child(
                arke_icon_btn(("hab-dec", idx), 26.0, false, p)
                    .on_click(cx.listener(move |this, _, _, c| {
                        this.increment_habit_progress(&hid_dec, date, -1, c);
                    }))
                    .child(svg_icon("icons/minus.svg", 13.0, p.body_fg())),
            )
            .child(
                div()
                    .px(px(6.))
                    .text_size(px(FS_XS))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if row.is_done { accent } else { p.body_fg() })
                    .child(label),
            )
            .child(
                arke_icon_btn(("hab-inc", idx), 26.0, false, p)
                    .on_click(cx.listener(move |this, _, _, c| {
                        this.increment_habit_progress(&hid, date, 1, c);
                    }))
                    .child(svg_icon("icons/plus.svg", 13.0, accent)),
            )
            .into_any_element();
    }

    div()
        .id(("hab-chk", idx))
        .size(px(24.))
        .rounded(px(999.))
        .bg(if row.is_done {
            accent
        } else if row.is_skipped {
            p.wash_strong()
        } else {
            gpui::transparent_black()
        })
        .border_2()
        .border_color(if row.is_done {
            accent
        } else if row.is_skipped {
            p.muted_fg
        } else {
            accent.opacity(0.65)
        })
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
        .on_click(cx.listener(move |this, _, _, c| this.toggle_habit_checkin(&hid, date, c)))
        .when(row.is_done, |el| {
            el.child(svg_icon("icons/check.svg", 13.0, p.primary_fg))
        })
        .when(row.is_skipped && !row.is_done, |el| {
            el.child(svg_icon("icons/minus.svg", 12.0, p.muted_fg))
        })
        .into_any_element()
}

fn render_habit_meta_row(row: &HabitDayRow, locale: LocaleMode, p: NotoPalette) -> AnyElement {
    let mut meta = div().flex().items_center().gap(px(8.));
    if row.stats.current_streak > 0 {
        meta = meta.child(
            div()
                .flex()
                .items_center()
                .gap(px(3.))
                .child(svg_icon("icons/flame.svg", 13.0, p.warning()))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.warning())
                        .child(format!("{}", row.stats.current_streak)),
                ),
        );
    }
    if let Some(ref rem) = row.habit.reminder
        && rem.enabled
    {
        let ico = if rem.is_alarm {
            "icons/alarm.svg"
        } else {
            "icons/bell.svg"
        };
        meta = meta.child(
            div()
                .flex()
                .items_center()
                .gap(px(3.))
                .child(svg_icon(ico, 12.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(rem.time_hhmm.clone()),
                ),
        );
    }
    if row.is_skipped {
        meta = meta.child(
            div()
                .px(px(6.))
                .py(px(1.))
                .rounded(px(4.))
                .bg(p.muted)
                .text_size(px(11.))
                .text_color(p.muted_fg)
                .child(if locale == LocaleMode::Vi {
                    "Đã bỏ qua"
                } else {
                    "Skipped"
                }),
        );
    }
    meta.into_any_element()
}

fn render_habit_row(
    shell: &NotoShell,
    row: &HabitDayRow,
    date: NaiveDate,
    idx: usize,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let accent = hsla_from_hex(&row.habit.color);
    let is_sel = shell.tasks_ui.habits_ui.selected_habit_id.as_deref() == Some(&row.habit.id);
    let hid_sel = row.habit.id.clone();
    let hid_skip = row.habit.id.clone();
    let grp = SharedString::from(format!("hab-row-{idx}"));
    let skip_tip = if row.is_skipped {
        strings.habits_unskip_btn
    } else {
        strings.habits_skip_btn
    };

    div()
        .id(("hab-item", idx))
        .group(grp.clone())
        .w_full()
        .px(px(12.))
        .py(px(10.))
        .rounded(px(8.))
        .bg(if is_sel {
            p.lists_active_bg()
        } else {
            gpui::transparent_black()
        })
        .border_b_1()
        .border_color(p.hairline)
        .flex()
        .items_center()
        .gap(px(12.))
        .cursor_pointer()
        .hover(move |s| if is_sel { s } else { s.bg(p.wash()) })
        .on_click(cx.listener(move |this, _, w, c| this.select_habit(Some(hid_sel.clone()), w, c)))
        .child(
            div()
                .flex_none()
                .size(px(32.))
                .rounded(px(8.))
                .bg(accent.opacity(0.14))
                .flex()
                .items_center()
                .justify_center()
                .child(svg_icon(habit_icon_asset(&row.habit.icon), 16.0, accent)),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .truncate()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if row.is_done || row.is_skipped {
                            p.muted_fg
                        } else {
                            p.heading_fg()
                        })
                        .when(row.is_done, gpui::Styled::line_through)
                        .child(row.habit.name.clone()),
                )
                .child(render_habit_meta_row(row, shell.locale, p)),
        )
        .child(
            div()
                .opacity(0.0)
                .group_hover(grp, |s| s.opacity(1.0))
                .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
                .child(with_tooltip(
                    arke_icon_btn(("hab-skip", idx), 26.0, row.is_skipped, p)
                        .on_click(cx.listener(move |this, _, _, c| {
                            this.toggle_habit_skip(&hid_skip, date, c);
                        }))
                        .child(svg_icon("icons/circle-minus.svg", 14.0, p.muted_fg)),
                    skip_tip,
                )),
        )
        .child(render_habit_progress_controls(
            row, date, accent, idx, p, cx,
        ))
        .into_any_element()
}

fn render_habits_empty_state(
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .py(px(56.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(10.))
        .child(svg_icon("icons/flame.svg", 34.0, p.muted_fg))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(strings.habits_empty_title),
        )
        .child(
            div()
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(strings.habits_empty_desc),
        )
        .child(
            arke_primary_btn("hab-empty-new-btn", p)
                .mt(px(4.))
                .on_click(cx.listener(|this, _, w, c| this.open_new_habit_modal(w, c)))
                .child(svg_icon("icons/plus.svg", 15.0, p.primary_fg))
                .child(strings.habits_new_btn),
        )
        .into_any_element()
}

fn render_habits_grouped_list(
    shell: &NotoShell,
    rows: &[HabitDayRow],
    sel_date: NaiveDate,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Vec<AnyElement> {
    if rows.is_empty() {
        return vec![render_habits_empty_state(strings, p, cx)];
    }
    let mut sections = Vec::new();
    let mut idx = 0usize;
    let groups = [
        HabitTimeOfDay::Morning,
        HabitTimeOfDay::Afternoon,
        HabitTimeOfDay::Evening,
        HabitTimeOfDay::Anytime,
    ];
    for tod in groups {
        let group_rows: Vec<&HabitDayRow> = rows
            .iter()
            .filter(|r| !r.habit.archived && r.habit.time_of_day == tod)
            .collect();
        if group_rows.is_empty() {
            continue;
        }
        let mut section = div().w_full().flex().flex_col().child(
            div()
                .px(px(6.))
                .py(px(6.))
                .text_size(px(FS_XS))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(time_of_day_label(tod, strings)),
        );
        for r in group_rows {
            section = section.child(render_habit_row(shell, r, sel_date, idx, strings, p, cx));
            idx += 1;
        }
        sections.push(section.into_any_element());
    }
    let archived_rows: Vec<&HabitDayRow> = rows.iter().filter(|r| r.habit.archived).collect();
    if !archived_rows.is_empty() {
        let mut section = div().w_full().flex().flex_col().child(
            div()
                .px(px(6.))
                .py(px(6.))
                .text_size(px(FS_XS))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(strings.focus_tab_archived),
        );
        for r in archived_rows {
            section = section.child(render_habit_row(shell, r, sel_date, idx, strings, p, cx));
            idx += 1;
        }
        sections.push(section.into_any_element());
    }
    sections
}

/// Renders the dedicated `NavSection::Habits` workspace (Main list + Right Detail Panel).
pub(crate) fn render_habits_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let today = Local::now().date_naive();
    let sel_date = shell.tasks_ui.habits_ui.selected_date;
    let show_archived = shell.tasks_ui.habits_ui.show_archived;
    let rows = list_habits_for_date(&shell.snapshot, sel_date, show_archived);

    let sched_total = rows
        .iter()
        .filter(|r| !r.habit.archived && r.scheduled_today)
        .count();
    let sched_done = rows
        .iter()
        .filter(|r| !r.habit.archived && r.scheduled_today && r.is_done)
        .count();

    let trailing = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            arke_quiet_btn("hab-toggle-archived", show_archived, p)
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.habits_ui.show_archived = !this.tasks_ui.habits_ui.show_archived;
                    c.notify();
                }))
                .child(svg_icon("icons/archive.svg", 14.0, p.muted_fg))
                .child(
                    div()
                        .text_color(p.body_fg())
                        .child(strings.habits_show_archived),
                ),
        )
        .child(
            arke_primary_btn("hab-new-btn", p)
                .on_click(cx.listener(|this, _, w, c| this.open_new_habit_modal(w, c)))
                .child(svg_icon("icons/plus.svg", 15.0, p.primary_fg))
                .child(strings.habits_new_btn),
        )
        .into_any_element();

    let mut content = div()
        .w_full()
        .max_w(px(860.))
        .mx_auto()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(render_week_selector_strip(shell, today, wstrings, p, cx));

    if sched_total > 0 {
        content = content.child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.muted_fg)
                        .child(format!("{sched_done}/{sched_total}")),
                )
                .child(orbi_progress_bar(sched_done, sched_total, p)),
        );
    }
    content = content.children(render_habits_grouped_list(
        shell, &rows, sel_date, strings, p, cx,
    ));

    let left_pane = div()
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .flex()
        .flex_col()
        .child(render_fern_list_header(
            shell,
            strings.habits_title,
            Some(shell.prefs.date_format.format_short_day_month(sel_date)),
            trailing,
            p,
            cx,
        ))
        .child(
            div()
                .id("habits-list-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .px(px(20.))
                .pb(px(32.))
                .child(content),
        );

    div()
        .size_full()
        .flex()
        .flex_row()
        .overflow_hidden()
        .child(left_pane)
        .children(render_habit_detail_panel(shell, p, cx))
        .into_any_element()
}

fn render_today_habit_chip(
    row: &HabitDayRow,
    today: NaiveDate,
    idx: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let accent = hsla_from_hex(&row.habit.color);
    let hid = row.habit.id.clone();
    let is_count = row.habit.goal_type == HabitGoalType::Count;
    let suffix = if is_count {
        format!(" {}/{}", row.value, row.target.max(1))
    } else {
        String::new()
    };
    div()
        .id(("today-hab-chip", idx))
        .h(px(28.))
        .px(px(10.))
        .rounded(px(999.))
        .bg(if row.is_done {
            accent.opacity(0.16)
        } else {
            p.paper()
        })
        .border_1()
        .border_color(if row.is_done { accent } else { p.border })
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .on_click(cx.listener(move |this, _, _, c| {
            if is_count {
                this.increment_habit_progress(&hid, today, 1, c);
            } else {
                this.toggle_habit_checkin(&hid, today, c);
            }
        }))
        .child(svg_icon(
            if row.is_done {
                "icons/check.svg"
            } else {
                habit_icon_asset(&row.habit.icon)
            },
            13.0,
            accent,
        ))
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if row.is_done { p.muted_fg } else { p.body_fg() })
                .child(format!("{}{suffix}", row.habit.name)),
        )
        .into_any_element()
}

/// Compact collapsible "Thói quen hôm nay" strip rendered at the top of the Today task view.
pub(crate) fn render_today_habits_strip(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let today = Local::now().date_naive();
    let rows: Vec<HabitDayRow> = list_habits_for_date(&shell.snapshot, today, false)
        .into_iter()
        .filter(|r| r.scheduled_today)
        .collect();
    if rows.is_empty() {
        return None;
    }
    let strings = desktop_strings_for(shell.locale);
    let collapsed = shell.tasks_ui.habits_ui.today_strip_collapsed;
    let done_cnt = rows.iter().filter(|r| r.is_done).count();

    let header = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .id("today-habits-toggle")
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.habits_ui.today_strip_collapsed =
                        !this.tasks_ui.habits_ui.today_strip_collapsed;
                    c.notify();
                }))
                .child(svg_icon(
                    if collapsed {
                        "icons/chevron-right.svg"
                    } else {
                        "icons/chevron-down.svg"
                    },
                    13.0,
                    p.muted_fg,
                ))
                .child(svg_icon("icons/flame.svg", 14.0, p.warning()))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.heading_fg())
                        .child(strings.habits_today_strip),
                )
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(format!("{done_cnt}/{}", rows.len())),
                ),
        )
        .child(
            div()
                .id("today-habits-open-all")
                .px(px(6.))
                .py(px(2.))
                .rounded(px(5.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(|this, _, _, c| {
                    this.active_section = NavSection::Habits;
                    this.tasks_ui.habits_ui.selected_date = Local::now().date_naive();
                    c.notify();
                }))
                .text_size(px(FS_XS))
                .text_color(p.readable_accent)
                .child(strings.habits_title),
        );

    let mut box_el = div()
        .w_full()
        .mb(px(10.))
        .px(px(10.))
        .py(px(8.))
        .rounded(px(8.))
        .border_1()
        .border_color(p.hairline)
        .bg(p.muted.opacity(0.45))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(header);

    if !collapsed {
        let mut chips = div().w_full().flex().flex_wrap().gap(px(6.));
        for (idx, row) in rows.iter().enumerate() {
            chips = chips.child(render_today_habit_chip(row, today, idx, p, cx));
        }
        box_el = box_el.child(chips);
    }

    Some(box_el.into_any_element())
}
