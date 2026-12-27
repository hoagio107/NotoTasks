//! Habits View matching GPUI `views/habits.rs` & `views/habits/detail_panel.rs` 1:1:
//! Flat borderless rows in centered `max_w 860px` grouped by Time of Day + Archived,
//! daily progress summary bar, 7-day Week Strip, Empty Hero, sticky 380px Right Habit Detail Panel
//! (Edit/Archive/Delete/Close, 26-week container heatmap, interactive Month Cal, Skip & Note),
//! and full 480px Habit Create/Edit Modal.

use crate::actions::Action;
use crate::copy::copy_for;
use crate::modal_state::{HABIT_COLORS_10, HABIT_ICONS_10, HabitEditorState};
use crate::mutators::shift_naive_month;
use crate::state::{AppState, InputTarget};
use crate::views::tasks_list::{FERN_HEADER_HEIGHT, render_fern_header};
use crate::views::{count_f32, u64_f32};
use chrono::{Datelike, Days, Local, NaiveDate, Weekday};
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, draw_popover_surface, icon_button, pill_button, progress_bar_4px,
    segmented_control, switch_control, text_input_box,
};
use notoplus_domain::habits_ops::{
    HabitDayRow, build_habit_heatmap, compute_habit_stats, is_log_completed, list_habits_for_date,
};
use notoplus_domain::i18n::{desktop_strings_for, strings_for};
use notoplus_domain::models::{
    HabitFrequency, HabitGoalType, HabitLogStatus, HabitRecord, HabitTimeOfDay, LocaleMode,
    format_date_ymd, habit_log_id,
};

fn weekday_short(wd: Weekday, locale: LocaleMode) -> &'static str {
    let ws = strings_for(locale);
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

pub(crate) fn render_habits_view(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    rect: Rect,
    viewport_w: f32,
) {
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let today = Local::now().date_naive();

    let mut outer = rect;
    let detail_r = if viewport_w >= 920.0 && state.selected_habit_id.is_some() {
        Some(outer.cut_right(380.0))
    } else {
        None
    };

    let mut left = outer;
    let date_sub = state
        .prefs
        .date_format
        .format_short_day_month(state.habit_date);
    let mut right_slot = render_fern_header(
        ui,
        state,
        left.cut_top(FERN_HEADER_HEIGHT),
        copy.nav_habits,
        Some(&date_sub),
        272.0,
        viewport_w,
    );
    pill_button(
        ui,
        widget_id("hab-new-btn"),
        right_slot.cut_right(134.0).center(132.0, 32.0),
        Some(icons::ADD),
        copy.habit_new,
        ButtonTone::Primary,
        Action::OpenNewHabitModal,
    );
    let _ = right_slot.cut_right(8.0);
    pill_button(
        ui,
        widget_id("hab-show-arch"),
        right_slot.center(126.0, 30.0),
        Some(icons::ARCHIVE),
        if is_vi {
            "Đã lưu trữ"
        } else {
            "Show archived"
        },
        if state.show_archived_habits {
            ButtonTone::Primary
        } else {
            ButtonTone::Secondary
        },
        Action::ToggleShowArchivedHabits,
    );

    // 7-day Week Selector Strip (centered max_w 860px)
    let strip_outer = left.cut_top(58.0);
    let center_w = (strip_outer.w - 40.0).clamp(260.0, 860.0);
    let center_x = strip_outer.x + (strip_outer.w - center_w) * 0.5;
    render_week_strip(
        ui,
        state,
        today,
        Rect::new(center_x, strip_outer.y + 4.0, center_w, 50.0),
    );

    let rows = list_habits_for_date(
        &state.snapshot,
        state.habit_date,
        state.show_archived_habits,
    );
    if rows.is_empty() {
        render_habits_empty_hero(ui, left, is_vi, copy.habit_new);
    } else {
        render_habits_grouped_list(ui, state, &rows, left, center_x, center_w);
    }

    if let Some(dr) = detail_r
        && let Some(hid) = state.selected_habit_id.as_deref()
        && let Some(habit) = state.snapshot.habits.iter().find(|h| h.id == hid)
    {
        render_habit_detail_panel(ui, state, habit, today, dr);
    }
}

fn render_habits_empty_hero(ui: &mut Ui<'_, Action>, area: Rect, is_vi: bool, new_lbl: &str) {
    let p = ui.palette;
    let c = area.center(320.0, 170.0);
    let ico = Rect::new(c.cx() - 28.0, c.y, 56.0, 56.0);
    ui.out.draw.circle(
        Point::new(ico.cx(), ico.cy()),
        28.0,
        Some(p.accent_soft),
        None,
    );
    ui.out.draw.icon(ico, icons::FLAME, 26.0, p.accent);
    ui.out.draw.text(
        Rect::new(c.x, c.y + 68.0, c.w, 24.0),
        if is_vi {
            "Chưa có thói quen nào"
        } else {
            "No habits yet"
        },
        TextStyle::new(15.0, FontWeight::SemiBold, p.text).align(TextAlign::Center),
    );
    ui.out.draw.text(
        Rect::new(c.x, c.y + 94.0, c.w, 22.0),
        if is_vi {
            "Bắt đầu xây dựng thói quen hằng ngày của bạn."
        } else {
            "Start building consistent daily routines."
        },
        TextStyle::new(12.5, FontWeight::Regular, p.muted).align(TextAlign::Center),
    );
    pill_button(
        ui,
        widget_id("hab-empty-cta"),
        Rect::new(c.cx() - 80.0, c.y + 126.0, 160.0, 34.0),
        Some(icons::ADD),
        new_lbl,
        ButtonTone::Primary,
        Action::OpenNewHabitModal,
    );
}

fn render_habits_grouped_list(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    rows: &[HabitDayRow],
    mut area: Rect,
    center_x: f32,
    center_w: f32,
) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;

    // Daily Progress Summary Bar
    let active_rows: Vec<&HabitDayRow> = rows.iter().filter(|r| !r.habit.archived).collect();
    let done_cnt = active_rows.iter().filter(|r| r.is_done).count();
    let total_cnt = active_rows.len();
    let prog_outer = area.cut_top(38.0);
    let mut pr = Rect::new(center_x, prog_outer.y + 6.0, center_w, 26.0);
    let pct = (done_cnt * 100).checked_div(total_cnt).unwrap_or(0);
    let stat_lbl = if is_vi {
        format!("Tiến độ ngày · {done_cnt}/{total_cnt} ({pct}%)")
    } else {
        format!("Daily progress · {done_cnt}/{total_cnt} ({pct}%)")
    };
    let sw = ui.measure(&stat_lbl, 12.0, FontWeight::Medium, true) + 12.0;
    ui.out.draw.text(
        pr.cut_left(sw.min(260.0)),
        stat_lbl,
        TextStyle::new(12.0, FontWeight::Medium, p.dim).tabular(),
    );
    progress_bar_4px(
        ui,
        Rect::new(pr.x + 8.0, pr.cy() - 4.0, (pr.w - 8.0).max(60.0), 8.0),
        done_cnt,
        total_cnt.max(1),
        if total_cnt > 0 && done_cnt == total_cnt {
            p.success
        } else {
            p.accent
        },
    );

    let scroll_vp = Rect::new(center_x, area.y + 4.0, center_w, (area.h - 12.0).max(80.0));
    let est_h = count_f32(rows.len()) * 58.0 + 180.0;
    let scroll_y = ui.register_scroll(widget_id("hab-list-scroll"), scroll_vp, est_h);
    ui.push_clip(scroll_vp, 0.0);
    let mut y = scroll_vp.y - scroll_y;

    let time_groups = [
        (
            HabitTimeOfDay::Morning,
            icons::SUNRISE,
            if is_vi { "Buổi sáng" } else { "Morning" },
        ),
        (
            HabitTimeOfDay::Afternoon,
            icons::SUN,
            if is_vi { "Buổi chiều" } else { "Afternoon" },
        ),
        (
            HabitTimeOfDay::Evening,
            icons::MOON,
            if is_vi { "Buổi tối" } else { "Evening" },
        ),
        (
            HabitTimeOfDay::Anytime,
            icons::CLOCK,
            if is_vi {
                "Bất kỳ lúc nào"
            } else {
                "Anytime"
            },
        ),
    ];

    for (tod, ico, lbl) in time_groups {
        let group_rows: Vec<&HabitDayRow> = rows
            .iter()
            .filter(|r| !r.habit.archived && r.habit.time_of_day == tod)
            .collect();
        if group_rows.is_empty() {
            continue;
        }
        let mut gh = Rect::new(scroll_vp.x, y, scroll_vp.w, 26.0);
        ui.out.draw.icon(gh.cut_left(16.0), ico, 12.0, p.muted);
        let _ = gh.cut_left(6.0);
        ui.out.draw.text(
            gh,
            format!("{lbl} ({})", group_rows.len()),
            TextStyle::new(11.5, FontWeight::SemiBold, p.muted).tabular(),
        );
        y += 28.0;
        for row in group_rows {
            render_flat_habit_row(ui, state, row, Rect::new(scroll_vp.x, y, scroll_vp.w, 54.0));
            y += 54.0;
        }
        y += 10.0;
    }

    if state.show_archived_habits {
        let arch_rows: Vec<&HabitDayRow> = rows.iter().filter(|r| r.habit.archived).collect();
        if !arch_rows.is_empty() {
            ui.out.draw.text(
                Rect::new(scroll_vp.x, y, scroll_vp.w, 26.0),
                if is_vi {
                    format!("Đã lưu trữ ({})", arch_rows.len())
                } else {
                    format!("Archived ({})", arch_rows.len())
                },
                TextStyle::new(11.5, FontWeight::SemiBold, p.muted).tabular(),
            );
            y += 28.0;
            for row in arch_rows {
                render_flat_habit_row(ui, state, row, Rect::new(scroll_vp.x, y, scroll_vp.w, 54.0));
                y += 54.0;
            }
        }
    }
    ui.pop_clip();
}

/// Flat borderless habit row (`border_b_1`, NO card box matching GPUI `views/habits.rs` 1:1).
fn render_flat_habit_row(ui: &mut Ui<'_, Action>, state: &AppState, row: &HabitDayRow, rect: Rect) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let hid = &row.habit.id;
    let id = widget_id(("hab-row", hid.as_str()));
    let selected = state.selected_habit_id.as_deref() == Some(hid.as_str());
    let hovered = ui.is_hovered(id);

    if selected {
        ui.out.draw.fill_rect(rect, 8.0, p.accent_soft);
    } else if hovered {
        ui.out.draw.fill_rect(rect, 8.0, p.glow);
    }
    ui.out.draw.line(
        Point::new(rect.x + 8.0, rect.bottom()),
        Point::new(rect.right() - 8.0, rect.bottom()),
        1.0,
        p.hairline,
    );

    let tint = Color::from_hex(&row.habit.color).map_or(p.accent, |c| p.badge_tint(c));
    let mut inner = rect.inset(10.0, 6.0);

    // Per-habit custom icon badge
    let ico_slot = inner.cut_left(36.0).center(32.0, 32.0);
    ui.out.draw.fill_rect(ico_slot, 8.0, tint.alpha(0.18));
    ui.out.draw.icon(
        ico_slot,
        icons::habit_icon_glyph(&row.habit.icon),
        14.5,
        tint,
    );
    let _ = inner.cut_left(10.0);

    render_habit_row_actions(
        ui,
        state,
        row,
        tint,
        hovered || row.is_skipped || selected,
        &mut inner,
    );

    // Title + muted/strikethrough when done or skipped + reminder/skipped/streak metadata
    let muted_done = row.is_done || row.is_skipped;
    let mut top = inner.cut_top(22.0);
    if row.is_skipped {
        let s_lbl = if is_vi { "Đã bỏ qua" } else { "Skipped" };
        let sw = ui.measure(s_lbl, 10.0, FontWeight::SemiBold, false) + 14.0;
        let sr = top.cut_right(sw).center(sw, 18.0);
        ui.out.draw.fill_rect(sr, 9.0, p.warning.alpha(0.18));
        ui.out.draw.text(
            sr,
            s_lbl,
            TextStyle::new(10.0, FontWeight::SemiBold, p.warning).align(TextAlign::Center),
        );
        let _ = top.cut_right(6.0);
    }
    ui.out.draw.text(
        top,
        &row.habit.name,
        TextStyle::new(
            14.0,
            FontWeight::Medium,
            if muted_done { p.muted } else { p.text },
        )
        .strike(muted_done),
    );

    let sub = inner.cut_top(18.0);
    let mut meta_parts = vec![format!(
        "{} {}d",
        copy.habit_streak, row.stats.current_streak
    )];
    if let Some(rem) = &row.habit.reminder
        && rem.enabled
    {
        let prefix = if rem.is_alarm {
            if is_vi { "Báo thức" } else { "Alarm" }
        } else if is_vi {
            "Nhắc"
        } else {
            "Rem"
        };
        meta_parts.push(format!("{prefix} {}", rem.time_hhmm));
    }
    if row.habit.goal_type == HabitGoalType::Count {
        meta_parts.push(format!("{}/{}", row.value, row.target.max(1)));
    }
    ui.out.draw.text(
        sub,
        meta_parts.join(" · "),
        TextStyle::new(11.5, FontWeight::Regular, p.muted).tabular(),
    );
    ui.click_spot(
        id,
        inner,
        Action::SelectHabit(hid.clone()),
        CursorKind::Hand,
        None,
    );
}

fn render_habit_row_actions(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    row: &HabitDayRow,
    tint: Color,
    show_skip: bool,
    inner: &mut Rect,
) {
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let hid = &row.habit.id;
    if row.habit.goal_type == HabitGoalType::Count {
        render_habit_count_controls(ui, row, tint, inner);
    } else {
        let chk_r = inner.cut_right(32.0).center(26.0, 26.0);
        let chk_id = widget_id(("hab-chk", hid.as_str()));
        ui.out.draw.circle(
            Point::new(chk_r.cx(), chk_r.cy()),
            12.0,
            if row.is_done { Some(tint) } else { None },
            Some((1.8, if row.is_done { tint } else { pal.hairline })),
        );
        if row.is_done {
            ui.out.draw.icon(chk_r, icons::CHECK, 11.5, Color::WHITE);
        }
        ui.click_spot(
            chk_id,
            chk_r,
            Action::ToggleHabitCheckin {
                habit_id: hid.clone(),
                date: state.habit_date,
            },
            CursorKind::Hand,
            None,
        );
    }
    let _ = inner.cut_right(6.0);
    if show_skip {
        let skip_r = inner.cut_right(28.0).center(26.0, 26.0);
        icon_button(
            ui,
            widget_id(("hab-skip", hid.as_str())),
            skip_r,
            icons::CANCEL_CIRCLE,
            11.5,
            row.is_skipped,
            copy.habit_skip,
            Action::ToggleHabitSkip(hid.clone()),
        );
        let _ = inner.cut_right(4.0);
    }
}

fn render_week_strip(ui: &mut Ui<'_, Action>, state: &AppState, today: NaiveDate, mut rect: Rect) {
    let p = ui.palette;
    let ws = strings_for(state.prefs.locale);
    let sel = state.habit_date;
    let mon_off = u64::from(sel.weekday().num_days_from_monday());
    let start = sel.checked_sub_days(Days::new(mon_off)).unwrap_or(sel);

    icon_button(
        ui,
        widget_id("hab-wk-prev"),
        rect.cut_left(30.0).center(30.0, 30.0),
        icons::CHEVRON_LEFT,
        13.0,
        false,
        "<",
        Action::HabitShiftWeek(-7),
    );
    let _ = rect.cut_left(8.0);
    if sel != today {
        pill_button(
            ui,
            widget_id("hab-wk-today"),
            rect.cut_right(76.0).center(74.0, 30.0),
            None,
            ws.today,
            ButtonTone::Secondary,
            Action::HabitSelectDate(today),
        );
        let _ = rect.cut_right(6.0);
    }
    icon_button(
        ui,
        widget_id("hab-wk-next"),
        rect.cut_right(30.0).center(30.0, 30.0),
        icons::CHEVRON_RIGHT,
        13.0,
        false,
        ">",
        Action::HabitShiftWeek(7),
    );
    let _ = rect.cut_right(8.0);

    let gap = 6.0;
    let cw = (rect.w - gap * 6.0) / 7.0;
    for off in 0..7_u64 {
        let day = start + Days::new(off);
        let cell = Rect::new(rect.x + u64_f32(off) * (cw + gap), rect.y, cw, rect.h);
        let id = widget_id(("hab-wk-day", off));
        let is_sel = day == sel;
        let is_today = day == today;
        if is_sel {
            ui.out.draw.fill_rect(cell, 9.0, p.accent);
        } else if is_today {
            ui.out.draw.fill_rect(cell, 9.0, p.accent_soft);
            ui.out
                .draw
                .stroke_rect(cell, 9.0, 1.0, p.accent.alpha(0.55));
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(cell, 9.0, p.glow);
        }
        ui.out.draw.text(
            Rect::new(cell.x, cell.y + 4.0, cell.w, 16.0),
            weekday_short(day.weekday(), state.prefs.locale),
            TextStyle::new(
                10.5,
                FontWeight::Medium,
                if is_sel { p.on_accent } else { p.muted },
            )
            .align(TextAlign::Center),
        );
        ui.out.draw.text(
            Rect::new(cell.x, cell.y + 21.0, cell.w, 22.0),
            day.day().to_string(),
            TextStyle::new(
                13.5,
                if is_sel || is_today {
                    FontWeight::Bold
                } else {
                    FontWeight::Medium
                },
                if is_sel {
                    p.on_accent
                } else if is_today {
                    p.accent
                } else {
                    p.text
                },
            )
            .align(TextAlign::Center)
            .tabular(),
        );
        ui.click_spot(
            id,
            cell,
            Action::HabitSelectDate(day),
            CursorKind::Hand,
            None,
        );
    }
}

fn render_habit_count_controls(
    ui: &mut Ui<'_, Action>,
    row: &HabitDayRow,
    tint: Color,
    inner: &mut Rect,
) {
    let p = ui.palette;
    let hid = &row.habit.id;
    let step_i = i32::try_from(row.habit.step_value.max(1)).unwrap_or(1);
    pill_button(
        ui,
        widget_id(("hab-inc", hid.as_str())),
        inner.cut_right(26.0).center(26.0, 26.0),
        Some(icons::ADD),
        "",
        ButtonTone::Secondary,
        Action::IncrementHabit {
            habit_id: hid.clone(),
            delta: step_i,
        },
    );
    let lbl = if row.habit.unit.trim().is_empty() {
        format!("{}/{}", row.value, row.target.max(1))
    } else {
        format!(
            "{}/{} {}",
            row.value,
            row.target.max(1),
            row.habit.unit.trim()
        )
    };
    ui.out.draw.text(
        inner.cut_right(64.0),
        lbl,
        TextStyle::new(
            12.0,
            FontWeight::SemiBold,
            if row.is_done { tint } else { p.text },
        )
        .align(TextAlign::Center)
        .tabular(),
    );
    pill_button(
        ui,
        widget_id(("hab-dec", hid.as_str())),
        inner.cut_right(26.0).center(26.0, 26.0),
        Some(icons::MINUS),
        "",
        ButtonTone::Secondary,
        Action::IncrementHabit {
            habit_id: hid.clone(),
            delta: -step_i,
        },
    );
}

/// Sticky 380px Right Habit Detail Panel (Edit | Archive | Delete | Close, KPI order Current|Best/30d|Total,
/// interactive Month Cal, 26-week container heatmap, Skip/Unskip, and hydrated daily note).
fn render_habit_detail_panel(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    habit: &HabitRecord,
    today: NaiveDate,
    rect: Rect,
) {
    let pal = ui.palette;
    let tint = Color::from_hex(&habit.color).map_or(pal.accent, |c| pal.badge_tint(c));
    let summary = compute_habit_stats(habit, &state.snapshot.habit_logs, today);

    ui.out.draw.fill_rect(rect, 0.0, pal.detail_bg);
    ui.out.draw.line(
        Point::new(rect.x, rect.y),
        Point::new(rect.x, rect.bottom()),
        1.0,
        pal.hairline,
    );

    let mut col = rect;
    render_habit_detail_header(ui, state, habit, tint, col.cut_top(48.0));

    let scroll_vp = col.inset(16.0, 12.0);
    let scroll_y = ui.register_scroll(widget_id("hab-detail-scroll"), scroll_vp, 720.0);
    ui.push_clip(scroll_vp, 0.0);
    let mut cur_y = scroll_vp.y - scroll_y;
    let base_x = scroll_vp.x;
    let panel_w = scroll_vp.w;

    if let Some(desc) = habit
        .description
        .as_deref()
        .filter(|s| !s.trim().is_empty())
    {
        ui.out.draw.text(
            Rect::new(base_x, cur_y, panel_w, 22.0),
            desc,
            TextStyle::new(12.5, FontWeight::Regular, pal.dim),
        );
        cur_y += 28.0;
    }

    render_habit_detail_kpis(ui, state, &summary, tint, base_x, cur_y, panel_w);
    cur_y += 130.0;

    cur_y += render_habit_month_cal(ui, state, habit, tint, base_x, cur_y, panel_w);
    cur_y += 14.0;
    cur_y += render_habit_heatmap_26w(ui, state, habit, tint, today, base_x, cur_y, panel_w);
    render_habit_detail_note(ui, state, habit, base_x, cur_y, panel_w);
    ui.pop_clip();
}

fn render_habit_detail_header(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    habit: &HabitRecord,
    tint: Color,
    rect: Rect,
) {
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let mut hdr = rect.inset(14.0, 8.0);
    ui.out.draw.line(
        Point::new(rect.x, rect.bottom()),
        Point::new(rect.right(), rect.bottom()),
        1.0,
        pal.hairline,
    );
    icon_button(
        ui,
        widget_id("hab-dp-close"),
        hdr.cut_right(28.0).center(28.0, 28.0),
        icons::CLOSE,
        12.5,
        false,
        copy.cancel,
        Action::CloseHabitDetail,
    );
    icon_button(
        ui,
        widget_id(("hab-del", habit.id.as_str())),
        hdr.cut_right(28.0).center(28.0, 28.0),
        icons::DELETE,
        12.5,
        false,
        copy.delete,
        Action::RequestDeleteHabit(habit.id.clone()),
    );
    icon_button(
        ui,
        widget_id(("hab-arch", habit.id.as_str())),
        hdr.cut_right(28.0).center(28.0, 28.0),
        icons::ARCHIVE,
        12.5,
        habit.archived,
        if habit.archived {
            if is_vi {
                "Bỏ lưu trữ"
            } else {
                "Unarchive"
            }
        } else if is_vi {
            "Lưu trữ"
        } else {
            "Archive"
        },
        Action::ToggleArchiveHabit(habit.id.clone()),
    );
    icon_button(
        ui,
        widget_id(("hab-edit", habit.id.as_str())),
        hdr.cut_right(28.0).center(28.0, 28.0),
        icons::EDIT,
        12.5,
        false,
        if is_vi { "Sửa" } else { "Edit" },
        Action::OpenEditHabitModal(habit.id.clone()),
    );
    let ico_r = hdr.cut_left(24.0);
    ui.out
        .draw
        .icon(ico_r, icons::habit_icon_glyph(&habit.icon), 15.0, tint);
    let _ = hdr.cut_left(6.0);
    ui.out.draw.text(
        hdr,
        &habit.name,
        TextStyle::new(15.0, FontWeight::Bold, pal.text),
    );
}

fn render_habit_detail_kpis(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    summary: &notoplus_domain::habits_ops::HabitStats,
    tint: Color,
    base_x: f32,
    cur_y: f32,
    panel_w: f32,
) {
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let ds = desktop_strings_for(state.prefs.locale);
    let total_lbl = if state.prefs.locale == LocaleMode::Vi {
        "Tổng lần xong"
    } else {
        "Total"
    };
    let kpis = [
        (
            copy.habit_streak,
            format!("{}d", summary.current_streak),
            tint,
        ),
        (
            copy.habit_best,
            format!("{}d", summary.best_streak),
            pal.warning,
        ),
        (
            ds.habits_rate_30d,
            format!("{}%", summary.completion_rate_30d),
            pal.info,
        ),
        (
            total_lbl,
            summary.total_completions.to_string(),
            pal.success,
        ),
    ];
    let kw = (panel_w - 8.0) * 0.5;
    for (idx, (lbl, val, col)) in kpis.into_iter().enumerate() {
        let tile = Rect::new(
            base_x + count_f32(idx % 2) * (kw + 8.0),
            cur_y + count_f32(idx / 2) * 60.0,
            kw,
            52.0,
        );
        ui.out.draw.fill_rect(tile, 9.0, pal.card);
        ui.out.draw.stroke_rect(tile, 9.0, 1.0, pal.hairline);
        ui.out.draw.text(
            Rect::new(tile.x + 10.0, tile.y + 6.0, tile.w - 20.0, 22.0),
            val,
            TextStyle::new(16.0, FontWeight::Bold, col).tabular(),
        );
        ui.out.draw.text(
            Rect::new(tile.x + 10.0, tile.y + 28.0, tile.w - 20.0, 16.0),
            lbl,
            TextStyle::new(11.0, FontWeight::Regular, pal.muted),
        );
    }
}

fn render_habit_detail_note(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    habit: &HabitRecord,
    base_x: f32,
    mut cur_y: f32,
    panel_w: f32,
) {
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let lid = habit_log_id(&habit.id, &format_date_ymd(state.habit_date));
    let is_skipped = state
        .snapshot
        .habit_logs
        .iter()
        .find(|l| l.id == lid)
        .is_some_and(|l| l.status == HabitLogStatus::Skipped);
    let mut note_hdr = Rect::new(base_x, cur_y, panel_w, 26.0);
    pill_button(
        ui,
        widget_id("hab-dp-skip"),
        note_hdr.cut_right(148.0),
        Some(icons::CANCEL_CIRCLE),
        if is_skipped {
            if is_vi {
                "Bỏ qua: Tắt"
            } else {
                "Unskip day"
            }
        } else if is_vi {
            "Bỏ qua hôm nay"
        } else {
            "Skip day"
        },
        if is_skipped {
            ButtonTone::Primary
        } else {
            ButtonTone::Secondary
        },
        Action::ToggleHabitSkip(habit.id.clone()),
    );
    let date_lbl = state
        .prefs
        .date_format
        .format_short_day_month(state.habit_date);
    ui.out.draw.text(
        note_hdr,
        if is_vi {
            format!("Ghi chú ({date_lbl})")
        } else {
            format!("Note ({date_lbl})")
        },
        TextStyle::new(12.0, FontWeight::SemiBold, pal.dim).tabular(),
    );
    cur_y += 32.0;

    let mut note_r = Rect::new(base_x, cur_y, panel_w, 34.0);
    let save_r = note_r.cut_right(68.0);
    let _ = note_r.cut_right(6.0);
    text_input_box(
        ui,
        widget_id(("input", InputTarget::HabitNote)),
        note_r,
        &state.habit_note_buf,
        copy.habit_note_placeholder,
        Action::FocusInput(InputTarget::HabitNote),
    );
    pill_button(
        ui,
        widget_id("hab-note-save"),
        save_r,
        None,
        copy.save,
        ButtonTone::Primary,
        Action::SaveHabitNote,
    );
}

fn render_habit_heatmap_26w(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    habit: &HabitRecord,
    tint: Color,
    today: NaiveDate,
    base_x: f32,
    cur_y: f32,
    panel_w: f32,
) -> f32 {
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    ui.out.draw.text(
        Rect::new(base_x, cur_y, panel_w, 20.0),
        copy.habit_heatmap,
        TextStyle::new(12.0, FontWeight::SemiBold, pal.dim),
    );
    let cells = build_habit_heatmap(habit, &state.snapshot.habit_logs, today, 26);
    let inner_w = (panel_w - 16.0).max(160.0);
    let gap = 2.0_f32;
    let cell_sz = ((inner_w - 25.0 * gap) / 26.0).clamp(6.0, 12.0);
    let grid_h = 7.0 * cell_sz + 6.0 * gap;
    let box_r = Rect::new(base_x, cur_y + 24.0, panel_w, grid_h + 16.0);
    ui.out.draw.fill_rect(box_r, 10.0, pal.well);
    ui.out.draw.stroke_rect(box_r, 10.0, 1.0, pal.hairline);
    for (idx, cell) in cells.iter().enumerate() {
        let cr = Rect::new(
            box_r.x + 8.0 + count_f32(idx / 7) * (cell_sz + gap),
            box_r.y + 8.0 + count_f32(idx % 7) * (cell_sz + gap),
            cell_sz,
            cell_sz,
        );
        let fill = match cell.level {
            0 => pal.track,
            1 => tint.alpha(0.32),
            2 => tint.alpha(0.55),
            3 => tint.alpha(0.78),
            _ => tint,
        };
        ui.out.draw.fill_rect(cr, 2.0, fill);
    }
    24.0 + box_r.h + 14.0
}

fn render_habit_month_cal(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    habit: &HabitRecord,
    tint: Color,
    origin_x: f32,
    origin_y: f32,
    width: f32,
) -> f32 {
    let pal = ui.palette;
    let ws = strings_for(state.prefs.locale);
    let anchor = state.habit_cal_month;
    let first = NaiveDate::from_ymd_opt(anchor.year(), anchor.month(), 1).unwrap_or(anchor);
    let lead = usize::try_from(first.weekday().num_days_from_monday()).unwrap_or(0);
    let next_m = shift_naive_month(first, 1);
    let dim = usize::try_from((next_m - first).num_days()).unwrap_or(30);

    let mut hdr = Rect::new(origin_x, origin_y, width, 26.0);
    icon_button(
        ui,
        widget_id("hab-cal-next"),
        hdr.cut_right(24.0).center(24.0, 24.0),
        icons::CHEVRON_RIGHT,
        11.0,
        false,
        ">",
        Action::HabitShiftCalMonth(1),
    );
    let _ = hdr.cut_right(2.0);
    icon_button(
        ui,
        widget_id("hab-cal-prev"),
        hdr.cut_right(24.0).center(24.0, 24.0),
        icons::CHEVRON_LEFT,
        11.0,
        false,
        "<",
        Action::HabitShiftCalMonth(-1),
    );
    ui.out.draw.text(
        hdr,
        format!("{:02}/{}", anchor.month(), anchor.year()),
        TextStyle::new(12.5, FontWeight::SemiBold, pal.text).tabular(),
    );

    let cw = width / 7.0;
    let wds = [
        ws.weekday_mon,
        ws.weekday_tue,
        ws.weekday_wed,
        ws.weekday_thu,
        ws.weekday_fri,
        ws.weekday_sat,
        ws.weekday_sun,
    ];
    for (idx, wd) in wds.iter().enumerate() {
        ui.out.draw.text(
            Rect::new(origin_x + count_f32(idx) * cw, origin_y + 28.0, cw, 16.0),
            *wd,
            TextStyle::new(10.0, FontWeight::Medium, pal.muted).align(TextAlign::Center),
        );
    }

    let total_cells = (lead + dim).div_ceil(7) * 7;
    let rows = total_cells / 7;
    for cell_i in 0..total_cells {
        if cell_i < lead || cell_i >= lead + dim {
            continue;
        }
        let dnum = u32::try_from(cell_i - lead + 1).unwrap_or(1);
        let day = NaiveDate::from_ymd_opt(anchor.year(), anchor.month(), dnum).unwrap_or(first);
        let lid = habit_log_id(&habit.id, &format_date_ymd(day));
        let log = state.snapshot.habit_logs.iter().find(|l| l.id == lid);
        let done = log.is_some_and(|l| is_log_completed(habit, l));
        let skipped = log.is_some_and(|l| l.status == HabitLogStatus::Skipped);
        let is_sel = day == state.habit_date;
        let cell_r = Rect::new(
            origin_x + count_f32(cell_i % 7) * cw + 2.0,
            origin_y + 46.0 + count_f32(cell_i / 7) * 30.0,
            cw - 4.0,
            26.0,
        );
        let cid = widget_id(("hab-mc-d", cell_i));
        if done {
            ui.out.draw.fill_rect(cell_r, 6.0, tint);
        } else if skipped {
            ui.out.draw.fill_rect(cell_r, 6.0, pal.warning.alpha(0.28));
        } else if ui.is_hovered(cid) {
            ui.out.draw.fill_rect(cell_r, 6.0, pal.glow);
        }
        if is_sel {
            ui.out.draw.stroke_rect(cell_r, 6.0, 1.5, pal.text);
        }
        ui.out.draw.text(
            cell_r,
            dnum.to_string(),
            TextStyle::new(
                11.0,
                if done || is_sel {
                    FontWeight::Bold
                } else {
                    FontWeight::Regular
                },
                if done { Color::WHITE } else { pal.text },
            )
            .align(TextAlign::Center)
            .tabular(),
        );
        ui.click_spot(
            cid,
            cell_r,
            Action::ToggleHabitCheckin {
                habit_id: habit.id.clone(),
                date: day,
            },
            CursorKind::Hand,
            None,
        );
    }
    48.0 + count_f32(rows) * 30.0
}

// ============================================================================
// Full 480px Habit Create / Edit Modal (1:1 GPUI)
// ============================================================================

pub(crate) fn render_habit_editor_modal(ui: &mut Ui<'_, Action>, state: &AppState) {
    let Some(ed) = &state.habit_editor else {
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
        widget_id("hed-scrim"),
        ui.viewport,
        Action::CloseOverlays,
        CursorKind::Arrow,
        None,
    );

    let mh = (ui.viewport.h - 40.0).clamp(380.0, 580.0);
    let modal = ui.viewport.center(480.0, mh);
    draw_popover_surface(ui, modal);
    let mut inner = modal.inset(18.0, 14.0);

    let title = match (ed.editing_id.is_some(), is_vi) {
        (true, true) => "Chỉnh sửa thói quen",
        (true, false) => "Edit Habit",
        (false, true) => "Thói quen mới",
        (false, false) => "New Habit",
    };
    ui.out.draw.text(
        inner.cut_top(26.0),
        title,
        TextStyle::new(15.5, FontWeight::SemiBold, p.text),
    );
    let _ = inner.cut_top(8.0);

    let mut ftr = inner.cut_bottom(34.0);
    let ok_r = ftr.cut_right(98.0);
    let _ = ftr.cut_right(8.0);
    let cancel_r = ftr.cut_right(82.0);
    pill_button(
        ui,
        widget_id("hed-cancel"),
        cancel_r,
        None,
        copy.cancel,
        ButtonTone::Secondary,
        Action::CloseOverlays,
    );
    pill_button(
        ui,
        widget_id("hed-save"),
        ok_r,
        None,
        if ed.editing_id.is_some() {
            copy.save
        } else {
            copy.add_btn
        },
        ButtonTone::Primary,
        Action::HabitEditorSubmit,
    );
    let _ = inner.cut_bottom(8.0);

    let sy = ui.register_scroll(widget_id("hed-body-scroll"), inner, 540.0);
    ui.push_clip(inner, 4.0);
    let mut y = inner.y - sy;
    let x = inner.x;
    let w = inner.w;

    y = render_habit_editor_basics(ui, ed, x, y, w, is_vi, copy.habit_name_placeholder);
    y = render_habit_editor_goal_and_freq(ui, ed, x, y, w, is_vi);
    render_habit_editor_time_and_reminder(ui, ed, x, y, w, is_vi);
    ui.pop_clip();
    ui.set_layer(0);
}

fn render_habit_editor_basics(
    ui: &mut Ui<'_, Action>,
    ed: &HabitEditorState,
    origin_x: f32,
    mut cur_y: f32,
    width: f32,
    is_vi: bool,
    name_ph: &str,
) -> f32 {
    let pal = ui.palette;
    text_input_box(
        ui,
        widget_id(("input", InputTarget::HabitEditorName)),
        Rect::new(origin_x, cur_y, width, 34.0),
        &ed.name_buf,
        name_ph,
        Action::FocusInput(InputTarget::HabitEditorName),
    );
    cur_y += 42.0;
    text_input_box(
        ui,
        widget_id(("input", InputTarget::HabitEditorDesc)),
        Rect::new(origin_x, cur_y, width, 34.0),
        &ed.desc_buf,
        if is_vi {
            "Mô tả (tuỳ chọn)..."
        } else {
            "Description (optional)..."
        },
        Action::FocusInput(InputTarget::HabitEditorDesc),
    );
    cur_y += 44.0;

    let cw = width / 10.0;
    for (idx, hex) in HABIT_COLORS_10.iter().enumerate() {
        let cell_r = Rect::new(origin_x + count_f32(idx) * cw, cur_y, cw, 28.0);
        let swatch = Color::from_hex(hex).unwrap_or(pal.accent);
        let on = ed.color.eq_ignore_ascii_case(hex);
        ui.out.draw.circle(
            Point::new(cell_r.cx(), cell_r.cy()),
            if on { 10.5 } else { 8.5 },
            Some(swatch),
            on.then_some((2.0, pal.text)),
        );
        ui.click_spot(
            widget_id(("hed-col", idx)),
            cell_r,
            Action::HabitEditorSetColor((*hex).to_string()),
            CursorKind::Hand,
            None,
        );
    }
    cur_y += 36.0;

    for (idx, name) in HABIT_ICONS_10.iter().enumerate() {
        let cell_r = Rect::new(origin_x + count_f32(idx) * cw + 2.0, cur_y, cw - 4.0, 32.0);
        let on = ed.icon.eq_ignore_ascii_case(name);
        let id = widget_id(("hed-ico", idx));
        if on {
            ui.out.draw.fill_rect(cell_r, 7.0, pal.accent_soft);
            ui.out.draw.stroke_rect(cell_r, 7.0, 1.0, pal.accent);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(cell_r, 7.0, pal.glow);
        }
        ui.out.draw.icon(
            cell_r,
            icons::habit_icon_glyph(name),
            14.5,
            if on { pal.accent } else { pal.text },
        );
        ui.click_spot(
            id,
            cell_r,
            Action::HabitEditorSetIcon((*name).to_string()),
            CursorKind::Hand,
            None,
        );
    }
    cur_y + 42.0
}

fn render_habit_editor_goal_and_freq(
    ui: &mut Ui<'_, Action>,
    ed: &HabitEditorState,
    origin_x: f32,
    mut cur_y: f32,
    width: f32,
    is_vi: bool,
) -> f32 {
    segmented_control(
        ui,
        widget_id("hed-goal"),
        Rect::new(origin_x, cur_y, width, 32.0),
        &[
            (
                if is_vi {
                    "Đánh dấu (Check)"
                } else {
                    "Check-in"
                },
                Action::HabitEditorSetGoalType(HabitGoalType::Check),
            ),
            (
                if is_vi {
                    "Đếm số lượng (Count)"
                } else {
                    "Count Target"
                },
                Action::HabitEditorSetGoalType(HabitGoalType::Count),
            ),
        ],
        usize::from(ed.goal_type == HabitGoalType::Count),
    );
    cur_y += 40.0;
    if ed.goal_type == HabitGoalType::Count {
        let mut grow = Rect::new(origin_x, cur_y, width, 32.0);
        let left = grow.cut_left((width - 8.0) * 0.45);
        let _ = grow.cut_left(8.0);
        text_input_box(
            ui,
            widget_id(("input", InputTarget::HabitEditorTarget)),
            left,
            &ed.target_buf,
            if is_vi {
                "Mục tiêu (VD: 8)"
            } else {
                "Target (e.g. 8)"
            },
            Action::FocusInput(InputTarget::HabitEditorTarget),
        );
        text_input_box(
            ui,
            widget_id(("input", InputTarget::HabitEditorUnit)),
            grow,
            &ed.unit_buf,
            if is_vi {
                "Đơn vị (ly, trang...)"
            } else {
                "Unit (cups, pages...)"
            },
            Action::FocusInput(InputTarget::HabitEditorUnit),
        );
        cur_y += 40.0;
    }

    let f_idx = match ed.frequency {
        HabitFrequency::Daily => 0,
        HabitFrequency::SpecificDays { .. } => 1,
        HabitFrequency::TimesPerWeek { .. } => 2,
    };
    segmented_control(
        ui,
        widget_id("hed-freq"),
        Rect::new(origin_x, cur_y, width, 32.0),
        &[
            (
                if is_vi { "Hằng ngày" } else { "Daily" },
                Action::HabitEditorSetFreqMode(0),
            ),
            (
                if is_vi {
                    "Ngày cụ thể"
                } else {
                    "Specific days"
                },
                Action::HabitEditorSetFreqMode(1),
            ),
            (
                if is_vi {
                    "Số lần / tuần"
                } else {
                    "Times / week"
                },
                Action::HabitEditorSetFreqMode(2),
            ),
        ],
        f_idx,
    );
    cur_y += 40.0;
    render_habit_editor_freq_details(ui, ed, origin_x, cur_y, width, is_vi)
}

fn render_habit_editor_freq_details(
    ui: &mut Ui<'_, Action>,
    ed: &HabitEditorState,
    origin_x: f32,
    cur_y: f32,
    width: f32,
    is_vi: bool,
) -> f32 {
    let pal = ui.palette;
    match ed.frequency {
        HabitFrequency::SpecificDays { .. } => {
            let days = if is_vi {
                ["CN", "T2", "T3", "T4", "T5", "T6", "T7"]
            } else {
                ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
            };
            let dw = (width - 24.0) / 7.0;
            for (idx, lbl) in days.iter().enumerate() {
                let dv = u8::try_from(idx).unwrap_or(0);
                let on = ed.weekdays.contains(&dv);
                pill_button(
                    ui,
                    widget_id(("hed-wd", idx)),
                    Rect::new(origin_x + count_f32(idx) * (dw + 4.0), cur_y, dw, 28.0),
                    None,
                    lbl,
                    if on {
                        ButtonTone::Primary
                    } else {
                        ButtonTone::Secondary
                    },
                    Action::HabitEditorToggleWeekday(dv),
                );
            }
            cur_y + 36.0
        }
        HabitFrequency::TimesPerWeek { .. } => {
            let mut row = Rect::new(origin_x, cur_y, width, 30.0);
            pill_button(
                ui,
                widget_id("hed-tpw-dec"),
                row.cut_left(34.0),
                Some(icons::MINUS),
                "",
                ButtonTone::Secondary,
                Action::HabitEditorStepTimesPerWeek(-1),
            );
            ui.out.draw.text(
                row.cut_left(130.0),
                if is_vi {
                    format!("{} lần / tuần", ed.times_per_week)
                } else {
                    format!("{} times / week", ed.times_per_week)
                },
                TextStyle::new(13.0, FontWeight::SemiBold, pal.text)
                    .align(TextAlign::Center)
                    .tabular(),
            );
            pill_button(
                ui,
                widget_id("hed-tpw-inc"),
                row.cut_left(34.0),
                Some(icons::ADD),
                "",
                ButtonTone::Secondary,
                Action::HabitEditorStepTimesPerWeek(1),
            );
            cur_y + 38.0
        }
        HabitFrequency::Daily => cur_y,
    }
}

fn render_habit_editor_time_and_reminder(
    ui: &mut Ui<'_, Action>,
    ed: &HabitEditorState,
    x: f32,
    mut y: f32,
    w: f32,
    is_vi: bool,
) {
    let p = ui.palette;
    let tod_idx = match ed.time_of_day {
        HabitTimeOfDay::Morning => 0,
        HabitTimeOfDay::Afternoon => 1,
        HabitTimeOfDay::Evening => 2,
        HabitTimeOfDay::Anytime => 3,
    };
    segmented_control(
        ui,
        widget_id("hed-tod"),
        Rect::new(x, y, w, 32.0),
        &[
            (
                if is_vi { "Sáng" } else { "Morning" },
                Action::HabitEditorSetTimeOfDay(HabitTimeOfDay::Morning),
            ),
            (
                if is_vi { "Chiều" } else { "Afternoon" },
                Action::HabitEditorSetTimeOfDay(HabitTimeOfDay::Afternoon),
            ),
            (
                if is_vi { "Tối" } else { "Evening" },
                Action::HabitEditorSetTimeOfDay(HabitTimeOfDay::Evening),
            ),
            (
                if is_vi { "Bất kỳ" } else { "Anytime" },
                Action::HabitEditorSetTimeOfDay(HabitTimeOfDay::Anytime),
            ),
        ],
        tod_idx,
    );
    y += 42.0;

    let mut rrow = Rect::new(x, y, w, 30.0);
    let sw = rrow.cut_right(44.0).center(40.0, 22.0);
    ui.out.draw.text(
        rrow,
        if is_vi {
            "Nhắc nhở hằng ngày"
        } else {
            "Daily reminder"
        },
        TextStyle::new(13.0, FontWeight::Medium, p.text),
    );
    switch_control(
        ui,
        widget_id("hed-rem-sw"),
        sw,
        ed.reminder_enabled,
        Action::HabitEditorToggleReminder,
    );
    y += 36.0;

    if ed.reminder_enabled {
        let mut r2 = Rect::new(x, y, w, 32.0);
        text_input_box(
            ui,
            widget_id(("input", InputTarget::HabitEditorRemTime)),
            r2.cut_left(104.0),
            &ed.reminder_time_buf,
            "08:00",
            Action::FocusInput(InputTarget::HabitEditorRemTime),
        );
        let _ = r2.cut_left(10.0);
        segmented_control(
            ui,
            widget_id("hed-rem-mode"),
            r2,
            &[
                (
                    if is_vi { "Thông báo" } else { "Notification" },
                    Action::HabitEditorSetReminderAlarm(false),
                ),
                (
                    if is_vi { "Báo thức" } else { "Alarm" },
                    Action::HabitEditorSetReminderAlarm(true),
                ),
            ],
            usize::from(ed.reminder_is_alarm),
        );
    }
}
