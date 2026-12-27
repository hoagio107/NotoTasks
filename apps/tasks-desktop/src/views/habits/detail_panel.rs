use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_actions::shift_naive_month;
use crate::shell::ui_kit::{arke_icon_btn, arke_quiet_btn, arke_standard_btn, with_tooltip};
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette, hsla_from_hex};
use crate::views::habits::habit_icon_asset;
use chrono::{Datelike as _, Local, NaiveDate};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, div,
};
use gpui_component::input::Input;
use notoplus_domain::habits_ops::{build_habit_heatmap, compute_habit_stats, is_log_completed};
use notoplus_domain::i18n::{DesktopStrings, WidgetStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::{HabitLogStatus, HabitRecord, format_date_ymd, habit_log_id};

fn render_kpi_tile(label: &'static str, value: String, accent: Hsla, p: NotoPalette) -> AnyElement {
    div()
        .flex_1()
        .min_w(px(72.))
        .p(px(10.))
        .rounded(px(8.))
        .bg(p.muted.opacity(0.6))
        .border_1()
        .border_color(p.hairline)
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .text_size(px(17.))
                .font_weight(FontWeight::BOLD)
                .text_color(accent)
                .child(value),
        )
        .child(
            div()
                .text_size(px(11.))
                .text_color(p.muted_fg)
                .truncate()
                .child(label),
        )
        .into_any_element()
}

fn render_habit_cal_day_cell(
    shell: &NotoShell,
    habit: &HabitRecord,
    day: NaiveDate,
    cell: usize,
    accent: Hsla,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let sel_date = shell.tasks_ui.habits_ui.selected_date;
    let ymd = format_date_ymd(day);
    let lid = habit_log_id(&habit.id, &ymd);
    let log = shell.snapshot.habit_logs.iter().find(|l| l.id == lid);
    let done = log.is_some_and(|l| is_log_completed(habit, l));
    let skipped = log.is_some_and(|l| l.status == HabitLogStatus::Skipped);
    let is_sel = day == sel_date;
    let hid = habit.id.clone();

    div()
        .id(("hab-cal-d", cell))
        .flex_1()
        .h(px(28.))
        .rounded(px(6.))
        .bg(if done {
            accent
        } else if skipped {
            p.wash_strong()
        } else {
            gpui::transparent_black()
        })
        .border_1()
        .border_color(if is_sel {
            p.foreground
        } else {
            gpui::transparent_black()
        })
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| if done { s } else { s.bg(p.wash()) })
        .on_click(cx.listener(move |this, _, w, c| {
            this.set_habit_selected_date(day, w, c);
            this.toggle_habit_checkin(&hid, day, c);
        }))
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(if done || is_sel {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if done { p.primary_fg } else { p.body_fg() })
                .child(format!("{}", day.day())),
        )
        .into_any_element()
}

fn render_habit_month_calendar(
    shell: &NotoShell,
    habit: &HabitRecord,
    accent: Hsla,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let ws = strings_for(shell.locale);
    let anchor = shell.tasks_ui.habits_ui.detail_cal_month;
    let first = NaiveDate::from_ymd_opt(anchor.year(), anchor.month(), 1).unwrap_or(anchor);
    let lead = usize::try_from(first.weekday().num_days_from_monday()).unwrap_or(0);
    let next_month_first = shift_naive_month(first, 1);
    let days_in_month = usize::try_from((next_month_first - first).num_days()).unwrap_or(30);

    let hdr = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(format!("{:02}/{}", anchor.month(), anchor.year())),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(2.))
                .child(
                    arke_icon_btn("hab-cal-prev", 24.0, false, p)
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.habits_ui.detail_cal_month =
                                shift_naive_month(this.tasks_ui.habits_ui.detail_cal_month, -1);
                            c.notify();
                        }))
                        .child(svg_icon("icons/chevron-left.svg", 13.0, p.muted_fg)),
                )
                .child(
                    arke_icon_btn("hab-cal-next", 24.0, false, p)
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.habits_ui.detail_cal_month =
                                shift_naive_month(this.tasks_ui.habits_ui.detail_cal_month, 1);
                            c.notify();
                        }))
                        .child(svg_icon("icons/chevron-right.svg", 13.0, p.muted_fg)),
                ),
        );

    let wds = [
        ws.weekday_mon,
        ws.weekday_tue,
        ws.weekday_wed,
        ws.weekday_thu,
        ws.weekday_fri,
        ws.weekday_sat,
        ws.weekday_sun,
    ];
    let mut wd_row = div().w_full().flex().items_center().gap(px(4.));
    for wd in wds {
        wd_row = wd_row.child(
            div()
                .flex_1()
                .text_center()
                .text_size(px(10.5))
                .text_color(p.muted_fg)
                .child(wd),
        );
    }

    let mut weeks_col = div().w_full().flex().flex_col().gap(px(4.));
    let total_cells = (lead + days_in_month).div_ceil(7) * 7;
    for row_idx in 0..(total_cells / 7) {
        let mut row_el = div().w_full().flex().items_center().gap(px(4.));
        for col_idx in 0..7 {
            let cell = row_idx * 7 + col_idx;
            if cell < lead || cell >= lead + days_in_month {
                row_el = row_el.child(div().flex_1().h(px(28.)));
                continue;
            }
            let day_num = u32::try_from(cell - lead + 1).unwrap_or(1);
            let day =
                NaiveDate::from_ymd_opt(anchor.year(), anchor.month(), day_num).unwrap_or(first);
            row_el = row_el.child(render_habit_cal_day_cell(
                shell, habit, day, cell, accent, p, cx,
            ));
        }
        weeks_col = weeks_col.child(row_el);
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(hdr)
        .child(wd_row)
        .child(weeks_col)
        .into_any_element()
}

fn render_habit_heatmap(
    shell: &NotoShell,
    habit: &HabitRecord,
    accent: Hsla,
    strings: &DesktopStrings,
    p: NotoPalette,
) -> AnyElement {
    let today = Local::now().date_naive();
    let cells = build_habit_heatmap(habit, &shell.snapshot.habit_logs, today, 26);
    let mut cols = div().flex().items_start().gap(px(2.));
    for week in cells.chunks(7) {
        let mut col = div().flex().flex_col().gap(px(2.));
        for cell in week {
            let bg = match cell.level {
                0 => p.wash_strong(),
                1 => accent.opacity(0.28),
                2 => accent.opacity(0.52),
                3 => accent.opacity(0.78),
                _ => accent,
            };
            col = col.child(div().size(px(10.)).rounded(px(2.)).bg(bg));
        }
        cols = cols.child(col);
    }
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(strings.habits_heatmap_title),
        )
        .child(
            div()
                .w_full()
                .p(px(8.))
                .rounded(px(8.))
                .bg(p.muted.opacity(0.45))
                .overflow_hidden()
                .child(cols),
        )
        .into_any_element()
}

fn render_habit_detail_header(
    habit: &HabitRecord,
    accent: Hsla,
    strings: &DesktopStrings,
    ws: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let hid_edit = habit.id.clone();
    let hid_arch = habit.id.clone();
    let hid_del = habit.id.clone();
    div()
        .w_full()
        .px(px(16.))
        .py(px(12.))
        .border_b_1()
        .border_color(p.hairline)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .size(px(28.))
                        .rounded(px(7.))
                        .bg(accent.opacity(0.15))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg_icon(habit_icon_asset(&habit.icon), 15.0, accent)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.heading_fg())
                        .child(habit.name.clone()),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(2.))
                .child(with_tooltip(
                    arke_icon_btn("hab-det-edit", 28.0, false, p)
                        .on_click(cx.listener(move |this, _, w, c| {
                            this.open_edit_habit_modal(&hid_edit, w, c);
                        }))
                        .child(svg_icon("icons/pencil.svg", 14.0, p.muted_fg)),
                    strings.habits_edit_title,
                ))
                .child(with_tooltip(
                    arke_icon_btn("hab-det-arch", 28.0, habit.archived, p)
                        .on_click(cx.listener(move |this, _, _, c| {
                            this.toggle_archive_habit(&hid_arch, c);
                        }))
                        .child(svg_icon("icons/archive.svg", 14.0, p.muted_fg)),
                    if habit.archived {
                        strings.habits_unarchive_btn
                    } else {
                        strings.habits_archive_btn
                    },
                ))
                .child(with_tooltip(
                    arke_icon_btn("hab-det-del", 28.0, false, p)
                        .on_click(cx.listener(move |this, _, _, c| {
                            this.tasks_ui.habits_ui.confirm_delete_habit_id = Some(hid_del.clone());
                            c.notify();
                        }))
                        .child(svg_icon("icons/trash.svg", 14.0, p.destructive)),
                    ws.detail_delete,
                ))
                .child(
                    arke_icon_btn("hab-det-close", 28.0, false, p)
                        .on_click(cx.listener(|this, _, w, c| this.select_habit(None, w, c)))
                        .child(svg_icon("icons/x.svg", 14.0, p.muted_fg)),
                ),
        )
        .into_any_element()
}

fn render_habit_note_section(
    shell: &NotoShell,
    habit_id: &str,
    sel_date: NaiveDate,
    is_skipped: bool,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let hid_skip = habit_id.to_string();
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.heading_fg())
                        .child(SharedString::from(format!(
                            "{} ({})",
                            strings.habits_note_placeholder.trim_end_matches("..."),
                            shell.prefs.date_format.format_short_day_month(sel_date)
                        ))),
                )
                .child(
                    arke_quiet_btn("hab-det-skip", is_skipped, p)
                        .h(px(26.))
                        .px(px(8.))
                        .on_click(cx.listener(move |this, _, _, c| {
                            this.toggle_habit_skip(&hid_skip, sel_date, c);
                        }))
                        .child(svg_icon("icons/circle-minus.svg", 13.0, p.muted_fg))
                        .child(div().text_size(px(FS_XS)).text_color(p.body_fg()).child(
                            if is_skipped {
                                strings.habits_unskip_btn
                            } else {
                                strings.habits_skip_btn
                            },
                        )),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .flex_1()
                        .child(Input::new(&shell.tasks_ui.habits_ui.day_note_input)),
                )
                .child(
                    arke_standard_btn("hab-save-note", false, p)
                        .h(px(32.))
                        .on_click(cx.listener(|this, _, _, c| this.save_selected_habit_day_note(c)))
                        .child(svg_icon("icons/check.svg", 14.0, p.body_fg())),
                ),
        )
        .into_any_element()
}

/// Renders the right-hand Habit Detail & Analytics panel (`380px`).
pub(crate) fn render_habit_detail_panel(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let hid = shell.tasks_ui.habits_ui.selected_habit_id.as_deref()?;
    let habit = shell.snapshot.habits.iter().find(|h| h.id == hid)?.clone();
    let strings = desktop_strings_for(shell.locale);
    let ws = strings_for(shell.locale);
    let accent = hsla_from_hex(&habit.color);
    let today = Local::now().date_naive();
    let sel_date = shell.tasks_ui.habits_ui.selected_date;
    let stats = compute_habit_stats(&habit, &shell.snapshot.habit_logs, today);

    let ymd = format_date_ymd(sel_date);
    let lid = habit_log_id(&habit.id, &ymd);
    let is_skipped = shell
        .snapshot
        .habit_logs
        .iter()
        .find(|l| l.id == lid)
        .is_some_and(|l| l.status == HabitLogStatus::Skipped);

    let kpis = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .w_full()
                .flex()
                .gap(px(8.))
                .child(render_kpi_tile(
                    strings.habits_streak_current,
                    format!("{}", stats.current_streak),
                    p.warning(),
                    p,
                ))
                .child(render_kpi_tile(
                    strings.habits_streak_best,
                    format!("{}", stats.best_streak),
                    accent,
                    p,
                )),
        )
        .child(
            div()
                .w_full()
                .flex()
                .gap(px(8.))
                .child(render_kpi_tile(
                    strings.habits_rate_30d,
                    format!("{}%", stats.completion_rate_30d),
                    p.success(),
                    p,
                ))
                .child(render_kpi_tile(
                    strings.habits_total_done,
                    format!("{}", stats.total_completions),
                    p.heading_fg(),
                    p,
                )),
        );

    let body = div()
        .id("hab-detail-scroll")
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
        .p(px(16.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .when_some(habit.description.clone(), |el, desc| {
            el.child(
                div()
                    .text_size(px(FS_SM))
                    .text_color(p.muted_fg)
                    .child(desc),
            )
        })
        .child(kpis)
        .child(render_habit_month_calendar(shell, &habit, accent, p, cx))
        .child(render_habit_heatmap(shell, &habit, accent, strings, p))
        .child(render_habit_note_section(
            shell, &habit.id, sel_date, is_skipped, strings, p, cx,
        ));

    Some(
        div()
            .id("habit-detail-panel")
            .flex_none()
            .w(px(380.))
            .h_full()
            .bg(p.paper())
            .border_l_1()
            .border_color(p.border)
            .flex()
            .flex_col()
            .child(render_habit_detail_header(
                &habit, accent, strings, ws, p, cx,
            ))
            .child(body)
            .into_any_element(),
    )
}
