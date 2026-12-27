use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::StatsChartMode;
use crate::shell::ui_kit::{
    arke_segment_item, arke_segmented_track, heading_text, orbi_pastel_pill, orbi_progress_bar,
    view_toolbar,
};
use crate::theme::px;
use crate::theme::{FS_DISPLAY_XS, FS_SM, FS_XS, NotoPalette, priority_pill_colors};
use gpui::{
    AnyElement, Context, Hsla, InteractiveElement, IntoElement, ParentElement, PathBuilder,
    SharedString, StatefulInteractiveElement, Styled, canvas, div, point,
};
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::Priority;
use notoplus_domain::tasks_analytics::{StatisticsBucket, StatisticsRange};

const PLOT_HEIGHT: f32 = 150.0;

fn arke_kpi_card(
    icon: &'static str,
    label: &'static str,
    value: impl Into<SharedString>,
    sub_value: Option<String>,
    accent: Hsla,
    accent_bg: Hsla,
    p: NotoPalette,
) -> AnyElement {
    let mut val_row = div().flex().items_baseline().gap(px(4.)).child(
        div()
            .text_size(px(FS_DISPLAY_XS))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(p.heading_fg())
            .child(value.into()),
    );
    if let Some(sub) = sub_value {
        val_row = val_row.child(
            div()
                .text_size(px(FS_XS))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(p.muted_fg)
                .child(sub),
        );
    }

    div()
        .flex_1()
        .min_w(px(150.))
        .px(px(14.))
        .py(px(12.))
        .rounded(px(10.))
        .bg(p.elevated_bg())
        .border_1()
        .border_color(p.hairline)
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
                        .text_size(px(FS_SM))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(p.muted_fg)
                        .child(label),
                )
                .child(
                    div()
                        .size(px(26.))
                        .rounded(px(6.))
                        .bg(accent_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg_icon(icon, 14.0, accent)),
                ),
        )
        .child(val_row)
        .into_any_element()
}

fn count_to_f32(n: usize) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(u16::MAX))
}

fn legend_dot(label: &'static str, color: Hsla, p: NotoPalette) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .child(div().size(px(8.)).rounded(px(999.)).bg(color))
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(label),
        )
        .into_any_element()
}

/// Exact Tauri `StatisticsView` header: left `[icon] Statistics`, right `[Range track] [Bar | Line track]`.
fn render_stats_header(
    active_range: StatisticsRange,
    chart_mode: StatsChartMode,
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

    let left = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(svg_icon("icons/chart-pie.svg", 18.0, p.heading_fg()))
        .child(heading_text(strings.task_nav_statistics, p))
        .into_any_element();

    let right = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(arke_segmented_track(p).children(ranges.map(|(id, lbl, r)| {
            arke_segment_item(id, None, lbl, active_range == r, p).on_click(cx.listener(
                move |this, _, _, inner_cx| {
                    this.tasks_ui.stats_range = r;
                    this.refresh_view_cache();
                    inner_cx.notify();
                },
            ))
        })))
        .child(
            arke_segmented_track(p)
                .child(
                    arke_segment_item(
                        "stats-mode-bar",
                        None,
                        strings.stats_chart_bar,
                        chart_mode == StatsChartMode::Bar,
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, inner_cx| {
                        this.tasks_ui.stats_chart_mode = StatsChartMode::Bar;
                        inner_cx.notify();
                    })),
                )
                .child(
                    arke_segment_item(
                        "stats-mode-line",
                        None,
                        strings.stats_chart_line,
                        chart_mode == StatsChartMode::Line,
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, inner_cx| {
                        this.tasks_ui.stats_chart_mode = StatsChartMode::Line;
                        inner_cx.notify();
                    })),
                ),
        )
        .into_any_element();

    view_toolbar(left, right, p)
}

fn bar_height(val: usize, max_val: usize) -> f32 {
    if val == 0 {
        return 0.0;
    }
    ((count_to_f32(val) / count_to_f32(max_val.max(1))) * PLOT_HEIGHT).clamp(3.0, PLOT_HEIGHT)
}

fn should_show_x_label(idx: usize, total: usize) -> bool {
    if total <= 14 {
        return true;
    }
    idx == 0 || idx + 1 == total || idx.is_multiple_of(5)
}

fn render_stats_bar_column(
    b_idx: usize,
    total_buckets: usize,
    bucket: &StatisticsBucket,
    max_bucket: usize,
    hovered: Option<usize>,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let h_done = bar_height(bucket.completed, max_bucket);
    let h_created = bar_height(bucket.created, max_bucket);
    let h_overdue = bar_height(bucket.overdue, max_bucket);
    let is_hov = hovered == Some(b_idx);
    let bar_w = if total_buckets > 14 { 4.0 } else { 6.0 };
    let show_lbl = should_show_x_label(b_idx, total_buckets);

    div()
        .id(SharedString::from(format!("stats-b-{b_idx}")))
        .flex_1()
        .min_w(px(if total_buckets > 14 { 20.0 } else { 26.0 }))
        .h(px(PLOT_HEIGHT + 22.0))
        .rounded(px(4.))
        .bg(if is_hov {
            p.hover
        } else {
            gpui::transparent_black()
        })
        .flex()
        .flex_col()
        .items_center()
        .justify_end()
        .cursor_pointer()
        .on_hover(cx.listener(move |this, is_over: &bool, _, inner_cx| {
            this.tasks_ui.stats_hover_bucket = is_over.then_some(b_idx);
            inner_cx.notify();
        }))
        .child(
            div()
                .h(px(PLOT_HEIGHT))
                .flex()
                .items_end()
                .gap(px(2.))
                .child(
                    div()
                        .w(px(bar_w))
                        .h(px(h_done))
                        .rounded_t(px(3.))
                        .bg(p.primary),
                )
                .child(
                    div()
                        .w(px(bar_w))
                        .h(px(h_created))
                        .rounded_t(px(3.))
                        .bg(p.teal()),
                )
                .child(
                    div()
                        .w(px(bar_w))
                        .h(px(h_overdue))
                        .rounded_t(px(3.))
                        .bg(p.warning()),
                ),
        )
        .child(
            div()
                .h(px(22.))
                .flex()
                .items_center()
                .text_size(px(11.5))
                .text_color(p.muted_fg)
                .child(if show_lbl {
                    bucket.label.clone()
                } else {
                    String::new()
                }),
        )
        .into_any_element()
}

fn paint_series_polyline(
    values: &[usize],
    max_bucket: usize,
    bounds: gpui::Bounds<gpui::Pixels>,
    color: Hsla,
    window: &mut gpui::Window,
) {
    if values.is_empty() {
        return;
    }
    let left = f32::from(bounds.origin.x);
    let top = f32::from(bounds.origin.y);
    let width = f32::from(bounds.size.width).max(1.0);
    let height = f32::from(bounds.size.height).max(1.0);
    let count = values.len();
    let max_f = count_to_f32(max_bucket.max(1));
    let step = width / count_to_f32(count).max(1.0);

    let zoom = crate::theme::current_ui_zoom();
    let pad = 3.0 * zoom;
    let pts: Vec<(f32, f32)> = values
        .iter()
        .enumerate()
        .map(|(idx, &val)| {
            let x = left + step * (count_to_f32(idx) + 0.5);
            let ratio = (count_to_f32(val) / max_f).clamp(0.0, 1.0);
            let y = top + (height - pad * 2.0) * (1.0 - ratio) + pad;
            (x, y)
        })
        .collect();

    if pts.len() >= 2 {
        let mut pb = PathBuilder::stroke(gpui::px(2.0 * zoom));
        pb.move_to(point(gpui::px(pts[0].0), gpui::px(pts[0].1)));
        for &(x, y) in &pts[1..] {
            pb.line_to(point(gpui::px(x), gpui::px(y)));
        }
        if let Ok(path) = pb.build() {
            window.paint_path(path, color);
        }
    }
    let dot_r = 3.0 * zoom;
    for (x, y) in pts {
        let dot_bounds = gpui::Bounds::new(
            point(gpui::px(x - dot_r), gpui::px(y - dot_r)),
            gpui::size(gpui::px(dot_r * 2.0), gpui::px(dot_r * 2.0)),
        );
        window.paint_quad(
            gpui::fill(dot_bounds, color).corner_radii(gpui::Corners::all(gpui::px(999.0))),
        );
    }
}

fn render_stats_line_canvas(
    buckets: &[StatisticsBucket],
    max_bucket: usize,
    hovered: Option<usize>,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let total = buckets.len();
    let done_vals: Vec<usize> = buckets.iter().map(|b| b.completed).collect();
    let created_vals: Vec<usize> = buckets.iter().map(|b| b.created).collect();
    let overdue_vals: Vec<usize> = buckets.iter().map(|b| b.overdue).collect();
    let col_done = p.primary;
    let col_created = p.teal();
    let col_overdue = p.warning();

    let line_layer = canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            paint_series_polyline(&created_vals, max_bucket, bounds, col_created, window);
            paint_series_polyline(&done_vals, max_bucket, bounds, col_done, window);
            paint_series_polyline(&overdue_vals, max_bucket, bounds, col_overdue, window);
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .right_0()
    .h(px(PLOT_HEIGHT));

    let mut hover_cols = div().w_full().h(px(PLOT_HEIGHT + 22.0)).flex().items_end();
    for (b_idx, bucket) in buckets.iter().enumerate() {
        let is_hov = hovered == Some(b_idx);
        let show_lbl = should_show_x_label(b_idx, total);
        hover_cols = hover_cols.child(
            div()
                .id(SharedString::from(format!("stats-l-{b_idx}")))
                .flex_1()
                .min_w(px(if total > 14 { 20.0 } else { 26.0 }))
                .h_full()
                .bg(if is_hov {
                    p.hover.opacity(0.45)
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .flex_col()
                .items_center()
                .justify_end()
                .cursor_pointer()
                .on_hover(cx.listener(move |this, is_over: &bool, _, inner_cx| {
                    this.tasks_ui.stats_hover_bucket = is_over.then_some(b_idx);
                    inner_cx.notify();
                }))
                .child(
                    div()
                        .h(px(22.))
                        .flex()
                        .items_center()
                        .text_size(px(11.5))
                        .text_color(p.muted_fg)
                        .child(if show_lbl {
                            bucket.label.clone()
                        } else {
                            String::new()
                        }),
                ),
        );
    }

    div()
        .relative()
        .w_full()
        .min_w(px(if total > 14 {
            count_to_f32(total) * 22.0
        } else {
            0.0
        }))
        .h(px(PLOT_HEIGHT + 22.0))
        .child(hover_cols)
        .child(line_layer)
        .into_any_element()
}

fn render_stats_chart_grid(plot: AnyElement, max_bucket: usize, p: NotoPalette) -> AnyElement {
    let mid_label = if max_bucket <= 1 {
        String::new()
    } else {
        (max_bucket / 2).to_string()
    };
    let y_axis = div()
        .w(px(28.))
        .h(px(PLOT_HEIGHT))
        .flex()
        .flex_col()
        .justify_between()
        .items_end()
        .pr(px(4.))
        .child(
            div()
                .text_size(px(11.5))
                .text_color(p.muted_fg)
                .child(max_bucket.to_string()),
        )
        .child(
            div()
                .text_size(px(11.5))
                .text_color(p.muted_fg)
                .child(mid_label),
        )
        .child(div().text_size(px(11.5)).text_color(p.muted_fg).child("0"));

    div()
        .relative()
        .w_full()
        .flex()
        .items_start()
        .gap(px(6.))
        .child(y_axis)
        .child(
            div()
                .id("stats-plot-hscroll")
                .flex_1()
                .min_w(px(0.))
                .overflow_x_scroll()
                .relative()
                .child(
                    div()
                        .absolute()
                        .top(px(0.))
                        .left_0()
                        .right_0()
                        .h(px(1.))
                        .bg(p.border.opacity(0.45)),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(PLOT_HEIGHT / 2.0))
                        .left_0()
                        .right_0()
                        .h(px(1.))
                        .bg(p.border.opacity(0.45)),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(PLOT_HEIGHT))
                        .left_0()
                        .right_0()
                        .h(px(1.))
                        .bg(p.border.opacity(0.6)),
                )
                .child(plot),
        )
        .into_any_element()
}

fn render_stats_chart(
    shell: &NotoShell,
    stats: &notoplus_domain::tasks_analytics::TaskStatisticsSummary,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let max_bucket = stats
        .buckets
        .iter()
        .map(|b| b.completed.max(b.created).max(b.overdue))
        .max()
        .unwrap_or(1)
        .max(1);
    let chart_mode = shell.tasks_ui.stats_chart_mode;
    let hovered = shell.tasks_ui.stats_hover_bucket;
    let total_buckets = stats.buckets.len();

    let plot: AnyElement = match chart_mode {
        StatsChartMode::Bar => {
            let mut cols = div()
                .w_full()
                .min_w(px(if total_buckets > 14 {
                    count_to_f32(total_buckets) * 22.0
                } else {
                    0.0
                }))
                .flex()
                .items_end()
                .gap(px(2.))
                .h(px(PLOT_HEIGHT + 22.0));
            for (b_idx, bucket) in stats.buckets.iter().enumerate() {
                cols = cols.child(render_stats_bar_column(
                    b_idx,
                    total_buckets,
                    bucket,
                    max_bucket,
                    hovered,
                    p,
                    cx,
                ));
            }
            cols.into_any_element()
        }
        StatsChartMode::Line => {
            render_stats_line_canvas(&stats.buckets, max_bucket, hovered, p, cx)
        }
    };

    let readout_text = hovered.and_then(|idx| stats.buckets.get(idx)).map_or_else(
        || strings.stats_hover_hint.to_string(),
        |b| {
            format!(
                "{}: {}: {} • {}: {} • {}: {}",
                b.label,
                strings.stats_completed_label,
                b.completed,
                strings.stats_total_label,
                b.created,
                strings.task_nav_overdue,
                b.overdue
            )
        },
    );
    let readout_bar = div()
        .h(px(30.))
        .px(px(12.))
        .rounded(px(8.))
        .bg(if hovered.is_some() {
            p.primary_soft()
        } else {
            p.column_bg()
        })
        .flex()
        .items_center()
        .text_size(px(FS_XS))
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(if hovered.is_some() {
            p.primary
        } else {
            p.muted_fg
        })
        .child(readout_text);

    div()
        .py(px(14.))
        .border_b_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(p.heading_fg())
                        .child(strings.stats_activity_trend),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .child(legend_dot(strings.stats_completed_label, p.primary, p))
                        .child(legend_dot(strings.stats_total_label, p.teal(), p))
                        .child(legend_dot(strings.task_nav_overdue, p.warning(), p)),
                ),
        )
        .child(readout_bar)
        .child(render_stats_chart_grid(plot, max_bucket, p))
        .into_any_element()
}

fn render_stats_project_breakdown(
    projects: &[notoplus_domain::tasks_analytics::ProjectStatRow],
    strings: &DesktopStrings,
    p: NotoPalette,
) -> AnyElement {
    let mut card = div()
        .flex_1()
        .min_w(px(280.))
        .py(px(12.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(strings.stats_by_project),
        );
    for pr in projects {
        card = card.child(
            div()
                .py(px(8.))
                .border_t_1()
                .border_color(p.border_subtle())
                .flex()
                .items_center()
                .justify_between()
                .gap(px(14.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(p.heading_fg())
                        .child(pr.project_name.clone()),
                )
                .child(
                    div()
                        .w(px(130.))
                        .child(orbi_progress_bar(pr.completed, pr.total, p)),
                ),
        );
    }
    card.into_any_element()
}

pub(crate) fn render_statistics_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let stats = &shell.tasks_ui.derived_cache.stats;

    let mut prio_rows = div().flex().flex_wrap().gap(px(8.));
    for row in &stats.by_priority {
        let name = match row.priority {
            Priority::Urgent => wstrings.priority_urgent,
            Priority::High => wstrings.priority_high,
            Priority::Medium => wstrings.priority_medium,
            Priority::Low => wstrings.priority_low,
            Priority::None => wstrings.priority_none,
        };
        let (fg, bg) = priority_pill_colors(row.priority, p);
        prio_rows = prio_rows.child(orbi_pastel_pill(format!("{name}: {}", row.count), fg, bg));
    }

    let prio_card = div()
        .w(px(280.))
        .flex_shrink_0()
        .py(px(12.))
        .pl(px(18.))
        .border_l_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(strings.stats_by_priority),
        )
        .child(prio_rows);

    let proj_card = render_stats_project_breakdown(&stats.by_project, strings, p);

    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .child(render_stats_header(
            shell.tasks_ui.stats_range,
            shell.tasks_ui.stats_chart_mode,
            strings,
            p,
            cx,
        ))
        .child(
            div()
                .id("stats-body-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .px(px(20.))
                .py(px(16.))
                .pb(px(76.))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(18.))
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_wrap()
                                .gap(px(12.))
                                .child(arke_kpi_card(
                                    "icons/check.svg",
                                    strings.stats_completed_label,
                                    stats.completed_tasks.to_string(),
                                    Some(format!("/{}", stats.total_tasks)),
                                    p.success(),
                                    p.success_soft(),
                                    p,
                                ))
                                .child(arke_kpi_card(
                                    "icons/timeline.svg",
                                    strings.stats_total_label,
                                    stats.total_tasks.to_string(),
                                    None,
                                    p.primary,
                                    p.primary_soft(),
                                    p,
                                ))
                                .child(arke_kpi_card(
                                    "icons/chart-pie.svg",
                                    strings.stats_rate_label,
                                    format!("{}%", stats.completion_rate_pct),
                                    None,
                                    p.warning(),
                                    p.warning_soft(),
                                    p,
                                ))
                                .child(arke_kpi_card(
                                    "icons/alert-circle.svg",
                                    strings.task_nav_overdue,
                                    stats.overdue_tasks.to_string(),
                                    None,
                                    p.destructive,
                                    p.destructive_soft(),
                                    p,
                                )),
                        )
                        .child(render_stats_chart(shell, stats, strings, p, cx))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_start()
                                .gap(px(16.))
                                .child(proj_card)
                                .child(prio_card),
                        ),
                ),
        )
        .into_any_element()
}
