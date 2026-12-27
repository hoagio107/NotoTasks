//! Secondary organization views matching GPUI 1:1 on Smooth frosted glass:
//! Recurring (partitioned Active/Ended + expandable concrete & 3 upcoming virtual occurrences),
//! Tags Manager (header search + 4-option sort dropdown + 425px Edit Tag Modal + Confirm Delete),
//! Statistics (4 KPIs w/ icons, 3-series Bar & Line Activity Trend w/ hover readout, 2-col Project/Priority),
//! and Completed / Won't Do / Trash views (reverse-chronological sort, empty heroes, Restore/Purge).

use crate::actions::Action;
use crate::copy::copy_for;
use crate::modal_state::StatsChartMode;
use crate::state::{AppState, InputTarget};
use crate::views::count_f32;
use crate::views::pickers::render_palette_40_grid;
use crate::views::tasks_list::{
    FERN_HEADER_HEIGHT, deterministic_tag_color, priority_ring_color, render_fern_header,
    render_toolbar_more_button,
};
use chrono::Local;
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, HitSpot, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, checkbox_square, draw_card_14, draw_popover_surface, icon_button, pill_button,
    progress_bar_4px, segmented_control, text_input_box,
};
use notoplus_domain::models::{LocaleMode, Priority, TaskRecord};
use notoplus_domain::recurrence::{format_repeat_summary, local_ms_to_naive_date};
use notoplus_domain::tasks_analytics::{
    StatisticsRange, TagSortOrder, TaskStatisticsSummary, collect_recurring_series_snapshot,
    collect_tag_summaries, compute_task_statistics, partition_recurring_tasks,
};
use notoplus_domain::tasks_ops::trashed_root_tasks;

// ============================================================================
// 1. Recurring View (partition_recurring_tasks + expandable occurrences drawer)
// ============================================================================

pub(crate) fn render_recurring_view(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    rect: Rect,
    viewport_w: f32,
) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let today = Local::now().date_naive();
    let overview = partition_recurring_tasks(&state.snapshot);
    let total_cnt = overview.active.len() + overview.ended.len();

    let mut area = rect;
    let title = format!("{} · {total_cnt}", copy.nav_recurring);
    let mut tb = render_fern_header(
        ui,
        state,
        area.cut_top(FERN_HEADER_HEIGHT),
        &title,
        None,
        242.0,
        viewport_w,
    );
    render_toolbar_more_button(ui, state, tb.cut_right(32.0).center(32.0, 32.0));
    let _ = tb.cut_right(8.0);
    pill_button(
        ui,
        widget_id("rec-grp-status"),
        tb.center(194.0, 30.0),
        Some(icons::LAYER),
        if is_vi {
            "Nhóm theo trạng thái"
        } else {
            "Group by status"
        },
        if state.recurring_group_by_status {
            ButtonTone::Primary
        } else {
            ButtonTone::Secondary
        },
        Action::ToggleRecurringGroupByStatus,
    );

    if total_cnt == 0 {
        let c = area.center(300.0, 120.0);
        let ico = Rect::new(c.cx() - 24.0, c.y, 48.0, 48.0);
        ui.out.draw.circle(
            Point::new(ico.cx(), ico.cy()),
            24.0,
            Some(p.accent_soft),
            None,
        );
        ui.out.draw.icon(ico, icons::REPEAT, 22.0, p.accent);
        ui.out.draw.text(
            Rect::new(c.x, c.y + 60.0, c.w, 24.0),
            if is_vi {
                "Chưa có công việc lặp lại nào"
            } else {
                "No recurring tasks yet"
            },
            TextStyle::new(14.5, FontWeight::SemiBold, p.text).align(TextAlign::Center),
        );
        return;
    }

    let scroll_vp = area.inset(20.0, 8.0);
    let est_h = count_f32(total_cnt) * 60.0
        + count_f32(state.expanded_recurring_series.len()) * 160.0
        + 100.0;
    let sy = ui.register_scroll(widget_id("rec-scroll"), scroll_vp, est_h);
    ui.push_clip(scroll_vp, 0.0);
    let mut y = scroll_vp.y - sy;

    if state.recurring_group_by_status {
        if !overview.active.is_empty() {
            ui.out.draw.text(
                Rect::new(scroll_vp.x, y, scroll_vp.w, 24.0),
                if is_vi {
                    format!("Đang hoạt động ({})", overview.active.len())
                } else {
                    format!("Active Recurring Series ({})", overview.active.len())
                },
                TextStyle::new(12.0, FontWeight::SemiBold, p.accent).tabular(),
            );
            y += 28.0;
            for t in &overview.active {
                y = render_recurring_series_row(ui, state, t, today, scroll_vp.x, y, scroll_vp.w);
            }
            y += 12.0;
        }
        if !overview.ended.is_empty() {
            ui.out.draw.text(
                Rect::new(scroll_vp.x, y, scroll_vp.w, 24.0),
                if is_vi {
                    format!("Đã kết thúc ({})", overview.ended.len())
                } else {
                    format!("Ended Series ({})", overview.ended.len())
                },
                TextStyle::new(12.0, FontWeight::SemiBold, p.muted).tabular(),
            );
            y += 28.0;
            for t in &overview.ended {
                y = render_recurring_series_row(ui, state, t, today, scroll_vp.x, y, scroll_vp.w);
            }
        }
    } else {
        for t in overview.active.iter().chain(overview.ended.iter()) {
            y = render_recurring_series_row(ui, state, t, today, scroll_vp.x, y, scroll_vp.w);
        }
    }
    ui.pop_clip();
}

fn render_recurring_series_row(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    task: &TaskRecord,
    today: chrono::NaiveDate,
    origin_x: f32,
    mut cur_y: f32,
    width: f32,
) -> f32 {
    let pal = ui.palette;
    let snap = collect_recurring_series_snapshot(&state.snapshot, task, today, 3);
    let expanded = state.expanded_recurring_series.contains(&snap.series_id);
    let is_sel = state
        .detail_draft
        .as_ref()
        .is_some_and(|d| d.task_id == task.id);

    let row_r = Rect::new(origin_x, cur_y, width, 44.0);
    let id = widget_id(("rec-row", task.id.as_str()));
    if is_sel {
        ui.out.draw.fill_rect(row_r, 7.0, pal.accent_soft);
    } else if ui.is_hovered(id) {
        ui.out.draw.fill_rect(row_r, 7.0, pal.glow);
    }
    ui.out.draw.line(
        Point::new(row_r.x + 8.0, row_r.bottom()),
        Point::new(row_r.right() - 8.0, row_r.bottom()),
        1.0,
        pal.hairline,
    );

    let mut inner = row_r.inset(8.0, 0.0);
    let chev_r = inner.cut_left(22.0);
    ui.out.draw.icon(
        chev_r,
        if expanded {
            icons::CHEVRON_DOWN
        } else {
            icons::CHEVRON_RIGHT
        },
        10.5,
        pal.muted,
    );
    ui.click_spot(
        widget_id(("rec-exp", task.id.as_str())),
        chev_r,
        Action::ToggleRecurringExpanded(snap.series_id.clone()),
        CursorKind::Hand,
        None,
    );
    checkbox_square(
        ui,
        widget_id(("rec-chk", task.id.as_str())),
        inner.cut_left(24.0),
        task.completed,
        priority_ring_color(&pal, task.priority.unwrap_or(Priority::None)),
        Action::ToggleTaskComplete(task.id.clone()),
    );
    ui.out
        .draw
        .icon(inner.cut_left(18.0), icons::REPEAT, 12.0, pal.accent);
    let _ = inner.cut_left(6.0);

    if let Some(cfg) = &task.repeat_config {
        let sum = format_repeat_summary(cfg, state.prefs.locale);
        let sw = (ui.measure(&sum, 11.0, FontWeight::Medium, false) + 18.0).min(170.0);
        let sr = inner.cut_right(sw).center(sw, 22.0);
        ui.out.draw.fill_rect(sr, 11.0, pal.accent_soft);
        ui.out.draw.text(
            sr,
            sum,
            TextStyle::new(11.0, FontWeight::Medium, pal.accent).align(TextAlign::Center),
        );
        let _ = inner.cut_right(8.0);
    }
    if let Some(ms) = task.scheduled_date.or(task.due_date) {
        let dl = state
            .prefs
            .date_format
            .format_short_day_month(local_ms_to_naive_date(ms));
        let dw = ui.measure(&dl, 11.5, FontWeight::Medium, true) + 8.0;
        ui.out.draw.text(
            inner.cut_right(dw),
            dl,
            TextStyle::new(11.5, FontWeight::Medium, pal.dim)
                .align(TextAlign::Right)
                .tabular(),
        );
        let _ = inner.cut_right(8.0);
    }
    let prog = format!("{}/{}", snap.completed_count, snap.total_spawned_count);
    let pw = ui.measure(&prog, 11.0, FontWeight::Medium, true) + 12.0;
    ui.out.draw.text(
        inner.cut_right(pw),
        prog,
        TextStyle::new(11.0, FontWeight::Medium, pal.muted)
            .align(TextAlign::Right)
            .tabular(),
    );
    ui.out.draw.text(
        inner,
        &task.title,
        TextStyle::new(
            14.0,
            FontWeight::Regular,
            if task.completed { pal.muted } else { pal.text },
        )
        .strike(task.completed),
    );
    ui.add_spot(HitSpot {
        id,
        rect: inner,
        layer: 0,
        action: Some(Action::SelectTask(task.id.clone())),
        alt_action: Some(Action::OpenTaskContextMenu(task.id.clone())),
        hover_action: None,
        cursor: CursorKind::Hand,
        tooltip: None,
        is_text_input: false,
        drag_source: None,
        drop_target: None,
    });
    cur_y += 44.0;
    if expanded {
        cur_y = render_recurring_expanded_occurrences(ui, state, &snap, origin_x, cur_y, width);
    }
    cur_y
}

fn render_recurring_expanded_occurrences(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    snap: &notoplus_domain::tasks_analytics::RecurringSeriesSnapshot,
    origin_x: f32,
    mut cur_y: f32,
    width: f32,
) -> f32 {
    let pal = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    for &up_d in &snap.upcoming_dates {
        let ur = Rect::new(origin_x + 36.0, cur_y, (width - 44.0).max(120.0), 30.0);
        ui.out.draw.text(
            ur.inset(8.0, 0.0),
            format!(
                "◦ {} · {}",
                state.prefs.date_format.format_short_day_month(up_d),
                if is_vi { "Sắp tới" } else { "Upcoming" }
            ),
            TextStyle::new(12.0, FontWeight::Regular, pal.muted).tabular(),
        );
        cur_y += 30.0;
    }
    for occ in &snap.concrete_occurrences {
        let mut ocr = Rect::new(origin_x + 36.0, cur_y, (width - 44.0).max(120.0), 32.0);
        checkbox_square(
            ui,
            widget_id(("rec-occ-chk", occ.id.as_str())),
            ocr.cut_left(22.0),
            occ.completed,
            pal.none_prio,
            Action::ToggleTaskComplete(occ.id.clone()),
        );
        let dl = occ
            .scheduled_date
            .or(occ.due_date)
            .map_or_else(String::new, |ms| {
                state
                    .prefs
                    .date_format
                    .format_short_day_month(local_ms_to_naive_date(ms))
            });
        ui.out.draw.text(
            ocr.inset(6.0, 0.0),
            format!("{dl}  {}", occ.title),
            TextStyle::new(
                12.5,
                FontWeight::Regular,
                if occ.completed { pal.muted } else { pal.text },
            )
            .strike(occ.completed)
            .tabular(),
        );
        ui.click_spot(
            widget_id(("rec-occ-sel", occ.id.as_str())),
            ocr,
            Action::SelectTask(occ.id.clone()),
            CursorKind::Hand,
            None,
        );
        cur_y += 32.0;
    }
    cur_y + 6.0
}

// ============================================================================
// 2. Tags Manager (Header Search + 4-option Sort + Centered 520px + 425px Edit Tag Modal)
// ============================================================================

pub(crate) fn render_tags_manager_view(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    rect: Rect,
    viewport_w: f32,
) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let q = state.tag_search_buf.text().trim();
    let tags = collect_tag_summaries(&state.snapshot, q, state.tag_sort_order);

    let mut area = rect;
    let title = format!("{} · {}", copy.nav_tags, tags.len());
    let mut tb = render_fern_header(
        ui,
        state,
        area.cut_top(FERN_HEADER_HEIGHT),
        &title,
        None,
        326.0,
        viewport_w,
    );
    // Sort dropdown button + 192px Search input (NO extra inline Create Tag bar!)
    let sort_lbl = match (state.tag_sort_order, is_vi) {
        (TagSortOrder::NameAsc, _) => "A–Z",
        (TagSortOrder::NameDesc, _) => "Z–A",
        (TagSortOrder::CountDesc, true) => "Nhiều nhất",
        (TagSortOrder::CountDesc, false) => "Most used",
        (TagSortOrder::CountAsc, true) => "Ít nhất",
        (TagSortOrder::CountAsc, false) => "Least used",
    };
    let sort_r = tb.cut_right(112.0).center(110.0, 30.0);
    pill_button(
        ui,
        widget_id("tags-sort-btn"),
        sort_r,
        Some(icons::SORT),
        sort_lbl,
        if state.show_tag_sort_popover {
            ButtonTone::Primary
        } else {
            ButtonTone::Secondary
        },
        Action::ToggleTagSortPopover,
    );
    let _ = tb.cut_right(8.0);
    let srch_r = tb.cut_right(192.0).center(192.0, 30.0);
    text_input_box(
        ui,
        widget_id(("input", InputTarget::TagSearch)),
        srch_r,
        &state.tag_search_buf,
        if is_vi {
            "Tìm thẻ..."
        } else {
            "Search tags..."
        },
        Action::FocusInput(InputTarget::TagSearch),
    );

    if tags.is_empty() {
        let c = area.center(300.0, 120.0);
        let ico = Rect::new(c.cx() - 24.0, c.y, 48.0, 48.0);
        ui.out.draw.circle(
            Point::new(ico.cx(), ico.cy()),
            24.0,
            Some(p.accent_soft),
            None,
        );
        ui.out.draw.icon(ico, icons::TAG, 22.0, p.accent);
        ui.out.draw.text(
            Rect::new(c.x, c.y + 60.0, c.w, 24.0),
            if is_vi {
                "Chưa có thẻ nào"
            } else {
                "No tags found"
            },
            TextStyle::new(14.5, FontWeight::SemiBold, p.text).align(TextAlign::Center),
        );
    } else {
        render_tags_manager_list(ui, state, &tags, area);
    }

    if state.show_tag_sort_popover {
        render_tag_sort_popover(ui, state, sort_r, is_vi);
    }
}

/// 425px Edit Global Tag Modal (Name + 40-color swatch picker).
pub(crate) fn render_tag_editor_modal(ui: &mut Ui<'_, Action>, state: &AppState) {
    let Some(te) = &state.tag_editor else {
        return;
    };
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;

    ui.set_layer(2);
    ui.out.draw.fill_rect(
        ui.viewport,
        0.0,
        Color::BLACK.alpha(if p.is_dark { 0.45 } else { 0.22 }),
    );
    ui.click_spot(
        widget_id("ted-scrim"),
        ui.viewport,
        Action::CloseOverlays,
        CursorKind::Arrow,
        None,
    );
    let mh = if te.show_color_picker { 318.0 } else { 214.0 };
    let modal = ui.viewport.center(425.0, mh);
    draw_popover_surface(ui, modal);
    let mut inner = modal.inset(18.0, 16.0);

    ui.out.draw.text(
        inner.cut_top(24.0),
        if is_vi {
            "Chỉnh sửa thẻ"
        } else {
            "Edit Tag"
        },
        TextStyle::new(15.0, FontWeight::SemiBold, p.text),
    );
    let _ = inner.cut_top(10.0);
    text_input_box(
        ui,
        widget_id(("input", InputTarget::TagEditorName)),
        inner.cut_top(36.0),
        &te.name_buf,
        copy.tags_new_placeholder,
        Action::FocusInput(InputTarget::TagEditorName),
    );
    let _ = inner.cut_top(10.0);

    let col_r = inner.cut_top(34.0);
    let swatch = te
        .color
        .as_deref()
        .and_then(Color::from_hex)
        .unwrap_or(p.accent);
    let cid = widget_id("ted-col-tog");
    ui.out.draw.fill_rect(
        col_r,
        8.0,
        if ui.is_hovered(cid) {
            p.card_hover
        } else {
            p.card
        },
    );
    ui.out.draw.stroke_rect(col_r, 8.0, 1.0, p.hairline);
    let mut ci = col_r.inset(10.0, 0.0);
    ui.out.draw.circle(
        Point::new(ci.cut_left(16.0).cx(), col_r.cy()),
        6.5,
        Some(swatch),
        None,
    );
    let _ = ci.cut_left(8.0);
    ui.out.draw.text(
        ci,
        if is_vi {
            "Chọn màu thẻ (40 màu)"
        } else {
            "Pick tag color (40 colors)"
        },
        TextStyle::new(12.5, FontWeight::Medium, p.text),
    );
    ui.click_spot(
        cid,
        col_r,
        Action::TagEditorToggleColorPicker,
        CursorKind::Hand,
        None,
    );

    if te.show_color_picker {
        let _ = inner.cut_top(8.0);
        render_palette_40_grid(
            ui,
            inner.cut_top(98.0),
            te.color.as_deref(),
            "ted-c40",
            Action::TagEditorSetColor,
        );
    }

    let mut ftr = inner.cut_bottom(34.0);
    let ok_r = ftr.cut_right(92.0);
    let _ = ftr.cut_right(8.0);
    let cancel_r = ftr.cut_right(80.0);
    pill_button(
        ui,
        widget_id("ted-cancel"),
        cancel_r,
        None,
        copy.cancel,
        ButtonTone::Secondary,
        Action::CloseOverlays,
    );
    pill_button(
        ui,
        widget_id("ted-save"),
        ok_r,
        None,
        copy.save,
        ButtonTone::Primary,
        Action::TagEditorSubmit,
    );
    ui.set_layer(0);
}

// ============================================================================
// 3. Statistics View (KPIs w/ icons, 3-Series Bar & Line + Hover Readout, Project + Priority)
// ============================================================================

pub(crate) fn render_statistics_view(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    rect: Rect,
    viewport_w: f32,
) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();
    let summary = compute_task_statistics(&state.snapshot, state.stats_range, today, now_ms);

    let mut area = rect;
    let mut right_slot = render_fern_header(
        ui,
        state,
        area.cut_top(FERN_HEADER_HEIGHT),
        copy.nav_stats,
        None,
        436.0,
        viewport_w,
    );
    // Bar | Line switcher + Range switcher
    segmented_control(
        ui,
        widget_id("stats-mode"),
        right_slot.cut_right(112.0).center(110.0, 30.0),
        &[
            (
                if is_vi { "Cột" } else { "Bar" },
                Action::SetStatsChartMode(StatsChartMode::Bar),
            ),
            (
                if is_vi { "Đường" } else { "Line" },
                Action::SetStatsChartMode(StatsChartMode::Line),
            ),
        ],
        usize::from(state.stats_chart_mode == StatsChartMode::Line),
    );
    let _ = right_slot.cut_right(8.0);
    let sel_i = match state.stats_range {
        StatisticsRange::Days7 => 0,
        StatisticsRange::Days30 => 1,
        StatisticsRange::ThisMonth => 2,
        StatisticsRange::ThisYear => 3,
    };
    segmented_control(
        ui,
        widget_id("stats-range"),
        right_slot.center(right_slot.w.min(308.0), 30.0),
        &[
            (copy.stats_7d, Action::SetStatsRange(StatisticsRange::Days7)),
            (
                copy.stats_30d,
                Action::SetStatsRange(StatisticsRange::Days30),
            ),
            (
                copy.stats_month,
                Action::SetStatsRange(StatisticsRange::ThisMonth),
            ),
            (
                copy.stats_year,
                Action::SetStatsRange(StatisticsRange::ThisYear),
            ),
        ],
        sel_i,
    );

    let scroll_vp = area.inset(20.0, 10.0);
    let max_w = scroll_vp.w;
    let scroll_y = ui.register_scroll(widget_id("stats-scroll"), scroll_vp, 680.0);
    ui.push_clip(scroll_vp, 0.0);
    let mut y = scroll_vp.y - scroll_y;
    let x = scroll_vp.x;

    // 4 KPI Cards in exact GPUI order: Completed (/total) | Total | Rate | Overdue w/ 26px icons
    let gap = 12.0;
    let kw = (max_w - gap * 3.0) * 0.25;
    let kpis = [
        (
            copy.stats_completed,
            format!("{}/{}", summary.completed_tasks, summary.total_tasks),
            icons::CHECK_CIRCLE,
            p.success,
        ),
        (
            copy.stats_total,
            summary.total_tasks.to_string(),
            icons::LIST,
            p.text,
        ),
        (
            copy.stats_rate,
            format!("{}%", summary.completion_rate_pct),
            icons::CHART,
            p.accent,
        ),
        (
            copy.stats_overdue,
            summary.overdue_tasks.to_string(),
            icons::WARNING,
            p.danger,
        ),
    ];
    for (i, (lbl, val, ico, col)) in kpis.into_iter().enumerate() {
        let r = Rect::new(x + count_f32(i) * (kw + gap), y, kw, 86.0);
        draw_card_14(ui, r, false);
        let mut inner = r.inset(14.0, 12.0);
        let mut top = inner.cut_top(26.0);
        let badge = top.cut_right(26.0);
        ui.out.draw.fill_rect(badge, 7.0, col.alpha(0.16));
        ui.out.draw.icon(badge, ico, 13.5, col);
        ui.out
            .draw
            .text(top, lbl, TextStyle::new(12.0, FontWeight::Medium, p.muted));
        let _ = inner.cut_top(4.0);
        ui.out.draw.text(
            inner,
            val,
            TextStyle::new(24.0, FontWeight::Bold, col).tabular(),
        );
    }
    y += 102.0;

    y = render_stats_3series_trend(ui, state, &summary, x, y, max_w);
    render_stats_bottom_row(ui, state, &summary, x, y, max_w);
    ui.pop_clip();
}

fn render_stats_3series_trend(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    summary: &TaskStatisticsSummary,
    x: f32,
    y: f32,
    max_w: f32,
) -> f32 {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let card = Rect::new(x, y, max_w, 276.0);
    draw_card_14(ui, card, false);
    let mut inner = card.inset(16.0, 14.0);

    // Header + 3-dot legend + interactive hover readout
    let mut hdr = inner.cut_top(24.0);
    let legend = [
        (if is_vi { "Quá hạn" } else { "Overdue" }, p.danger),
        (if is_vi { "Tạo mới" } else { "Created" }, p.accent),
        (if is_vi { "Hoàn thành" } else { "Completed" }, p.success),
    ];
    for (lbl, col) in legend {
        let lw = ui.measure(lbl, 11.0, FontWeight::Medium, false) + 22.0;
        let mut lr = hdr.cut_right(lw);
        ui.out.draw.circle(
            Point::new(lr.cut_left(12.0).cx(), hdr.cy()),
            4.0,
            Some(col),
            None,
        );
        ui.out
            .draw
            .text(lr, lbl, TextStyle::new(11.0, FontWeight::Medium, p.dim));
        let _ = hdr.cut_right(8.0);
    }
    let heading = if let Some(hidx) = state.stats_hover_bucket
        && let Some(b) = summary.buckets.get(hidx)
    {
        format!(
            "{} · ✓ {} · + {} · ! {}",
            b.label, b.completed, b.created, b.overdue
        )
    } else if is_vi {
        "Xu hướng hoạt động (3 chuỗi)".to_string()
    } else {
        "Activity Trend (3-Series)".to_string()
    };
    ui.out.draw.text(
        hdr,
        heading,
        TextStyle::new(13.0, FontWeight::SemiBold, p.text).tabular(),
    );
    let _ = inner.cut_top(10.0);

    let raw_max = summary
        .buckets
        .iter()
        .flat_map(|b| [b.completed, b.created, b.overdue])
        .max()
        .unwrap_or(1)
        .max(1);
    let max_val = raw_max.div_ceil(3) * 3;
    let y_axis_w = 32.0;
    let plot_h = (inner.h - 24.0).max(80.0);
    // Y-axis gridlines & labels
    for step in 0..=3_usize {
        let frac = count_f32(step) / 3.0;
        let gy = inner.y + plot_h * (1.0 - frac);
        let val = (max_val * step) / 3;
        ui.out.draw.text(
            Rect::new(inner.x, gy - 8.0, y_axis_w - 6.0, 16.0),
            val.to_string(),
            TextStyle::new(10.0, FontWeight::Regular, p.muted)
                .align(TextAlign::Right)
                .tabular(),
        );
        ui.out.draw.line(
            Point::new(inner.x + y_axis_w, gy),
            Point::new(inner.right(), gy),
            1.0,
            p.hairline,
        );
    }

    let chart_vp = Rect::new(
        inner.x + y_axis_w,
        inner.y,
        (inner.w - y_axis_w).max(120.0),
        inner.h,
    );
    render_stats_trend_plot(ui, state, summary, chart_vp, plot_h, max_val);
    y + 290.0
}

fn render_stats_trend_plot(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    summary: &TaskStatisticsSummary,
    chart_vp: Rect,
    plot_h: f32,
    max_val: usize,
) {
    let pal = ui.palette;
    let bucket_w = (chart_vp.w / count_f32(summary.buckets.len().max(1))).max(44.0);
    let total_w = count_f32(summary.buckets.len()) * bucket_w;
    let sx = ui.register_hscroll(widget_id("stats-trend-hscroll"), chart_vp, total_w);
    ui.push_clip(chart_vp, 0.0);

    let mut pts_done = Vec::new();
    let mut pts_created = Vec::new();
    let mut pts_over = Vec::new();

    for (idx, bucket) in summary.buckets.iter().enumerate() {
        let bx = chart_vp.x + count_f32(idx) * bucket_w - sx;
        let col_r = Rect::new(bx, chart_vp.y, bucket_w, plot_h);
        if state.stats_hover_bucket == Some(idx) {
            ui.out.draw.fill_rect(col_r, 6.0, pal.glow);
        }
        let h_done = (count_f32(bucket.completed) / count_f32(max_val)) * (plot_h - 8.0);
        let h_cre = (count_f32(bucket.created) / count_f32(max_val)) * (plot_h - 8.0);
        let h_ov = (count_f32(bucket.overdue) / count_f32(max_val)) * (plot_h - 8.0);
        let base_y = chart_vp.y + plot_h;
        let cx = bx + bucket_w * 0.5;
        pts_done.push(Point::new(cx, base_y - h_done));
        pts_created.push(Point::new(cx, base_y - h_cre));
        pts_over.push(Point::new(cx, base_y - h_ov));

        if state.stats_chart_mode == StatsChartMode::Bar {
            let bw = ((bucket_w - 14.0) / 3.0).clamp(6.0, 14.0);
            let start_x = cx - bw * 1.5 - 2.0;
            for (si, (bh, col)) in [
                (h_done, pal.success),
                (h_cre, pal.accent),
                (h_ov, pal.danger),
            ]
            .into_iter()
            .enumerate()
            {
                if bh > 0.5 {
                    ui.out.draw.fill_rect(
                        Rect::new(start_x + count_f32(si) * (bw + 2.0), base_y - bh, bw, bh),
                        3.0,
                        col,
                    );
                }
            }
        }
        ui.out.draw.text(
            Rect::new(bx, base_y + 4.0, bucket_w, 18.0),
            &bucket.label,
            TextStyle::new(10.0, FontWeight::Regular, pal.muted)
                .align(TextAlign::Center)
                .tabular(),
        );
        ui.add_spot(HitSpot {
            id: widget_id(("stats-b", idx)),
            rect: col_r,
            layer: 0,
            action: Some(Action::SetStatsHoverBucket(Some(idx))),
            alt_action: None,
            hover_action: Some(Action::SetStatsHoverBucket(Some(idx))),
            cursor: CursorKind::Hand,
            tooltip: None,
            is_text_input: false,
            drag_source: None,
            drop_target: None,
        });
    }

    if state.stats_chart_mode == StatsChartMode::Line {
        for (pts, col) in [
            (&pts_created, pal.accent),
            (&pts_done, pal.success),
            (&pts_over, pal.danger),
        ] {
            for win in pts.windows(2) {
                ui.out.draw.line(win[0], win[1], 2.0, col);
            }
            for &pt in pts {
                ui.out.draw.circle(pt, 3.5, Some(col), None);
            }
        }
    }
    ui.pop_clip();
}

fn render_tags_manager_list(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    tags: &[notoplus_domain::tasks_analytics::TagSummaryRow],
    area: Rect,
) {
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let cw = (area.w - 40.0).clamp(260.0, 520.0);
    let cx = area.x + (area.w - cw) * 0.5;
    let scroll_vp = Rect::new(cx, area.y + 8.0, cw, (area.h - 16.0).max(80.0));
    let sy = ui.register_scroll(
        widget_id("tags-scroll"),
        scroll_vp,
        count_f32(tags.len()) * 48.0 + 40.0,
    );
    ui.push_clip(scroll_vp, 0.0);
    let mut cur_y = scroll_vp.y - sy;
    for (idx, tag) in tags.iter().enumerate() {
        let row_r = Rect::new(scroll_vp.x, cur_y, scroll_vp.w, 44.0);
        let id = widget_id(("tag-mgr-row", idx));
        if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row_r, 7.0, pal.glow);
        }
        ui.out.draw.line(
            Point::new(row_r.x + 8.0, row_r.bottom()),
            Point::new(row_r.right() - 8.0, row_r.bottom()),
            1.0,
            pal.hairline,
        );
        let mut inner = row_r.inset(10.0, 0.0);
        let col = Color::from_hex(&tag.color)
            .map_or_else(|| deterministic_tag_color(&tag.name), |c| pal.badge_tint(c));
        ui.out
            .draw
            .icon(inner.cut_left(22.0), icons::TAG, 14.0, col);
        let _ = inner.cut_left(8.0);
        icon_button(
            ui,
            widget_id(("tag-del", idx)),
            inner.cut_right(28.0).center(26.0, 26.0),
            icons::DELETE,
            12.5,
            false,
            copy.delete,
            Action::RequestDeleteTag(tag.name.clone()),
        );
        icon_button(
            ui,
            widget_id(("tag-edit", idx)),
            inner.cut_right(28.0).center(26.0, 26.0),
            icons::EDIT,
            12.5,
            false,
            if is_vi { "Sửa thẻ" } else { "Edit tag" },
            Action::OpenEditTagModal(tag.name.clone()),
        );
        ui.out.draw.text(
            inner.cut_right(40.0),
            tag.task_count.to_string(),
            TextStyle::new(12.0, FontWeight::Medium, pal.muted)
                .align(TextAlign::Right)
                .tabular(),
        );
        ui.out.draw.text(
            inner,
            format!("#{}", tag.name),
            TextStyle::new(13.5, FontWeight::Medium, pal.text),
        );
        ui.click_spot(
            id,
            inner,
            Action::SelectTagFilter(Some(tag.name.clone())),
            CursorKind::Hand,
            None,
        );
        cur_y += 46.0;
    }
    ui.pop_clip();
}

fn render_tag_sort_popover(ui: &mut Ui<'_, Action>, state: &AppState, sort_r: Rect, is_vi: bool) {
    let pal = ui.palette;
    ui.set_layer(2);
    ui.click_spot(
        widget_id("tag-sort-scrim"),
        ui.viewport,
        Action::ToggleTagSortPopover,
        CursorKind::Arrow,
        None,
    );
    let pop = Rect::new(sort_r.right() - 184.0, sort_r.bottom() + 6.0, 184.0, 140.0)
        .clamp_to(ui.viewport, 12.0);
    draw_popover_surface(ui, pop);
    let mut list = pop.inset(8.0, 8.0);
    let opts = [
        (
            TagSortOrder::NameAsc,
            if is_vi {
                "Tên A → Z"
            } else {
                "Name A → Z"
            },
        ),
        (
            TagSortOrder::NameDesc,
            if is_vi {
                "Tên Z → A"
            } else {
                "Name Z → A"
            },
        ),
        (
            TagSortOrder::CountDesc,
            if is_vi {
                "Nhiều việc nhất"
            } else {
                "Count High → Low"
            },
        ),
        (
            TagSortOrder::CountAsc,
            if is_vi {
                "Ít việc nhất"
            } else {
                "Count Low → High"
            },
        ),
    ];
    for (idx, (ord, lbl)) in opts.into_iter().enumerate() {
        let row_r = list.cut_top(30.0);
        let on = state.tag_sort_order == ord;
        let oid = widget_id(("tag-so", idx));
        if on {
            ui.out.draw.fill_rect(row_r, 6.0, pal.accent_soft);
        } else if ui.is_hovered(oid) {
            ui.out.draw.fill_rect(row_r, 6.0, pal.glow);
        }
        ui.out.draw.text(
            row_r.inset(10.0, 0.0),
            lbl,
            TextStyle::new(
                12.5,
                if on {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                if on { pal.accent } else { pal.text },
            ),
        );
        ui.click_spot(
            oid,
            row_r,
            Action::SetTagSortOrder(ord),
            CursorKind::Hand,
            None,
        );
        let _ = list.cut_top(2.0);
    }
    ui.set_layer(0);
}

fn render_stats_bottom_row(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    summary: &TaskStatisticsSummary,
    x: f32,
    y: f32,
    max_w: f32,
) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let right_w = 280.0_f32.min(max_w * 0.44);
    let left_w = (max_w - right_w - 12.0).max(200.0);
    let row_h = 224.0;

    // Left: By Project list with progress bars
    let proj_card = Rect::new(x, y, left_w, row_h);
    draw_card_14(ui, proj_card, false);
    let mut pi = proj_card.inset(16.0, 14.0);
    ui.out.draw.text(
        pi.cut_top(24.0),
        if is_vi { "Theo dự án" } else { "By Project" },
        TextStyle::new(13.0, FontWeight::SemiBold, p.text),
    );
    let _ = pi.cut_top(6.0);
    for pr in summary.by_project.iter().take(5) {
        let mut r = pi.cut_top(32.0);
        let mut top = r.cut_top(18.0);
        ui.out.draw.text(
            top.cut_right(62.0),
            format!("{}/{}", pr.completed, pr.total),
            TextStyle::new(11.5, FontWeight::Medium, p.muted)
                .align(TextAlign::Right)
                .tabular(),
        );
        ui.out.draw.text(
            top,
            &pr.project_name,
            TextStyle::new(12.5, FontWeight::Medium, p.text),
        );
        progress_bar_4px(ui, r, pr.completed, pr.total.max(1), p.accent);
        let _ = pi.cut_top(4.0);
    }

    // Right 280px: By Priority pastel pills using `summary.by_priority` (incl. Priority::None!)
    let prio_card = Rect::new(x + left_w + 12.0, y, right_w, row_h);
    draw_card_14(ui, prio_card, false);
    let mut pri = prio_card.inset(16.0, 14.0);
    ui.out.draw.text(
        pri.cut_top(24.0),
        if is_vi {
            "Theo độ ưu tiên"
        } else {
            "By Priority"
        },
        TextStyle::new(13.0, FontWeight::SemiBold, p.text),
    );
    let _ = pri.cut_top(6.0);
    for row in &summary.by_priority {
        let pr_r = pri.cut_top(28.0);
        let col = priority_ring_color(&p, row.priority);
        let lbl = match row.priority {
            Priority::Urgent => copy.prio_urgent,
            Priority::High => copy.prio_high,
            Priority::Medium => copy.prio_medium,
            Priority::Low => copy.prio_low,
            Priority::None => copy.prio_none,
        };
        ui.out.draw.fill_rect(pr_r, 8.0, col.alpha(0.14));
        let mut ri = pr_r.inset(10.0, 0.0);
        ui.out.draw.icon(ri.cut_left(16.0), icons::FLAG, 12.0, col);
        let _ = ri.cut_left(6.0);
        ui.out.draw.text(
            ri.cut_right(36.0),
            row.count.to_string(),
            TextStyle::new(12.0, FontWeight::Bold, col)
                .align(TextAlign::Right)
                .tabular(),
        );
        ui.out
            .draw
            .text(ri, lbl, TextStyle::new(12.0, FontWeight::Medium, col));
        let _ = pri.cut_top(6.0);
    }
}

// ============================================================================
// 4. Archive (Completed / Won't Do) & Trash View (1:1 GPUI)
// ============================================================================

pub(crate) fn render_archive_or_trash_view(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    rect: Rect,
    viewport_w: f32,
    mode: ArchiveMode,
) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;

    let mut items: Vec<TaskRecord> = match mode {
        ArchiveMode::Completed => state
            .snapshot
            .tasks
            .iter()
            .filter(|t| {
                t.parent_id.is_none() && !t.is_trashed() && t.completed && !t.is_cancelled()
            })
            .cloned()
            .collect(),
        ArchiveMode::WontDo => state
            .snapshot
            .tasks
            .iter()
            .filter(|t| t.parent_id.is_none() && !t.is_trashed() && t.is_cancelled())
            .cloned()
            .collect(),
        ArchiveMode::Trash => trashed_root_tasks(&state.snapshot),
    };
    // Reverse-chronological sort by completed_at / deleted_at / updated_at
    items.sort_by(|a, b| {
        let ka = match mode {
            ArchiveMode::Trash => a.deleted_at.unwrap_or(a.updated_at),
            _ => a.completed_at.unwrap_or(a.updated_at),
        };
        let kb = match mode {
            ArchiveMode::Trash => b.deleted_at.unwrap_or(b.updated_at),
            _ => b.completed_at.unwrap_or(b.updated_at),
        };
        kb.cmp(&ka)
    });

    let base_title = match mode {
        ArchiveMode::Completed => copy.nav_completed,
        ArchiveMode::WontDo => copy.nav_wont_do,
        ArchiveMode::Trash => copy.nav_trash,
    };
    let title = format!("{base_title} · {}", items.len());
    let mut area = rect;
    let show_empty_btn = mode == ArchiveMode::Trash && !items.is_empty();
    let right_slot = render_fern_header(
        ui,
        state,
        area.cut_top(FERN_HEADER_HEIGHT),
        &title,
        None,
        if show_empty_btn { 146.0 } else { 0.0 },
        viewport_w,
    );
    if show_empty_btn {
        pill_button(
            ui,
            widget_id("trash-empty-btn"),
            right_slot.center(138.0, 30.0),
            Some(icons::DELETE),
            copy.empty_trash,
            ButtonTone::Danger,
            Action::EmptyTrash,
        );
    }

    if items.is_empty() {
        let empty_msg = match (mode, is_vi) {
            (ArchiveMode::Completed, true) => "Chưa có công việc hoàn thành nào.",
            (ArchiveMode::Completed, false) => "No completed tasks yet.",
            (ArchiveMode::WontDo, true) => "Không có công việc đã huỷ.",
            (ArchiveMode::WontDo, false) => "No won't-do tasks.",
            (ArchiveMode::Trash, true) => "Thùng rác đang trống.",
            (ArchiveMode::Trash, false) => "Trash is empty.",
        };
        ui.out.draw.text(
            area.inset(24.0, 56.0),
            empty_msg,
            TextStyle::new(13.5, FontWeight::Regular, p.muted).align(TextAlign::Center),
        );
        return;
    }

    let scroll_vp = area.inset(20.0, 8.0);
    let scroll_y = ui.register_scroll(
        widget_id(("arch-scroll", base_title)),
        scroll_vp,
        count_f32(items.len()) * 46.0 + 40.0,
    );
    ui.push_clip(scroll_vp, 0.0);
    let mut y = scroll_vp.y - scroll_y;
    for (idx, t) in items.iter().enumerate() {
        render_archive_row(
            ui,
            state,
            t,
            idx,
            mode,
            Rect::new(scroll_vp.x, y, scroll_vp.w, 44.0),
        );
        y += 46.0;
    }
    ui.pop_clip();
}

fn render_archive_row(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    t: &TaskRecord,
    idx: usize,
    mode: ArchiveMode,
    r: Rect,
) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let id = widget_id(("arch-row", idx));
    let is_sel = mode != ArchiveMode::Trash
        && state
            .detail_draft
            .as_ref()
            .is_some_and(|d| d.task_id == t.id);
    if is_sel {
        ui.out.draw.fill_rect(r, 7.0, p.accent_soft);
    } else if ui.is_hovered(id) {
        ui.out.draw.fill_rect(r, 7.0, p.glow);
    }
    ui.out.draw.line(
        Point::new(r.x + 8.0, r.bottom()),
        Point::new(r.right() - 8.0, r.bottom()),
        1.0,
        p.hairline,
    );

    let mut inner = r.inset(10.0, 0.0);
    let ts_ms = match mode {
        ArchiveMode::Trash => t.deleted_at.unwrap_or(t.updated_at),
        _ => t.completed_at.unwrap_or(t.updated_at),
    };
    let date_lbl = state
        .prefs
        .date_format
        .format_short_day_month(local_ms_to_naive_date(ts_ms));

    if mode == ArchiveMode::Trash {
        // Left trash icon + right "Restore" & "Delete forever" text buttons + Deleted Date (NO click-to-detail!)
        ui.out
            .draw
            .icon(inner.cut_left(22.0), icons::DELETE, 13.5, p.muted);
        let _ = inner.cut_left(6.0);
        let purge_lbl = if is_vi {
            "Xoá vĩnh viễn"
        } else {
            "Delete forever"
        };
        let pw = ui.measure(purge_lbl, 11.5, FontWeight::Medium, false) + 18.0;
        pill_button(
            ui,
            widget_id(("tr-purge", idx)),
            inner.cut_right(pw).center(pw, 26.0),
            None,
            purge_lbl,
            ButtonTone::Danger,
            Action::PurgeTrashedTask(t.id.clone()),
        );
        let _ = inner.cut_right(6.0);
        let rw = ui.measure(copy.restore, 11.5, FontWeight::Medium, false) + 22.0;
        pill_button(
            ui,
            widget_id(("tr-rest", idx)),
            inner.cut_right(rw).center(rw, 26.0),
            None,
            copy.restore,
            ButtonTone::Secondary,
            Action::RestoreTrashedTask(t.id.clone()),
        );
        let _ = inner.cut_right(8.0);
        ui.out.draw.text(
            inner.cut_right(64.0),
            date_lbl,
            TextStyle::new(11.5, FontWeight::Regular, p.muted)
                .align(TextAlign::Right)
                .tabular(),
        );
        ui.out.draw.text(
            inner,
            &t.title,
            TextStyle::new(13.5, FontWeight::Regular, p.muted).strike(true),
        );
        return;
    }

    if mode == ArchiveMode::WontDo {
        let x_box = inner.cut_left(24.0).center(18.0, 18.0);
        ui.out.draw.fill_rect(x_box, 4.5, p.muted.alpha(0.22));
        ui.out.draw.icon(x_box, icons::CLOSE, 10.0, p.muted);
        ui.click_spot(
            widget_id(("arch-wontdo", idx)),
            x_box,
            Action::ToggleTaskCancel(t.id.clone()),
            CursorKind::Hand,
            Some(if is_vi { "Khôi phục" } else { "Restore" }.to_string()),
        );
    } else {
        checkbox_square(
            ui,
            widget_id(("arch-chk", idx)),
            inner.cut_left(24.0),
            t.completed,
            priority_ring_color(&p, t.priority.unwrap_or(Priority::None)),
            Action::ToggleTaskComplete(t.id.clone()),
        );
    }
    let _ = inner.cut_left(6.0);
    ui.out.draw.text(
        inner.cut_right(64.0),
        date_lbl,
        TextStyle::new(11.5, FontWeight::Regular, p.muted)
            .align(TextAlign::Right)
            .tabular(),
    );
    ui.out.draw.text(
        inner,
        &t.title,
        TextStyle::new(14.0, FontWeight::Regular, p.muted).strike(true),
    );
    ui.click_spot(
        id,
        inner,
        Action::SelectTask(t.id.clone()),
        CursorKind::Hand,
        None,
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArchiveMode {
    Completed,
    WontDo,
    Trash,
}
