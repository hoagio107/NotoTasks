use crate::shell::NotoShell;
use crate::shell::sidebar::{heading_text, pill_chip, svg_icon};
use crate::theme::{FS_LG, FS_SM, FS_XS, NotoPalette};
use chrono::Local;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::Priority;
use notoplus_domain::tasks_analytics::{StatisticsRange, compute_task_statistics};

fn kpi_box(label: &'static str, value: impl Into<SharedString>, p: NotoPalette) -> AnyElement {
    div()
        .flex_1()
        .min_w(px(140.))
        .p(px(12.))
        .rounded(px(10.))
        .bg(p.card)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(label),
        )
        .child(
            div()
                .text_size(px(FS_LG))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(p.foreground)
                .child(value.into()),
        )
        .into_any_element()
}

fn count_to_f32(n: usize) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(u16::MAX))
}

fn render_stats_header(
    active_range: StatisticsRange,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let ranges = [
        ("stats-7d", strings.stats_range_7d, StatisticsRange::Days7),
        (
            "stats-30d",
            strings.stats_range_30d,
            StatisticsRange::Days30,
        ),
        (
            "stats-mo",
            strings.stats_range_month,
            StatisticsRange::ThisMonth,
        ),
        (
            "stats-yr",
            strings.stats_range_year,
            StatisticsRange::ThisYear,
        ),
    ];

    div()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(svg_icon("icons/chart-pie.svg", 18.0, p.foreground))
                .child(heading_text(strings.task_nav_statistics, p)),
        )
        .child(
            div()
                .flex()
                .gap(px(6.))
                .children(ranges.map(|(id, lbl, r)| {
                    let active = active_range == r;
                    div()
                        .id(id)
                        .h(px(28.))
                        .px(px(10.))
                        .rounded(px(6.))
                        .bg(if active { p.primary } else { p.card })
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            this.tasks_ui.stats_range = r;
                            inner_cx.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(if active { p.primary_fg } else { p.foreground })
                                .child(lbl),
                        )
                })),
        )
        .into_any_element()
}

fn render_stats_chart(
    stats: &notoplus_domain::tasks_analytics::TaskStatisticsSummary,
    strings: &DesktopStrings,
    p: NotoPalette,
) -> AnyElement {
    let max_bucket = stats
        .buckets
        .iter()
        .map(|b| b.completed.max(b.created).max(b.overdue))
        .max()
        .unwrap_or(1)
        .max(1);

    let mut bars = div().w_full().flex().items_end().gap(px(6.)).h(px(120.));
    for bucket in stats
        .buckets
        .iter()
        .rev()
        .take(12)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        let ratio = count_to_f32(bucket.completed.max(bucket.created)) / count_to_f32(max_bucket);
        let bar_h = (ratio * 84.0).max(6.0);
        bars = bars.child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_end()
                .gap(px(4.))
                .child(div().w(px(16.)).h(px(bar_h)).rounded(px(4.)).bg(p.primary))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(bucket.label.clone()),
                ),
        );
    }

    div()
        .p(px(14.))
        .rounded(px(10.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(strings.stats_activity_trend),
        )
        .child(bars)
        .into_any_element()
}

pub(crate) fn render_statistics_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let stats = compute_task_statistics(&shell.snapshot, shell.tasks_ui.stats_range, today, now_ms);

    let mut prio_rows = div().flex().flex_wrap().gap(px(8.));
    for row in &stats.by_priority {
        let name = match row.priority {
            Priority::Urgent => wstrings.priority_urgent,
            Priority::High => wstrings.priority_high,
            Priority::Medium => wstrings.priority_medium,
            Priority::Low => wstrings.priority_low,
            Priority::None => wstrings.priority_none,
        };
        prio_rows = prio_rows.child(pill_chip(format!("{name}: {}", row.count), p));
    }

    let mut proj_rows = div().flex().flex_col().gap(px(6.));
    for pr in &stats.by_project {
        proj_rows = proj_rows.child(
            div()
                .px(px(10.))
                .py(px(8.))
                .rounded(px(8.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(pr.project_name.clone()),
                )
                .child(pill_chip(format!("{}/{}", pr.completed, pr.total), p)),
        );
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(render_stats_header(
            shell.tasks_ui.stats_range,
            strings,
            p,
            cx,
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(10.))
                .child(kpi_box(
                    strings.stats_total_label,
                    stats.total_tasks.to_string(),
                    p,
                ))
                .child(kpi_box(
                    strings.stats_completed_label,
                    stats.completed_tasks.to_string(),
                    p,
                ))
                .child(kpi_box(
                    strings.stats_rate_label,
                    format!("{}%", stats.completion_rate_pct),
                    p,
                ))
                .child(kpi_box(
                    strings.task_nav_overdue,
                    stats.overdue_tasks.to_string(),
                    p,
                )),
        )
        .child(render_stats_chart(&stats, strings, p))
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(strings.stats_by_priority),
        )
        .child(prio_rows)
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(strings.stats_by_project),
        )
        .child(proj_rows)
        .into_any_element()
}
