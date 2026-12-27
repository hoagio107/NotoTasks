use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::{CalendarDisplayMode, GanttScale, TaskContextMenuState};
use crate::shell::ui_kit::{
    arke_icon_btn, arke_segment_item, arke_segmented_track, arke_standard_btn, window_drag_spacer,
    with_tooltip,
};
use crate::theme::px;
use crate::theme::{FS_DISPLAY_XS, FS_SM, FS_XS, NotoPalette, hsla_from_hex, priority_color};
use crate::views::tasks::calendar_hover::{attach_calendar_hover, render_task_meta_icons};
use crate::views::tasks::calendar_picker::month_short_label;
use crate::views::tasks::gantt::render_gantt_view;
use chrono::{Datelike, Days, Local, NaiveDate, Timelike, Weekday};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, Hsla, InteractiveElement, IntoElement, MouseButton,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, div,
};
use notoplus_domain::filters::{
    collect_virtual_recurring_matches, monday_of_week, project_color_hex, task_appears_on_date,
};
use notoplus_domain::i18n::{DesktopStrings, WidgetStrings, desktop_strings_for, strings_for};
use notoplus_domain::lunar::format_lunar_badge;
use notoplus_domain::models::{LocaleMode, Priority, TaskRecord};
use notoplus_domain::recurrence::{has_explicit_time, local_hh_mm};
use notoplus_domain::tasks_analytics::build_month_grid;
use notoplus_domain::tasks_ops::task_date_span;
use std::collections::HashMap;

const TIME_GUTTER_WIDTH: f32 = 82.0;
const HOUR_ROW_HEIGHT: f32 = 80.0;
const SPAN_LANE_HEIGHT: f32 = 62.0;
const DEFAULT_START_HOUR: u32 = 6;

#[derive(Clone, Copy)]
struct CalendarTaskEntry<'a> {
    task: &'a TaskRecord,
    day: NaiveDate,
    is_virtual: bool,
}

impl CalendarTaskEntry<'_> {
    fn toggle_id(self) -> String {
        if self.is_virtual {
            format!("virtual:{}:{}", self.task.id, self.day.format("%Y-%m-%d"))
        } else {
            self.task.id.clone()
        }
    }

    fn is_completed(self) -> bool {
        !self.is_virtual && self.task.completed
    }
}

struct CalendarRangeIndex<'a> {
    visible_roots: Vec<&'a TaskRecord>,
    by_id: HashMap<&'a str, &'a TaskRecord>,
    virtual_map: HashMap<NaiveDate, Vec<String>>,
}

impl<'a> CalendarRangeIndex<'a> {
    fn build(
        shell: &'a NotoShell,
        start_date: NaiveDate,
        end_date: NaiveDate,
        today: NaiveDate,
    ) -> Self {
        let all_roots: Vec<&TaskRecord> = shell
            .snapshot
            .tasks
            .iter()
            .filter(|t| t.parent_id.is_none() && !t.is_cancelled() && !t.is_trashed())
            .collect();
        let by_id: HashMap<&str, &TaskRecord> =
            all_roots.iter().map(|&t| (t.id.as_str(), t)).collect();
        let virtual_map =
            collect_virtual_recurring_matches(&all_roots, start_date, end_date, today);
        let show_done = shell.prefs.task_view_prefs.show_completed;
        let visible_roots = all_roots
            .into_iter()
            .filter(|t| show_done || !t.completed)
            .collect();
        Self {
            visible_roots,
            by_id,
            virtual_map,
        }
    }

    fn entries_for_day(&self, day: NaiveDate) -> Vec<CalendarTaskEntry<'a>> {
        let mut out: Vec<CalendarTaskEntry<'a>> = self
            .visible_roots
            .iter()
            .copied()
            .filter(|t| task_appears_on_date(t, day))
            .map(|task| CalendarTaskEntry {
                task,
                day,
                is_virtual: false,
            })
            .collect();
        if let Some(vids) = self.virtual_map.get(&day) {
            for vid in vids {
                if let Some(&source) = self.by_id.get(vid.as_str()) {
                    out.push(CalendarTaskEntry {
                        task: source,
                        day,
                        is_virtual: true,
                    });
                }
            }
        }
        out
    }

    fn multi_day_spans_in_range(
        &self,
        range_start: NaiveDate,
        range_end: NaiveDate,
    ) -> Vec<SpanBarItem<'a>> {
        let mut items = Vec::new();
        for &task in &self.visible_roots {
            let Some((s, e)) = task_date_span(task) else {
                continue;
            };
            if e <= s || e < range_start || s > range_end {
                continue;
            }
            let vis_s = s.max(range_start);
            let vis_e = e.min(range_end);
            let start_col = usize::try_from((vis_s - range_start).num_days()).unwrap_or(0);
            let end_col = usize::try_from((vis_e - range_start).num_days()).unwrap_or(start_col);
            items.push(SpanBarItem {
                entry: CalendarTaskEntry {
                    task,
                    day: vis_s,
                    is_virtual: false,
                },
                start_col,
                end_col,
                continues_left: s < range_start,
                continues_right: e > range_end,
                is_multi_day: true,
                span_dates: Some((s, e)),
            });
        }
        items
    }
}

#[derive(Clone, Copy)]
struct SpanBarItem<'a> {
    entry: CalendarTaskEntry<'a>,
    start_col: usize,
    end_col: usize,
    continues_left: bool,
    continues_right: bool,
    is_multi_day: bool,
    span_dates: Option<(NaiveDate, NaiveDate)>,
}

#[derive(Clone, Copy)]
struct PlacedSpan<'a> {
    item: SpanBarItem<'a>,
    lane: usize,
}

fn assign_span_lanes(mut items: Vec<SpanBarItem<'_>>) -> (Vec<PlacedSpan<'_>>, usize) {
    items.sort_by(|a, b| {
        b.is_multi_day
            .cmp(&a.is_multi_day)
            .then_with(|| a.start_col.cmp(&b.start_col))
            .then_with(|| b.end_col.cmp(&a.end_col))
    });
    let mut lane_ends: Vec<usize> = Vec::new();
    let mut placed = Vec::with_capacity(items.len());
    for item in items {
        let chosen = lane_ends.iter().position(|&end| end < item.start_col);
        let lane = if let Some(idx) = chosen {
            lane_ends[idx] = item.end_col;
            idx
        } else {
            lane_ends.push(item.end_col);
            lane_ends.len() - 1
        };
        placed.push(PlacedSpan { item, lane });
    }
    (placed, lane_ends.len())
}

#[must_use]
pub(crate) fn is_multi_day_task(task: &TaskRecord) -> bool {
    task_date_span(task).is_some_and(|(s, e)| e > s)
}

#[must_use]
pub(crate) fn task_block_accent(shell: &NotoShell, task: &TaskRecord, p: NotoPalette) -> Hsla {
    if let Some(pid) = task.project_id.as_deref()
        && let Some(proj) = shell.snapshot.projects.iter().find(|pr| pr.id == pid)
    {
        return hsla_from_hex(&project_color_hex(proj));
    }
    let prio = task.priority.unwrap_or(Priority::None);
    if prio == Priority::None {
        p.primary
    } else {
        priority_color(prio, p)
    }
}

fn task_clock_minutes(task: &TaskRecord) -> Option<u32> {
    let ms = task.scheduled_date.or(task.due_date)?;
    if !(task.has_time.unwrap_or(false) || has_explicit_time(ms)) {
        return None;
    }
    let (h, m) = local_hh_mm(ms);
    Some(h * 60 + m)
}

fn format_hour_gutter(hour: u32, locale: LocaleMode) -> String {
    if locale == LocaleMode::Vi {
        format!("{hour:02}:00")
    } else if hour == 0 {
        "12:00 AM".to_string()
    } else if hour < 12 {
        format!("{hour:02}:00 AM")
    } else if hour == 12 {
        "12:00 PM".to_string()
    } else {
        format!("{:02}:00 PM", hour - 12)
    }
}

fn format_compact_clock(mins: u32, locale: LocaleMode) -> String {
    let clamped = mins.min(24 * 60 - 1);
    let h = clamped / 60;
    let m = clamped % 60;
    if locale == LocaleMode::Vi {
        format!("{h:02}:{m:02}")
    } else {
        let suffix = if h < 12 { "AM" } else { "PM" };
        let h12 = match h % 12 {
            0 => 12,
            v => v,
        };
        if m == 0 {
            format!("{h12} {suffix}")
        } else {
            format!("{h12}:{m:02} {suffix}")
        }
    }
}

fn format_time_range(start_mins: u32, dur_mins: u32, locale: LocaleMode) -> String {
    let end_mins = start_mins.saturating_add(dur_mins).min(24 * 60 - 1);
    format!(
        "{} - {}",
        format_compact_clock(start_mins, locale),
        format_compact_clock(end_mins, locale)
    )
}

fn weekday_label(day: NaiveDate, wstrings: &WidgetStrings) -> &'static str {
    match day.weekday() {
        Weekday::Mon => wstrings.weekday_mon,
        Weekday::Tue => wstrings.weekday_tue,
        Weekday::Wed => wstrings.weekday_wed,
        Weekday::Thu => wstrings.weekday_thu,
        Weekday::Fri => wstrings.weekday_fri,
        Weekday::Sat => wstrings.weekday_sat,
        Weekday::Sun => wstrings.weekday_sun,
    }
}

fn render_calendar_mode_controls(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mode = shell.tasks_ui.calendar_display_mode;
    let gantt_scale = shell.tasks_ui.gantt_scale;

    let mode_seg = arke_segmented_track(p)
        .child(
            arke_segment_item(
                "cal-mode-week",
                None,
                strings.calendar_week_mode,
                mode == CalendarDisplayMode::Week,
                p,
            )
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.calendar_hover = None;
                this.tasks_ui.calendar_display_mode = CalendarDisplayMode::Week;
                c.notify();
            })),
        )
        .child(
            arke_segment_item(
                "cal-mode-month",
                None,
                strings.calendar_month_mode,
                mode == CalendarDisplayMode::Month,
                p,
            )
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.calendar_hover = None;
                this.tasks_ui.calendar_display_mode = CalendarDisplayMode::Month;
                c.notify();
            })),
        )
        .child(
            arke_segment_item(
                "cal-mode-gantt",
                None,
                strings.calendar_gantt_mode,
                mode == CalendarDisplayMode::Gantt,
                p,
            )
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.calendar_hover = None;
                this.tasks_ui.calendar_display_mode = CalendarDisplayMode::Gantt;
                c.notify();
            })),
        );

    let mut row = div().flex().items_center().gap(px(8.));
    if mode == CalendarDisplayMode::Gantt {
        let scale_seg = arke_segmented_track(p)
            .child(
                arke_segment_item(
                    "gantt-scale-day",
                    None,
                    strings.gantt_scale_day,
                    gantt_scale == GanttScale::Day,
                    p,
                )
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.gantt_scale = GanttScale::Day;
                    c.notify();
                })),
            )
            .child(
                arke_segment_item(
                    "gantt-scale-week",
                    None,
                    strings.gantt_scale_week,
                    gantt_scale == GanttScale::Week,
                    p,
                )
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.gantt_scale = GanttScale::Week;
                    c.notify();
                })),
            );
        row = row.child(scale_seg);
    }
    row.child(mode_seg).into_any_element()
}

fn render_calendar_header(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let anchor = shell.tasks_ui.selected_date;
    let show_lunar = shell.prefs.task_view_prefs.show_lunar_calendar;
    let show_done = shell.prefs.task_view_prefs.show_completed;
    let title = format!(
        "{} {}",
        month_short_label(anchor.month(), shell.locale),
        anchor.year()
    );

    let nav_group = div()
        .flex()
        .items_center()
        .gap(px(4.))
        .child(
            arke_icon_btn("cal-prev", 28.0, false, p)
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.calendar_hover = None;
                    this.shift_fern_calendar(false, c);
                }))
                .child(svg_icon("icons/chevron-left.svg", 15.0, p.body_fg())),
        )
        .child(
            arke_standard_btn("cal-today", false, p)
                .h(px(28.))
                .px(px(10.))
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.calendar_hover = None;
                    this.tasks_ui.selected_date = Local::now().date_naive();
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.foreground)
                        .child(strings.task_today_btn),
                ),
        )
        .child(
            arke_icon_btn("cal-next", 28.0, false, p)
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.calendar_hover = None;
                    this.shift_fern_calendar(true, c);
                }))
                .child(svg_icon("icons/chevron-right.svg", 15.0, p.body_fg())),
        );

    div()
        .w_full()
        .h(px(52.))
        .px(px(20.))
        .border_b_1()
        .border_color(p.hairline)
        .flex()
        .items_center()
        .gap(px(12.))
        .flex_shrink_0()
        .child(
            div()
                .text_size(px(FS_DISPLAY_XS))
                .font_weight(FontWeight::BOLD)
                .text_color(p.heading_fg())
                .child(title),
        )
        .child(window_drag_spacer())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(with_tooltip(
                    arke_icon_btn("cal-add-task", 28.0, false, p)
                        .on_click(cx.listener(|this, _, w, c| {
                            this.open_quick_add_popover(w, c);
                        }))
                        .child(svg_icon("icons/plus.svg", 15.0, p.body_fg())),
                    strings.task_quick_add_btn,
                ))
                .child(with_tooltip(
                    arke_icon_btn("cal-done-toggle", 28.0, show_done, p)
                        .on_click(cx.listener(|this, _, _, c| {
                            this.prefs.task_view_prefs.show_completed =
                                !this.prefs.task_view_prefs.show_completed;
                            this.persist_task_view_prefs(c);
                        }))
                        .child(svg_icon(
                            "icons/checks.svg",
                            14.0,
                            if show_done { p.primary } else { p.muted_fg },
                        )),
                    strings.toolbar_show_completed,
                ))
                .child(with_tooltip(
                    arke_icon_btn("cal-lunar-toggle", 28.0, show_lunar, p)
                        .on_click(cx.listener(|this, _, _, c| {
                            this.toggle_lunar_mode(c);
                        }))
                        .child(svg_icon(
                            "icons/moon.svg",
                            14.0,
                            if show_lunar { p.primary } else { p.muted_fg },
                        )),
                    strings.task_lunar_toggle,
                ))
                .child(render_calendar_mode_controls(shell, strings, p, cx))
                .child(nav_group),
        )
        .into_any_element()
}

fn render_span_checkbox(
    chk_id: SharedString,
    tid_chk: String,
    completed: bool,
    accent: Hsla,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .id(chk_id)
        .size(px(14.))
        .flex_shrink_0()
        .rounded(px(3.5))
        .border_1()
        .border_color(if completed {
            accent
        } else {
            p.foreground.opacity(0.45)
        })
        .bg(if completed {
            accent
        } else {
            gpui::transparent_black()
        })
        .flex()
        .items_center()
        .justify_center()
        .on_click(cx.listener(move |this, _, _, c| {
            c.stop_propagation();
            this.toggle_task_done(&tid_chk, c);
        }))
        .when(completed, |el| {
            el.child(svg_icon("icons/check.svg", 9.5, p.primary_fg))
        })
        .into_any_element()
}

fn render_card_meta_subrow(
    prefix_text: Option<String>,
    meta: Option<AnyElement>,
    indent_px: f32,
    p: NotoPalette,
) -> Option<AnyElement> {
    if prefix_text.is_none() && meta.is_none() {
        return None;
    }
    Some(
        div()
            .w_full()
            .pl(px(indent_px))
            .flex()
            .items_center()
            .gap(px(8.))
            .overflow_hidden()
            .when_some(prefix_text, |el, txt| {
                el.child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.muted_fg)
                        .child(txt),
                )
            })
            .children(meta)
            .into_any_element(),
    )
}

fn render_spanning_bar(
    shell: &NotoShell,
    placed: PlacedSpan<'_>,
    id_prefix: &str,
    idx: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let item = placed.item;
    let entry = item.entry;
    let task = entry.task;
    let accent = task_block_accent(shell, task, p);
    let completed = entry.is_completed();
    let selected =
        !entry.is_virtual && shell.tasks_ui.selected_task_id.as_deref() == Some(task.id.as_str());
    let tid_sel = task.id.clone();
    let tid_ctx = task.id.clone();

    let span_cols = item.end_col - item.start_col + 1;
    let left_ratio = f32::from(u16::try_from(item.start_col).unwrap_or(0)) / 7.0;
    let width_ratio = f32::from(u16::try_from(span_cols).unwrap_or(1)) / 7.0;
    let top_px = f32::from(u16::try_from(placed.lane).unwrap_or(0)) * SPAN_LANE_HEIGHT + 3.0;

    let range_hint = item.span_dates.filter(|_| item.is_multi_day).map(|(s, e)| {
        let df = shell.prefs.date_format;
        format!(
            "{}–{}",
            df.format_short_day_month(s),
            df.format_short_day_month(e)
        )
    });
    let meta = render_task_meta_icons(shell, task, entry.is_virtual, accent, true, p);
    let subrow = render_card_meta_subrow(range_hint, meta, 21.0, p);

    let bg_alpha = if completed {
        if p.is_dark { 0.11 } else { 0.06 }
    } else if entry.is_virtual {
        if p.is_dark { 0.15 } else { 0.08 }
    } else if p.is_dark {
        0.21
    } else {
        0.10
    };

    let title_row = div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(7.))
        .when(item.continues_left, |el| {
            el.child(svg_icon("icons/chevron-left.svg", 11.0, accent))
        })
        .child(render_span_checkbox(
            SharedString::from(format!("{id_prefix}-chk-{idx}")),
            entry.toggle_id(),
            completed,
            accent,
            p,
            cx,
        ))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::SEMIBOLD)
                .line_height(px(19.))
                .text_color(if completed {
                    p.muted_fg
                } else {
                    p.heading_fg()
                })
                .when(completed, Styled::line_through)
                .child(task.title.clone()),
        )
        .when(item.continues_right, |el| {
            el.child(svg_icon("icons/chevron-right.svg", 11.0, accent))
        });

    let bar = div()
        .id(SharedString::from(format!("{id_prefix}-{idx}")))
        .size_full()
        .px(px(10.))
        .py(px(7.))
        .when(!item.continues_left, |el| el.rounded_bl(px(5.)))
        .when(!item.continues_right, |el| el.rounded_br(px(5.)))
        .bg(accent.opacity(bg_alpha))
        .border_t_2()
        .border_color(if selected { p.ring } else { accent })
        .overflow_hidden()
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(4.))
        .cursor_pointer()
        .hover(move |s| s.bg(accent.opacity(if p.is_dark { 0.30 } else { 0.18 })))
        .on_click(cx.listener(move |this, _, _, c| {
            this.select_task(Some(tid_sel.clone()), c);
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, ev: &gpui::MouseDownEvent, _, c| {
                c.stop_propagation();
                this.tasks_ui.calendar_hover = None;
                this.tasks_ui.context_menu = Some(TaskContextMenuState {
                    task_id: tid_ctx.clone(),
                    anchor_x: f32::from(ev.position.x),
                    anchor_y: f32::from(ev.position.y),
                    active_sub: None,
                    draft_tags: Vec::new(),
                });
                c.notify();
            }),
        )
        .child(title_row)
        .children(subrow);

    let bar = attach_calendar_hover(bar, task.id.clone(), cx);

    div()
        .absolute()
        .top(px(top_px))
        .left(gpui::relative(left_ratio))
        .w(gpui::relative(width_ratio))
        .h(px(SPAN_LANE_HEIGHT - 6.0))
        .px(px(3.))
        .child(bar)
        .into_any_element()
}

fn render_week_header_row(
    shell: &NotoShell,
    days: &[NaiveDate],
    today: NaiveDate,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let show_lunar = shell.prefs.task_view_prefs.show_lunar_calendar;
    let mut row = div()
        .w_full()
        .h(px(60.))
        .border_b_1()
        .border_color(p.hairline)
        .flex()
        .flex_shrink_0()
        .child(
            div()
                .w(px(TIME_GUTTER_WIDTH))
                .flex_shrink_0()
                .h_full()
                .border_r_1()
                .border_color(p.hairline)
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(strings.calendar_time_col),
        );

    for (d_idx, &day) in days.iter().enumerate() {
        let is_today = day == today;
        let is_sel = day == shell.tasks_ui.selected_date;
        let wd = weekday_label(day, wstrings);
        let lunar = format_lunar_badge(day);
        let sub_text = if show_lunar {
            format!("{wd} • {lunar}")
        } else {
            wd.to_string()
        };
        let accent_fg = if is_today {
            p.readable_accent
        } else {
            p.heading_fg()
        };
        let sub_fg = if is_today {
            p.readable_accent
        } else {
            p.muted_fg
        };

        row = row.child(
            div()
                .id(SharedString::from(format!("wk-head-{d_idx}")))
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .border_r_1()
                .border_color(p.hairline)
                .bg(if is_sel && !is_today {
                    p.muted.opacity(0.45)
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(2.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.selected_date = day;
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(accent_fg)
                        .child(format!("{:02}", day.day())),
                )
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(if is_today {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(sub_fg)
                        .child(sub_text),
                ),
        );
    }
    row.into_any_element()
}

fn render_week_span_strip(
    shell: &NotoShell,
    days: &[NaiveDate],
    index: &CalendarRangeIndex<'_>,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let week_start = *days.first()?;
    let week_end = *days.last()?;
    let mut items = index.multi_day_spans_in_range(week_start, week_end);

    for (d_idx, &day) in days.iter().enumerate() {
        for entry in index.entries_for_day(day) {
            if !is_multi_day_task(entry.task) && task_clock_minutes(entry.task).is_none() {
                items.push(SpanBarItem {
                    entry,
                    start_col: d_idx,
                    end_col: d_idx,
                    continues_left: false,
                    continues_right: false,
                    is_multi_day: false,
                    span_dates: None,
                });
            }
        }
    }

    if items.is_empty() {
        return None;
    }

    let (placed, lane_count) = assign_span_lanes(items);
    let strip_h = (f32::from(u16::try_from(lane_count).unwrap_or(1)) * SPAN_LANE_HEIGHT + 8.0)
        .min(SPAN_LANE_HEIGHT * 4.0 + 8.0);
    let inner_h = f32::from(u16::try_from(lane_count).unwrap_or(1)) * SPAN_LANE_HEIGHT + 6.0;

    let mut grid_bg = div().absolute().inset_0().flex();
    for _ in 0..7 {
        grid_bg = grid_bg.child(
            div()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .border_r_1()
                .border_color(p.hairline),
        );
    }

    let mut track = div().relative().w_full().h(px(inner_h)).child(grid_bg);
    for (idx, pl) in placed.into_iter().enumerate() {
        track = track.child(render_spanning_bar(shell, pl, "wk-span", idx, p, cx));
    }

    Some(
        div()
            .w_full()
            .h(px(strip_h))
            .border_b_1()
            .border_color(p.border)
            .flex()
            .flex_shrink_0()
            .child(
                div()
                    .w(px(TIME_GUTTER_WIDTH))
                    .flex_shrink_0()
                    .h_full()
                    .border_r_1()
                    .border_color(p.hairline)
                    .flex()
                    .items_center()
                    .justify_center()
                    .px(px(6.))
                    .text_size(px(12.5))
                    .text_color(p.muted_fg)
                    .child(strings.calendar_all_day_label),
            )
            .child(
                div()
                    .id("wk-span-scroll")
                    .flex_1()
                    .min_w(px(0.))
                    .h_full()
                    .overflow_y_scroll()
                    .child(track),
            )
            .into_any_element(),
    )
}

#[derive(Clone, Copy)]
struct PlacedTimedBlock<'a> {
    entry: CalendarTaskEntry<'a>,
    start_mins: u32,
    dur_mins: u32,
    col_idx: usize,
    col_count: usize,
}

fn assign_timed_columns<'a>(
    mut events: Vec<(CalendarTaskEntry<'a>, u32, u32)>,
) -> Vec<PlacedTimedBlock<'a>> {
    events.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| b.2.cmp(&a.2)));
    let mut out: Vec<PlacedTimedBlock<'a>> = Vec::with_capacity(events.len());
    let mut i = 0;
    while i < events.len() {
        let mut cluster_end = events[i].1.saturating_add(events[i].2);
        let mut j = i + 1;
        while j < events.len() && events[j].1 < cluster_end {
            cluster_end = cluster_end.max(events[j].1.saturating_add(events[j].2));
            j += 1;
        }
        let mut col_ends: Vec<u32> = Vec::new();
        let mut cluster_cols: Vec<usize> = Vec::with_capacity(j - i);
        for &(.., start, dur) in &events[i..j] {
            let end = start.saturating_add(dur);
            let chosen = col_ends.iter().position(|&e| e <= start);
            let col = if let Some(idx) = chosen {
                col_ends[idx] = end;
                idx
            } else {
                col_ends.push(end);
                col_ends.len() - 1
            };
            cluster_cols.push(col);
        }
        let col_count = col_ends.len().max(1);
        for ((entry, start_mins, dur_mins), col_idx) in
            events[i..j].iter().copied().zip(cluster_cols)
        {
            out.push(PlacedTimedBlock {
                entry,
                start_mins,
                dur_mins,
                col_idx,
                col_count,
            });
        }
        i = j;
    }
    out
}

fn render_timed_card_details(
    time_range: String,
    meta: Option<AnyElement>,
    completed: bool,
    separate_row: bool,
    p: NotoPalette,
) -> AnyElement {
    let time_fg = if completed { p.muted_fg } else { p.body_fg() };
    if separate_row {
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(5.))
            .child(
                div()
                    .text_size(px(FS_XS))
                    .text_color(time_fg)
                    .child(time_range),
            )
            .children(meta)
            .into_any_element()
    } else {
        div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(8.))
            .overflow_hidden()
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(FS_XS))
                    .text_color(time_fg)
                    .child(time_range),
            )
            .children(meta)
            .into_any_element()
    }
}

fn render_week_timed_block(
    shell: &NotoShell,
    block: PlacedTimedBlock<'_>,
    start_hour: u32,
    d_idx: usize,
    t_idx: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let entry = block.entry;
    let task = entry.task;
    let offset_mins = block.start_mins.saturating_sub(start_hour * 60);
    let top_px = (f32::from(u16::try_from(offset_mins).unwrap_or(0)) / 60.0) * HOUR_ROW_HEIGHT;
    let h_px = ((f32::from(u16::try_from(block.dur_mins).unwrap_or(60)) / 60.0) * HOUR_ROW_HEIGHT)
        .max(66.0);
    let accent = task_block_accent(shell, task, p);
    let completed = entry.is_completed();
    let selected =
        !entry.is_virtual && shell.tasks_ui.selected_task_id.as_deref() == Some(task.id.as_str());
    let tid_sel = task.id.clone();
    let tid_ctx = task.id.clone();

    let col_w = 1.0 / f32::from(u16::try_from(block.col_count).unwrap_or(1));
    let col_l = f32::from(u16::try_from(block.col_idx).unwrap_or(0)) * col_w;

    let bg_alpha = if completed {
        if p.is_dark { 0.10 } else { 0.05 }
    } else if entry.is_virtual {
        if p.is_dark { 0.14 } else { 0.06 }
    } else if p.is_dark {
        0.19
    } else {
        0.09
    };

    let time_range = format_time_range(block.start_mins, block.dur_mins, shell.locale);
    let meta = render_task_meta_icons(shell, task, entry.is_virtual, accent, true, p);

    let card = div()
        .id(SharedString::from(format!("wk-blk-{d_idx}-{t_idx}")))
        .size_full()
        .px(px(10.))
        .py(px(8.))
        .rounded_b(px(5.))
        .bg(accent.opacity(bg_alpha))
        .border_t_2()
        .when(selected, |el| el.border_l_1().border_r_1().border_b_1())
        .border_color(if selected { p.ring } else { accent })
        .overflow_hidden()
        .cursor_pointer()
        .hover(move |s| s.bg(accent.opacity(if p.is_dark { 0.28 } else { 0.15 })))
        .on_click(cx.listener(move |this, _, _, c| {
            this.select_task(Some(tid_sel.clone()), c);
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, ev: &gpui::MouseDownEvent, _, c| {
                c.stop_propagation();
                this.tasks_ui.calendar_hover = None;
                this.tasks_ui.context_menu = Some(TaskContextMenuState {
                    task_id: tid_ctx.clone(),
                    anchor_x: f32::from(ev.position.x),
                    anchor_y: f32::from(ev.position.y),
                    active_sub: None,
                    draft_tags: Vec::new(),
                });
                c.notify();
            }),
        )
        .flex()
        .flex_col()
        .gap(px(5.))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap(px(5.))
                .when(completed, |el| {
                    el.child(svg_icon("icons/check.svg", 13.0, accent))
                })
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(px(19.))
                        .text_color(if completed {
                            p.muted_fg
                        } else {
                            p.heading_fg()
                        })
                        .when(completed, Styled::line_through)
                        .child(task.title.clone()),
                ),
        )
        .child(render_timed_card_details(
            time_range,
            meta,
            completed,
            h_px >= 90.0,
            p,
        ));

    let card = attach_calendar_hover(card, task.id.clone(), cx);

    div()
        .absolute()
        .top(px(top_px + 2.0))
        .left(gpui::relative(col_l))
        .w(gpui::relative(col_w))
        .h(px(h_px - 4.0))
        .px(px(3.))
        .child(card)
        .into_any_element()
}

fn render_week_quiet_band(
    shell: &NotoShell,
    days: &[NaiveDate],
    index: &CalendarRangeIndex<'_>,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if shell.tasks_ui.calendar_show_quiet_hours {
        return None;
    }
    let early_count: usize = days
        .iter()
        .map(|&d| {
            index
                .entries_for_day(d)
                .into_iter()
                .filter(|e| {
                    !is_multi_day_task(e.task)
                        && task_clock_minutes(e.task).is_some_and(|m| m < DEFAULT_START_HOUR * 60)
                })
                .count()
        })
        .sum();
    if early_count == 0 {
        return None;
    }
    Some(
        div()
            .id("cal-quiet-band")
            .w_full()
            .h(px(30.))
            .border_b_1()
            .border_color(p.hairline)
            .bg(p.muted.opacity(0.6))
            .flex()
            .items_center()
            .cursor_pointer()
            .hover(move |s| s.bg(p.wash()))
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.calendar_show_quiet_hours = true;
                c.notify();
            }))
            .child(
                div()
                    .w(px(TIME_GUTTER_WIDTH))
                    .flex_shrink_0()
                    .text_center()
                    .text_size(px(11.5))
                    .text_color(p.muted_fg)
                    .child("00–05"),
            )
            .child(
                div()
                    .px(px(10.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.readable_accent)
                    .child(format!("+{early_count} (00:00 – 05:59)")),
            )
            .into_any_element(),
    )
}

fn render_week_time_ruler(
    start_hour: u32,
    grid_height: f32,
    locale: LocaleMode,
    p: NotoPalette,
) -> AnyElement {
    let mut ruler = div()
        .w(px(TIME_GUTTER_WIDTH))
        .flex_shrink_0()
        .h(px(grid_height))
        .border_r_1()
        .border_color(p.hairline)
        .flex()
        .flex_col();
    for h in start_hour..24 {
        ruler = ruler.child(
            div()
                .w_full()
                .h(px(HOUR_ROW_HEIGHT))
                .pr(px(10.))
                .pt(px(4.))
                .text_right()
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.muted_fg)
                .child(format_hour_gutter(h, locale)),
        );
    }
    ruler.into_any_element()
}

fn render_now_time_indicator(start_hour: u32, p: NotoPalette) -> Option<AnyElement> {
    let now = Local::now();
    let now_mins = now.hour() * 60 + now.minute();
    if now_mins < start_hour * 60 {
        return None;
    }
    let offset = now_mins - start_hour * 60;
    let top_px = (f32::from(u16::try_from(offset).unwrap_or(0)) / 60.0) * HOUR_ROW_HEIGHT;
    Some(
        div()
            .absolute()
            .top(px(top_px))
            .left_0()
            .right_0()
            .h(px(2.))
            .bg(p.primary)
            .child(
                div()
                    .absolute()
                    .left(px(-3.5))
                    .top(px(-2.5))
                    .size(px(7.))
                    .rounded(px(999.))
                    .bg(p.primary),
            )
            .into_any_element(),
    )
}

fn render_week_time_grid(
    shell: &NotoShell,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let today = Local::now().date_naive();
    let week_start = monday_of_week(shell.tasks_ui.selected_date);
    let week_end = week_start + Days::new(6);
    let days: Vec<NaiveDate> = (0..7_u64).map(|d| week_start + Days::new(d)).collect();
    let index = CalendarRangeIndex::build(shell, week_start, week_end, today);

    let start_hour: u32 = if shell.tasks_ui.calendar_show_quiet_hours {
        0
    } else {
        DEFAULT_START_HOUR
    };
    let total_hours = 24 - start_hour;
    let grid_height = f32::from(u16::try_from(total_hours).unwrap_or(18)) * HOUR_ROW_HEIGHT;

    let mut cols_row = div().w_full().flex().child(render_week_time_ruler(
        start_hour,
        grid_height,
        shell.locale,
        p,
    ));

    for (d_idx, &day) in days.iter().enumerate() {
        let mut day_col = div()
            .relative()
            .flex_1()
            .min_w(px(0.))
            .h(px(grid_height))
            .border_r_1()
            .border_color(p.hairline);

        for h_idx in 0..total_hours {
            let top = f32::from(u16::try_from(h_idx).unwrap_or(0)) * HOUR_ROW_HEIGHT;
            day_col = day_col.child(
                div()
                    .absolute()
                    .top(px(top))
                    .left_0()
                    .right_0()
                    .h(px(HOUR_ROW_HEIGHT))
                    .border_b_1()
                    .border_color(p.hairline),
            );
        }

        let timed_raw: Vec<(CalendarTaskEntry<'_>, u32, u32)> = index
            .entries_for_day(day)
            .into_iter()
            .filter(|e| !is_multi_day_task(e.task))
            .filter_map(|entry| {
                let mins = task_clock_minutes(entry.task)?;
                let dur = entry
                    .task
                    .duration
                    .and_then(|d| u32::try_from(d).ok())
                    .unwrap_or(60)
                    .clamp(30, 360);
                (mins >= start_hour * 60).then_some((entry, mins, dur))
            })
            .collect();

        for (t_idx, block) in assign_timed_columns(timed_raw).into_iter().enumerate() {
            day_col = day_col.child(render_week_timed_block(
                shell, block, start_hour, d_idx, t_idx, p, cx,
            ));
        }
        if day == today {
            day_col = day_col.children(render_now_time_indicator(start_hour, p));
        }
        cols_row = cols_row.child(day_col);
    }

    div()
        .flex_1()
        .min_h(px(0.))
        .w_full()
        .flex()
        .flex_col()
        .child(render_week_header_row(
            shell, &days, today, strings, wstrings, p, cx,
        ))
        .children(render_week_span_strip(shell, &days, &index, strings, p, cx))
        .children(render_week_quiet_band(shell, &days, &index, p, cx))
        .child(
            div()
                .id("fern-cal-week-scroll")
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .overflow_y_scroll()
                .child(cols_row),
        )
        .into_any_element()
}

fn render_month_single_day_pill(
    shell: &NotoShell,
    entry: CalendarTaskEntry<'_>,
    id: SharedString,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let task = entry.task;
    let accent = task_block_accent(shell, task, p);
    let completed = entry.is_completed();
    let selected =
        !entry.is_virtual && shell.tasks_ui.selected_task_id.as_deref() == Some(task.id.as_str());
    let tid_sel = task.id.clone();
    let tid_chk = entry.toggle_id();
    let tid_ctx = task.id.clone();
    let chk_id = SharedString::from(format!("{id}-chk"));
    let clock_prefix = task_clock_minutes(task).map(|m| {
        let (h, mm) = (m / 60, m % 60);
        format!("{h:02}:{mm:02}")
    });
    let meta = render_task_meta_icons(shell, task, entry.is_virtual, accent, true, p);
    let subrow = render_card_meta_subrow(clock_prefix, meta, 21.0, p);
    let bg_alpha = if completed {
        if p.is_dark { 0.11 } else { 0.06 }
    } else if entry.is_virtual {
        if p.is_dark { 0.15 } else { 0.07 }
    } else if p.is_dark {
        0.20
    } else {
        0.10
    };

    let pill = div()
        .id(id)
        .w_full()
        .px(px(10.))
        .py(px(7.))
        .rounded_b(px(5.))
        .bg(accent.opacity(bg_alpha))
        .border_t_2()
        .border_color(if selected { p.ring } else { accent })
        .flex()
        .flex_col()
        .gap(px(4.))
        .cursor_pointer()
        .hover(move |s| s.bg(accent.opacity(if p.is_dark { 0.30 } else { 0.18 })))
        .on_click(cx.listener(move |this, _, _, c| {
            this.select_task(Some(tid_sel.clone()), c);
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, ev: &gpui::MouseDownEvent, _, c| {
                c.stop_propagation();
                this.tasks_ui.calendar_hover = None;
                this.tasks_ui.context_menu = Some(TaskContextMenuState {
                    task_id: tid_ctx.clone(),
                    anchor_x: f32::from(ev.position.x),
                    anchor_y: f32::from(ev.position.y),
                    active_sub: None,
                    draft_tags: Vec::new(),
                });
                c.notify();
            }),
        )
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap(px(7.))
                .child(render_span_checkbox(
                    chk_id, tid_chk, completed, accent, p, cx,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(px(19.))
                        .text_color(if completed {
                            p.muted_fg
                        } else {
                            p.heading_fg()
                        })
                        .when(completed, Styled::line_through)
                        .child(task.title.clone()),
                ),
        )
        .children(subrow);

    attach_calendar_hover(pill, task.id.clone(), cx).into_any_element()
}

fn render_month_day_numbers_row(
    week: &[notoplus_domain::filters::WeekDayCell; 7],
    w_idx: usize,
    show_lunar: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut day_nums_row = div().w_full().h(px(32.)).flex().flex_shrink_0();
    for (c_idx, cell) in week.iter().enumerate() {
        let date = cell.date;
        day_nums_row = day_nums_row.child(
            div()
                .id(SharedString::from(format!("mo-hdr-{w_idx}-{c_idx}")))
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .px(px(8.))
                .border_r_1()
                .border_color(p.hairline)
                .bg(if cell.is_selected {
                    p.primary.opacity(0.05)
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.selected_date = date;
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(if cell.is_today || cell.is_current_month {
                            FontWeight::BOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if cell.is_today {
                            p.readable_accent
                        } else if cell.is_current_month {
                            p.heading_fg()
                        } else {
                            p.muted_fg.opacity(0.42)
                        })
                        .child(format!("{:02}", cell.solar_day)),
                )
                .when(show_lunar, |el| {
                    el.child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.muted_fg.opacity(if cell.is_current_month {
                                0.85
                            } else {
                                0.38
                            }))
                            .child(cell.lunar_label.clone()),
                    )
                }),
        );
    }
    day_nums_row.into_any_element()
}

fn render_month_span_band(
    shell: &NotoShell,
    placed_spans: Vec<PlacedSpan<'_>>,
    visible_lanes: usize,
    w_idx: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if visible_lanes == 0 {
        return None;
    }
    let span_band_h = f32::from(u16::try_from(visible_lanes).unwrap_or(0)) * SPAN_LANE_HEIGHT;
    let mut bg = div().absolute().inset_0().flex();
    for _ in 0..7 {
        bg = bg.child(
            div()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .border_r_1()
                .border_color(p.hairline),
        );
    }
    let mut band = div()
        .relative()
        .w_full()
        .h(px(span_band_h))
        .flex_shrink_0()
        .child(bg);
    for (idx, pl) in placed_spans
        .into_iter()
        .filter(|pl| pl.lane < visible_lanes)
        .enumerate()
    {
        band = band.child(render_spanning_bar(
            shell,
            pl,
            &format!("mo-sp-{w_idx}"),
            idx,
            p,
            cx,
        ));
    }
    Some(band.into_any_element())
}

fn render_month_week_row(
    shell: &NotoShell,
    week: &[notoplus_domain::filters::WeekDayCell; 7],
    index: &CalendarRangeIndex<'_>,
    w_idx: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let show_lunar = shell.prefs.task_view_prefs.show_lunar_calendar;
    let w_start = week[0].date;
    let w_end = week[6].date;
    let (placed_spans, lane_count) =
        assign_span_lanes(index.multi_day_spans_in_range(w_start, w_end));
    let visible_lanes = lane_count.min(3);
    let max_single = 3_usize;

    let mut cells_row = div().flex_1().min_h(px(0.)).w_full().flex();
    for (c_idx, cell) in week.iter().enumerate() {
        let date = cell.date;
        let single_day: Vec<CalendarTaskEntry<'_>> = index
            .entries_for_day(date)
            .into_iter()
            .filter(|e| !is_multi_day_task(e.task))
            .collect();
        let extra_count = single_day.len().saturating_sub(max_single);

        let mut col = div()
            .id(SharedString::from(format!("mo-cell-{w_idx}-{c_idx}")))
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .px(px(5.))
            .pt(px(2.))
            .pb(px(6.))
            .border_r_1()
            .border_color(p.hairline)
            .bg(if cell.is_selected {
                p.primary.opacity(0.05)
            } else {
                gpui::transparent_black()
            })
            .flex()
            .flex_col()
            .gap(px(5.))
            .on_click(cx.listener(move |this, _, _, c| {
                this.tasks_ui.selected_date = date;
                c.notify();
            }));

        for (t_idx, entry) in single_day.into_iter().take(max_single).enumerate() {
            col = col.child(render_month_single_day_pill(
                shell,
                entry,
                SharedString::from(format!("mo-t-{w_idx}-{c_idx}-{t_idx}")),
                p,
                cx,
            ));
        }
        if extra_count > 0 {
            col = col.child(
                div()
                    .px(px(5.))
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.muted_fg)
                    .child(format!("+{extra_count}")),
            );
        }
        cells_row = cells_row.child(col);
    }

    div()
        .min_h(px(156.))
        .w_full()
        .border_b_1()
        .border_color(p.hairline)
        .flex()
        .flex_col()
        .child(render_month_day_numbers_row(week, w_idx, show_lunar, p, cx))
        .children(render_month_span_band(
            shell,
            placed_spans,
            visible_lanes,
            w_idx,
            p,
            cx,
        ))
        .child(cells_row)
        .into_any_element()
}

fn render_month_full_grid(
    shell: &NotoShell,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let today = Local::now().date_naive();
    let cells = build_month_grid(
        &shell.snapshot,
        shell.tasks_ui.selected_date,
        shell.tasks_ui.selected_date,
        today,
        wstrings,
    );
    let grid_start = cells.first().map_or(today, |c| c.date);
    let grid_end = cells.last().map_or(today, |c| c.date);
    let index = CalendarRangeIndex::build(shell, grid_start, grid_end, today);

    let weekdays = [
        wstrings.weekday_mon,
        wstrings.weekday_tue,
        wstrings.weekday_wed,
        wstrings.weekday_thu,
        wstrings.weekday_fri,
        wstrings.weekday_sat,
        wstrings.weekday_sun,
    ];
    let wd_row = div()
        .w_full()
        .h(px(30.))
        .border_b_1()
        .border_color(p.hairline)
        .flex()
        .flex_shrink_0()
        .children(weekdays.into_iter().map(|lbl| {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(lbl)
        }));

    let mut grid = div().w_full().flex().flex_col();
    for (w_idx, week) in cells.as_chunks::<7>().0.iter().enumerate() {
        grid = grid.child(render_month_week_row(shell, week, &index, w_idx, p, cx));
    }

    div()
        .flex_1()
        .min_h(px(0.))
        .w_full()
        .flex()
        .flex_col()
        .child(wd_row)
        .child(
            div()
                .id("fern-cal-month-scroll")
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .overflow_y_scroll()
                .child(grid),
        )
        .into_any_element()
}

/// Calendar section on the Icon Rail: Week Time-Grid, Full Month Grid (with continuous multi-day spans), and Gantt View.
pub(crate) fn render_calendar_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let body = match shell.tasks_ui.calendar_display_mode {
        CalendarDisplayMode::Week => render_week_time_grid(shell, strings, wstrings, p, cx),
        CalendarDisplayMode::Month => render_month_full_grid(shell, wstrings, p, cx),
        CalendarDisplayMode::Gantt => render_gantt_view(shell, strings, wstrings, p, cx),
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .child(render_calendar_header(shell, strings, p, cx))
        .child(body)
        .into_any_element()
}
