use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::{GanttScale, TaskContextMenuState};
use crate::shell::ui_kit::{arke_icon_btn, with_tooltip};
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette, hsla_from_hex, priority_color};
use crate::views::tasks::board::project_icon_path;
use crate::views::tasks::calendar::task_block_accent;
use crate::views::tasks::calendar_hover::{attach_calendar_hover, render_task_meta_icons};
use crate::views::tasks::calendar_picker::month_short_label;
use crate::views::tasks::projects_panel::render_project_mini_progress;
use chrono::{Datelike, Days, Local, NaiveDate, Weekday};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, Hsla, InteractiveElement, IntoElement, MouseButton,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, div,
};
use notoplus_domain::filters::{monday_of_week, project_color_hex};
use notoplus_domain::i18n::{DesktopStrings, WidgetStrings};
use notoplus_domain::lunar::format_lunar_badge;
use notoplus_domain::models::{LocaleMode, Priority, ProjectRecord, TaskRecord};
use notoplus_domain::tasks_ops::{project_date_span, task_date_span};

const TREE_COL_WIDTH: f32 = 268.0;
const PROJECT_ROW_HEIGHT: f32 = 54.0;
const TASK_ROW_HEIGHT: f32 = 60.0;
const INBOX_COLLAPSE_KEY: &str = "__gantt_inbox__";

struct GanttWindow {
    start: NaiveDate,
    end: NaiveDate,
    days: Vec<NaiveDate>,
    today: NaiveDate,
    today_idx: Option<usize>,
    scale: GanttScale,
}

impl GanttWindow {
    fn build(anchor: NaiveDate, scale: GanttScale, today: NaiveDate) -> Self {
        let start = monday_of_week(anchor);
        let count: u64 = match scale {
            GanttScale::Day => 14,
            GanttScale::Week => 28,
        };
        let days: Vec<NaiveDate> = (0..count).map(|d| start + Days::new(d)).collect();
        let end = *days.last().unwrap_or(&start);
        let today_idx = days.iter().position(|&d| d == today);
        Self {
            start,
            end,
            days,
            today,
            today_idx,
            scale,
        }
    }

    fn total_days_f32(&self) -> f32 {
        f32::from(u16::try_from(self.days.len()).unwrap_or(14)).max(1.0)
    }

    /// Maps an inclusive `(span_start, span_end)` onto `(left_ratio, width_ratio, clipped_left, clipped_right)`.
    fn span_ratios(
        &self,
        span_start: NaiveDate,
        span_end: NaiveDate,
    ) -> Option<(f32, f32, bool, bool)> {
        if span_end < self.start || span_start > self.end {
            return None;
        }
        let clipped_left = span_start < self.start;
        let clipped_right = span_end > self.end;
        let vis_start = span_start.max(self.start);
        let vis_end = span_end.min(self.end);
        let start_off = usize::try_from((vis_start - self.start).num_days()).unwrap_or(0);
        let span_days = usize::try_from((vis_end - vis_start).num_days() + 1).unwrap_or(1);
        let total = self.total_days_f32();
        let left = f32::from(u16::try_from(start_off).unwrap_or(0)) / total;
        let width = f32::from(u16::try_from(span_days).unwrap_or(1)) / total;
        Some((left, width, clipped_left, clipped_right))
    }
}

fn is_weekend(day: NaiveDate) -> bool {
    matches!(day.weekday(), Weekday::Sat | Weekday::Sun)
}

fn weekday_short(day: NaiveDate, wstrings: &WidgetStrings) -> &'static str {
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

fn render_gantt_month_strip(win: &GanttWindow, locale: LocaleMode, p: NotoPalette) -> AnyElement {
    let mut groups: Vec<(u32, i32, usize)> = Vec::new();
    for &d in &win.days {
        if let Some(last) = groups.last_mut()
            && last.0 == d.month()
            && last.1 == d.year()
        {
            last.2 += 1;
        } else {
            groups.push((d.month(), d.year(), 1));
        }
    }
    let total = win.total_days_f32();
    let mut row = div()
        .w_full()
        .h(px(22.))
        .border_b_1()
        .border_color(p.hairline)
        .flex();
    for (m, y, cnt) in groups {
        let ratio = f32::from(u16::try_from(cnt).unwrap_or(1)) / total;
        row = row.child(
            div()
                .w(gpui::relative(ratio))
                .h_full()
                .px(px(8.))
                .border_r_1()
                .border_color(p.hairline)
                .flex()
                .items_center()
                .text_size(px(11.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(format!("{} {y}", month_short_label(m, locale))),
        );
    }
    row.into_any_element()
}

fn render_gantt_day_strip(
    shell: &NotoShell,
    win: &GanttWindow,
    wstrings: &WidgetStrings,
    p: NotoPalette,
) -> AnyElement {
    let show_lunar = shell.prefs.task_view_prefs.show_lunar_calendar;
    let is_day_scale = win.scale == GanttScale::Day;
    let mut row = div().w_full().h(px(36.)).flex();

    for &day in &win.days {
        let is_today = day == win.today;
        let is_wknd = is_weekend(day);
        let is_mon = day.weekday() == Weekday::Mon;
        let bg = if is_today {
            p.primary_soft()
        } else if is_wknd {
            p.muted.opacity(0.55)
        } else {
            gpui::transparent_black()
        };
        let fg_main = if is_today {
            p.readable_accent
        } else {
            p.heading_fg()
        };
        let fg_sub = if is_today {
            p.readable_accent
        } else {
            p.muted_fg
        };

        let mut cell = div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .bg(bg)
            .border_r_1()
            .border_color(if !is_day_scale && is_mon {
                p.border
            } else {
                p.hairline
            })
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                div()
                    .text_size(px(if is_day_scale { 13.5 } else { 12. }))
                    .font_weight(if is_today || is_mon {
                        FontWeight::BOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(fg_main)
                    .child(format!("{:02}", day.day())),
            );
        if is_day_scale {
            let sub = if show_lunar {
                format!(
                    "{} {}",
                    weekday_short(day, wstrings),
                    format_lunar_badge(day)
                )
            } else {
                weekday_short(day, wstrings).to_string()
            };
            cell = cell.child(div().text_size(px(11.5)).text_color(fg_sub).child(sub));
        } else if is_mon {
            cell = cell.child(
                div()
                    .text_size(px(10.5))
                    .text_color(fg_sub)
                    .child(weekday_short(day, wstrings)),
            );
        }
        row = row.child(cell);
    }
    row.into_any_element()
}

fn render_gantt_header(
    shell: &NotoShell,
    win: &GanttWindow,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .w_full()
        .h(px(58.))
        .border_b_1()
        .border_color(p.border)
        .bg(p.paper())
        .flex()
        .flex_shrink_0()
        .child(
            div()
                .w(px(TREE_COL_WIDTH))
                .flex_shrink_0()
                .h_full()
                .px(px(12.))
                .border_r_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.heading_fg())
                        .child(strings.gantt_projects_tasks_col),
                )
                .child(with_tooltip(
                    arke_icon_btn("gantt-new-proj", 24.0, false, p)
                        .on_click(cx.listener(|this, _, _, c| {
                            this.open_create_project_modal(c);
                        }))
                        .child(svg_icon("icons/plus.svg", 13.0, p.muted_fg)),
                    strings.settings_add_project_short,
                )),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .flex()
                .flex_col()
                .child(render_gantt_month_strip(win, shell.locale, p))
                .child(render_gantt_day_strip(shell, win, wstrings, p)),
        )
        .into_any_element()
}

fn render_gantt_track_bg(win: &GanttWindow, p: NotoPalette) -> AnyElement {
    let is_day_scale = win.scale == GanttScale::Day;
    let mut bg_cols = div().absolute().inset_0().flex();
    for &day in &win.days {
        let is_today = day == win.today;
        let is_wknd = is_weekend(day);
        let is_mon = day.weekday() == Weekday::Mon;
        bg_cols = bg_cols.child(
            div()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .bg(if is_today {
                    p.primary.opacity(if p.is_dark { 0.08 } else { 0.045 })
                } else if is_wknd {
                    p.muted.opacity(0.35)
                } else {
                    gpui::transparent_black()
                })
                .border_r_1()
                .border_color(if !is_day_scale && is_mon {
                    p.border.opacity(0.7)
                } else {
                    p.hairline
                }),
        );
    }

    let mut wrapper = div().absolute().inset_0().child(bg_cols);
    if let Some(t_idx) = win.today_idx {
        let ratio = (f32::from(u16::try_from(t_idx).unwrap_or(0)) + 0.5) / win.total_days_f32();
        wrapper = wrapper.child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(gpui::relative(ratio))
                .w(px(1.5))
                .bg(p.primary.opacity(0.65)),
        );
    }
    wrapper.into_any_element()
}

fn render_gantt_jump_pill(
    id: SharedString,
    target_date: NaiveDate,
    is_before: bool,
    accent: Option<Hsla>,
    p: NotoPalette,
    df: notoplus_domain::models::DateFormatMode,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let label = if is_before {
        format!("← {}", df.format_short_day_month(target_date))
    } else {
        format!("{} →", df.format_short_day_month(target_date))
    };
    let (bg, border, hover_bg, fg) = accent.map_or_else(
        || (p.muted, p.hairline, p.wash_strong(), p.muted_fg),
        |c| {
            (
                c.opacity(if p.is_dark { 0.18 } else { 0.10 }),
                c.opacity(0.35),
                c.opacity(if p.is_dark { 0.28 } else { 0.18 }),
                p.body_fg(),
            )
        },
    );
    div()
        .id(id)
        .absolute()
        .top(px(7.))
        .when(is_before, |el| el.left(px(8.)))
        .when(!is_before, |el| el.right(px(8.)))
        .h(px(22.))
        .px(px(8.))
        .rounded(px(999.))
        .bg(bg)
        .border_1()
        .border_color(border)
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .on_click(cx.listener(move |this, _, _, c| {
            this.tasks_ui.selected_date = target_date;
            c.notify();
        }))
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .child(label)
        .into_any_element()
}

fn render_gantt_project_bar(
    shell: &NotoShell,
    project: &ProjectRecord,
    all_proj_tasks: &[&TaskRecord],
    win: &GanttWindow,
    proj_col: Hsla,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let p = shell.current_palette();
    let (ps, pe, is_explicit) = project_date_span(project, all_proj_tasks)?;
    let df = shell.prefs.date_format;
    let pid_click = project.id.clone();

    let Some((left, width, clip_l, clip_r)) = win.span_ratios(ps, pe) else {
        return Some(render_gantt_jump_pill(
            SharedString::from(format!("gantt-p-jump-{}", project.id)),
            ps,
            pe < win.start,
            Some(proj_col),
            p,
            df,
            cx,
        ));
    };

    let (done, total) = shell.tasks_ui.derived_cache.project_progress(&project.id);
    let pct = if total > 0 {
        f32::from(u16::try_from(done).unwrap_or(0))
            / f32::from(u16::try_from(total).unwrap_or(1)).max(1.0)
    } else {
        0.0
    };
    let pct_int = done
        .saturating_mul(100)
        .checked_div(total)
        .unwrap_or(0)
        .min(100);
    let span_text = if pe > ps {
        format!(
            "{} – {}",
            df.format_short_day_month(ps),
            df.format_short_day_month(pe)
        )
    } else {
        df.format_short_day_month(ps)
    };
    let label = if total > 0 {
        format!("{span_text} · {pct_int}% ({done}/{total})")
    } else {
        span_text
    };

    Some(
        div()
            .absolute()
            .top(px(11.))
            .left(gpui::relative(left))
            .w(gpui::relative(width))
            .h(px(32.))
            .px(px(3.))
            .child(
                div()
                    .id(SharedString::from(format!("gantt-p-bar-{}", project.id)))
                    .relative()
                    .size_full()
                    .overflow_hidden()
                    .when(!clip_l, |el| el.rounded_l(px(6.)))
                    .when(!clip_r, |el| el.rounded_r(px(6.)))
                    .bg(proj_col.opacity(if is_explicit {
                        if p.is_dark { 0.20 } else { 0.12 }
                    } else if p.is_dark {
                        0.13
                    } else {
                        0.07
                    }))
                    .border_1()
                    .border_color(proj_col.opacity(if is_explicit { 0.55 } else { 0.30 }))
                    .cursor_pointer()
                    .hover(move |s| s.border_color(proj_col))
                    .on_click(cx.listener(move |this, _, _, c| {
                        this.open_edit_project_modal(&pid_click, c);
                    }))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left_0()
                            .w(gpui::relative(pct.clamp(0.0, 1.0)))
                            .bg(proj_col.opacity(if p.is_dark { 0.36 } else { 0.24 })),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom_0()
                            .left_0()
                            .h(px(3.))
                            .w(gpui::relative(pct.clamp(0.0, 1.0)))
                            .bg(if total > 0 && done >= total {
                                p.success()
                            } else {
                                proj_col
                            }),
                    )
                    .child(
                        div()
                            .relative()
                            .size_full()
                            .px(px(10.))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(6.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .truncate()
                                    .text_size(px(FS_XS))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.heading_fg())
                                    .child(label),
                            ),
                    ),
            )
            .into_any_element(),
    )
}

fn render_gantt_project_row(
    shell: &NotoShell,
    project: &ProjectRecord,
    all_proj_tasks: &[&TaskRecord],
    win: &GanttWindow,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let proj_col = hsla_from_hex(&project_color_hex(project));
    let collapsed = shell
        .tasks_ui
        .collapsed_gantt_projects
        .contains(&project.id);
    let (done, total) = shell.tasks_ui.derived_cache.project_progress(&project.id);
    let pid_tog = project.id.clone();
    let pid_edit = project.id.clone();

    let header_line = div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .id(SharedString::from(format!("gantt-p-tog-{}", project.id)))
                .size(px(20.))
                .rounded(px(4.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    if !this.tasks_ui.collapsed_gantt_projects.remove(&pid_tog) {
                        this.tasks_ui
                            .collapsed_gantt_projects
                            .insert(pid_tog.clone());
                    }
                    c.notify();
                }))
                .child(svg_icon(
                    if collapsed {
                        "icons/chevron-right.svg"
                    } else {
                        "icons/chevron-down.svg"
                    },
                    12.0,
                    p.muted_fg,
                )),
        )
        .child(svg_icon(
            project_icon_path(project.icon.as_deref()),
            15.0,
            proj_col,
        ))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(project.name.clone()),
        )
        .when(total > 0, |el| {
            el.child(
                div()
                    .text_size(px(12.))
                    .text_color(p.muted_fg)
                    .child(format!("{done}/{total}")),
            )
        })
        .child(with_tooltip(
            div()
                .id(SharedString::from(format!("gantt-p-ed-{}", project.id)))
                .size(px(22.))
                .rounded(px(4.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.open_edit_project_modal(&pid_edit, c);
                }))
                .child(svg_icon("icons/calendar.svg", 13.0, p.muted_fg)),
            strings.board_edit_project_btn,
        ));

    let left_cell = div()
        .w(px(TREE_COL_WIDTH))
        .flex_shrink_0()
        .h_full()
        .px(px(10.))
        .bg(p.lists_bg().opacity(if p.is_dark { 0.72 } else { 0.85 }))
        .border_r_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(4.))
        .child(header_line)
        .children(render_project_mini_progress(done, total, 26.0, proj_col, p));

    let bar = render_gantt_project_bar(shell, project, all_proj_tasks, win, proj_col, cx);

    div()
        .w_full()
        .h(px(PROJECT_ROW_HEIGHT))
        .border_b_1()
        .border_color(p.hairline)
        .flex()
        .child(left_cell)
        .child(
            div()
                .relative()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .child(render_gantt_track_bg(win, p))
                .children(bar),
        )
        .into_any_element()
}

fn render_gantt_unscheduled_pill(
    task_id: &str,
    locale: LocaleMode,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tid_sched = task_id.to_string();
    div()
        .id(SharedString::from(format!("gantt-t-unsched-{task_id}")))
        .absolute()
        .top(px(18.))
        .left(px(10.))
        .h(px(24.))
        .px(px(9.))
        .rounded(px(5.))
        .bg(p.muted)
        .flex()
        .items_center()
        .gap(px(5.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash_strong()))
        .on_click(cx.listener(move |this, _, _, c| {
            this.select_task(Some(tid_sched.clone()), c);
        }))
        .child(svg_icon("icons/calendar.svg", 12.0, p.muted_fg))
        .child(
            div()
                .text_size(px(12.))
                .text_color(p.muted_fg)
                .child(if locale == LocaleMode::Vi {
                    "Chưa đặt ngày"
                } else {
                    "Unscheduled"
                }),
        )
        .into_any_element()
}

fn render_gantt_task_bar(
    shell: &NotoShell,
    task: &TaskRecord,
    win: &GanttWindow,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let accent = task_block_accent(shell, task, p);
    let df = shell.prefs.date_format;
    let Some((ts, te)) = task_date_span(task) else {
        return render_gantt_unscheduled_pill(&task.id, shell.locale, p, cx);
    };

    let Some((left, width, clip_l, clip_r)) = win.span_ratios(ts, te) else {
        return render_gantt_jump_pill(
            SharedString::from(format!("gantt-t-jump-{}", task.id)),
            ts,
            te < win.start,
            None,
            p,
            df,
            cx,
        );
    };

    let selected = shell.tasks_ui.selected_task_id.as_deref() == Some(task.id.as_str());
    let tid_sel = task.id.clone();
    let tid_ctx = task.id.clone();
    let meta = render_task_meta_icons(shell, task, false, accent, true, p);
    let span_hint = (te > ts).then(|| {
        format!(
            "{}–{}",
            df.format_short_day_month(ts),
            df.format_short_day_month(te)
        )
    });
    let subrow = (span_hint.is_some() || meta.is_some()).then(|| {
        div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(8.))
            .overflow_hidden()
            .when_some(span_hint, |el, sh| {
                el.child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.muted_fg)
                        .child(sh),
                )
            })
            .children(meta)
    });

    let bar_inner = div()
        .id(SharedString::from(format!("gantt-t-bar-{}", task.id)))
        .size_full()
        .px(px(10.))
        .py(px(6.))
        .when(!clip_l, |el| el.rounded_bl(px(5.)))
        .when(!clip_r, |el| el.rounded_br(px(5.)))
        .bg(accent.opacity(if task.completed {
            if p.is_dark { 0.11 } else { 0.06 }
        } else if p.is_dark {
            0.22
        } else {
            0.12
        }))
        .border_t_2()
        .border_color(if selected { p.ring } else { accent })
        .overflow_hidden()
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(4.))
        .cursor_pointer()
        .hover(move |s| s.bg(accent.opacity(if p.is_dark { 0.30 } else { 0.20 })))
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
                .truncate()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::SEMIBOLD)
                .line_height(px(18.))
                .text_color(if task.completed {
                    p.muted_fg
                } else {
                    p.heading_fg()
                })
                .when(task.completed, Styled::line_through)
                .child(task.title.clone()),
        )
        .children(subrow);

    let bar_inner = attach_calendar_hover(bar_inner, task.id.clone(), cx);

    div()
        .absolute()
        .top(px(5.))
        .left(gpui::relative(left))
        .w(gpui::relative(width))
        .h(px(50.))
        .px(px(3.))
        .child(bar_inner)
        .into_any_element()
}

fn render_gantt_task_row(
    shell: &NotoShell,
    task: &TaskRecord,
    win: &GanttWindow,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let selected = shell.tasks_ui.selected_task_id.as_deref() == Some(task.id.as_str());
    let prio = task.priority.unwrap_or(Priority::None);
    let prio_col = priority_color(prio, p);
    let tid_sel = task.id.clone();
    let tid_chk = task.id.clone();
    let tid_ctx = task.id.clone();

    let left_cell = div()
        .id(SharedString::from(format!("gantt-t-left-{}", task.id)))
        .w(px(TREE_COL_WIDTH))
        .flex_shrink_0()
        .h_full()
        .pl(px(28.))
        .pr(px(10.))
        .bg(if selected {
            p.selected
        } else {
            gpui::transparent_black()
        })
        .border_r_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .gap(px(7.))
        .cursor_pointer()
        .hover(move |s| if selected { s } else { s.bg(p.wash()) })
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
                .id(SharedString::from(format!("gantt-t-chk-{}", task.id)))
                .size(px(15.))
                .flex_shrink_0()
                .rounded(px(4.))
                .border_1()
                .border_color(if task.completed {
                    p.primary
                } else if prio != Priority::None {
                    prio_col
                } else {
                    p.line_strong()
                })
                .bg(if task.completed {
                    p.primary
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
                .when(task.completed, |el| {
                    el.child(svg_icon("icons/check.svg", 10.0, p.primary_fg))
                }),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .text_size(px(FS_SM))
                .text_color(if task.completed {
                    p.muted_fg
                } else {
                    p.body_fg()
                })
                .when(task.completed, Styled::line_through)
                .child(task.title.clone()),
        );

    div()
        .w_full()
        .h(px(TASK_ROW_HEIGHT))
        .border_b_1()
        .border_color(p.hairline)
        .flex()
        .child(left_cell)
        .child(
            div()
                .relative()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .child(render_gantt_track_bg(win, p))
                .child(render_gantt_task_bar(shell, task, win, p, cx)),
        )
        .into_any_element()
}

fn render_gantt_inbox_header(
    shell: &NotoShell,
    count: usize,
    win: &GanttWindow,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let collapsed = shell
        .tasks_ui
        .collapsed_gantt_projects
        .contains(INBOX_COLLAPSE_KEY);
    div()
        .w_full()
        .h(px(PROJECT_ROW_HEIGHT))
        .border_b_1()
        .border_color(p.hairline)
        .flex()
        .child(
            div()
                .id("gantt-inbox-toggle")
                .w(px(TREE_COL_WIDTH))
                .flex_shrink_0()
                .h_full()
                .px(px(10.))
                .bg(p.lists_bg().opacity(if p.is_dark { 0.72 } else { 0.85 }))
                .border_r_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| {
                    if !this
                        .tasks_ui
                        .collapsed_gantt_projects
                        .remove(INBOX_COLLAPSE_KEY)
                    {
                        this.tasks_ui
                            .collapsed_gantt_projects
                            .insert(INBOX_COLLAPSE_KEY.to_string());
                    }
                    c.notify();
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
                .child(svg_icon("icons/inbox.svg", 15.0, p.muted_fg))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.heading_fg())
                        .child(strings.smart_inbox),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(p.muted_fg)
                        .child(count.to_string()),
                ),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .child(render_gantt_track_bg(win, p)),
        )
        .into_any_element()
}

fn sort_gantt_tasks(tasks: &mut Vec<&TaskRecord>) {
    tasks.sort_by(|a, b| {
        let sa = task_date_span(a).map(|(s, _)| s);
        let sb = task_date_span(b).map(|(s, _)| s);
        match (sa, sb) {
            (Some(da), Some(db)) => da.cmp(&db).then_with(|| {
                a.order
                    .unwrap_or(f64::INFINITY)
                    .total_cmp(&b.order.unwrap_or(f64::INFINITY))
            }),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => a
                .order
                .unwrap_or(f64::INFINITY)
                .total_cmp(&b.order.unwrap_or(f64::INFINITY)),
        }
    });
}

/// Interactive Gantt timeline view integrated inside Calendar View.
pub(crate) fn render_gantt_view(
    shell: &NotoShell,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let today = Local::now().date_naive();
    let win = GanttWindow::build(
        shell.tasks_ui.selected_date,
        shell.tasks_ui.gantt_scale,
        today,
    );
    let show_done = shell.prefs.task_view_prefs.show_completed;

    let mut active_projects: Vec<&ProjectRecord> = shell
        .snapshot
        .projects
        .iter()
        .filter(|pr| pr.status.as_deref() != Some("archived"))
        .collect();
    active_projects.sort_by(|a, b| {
        a.order
            .unwrap_or(f64::INFINITY)
            .total_cmp(&b.order.unwrap_or(f64::INFINITY))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    let root_tasks: Vec<&TaskRecord> = shell
        .snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id.is_none() && !t.is_cancelled() && !t.is_trashed())
        .collect();

    let mut body = div().w_full().flex().flex_col();

    for proj in &active_projects {
        let all_proj_tasks: Vec<&TaskRecord> = root_tasks
            .iter()
            .copied()
            .filter(|t| t.project_id.as_deref() == Some(proj.id.as_str()))
            .collect();
        body = body.child(render_gantt_project_row(
            shell,
            proj,
            &all_proj_tasks,
            &win,
            strings,
            p,
            cx,
        ));
        if !shell.tasks_ui.collapsed_gantt_projects.contains(&proj.id) {
            let mut visible_tasks: Vec<&TaskRecord> = all_proj_tasks
                .into_iter()
                .filter(|t| show_done || !t.completed)
                .collect();
            sort_gantt_tasks(&mut visible_tasks);
            for task in visible_tasks {
                body = body.child(render_gantt_task_row(shell, task, &win, p, cx));
            }
        }
    }

    let mut inbox_tasks: Vec<&TaskRecord> = root_tasks
        .iter()
        .copied()
        .filter(|t| {
            t.project_id.is_none() && (show_done || !t.completed) && task_date_span(t).is_some()
        })
        .collect();
    if !inbox_tasks.is_empty() {
        sort_gantt_tasks(&mut inbox_tasks);
        body = body.child(render_gantt_inbox_header(
            shell,
            inbox_tasks.len(),
            &win,
            strings,
            p,
            cx,
        ));
        if !shell
            .tasks_ui
            .collapsed_gantt_projects
            .contains(INBOX_COLLAPSE_KEY)
        {
            for task in inbox_tasks {
                body = body.child(render_gantt_task_row(shell, task, &win, p, cx));
            }
        }
    }

    div()
        .flex_1()
        .min_h(px(0.))
        .w_full()
        .flex()
        .flex_col()
        .child(render_gantt_header(shell, &win, strings, wstrings, p, cx))
        .child(
            div()
                .id("gantt-body-scroll")
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .overflow_y_scroll()
                .child(body),
        )
        .into_any_element()
}
