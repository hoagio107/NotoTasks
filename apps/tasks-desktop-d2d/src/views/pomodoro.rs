//! Focus / Pomodoro View matching GPUI `views/tasks/focus.rs` 1:1 on Smooth frosted glass:
//! Titleless 54px bar (`Pomodoro | Stopwatch` left; `Ticking Sound | Tasks Drawer | Stats Drawer` right;
//! drawers closed by default), draining Countdown arc, target pill tucked under arc toggling `[15..60m]`,
//! 3-state center label (`Running`/`Paused`/`Start`), centered 3-circle pill dock (`Reset | Play/Pause | Stop&Save`),
//! 350px Focus Tasks Drawer (`Active | Archived` presets + create + Today's Tasks), and
//! 360px Focus Stats Drawer (4 KPI tiles w/ Daily Goal % & 3px bar + Day-grouped timeline).

use crate::actions::Action;
use crate::copy::copy_for;
use crate::modal_state::{FocusPresetTab, FocusSidePanel};
use crate::state::{AppState, InputTarget};
use crate::views::{count_f32, u32_f32};
use chrono::Local;
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, focus_orange_amber_gauge, icon_button, pill_button, segmented_control,
    text_input_box,
};
use notoplus_domain::models::{FocusSessionRecord, LocaleMode};
use notoplus_domain::recurrence::{local_hh_mm, local_ms_to_naive_date};

const DURATION_PRESETS_MIN: [u32; 5] = [15, 25, 35, 45, 60];
const DAILY_FOCUS_GOAL_MINS: u32 = 120;

pub(crate) fn render_pomodoro_view(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    rect: Rect,
    viewport_w: f32,
) {
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;

    let mut outer = rect;
    let side_r = match state.focus_side_panel {
        FocusSidePanel::Tasks if viewport_w >= 880.0 => {
            Some((FocusSidePanel::Tasks, outer.cut_right(350.0)))
        }
        FocusSidePanel::Stats if viewport_w >= 880.0 => {
            Some((FocusSidePanel::Stats, outer.cut_right(360.0)))
        }
        _ => None,
    };

    let mut main = outer;
    // Titleless 54px header bar matching GPUI `focus.rs` 1:1
    let mut hdr = main.cut_top(54.0).inset(20.0, 10.0);
    segmented_control(
        ui,
        widget_id("focus-mode-seg"),
        hdr.cut_left(212.0).center(212.0, 32.0),
        &[
            (copy.pomo_countdown, Action::PomodoroSetStopwatch(false)),
            (copy.pomo_stopwatch, Action::PomodoroSetStopwatch(true)),
        ],
        usize::from(state.pomodoro.is_stopwatch),
    );
    // Right tools: Stats Drawer, Tasks Drawer, Ticking Sound Bell
    icon_button(
        ui,
        widget_id("focus-btn-stats"),
        hdr.cut_right(32.0).center(32.0, 32.0),
        icons::CHART,
        14.5,
        state.focus_side_panel == FocusSidePanel::Stats,
        if is_vi {
            "Thống kê tập trung"
        } else {
            "Focus stats"
        },
        Action::FocusSetSidePanel(FocusSidePanel::Stats),
    );
    let _ = hdr.cut_right(4.0);
    icon_button(
        ui,
        widget_id("focus-btn-tasks"),
        hdr.cut_right(32.0).center(32.0, 32.0),
        icons::LIST,
        14.5,
        state.focus_side_panel == FocusSidePanel::Tasks,
        if is_vi {
            "Mẫu & Công việc"
        } else {
            "Presets & Tasks"
        },
        Action::FocusSetSidePanel(FocusSidePanel::Tasks),
    );
    let _ = hdr.cut_right(4.0);
    icon_button(
        ui,
        widget_id("focus-btn-tick"),
        hdr.cut_right(32.0).center(32.0, 32.0),
        icons::BELL,
        14.0,
        state.focus_ticking_sound,
        if is_vi {
            "Âm thanh tích tắc"
        } else {
            "Ticking sound"
        },
        Action::FocusToggleTickingSound,
    );
    if hdr.w > 12.0 {
        ui.add_caption(hdr);
    }

    render_focus_center_stage(ui, state, main);

    if let Some((panel, sr)) = side_r {
        match panel {
            FocusSidePanel::Tasks => render_focus_tasks_drawer(ui, state, sr, is_vi),
            FocusSidePanel::Stats => render_focus_stats_drawer(ui, state, sr, is_vi),
            FocusSidePanel::None => {}
        }
    }
}

fn render_focus_center_stage(ui: &mut Ui<'_, Action>, state: &AppState, main: Rect) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let center_x = main.cx();
    let gauge_sz = (main.h * 0.56).clamp(240.0, 336.0);
    let radius = gauge_sz * (136.0 / 336.0);
    let stroke = (gauge_sz * (15.0 / 336.0)).clamp(11.0, 16.0);
    let gauge_cy = main.y + gauge_sz * 0.52 + 12.0;
    let gauge_center = Point::new(center_x, gauge_cy);

    // Draining countdown arc (`remaining / total`, matching GPUI 1:1!)
    let (secs, progress) = if state.pomodoro.is_stopwatch {
        let prog = u32_f32(state.pomodoro.elapsed_secs % 3600) / 3600.0;
        (state.pomodoro.elapsed_secs, prog)
    } else {
        let total = state.pomodoro.total_secs.max(1);
        (
            state.pomodoro.remaining_secs,
            u32_f32(state.pomodoro.remaining_secs) / u32_f32(total),
        )
    };

    focus_orange_amber_gauge(ui, gauge_center, radius, stroke, progress);

    let clock_str = format!("{:02}:{:02}", secs / 60, secs % 60);
    let clock_sz = (gauge_sz * (58.0 / 336.0)).clamp(42.0, 58.0);
    ui.out.draw.text(
        Rect::new(
            center_x - 130.0,
            gauge_cy - clock_sz * 0.72,
            260.0,
            clock_sz + 8.0,
        ),
        clock_str,
        TextStyle::new(clock_sz, FontWeight::Bold, p.text)
            .align(TextAlign::Center)
            .tabular(),
    );

    // 3-state center label: Running / Paused / Start
    let has_progress = if state.pomodoro.is_stopwatch {
        state.pomodoro.elapsed_secs > 0
    } else {
        state.pomodoro.remaining_secs < state.pomodoro.total_secs
    };
    let status_lbl = if state.pomodoro.running {
        if is_vi { "Đang chạy" } else { "Running" }
    } else if has_progress {
        if is_vi {
            "Đang tạm dừng"
        } else {
            "Paused"
        }
    } else {
        copy.pomo_start
    };
    let st_r = Rect::new(center_x - 72.0, gauge_cy + clock_sz * 0.32, 144.0, 28.0);
    let st_id = widget_id("focus-center-status");
    if ui.is_hovered(st_id) {
        ui.out.draw.fill_rect(st_r, 14.0, p.glow);
    }
    ui.out.draw.text(
        st_r,
        status_lbl,
        TextStyle::new(
            14.5,
            FontWeight::Medium,
            if state.pomodoro.running {
                p.accent
            } else {
                p.muted
            },
        )
        .align(TextAlign::Center),
    );
    ui.click_spot(
        st_id,
        st_r,
        Action::PomodoroStartPause,
        CursorKind::Hand,
        None,
    );

    // Target pill tucked right inside/under open bottom of 270° arc, toggling `[15..60m]` presets on click
    let target_y = gauge_cy + radius * 0.78;
    render_focus_target_and_dock(ui, state, center_x, target_y, is_vi);
}

fn render_focus_target_and_dock(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    center_x: f32,
    mut y: f32,
    is_vi: bool,
) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let target_mins = (state.pomodoro.total_secs / 60).max(1);
    let linked_title = state
        .pomodoro
        .linked_task_id
        .as_deref()
        .and_then(|tid| state.snapshot.tasks.iter().find(|t| t.id == tid))
        .map(|t| t.title.as_str())
        .or_else(|| {
            state
                .prefs
                .focus_presets
                .iter()
                .find(|pr| pr.id == state.pomodoro.active_preset_id)
                .map(|pr| pr.name.as_str())
        });
    let target_text = match linked_title {
        Some(t) => format!("{t} • {target_mins}m"),
        None => format!("{} • {target_mins}m", copy.pomo_no_linked_task),
    };
    let pill_w =
        (ui.measure(&target_text, 13.0, FontWeight::Medium, true) + 42.0).clamp(168.0, 340.0);
    let target_r = Rect::new(center_x - pill_w * 0.5, y, pill_w, 34.0);
    let tid_btn = widget_id("focus-target-pill");
    ui.out.draw.fill_rect(
        target_r,
        17.0,
        if state.focus_presets_picker_open {
            p.accent_soft
        } else if ui.is_hovered(tid_btn) {
            p.card_hover
        } else {
            p.card
        },
    );
    ui.out.draw.stroke_rect(
        target_r,
        17.0,
        1.0,
        if state.focus_presets_picker_open {
            p.accent
        } else {
            p.hairline
        },
    );
    ui.out.draw.text(
        target_r.inset(14.0, 0.0),
        target_text,
        TextStyle::new(13.0, FontWeight::Medium, p.text)
            .align(TextAlign::Center)
            .tabular(),
    );
    ui.click_spot(
        tid_btn,
        target_r,
        Action::FocusTogglePresetsPicker,
        CursorKind::Hand,
        Some(
            if is_vi {
                "Chọn thời lượng"
            } else {
                "Pick duration"
            }
            .to_string(),
        ),
    );
    y += 46.0;

    // Collapsible `[15, 25, 35, 45, 60]` presets strip toggled by target pill
    if state.focus_presets_picker_open && !state.pomodoro.is_stopwatch {
        let chip_w = 52.0;
        let gap = 8.0;
        let total_w = 5.0 * chip_w + 4.0 * gap;
        let sx = center_x - total_w * 0.5;
        for (idx, &mins) in DURATION_PRESETS_MIN.iter().enumerate() {
            let cr = Rect::new(sx + count_f32(idx) * (chip_w + gap), y, chip_w, 30.0);
            let active = state.pomodoro.total_secs == mins * 60;
            pill_button(
                ui,
                widget_id(("focus-dur", mins)),
                cr,
                None,
                &format!("{mins}m"),
                if active {
                    ButtonTone::Primary
                } else {
                    ButtonTone::Secondary
                },
                Action::PomodoroSetMinutes(mins),
            );
        }
        y += 42.0;
    }

    render_focus_circle_dock(ui, state, center_x, y);
}

fn render_focus_circle_dock(ui: &mut Ui<'_, Action>, state: &AppState, center_x: f32, cur_y: f32) {
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let dock_w = 198.0;
    let dock_r = Rect::new(center_x - dock_w * 0.5, cur_y, dock_w, 72.0);
    ui.out.draw.fill_rect(dock_r, 36.0, pal.card);
    ui.out.draw.stroke_rect(dock_r, 36.0, 1.0, pal.hairline);

    let reset_c = Point::new(dock_r.x + 36.0, dock_r.cy());
    let play_c = Point::new(dock_r.cx(), dock_r.cy());
    let save_c = Point::new(dock_r.right() - 36.0, dock_r.cy());

    draw_circle_dock_btn(
        ui,
        widget_id("focus-reset"),
        reset_c,
        25.0,
        icons::RESET,
        16.0,
        false,
        copy.pomo_reset,
        Action::PomodoroReset,
    );
    draw_circle_dock_btn(
        ui,
        widget_id("focus-start-pause"),
        play_c,
        29.0,
        if state.pomodoro.running {
            icons::PAUSE
        } else {
            icons::PLAY
        },
        19.0,
        true,
        if state.pomodoro.running {
            copy.pomo_pause
        } else {
            copy.pomo_start
        },
        Action::PomodoroStartPause,
    );
    draw_circle_dock_btn(
        ui,
        widget_id("focus-log"),
        save_c,
        25.0,
        icons::CHECK,
        16.0,
        false,
        copy.pomo_complete_log,
        Action::PomodoroLogNow,
    );
}

#[expect(
    clippy::too_many_arguments,
    reason = "Circular dock button accepts center, radius, icon, size, primary style, tooltip, and action"
)]
fn draw_circle_dock_btn(
    ui: &mut Ui<'_, Action>,
    id: u64,
    center: Point,
    radius: f32,
    glyph: &str,
    icon_sz: f32,
    primary: bool,
    tip: &str,
    action: Action,
) {
    let p = ui.palette;
    let rect = Rect::new(
        center.x - radius,
        center.y - radius,
        radius * 2.0,
        radius * 2.0,
    );
    let bg = if primary {
        if ui.is_hovered(id) {
            p.accent.mix(Color::WHITE, 0.10)
        } else {
            p.accent
        }
    } else if ui.is_hovered(id) {
        p.card_hover
    } else {
        p.well
    };
    let fg = if primary { p.on_accent } else { p.text };
    ui.out.draw.circle(center, radius, Some(bg), None);
    ui.out.draw.icon(rect, glyph, icon_sz, fg);
    ui.click_spot(id, rect, action, CursorKind::Hand, Some(tip.to_string()));
}

// ============================================================================
// 350px Focus Tasks Drawer (`Active | Archived` presets + create + Today's Tasks)
// ============================================================================

fn render_focus_tasks_drawer(ui: &mut Ui<'_, Action>, state: &AppState, rect: Rect, is_vi: bool) {
    let p = ui.palette;
    ui.out.draw.fill_rect(rect, 0.0, p.detail_bg);
    ui.out.draw.line(
        Point::new(rect.x, rect.y),
        Point::new(rect.x, rect.bottom()),
        1.0,
        p.hairline,
    );
    let mut inner = rect.inset(14.0, 12.0);
    let mut hdr = inner.cut_top(28.0);
    icon_button(
        ui,
        widget_id("ftd-close"),
        hdr.cut_right(26.0),
        icons::CLOSE,
        11.5,
        false,
        "Close",
        Action::FocusSetSidePanel(FocusSidePanel::None),
    );
    ui.out.draw.text(
        hdr,
        if is_vi {
            "Mẫu tập trung & Công việc"
        } else {
            "Presets & Today's Tasks"
        },
        TextStyle::new(14.0, FontWeight::SemiBold, p.text),
    );
    let _ = inner.cut_top(8.0);

    // Active | Archived preset tabs
    segmented_control(
        ui,
        widget_id("ftd-ptab"),
        inner.cut_top(30.0),
        &[
            (
                if is_vi { "Đang dùng" } else { "Active" },
                Action::FocusSetPresetTab(FocusPresetTab::Active),
            ),
            (
                if is_vi { "Lưu trữ" } else { "Archived" },
                Action::FocusSetPresetTab(FocusPresetTab::Archived),
            ),
        ],
        usize::from(state.focus_preset_tab == FocusPresetTab::Archived),
    );
    let _ = inner.cut_top(8.0);

    // Inline Create Preset input + button
    if state.focus_preset_tab == FocusPresetTab::Active {
        let mut add_r = inner.cut_top(32.0);
        let btn = add_r.cut_right(32.0);
        let _ = add_r.cut_right(6.0);
        text_input_box(
            ui,
            widget_id(("input", InputTarget::FocusPresetName)),
            add_r,
            &state.focus_preset_input,
            if is_vi {
                "Tạo mẫu mới..."
            } else {
                "New focus preset..."
            },
            Action::FocusInput(InputTarget::FocusPresetName),
        );
        pill_button(
            ui,
            widget_id("ftd-preset-add"),
            btn,
            Some(icons::ADD),
            "",
            ButtonTone::Primary,
            Action::FocusCreatePresetSubmit,
        );
        let _ = inner.cut_top(10.0);
    }

    let show_arch = state.focus_preset_tab == FocusPresetTab::Archived;
    let presets: Vec<_> = state
        .prefs
        .focus_presets
        .iter()
        .filter(|pr| pr.archived == show_arch)
        .collect();
    let open_tasks: Vec<_> = state
        .snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id.is_none() && !t.completed && !t.is_cancelled() && !t.is_trashed())
        .take(15)
        .collect();

    let est_h = count_f32(presets.len()) * 42.0 + count_f32(open_tasks.len()) * 44.0 + 90.0;
    let sy = ui.register_scroll(widget_id("ftd-scroll"), inner, est_h);
    ui.push_clip(inner, 4.0);
    let mut cur_y = inner.y - sy;
    cur_y = render_focus_preset_rows(ui, state, &presets, inner, cur_y);

    cur_y += 10.0;
    ui.out.draw.line(
        Point::new(inner.x, cur_y),
        Point::new(inner.right(), cur_y),
        1.0,
        p.hairline,
    );
    cur_y += 10.0;
    ui.out.draw.text(
        Rect::new(inner.x, cur_y, inner.w, 22.0),
        if is_vi {
            "Công việc hôm nay"
        } else {
            "Today's Tasks"
        },
        TextStyle::new(12.0, FontWeight::SemiBold, p.muted),
    );
    cur_y += 26.0;
    render_focus_today_task_rows(ui, state, &open_tasks, inner, cur_y);
    ui.pop_clip();
}

fn render_focus_preset_rows(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    presets: &[&notoplus_domain::models::FocusPresetRecord],
    inner: Rect,
    mut cur_y: f32,
) -> f32 {
    let pal = ui.palette;
    for (idx, pr) in presets.iter().enumerate() {
        let row_r = Rect::new(inner.x, cur_y, inner.w, 36.0);
        let active =
            state.pomodoro.active_preset_id == pr.id && state.pomodoro.linked_task_id.is_none();
        let id = widget_id(("ftd-pr", idx));
        if active {
            ui.out.draw.fill_rect(row_r, 8.0, pal.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row_r, 8.0, pal.glow);
        }
        let mut ri = row_r.inset(8.0, 0.0);
        let col = Color::from_hex(&pr.color_hex).map_or(pal.accent, |c| pal.badge_tint(c));
        ui.out.draw.circle(
            Point::new(ri.cut_left(12.0).cx(), row_r.cy()),
            4.5,
            Some(col),
            None,
        );
        let _ = ri.cut_left(6.0);
        icon_button(
            ui,
            widget_id(("ftd-pr-arch", idx)),
            ri.cut_right(24.0).center(22.0, 22.0),
            icons::ARCHIVE,
            11.0,
            pr.archived,
            if pr.archived { "Unarchive" } else { "Archive" },
            Action::FocusToggleArchivePreset(pr.id.clone()),
        );
        let dur_r = ri.cut_right(42.0);
        ui.out.draw.text(
            dur_r,
            format!("{}m", pr.duration_minutes),
            TextStyle::new(11.5, FontWeight::SemiBold, pal.muted)
                .align(TextAlign::Right)
                .tabular(),
        );
        ui.out.draw.text(
            ri,
            &pr.name,
            TextStyle::new(
                12.5,
                if active {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                pal.text,
            ),
        );
        ui.click_spot(
            id,
            Rect::new(row_r.x, row_r.y, (row_r.w - 30.0).max(20.0), row_r.h),
            Action::PomodoroSelectPreset(pr.id.clone()),
            CursorKind::Hand,
            None,
        );
        cur_y += 40.0;
    }
    cur_y
}

fn render_focus_today_task_rows(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    open_tasks: &[&notoplus_domain::models::TaskRecord],
    inner: Rect,
    mut cur_y: f32,
) {
    let pal = ui.palette;
    for (idx, task) in open_tasks.iter().enumerate() {
        let row_r = Rect::new(inner.x, cur_y, inner.w, 40.0);
        let linked = state.pomodoro.linked_task_id.as_deref() == Some(task.id.as_str());
        let id = widget_id(("ftd-task", idx));
        if linked {
            ui.out.draw.fill_rect(row_r, 8.0, pal.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row_r, 8.0, pal.glow);
        }
        let mut ri = row_r.inset(8.0, 0.0);
        let play_r = ri.cut_right(26.0).center(24.0, 24.0);
        ui.out.draw.circle(
            Point::new(play_r.cx(), play_r.cy()),
            11.0,
            Some(pal.success),
            None,
        );
        ui.out.draw.icon(play_r, icons::PLAY, 9.5, Color::WHITE);
        ui.click_spot(
            widget_id(("ftd-t-play", idx)),
            play_r,
            Action::PomodoroStartForTask(task.id.clone()),
            CursorKind::Hand,
            None,
        );
        let _ = ri.cut_right(4.0);
        let logged_m: u32 = state
            .snapshot
            .focus_sessions
            .iter()
            .filter(|s| s.task_id.as_deref() == Some(task.id.as_str()))
            .map(|s| s.duration_minutes)
            .sum();
        if logged_m > 0 {
            ui.out.draw.text(
                ri.cut_right(42.0),
                format!("{logged_m}m"),
                TextStyle::new(11.0, FontWeight::Medium, pal.accent)
                    .align(TextAlign::Right)
                    .tabular(),
            );
        }
        ui.out.draw.text(
            ri,
            &task.title,
            TextStyle::new(
                12.5,
                if linked {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                pal.text,
            ),
        );
        let link_act = if linked {
            Action::PomodoroAttachTask(None)
        } else {
            Action::PomodoroAttachTask(Some(task.id.clone()))
        };
        ui.click_spot(
            id,
            Rect::new(row_r.x, row_r.y, (row_r.w - 34.0).max(20.0), row_r.h),
            link_act,
            CursorKind::Hand,
            None,
        );
        cur_y += 42.0;
    }
}

// ============================================================================
// 360px Focus Stats Drawer (4 KPI tiles w/ Daily Goal % + Day-grouped timeline, NO Delete btn)
// ============================================================================

fn render_focus_stats_drawer(ui: &mut Ui<'_, Action>, state: &AppState, rect: Rect, is_vi: bool) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let today = Local::now().date_naive();

    ui.out.draw.fill_rect(rect, 0.0, p.detail_bg);
    ui.out.draw.line(
        Point::new(rect.x, rect.y),
        Point::new(rect.x, rect.bottom()),
        1.0,
        p.hairline,
    );
    let mut inner = rect.inset(14.0, 12.0);
    let mut hdr = inner.cut_top(28.0);
    icon_button(
        ui,
        widget_id("fsd-close"),
        hdr.cut_right(26.0),
        icons::CLOSE,
        11.5,
        false,
        "Close",
        Action::FocusSetSidePanel(FocusSidePanel::None),
    );
    ui.out.draw.text(
        hdr,
        copy.pomo_history,
        TextStyle::new(14.0, FontWeight::SemiBold, p.text),
    );
    let _ = inner.cut_top(10.0);

    render_focus_stats_kpis(
        ui,
        &state.snapshot.focus_sessions,
        today,
        inner.cut_top(128.0),
        is_vi,
    );
    let _ = inner.cut_top(10.0);
    render_focus_history_timeline(ui, state, today, inner);
}

fn render_focus_stats_kpis(
    ui: &mut Ui<'_, Action>,
    sessions: &[FocusSessionRecord],
    today: chrono::NaiveDate,
    kgrid: Rect,
    is_vi: bool,
) {
    let pal = ui.palette;
    let today_count = sessions
        .iter()
        .filter(|s| local_ms_to_naive_date(s.ended_at_ms) == today)
        .count();
    let today_mins: u32 = sessions
        .iter()
        .filter(|s| local_ms_to_naive_date(s.ended_at_ms) == today)
        .map(|s| s.duration_minutes)
        .sum();
    let total_count = sessions.len();
    let total_mins: u32 = sessions.iter().map(|s| s.duration_minutes).sum();
    let goal_pct = ((today_mins * 100) / DAILY_FOCUS_GOAL_MINS).min(100);

    let kw = (kgrid.w - 8.0) * 0.5;
    let tiles = [
        (
            if is_vi {
                "Pomodoro hôm nay"
            } else {
                "Today's Pomodoros"
            },
            today_count.to_string(),
            pal.accent,
            false,
        ),
        (
            if is_vi {
                "Thời gian hôm nay"
            } else {
                "Today's Duration"
            },
            format!("{today_mins}m · {goal_pct}%"),
            pal.success,
            true,
        ),
        (
            if is_vi {
                "Tổng phiên"
            } else {
                "Total Pomodoros"
            },
            total_count.to_string(),
            pal.info,
            false,
        ),
        (
            if is_vi {
                "Tổng thời gian"
            } else {
                "Total Duration"
            },
            format!("{total_mins}m"),
            pal.warning,
            false,
        ),
    ];
    for (idx, (lbl, val, col, show_goal_bar)) in tiles.into_iter().enumerate() {
        let tile = Rect::new(
            kgrid.x + count_f32(idx % 2) * (kw + 8.0),
            kgrid.y + count_f32(idx / 2) * 64.0,
            kw,
            56.0,
        );
        ui.out.draw.fill_rect(tile, 9.0, pal.card);
        ui.out.draw.stroke_rect(tile, 9.0, 1.0, pal.hairline);
        ui.out.draw.text(
            Rect::new(tile.x + 10.0, tile.y + 6.0, tile.w - 20.0, 22.0),
            val,
            TextStyle::new(15.0, FontWeight::Bold, col).tabular(),
        );
        ui.out.draw.text(
            Rect::new(tile.x + 10.0, tile.y + 28.0, tile.w - 20.0, 16.0),
            lbl,
            TextStyle::new(10.5, FontWeight::Regular, pal.muted),
        );
        if show_goal_bar {
            let bar_r = Rect::new(tile.x + 10.0, tile.bottom() - 6.0, tile.w - 20.0, 3.0);
            ui.out.draw.fill_rect(bar_r, 1.5, pal.well);
            let frac = (u32_f32(goal_pct) / 100.0).clamp(0.0, 1.0);
            if frac > 0.0 {
                ui.out.draw.fill_rect(
                    Rect::new(bar_r.x, bar_r.y, (bar_r.w * frac).max(3.0), 3.0),
                    1.5,
                    pal.success,
                );
            }
        }
    }
}

fn render_focus_history_timeline(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    today: chrono::NaiveDate,
    inner: Rect,
) {
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let sessions = &state.snapshot.focus_sessions;
    let mut day_groups: Vec<(chrono::NaiveDate, Vec<&FocusSessionRecord>)> = Vec::new();
    for sess in sessions.iter().take(60) {
        let day = local_ms_to_naive_date(sess.ended_at_ms);
        if let Some(last) = day_groups.last_mut()
            && last.0 == day
        {
            last.1.push(sess);
        } else {
            day_groups.push((day, vec![sess]));
        }
    }

    let est_h =
        count_f32(day_groups.len()) * 28.0 + count_f32(sessions.len().min(60)) * 46.0 + 20.0;
    let sy = ui.register_scroll(widget_id("focus-hist-scroll"), inner, est_h);
    ui.push_clip(inner, 4.0);
    let mut cur_y = inner.y - sy;
    for (day, list) in day_groups {
        let dlbl = if day == today {
            copy.nav_today.to_string()
        } else {
            state.prefs.date_format.format_short_day_month(day)
        };
        ui.out.draw.text(
            Rect::new(inner.x, cur_y, inner.w, 22.0),
            dlbl,
            TextStyle::new(11.5, FontWeight::SemiBold, pal.muted).tabular(),
        );
        cur_y += 24.0;
        for sess in list {
            let row_r = Rect::new(inner.x, cur_y, inner.w, 42.0);
            ui.out.draw.line(
                Point::new(row_r.x, row_r.bottom()),
                Point::new(row_r.right(), row_r.bottom()),
                1.0,
                pal.hairline,
            );
            let mut ri = row_r.inset(4.0, 4.0);
            ui.out
                .draw
                .icon(ri.cut_left(20.0), icons::TARGET, 12.5, pal.accent);
            let _ = ri.cut_left(6.0);
            ui.out.draw.text(
                ri.cut_right(44.0),
                format!("{}m", sess.duration_minutes),
                TextStyle::new(12.0, FontWeight::SemiBold, pal.accent)
                    .align(TextAlign::Right)
                    .tabular(),
            );
            let (sh, sm) = local_hh_mm(sess.started_at_ms);
            let (eh, em) = local_hh_mm(sess.ended_at_ms);
            ui.out.draw.text(
                ri.cut_top(18.0),
                &sess.label,
                TextStyle::new(12.5, FontWeight::Medium, pal.text),
            );
            ui.out.draw.text(
                ri,
                format!("{sh:02}:{sm:02} – {eh:02}:{em:02}"),
                TextStyle::new(10.5, FontWeight::Regular, pal.muted).tabular(),
            );
            cur_y += 44.0;
        }
        cur_y += 6.0;
    }
    ui.pop_clip();
}
