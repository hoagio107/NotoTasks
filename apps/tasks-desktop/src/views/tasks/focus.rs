use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::{FocusMode, FocusSidePanel, FocusTab};
use crate::shell::ui_kit::{
    arke_icon_btn, arke_primary_btn, arke_segment_item, arke_segmented_track, window_drag_spacer,
    with_tooltip,
};
use crate::theme::px;
use crate::theme::{FS_15, FS_SM, FS_XS, NotoPalette, elev_menu, hsla_from_hex};
use chrono::Local;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Bounds, Context, Corners, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, PathBuilder, Pixels, StatefulInteractiveElement, Styled, Window, canvas, div,
    fill, point, rgb, size,
};
use gpui_component::input::Input;
use notoplus_domain::filters::task_appears_on_date;
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for};
use notoplus_domain::models::{FocusSessionRecord, LocaleMode};
use notoplus_domain::recurrence::{local_hh_mm, local_ms_to_naive_date};
use std::collections::BTreeMap;
use std::f32::consts::PI;

const GAUGE_BOX_SIZE: f32 = 336.0;
const GAUGE_RADIUS: f32 = 136.0;
const GAUGE_STROKE: f32 = 15.0;
const START_ANGLE_RAD: f32 = 0.75 * PI; // 135° (lower-left ~7:30)
const SWEEP_ANGLE_RAD: f32 = 1.5 * PI; // 270° clockwise to 405° (lower-right ~4:30)
const TRACK_SEGMENTS: u16 = 96;
const DURATION_PRESETS_MIN: [u32; 5] = [15, 25, 35, 45, 60];

fn format_focus_minutes(mins: u32) -> String {
    if mins >= 60 {
        let h = mins / 60;
        let m = mins % 60;
        if m == 0 {
            format!("{h}h")
        } else {
            format!("{h}h {m}m")
        }
    } else {
        format!("{mins}m")
    }
}

fn paint_circle(cx: f32, cy: f32, radius: f32, color: Hsla, window: &mut Window) {
    let bounds = Bounds::new(
        point(gpui::px(cx - radius), gpui::px(cy - radius)),
        size(gpui::px(radius * 2.0), gpui::px(radius * 2.0)),
    );
    window.paint_quad(fill(bounds, color).corner_radii(Corners::all(gpui::px(999.0))));
}

fn arc_point(cx: f32, cy: f32, radius: f32, angle: f32) -> (f32, f32) {
    (cx + radius * angle.cos(), cy + radius * angle.sin())
}

fn lerp_orange_amber(t: f32) -> Hsla {
    let clamped = t.clamp(0.0, 1.0);
    // Warm vivid orange (#FF5C00) -> golden amber (#FFA812)
    let start: Hsla = rgb(0x00FF_5C00).into();
    let end: Hsla = rgb(0x00FF_A812).into();
    Hsla {
        h: start.h + (end.h - start.h) * clamped,
        s: start.s + (end.s - start.s) * clamped,
        l: start.l + (end.l - start.l) * clamped,
        a: 1.0,
    }
}

fn paint_track_arc(cx: f32, cy: f32, scale: f32, track_color: Hsla, window: &mut Window) {
    let radius = GAUGE_RADIUS * scale;
    let stroke = GAUGE_STROKE * scale;
    let cap_r = stroke * 0.5;
    let mut pb = PathBuilder::stroke(gpui::px(stroke));
    for i in 0..=TRACK_SEGMENTS {
        let t = f32::from(i) / f32::from(TRACK_SEGMENTS);
        let (x, y) = arc_point(cx, cy, radius, START_ANGLE_RAD + SWEEP_ANGLE_RAD * t);
        if i == 0 {
            pb.move_to(point(gpui::px(x), gpui::px(y)));
        } else {
            pb.line_to(point(gpui::px(x), gpui::px(y)));
        }
    }
    if let Ok(path) = pb.build() {
        window.paint_path(path, track_color);
    }
    let (sx, sy) = arc_point(cx, cy, radius, START_ANGLE_RAD);
    let (ex, ey) = arc_point(cx, cy, radius, START_ANGLE_RAD + SWEEP_ANGLE_RAD);
    paint_circle(sx, sy, cap_r, track_color, window);
    paint_circle(ex, ey, cap_r, track_color, window);
}

fn paint_progress_arc_and_knob(
    cx: f32,
    cy: f32,
    scale: f32,
    progress: f32,
    p: NotoPalette,
    window: &mut Window,
) {
    let clamped = progress.clamp(0.0, 1.0);
    let radius = GAUGE_RADIUS * scale;
    let stroke = GAUGE_STROKE * scale;
    let cap_r = stroke * 0.5;
    let (sx, sy) = arc_point(cx, cy, radius, START_ANGLE_RAD);

    if clamped > 0.002 {
        const MAX_STEPS: u16 = 84;
        paint_circle(sx, sy, cap_r, lerp_orange_amber(0.0), window);

        for i in 0..MAX_STEPS {
            let t0 = f32::from(i) / f32::from(MAX_STEPS);
            if t0 >= clamped {
                break;
            }
            let t1 = (f32::from(i + 1) / f32::from(MAX_STEPS)).min(clamped);
            let a0 = START_ANGLE_RAD + SWEEP_ANGLE_RAD * t0;
            let a1 = START_ANGLE_RAD + SWEEP_ANGLE_RAD * t1;
            let seg_col = lerp_orange_amber(f32::midpoint(t0, t1));
            let (x0, y0) = arc_point(cx, cy, radius, a0);
            let (x1, y1) = arc_point(cx, cy, radius, a1);
            let mut pb = PathBuilder::stroke(gpui::px(stroke));
            pb.move_to(point(gpui::px(x0), gpui::px(y0)));
            pb.line_to(point(gpui::px(x1), gpui::px(y1)));
            if let Ok(path) = pb.build() {
                window.paint_path(path, seg_col);
            }
            paint_circle(x1, y1, cap_r, seg_col, window);
        }
    }

    let tip_angle = START_ANGLE_RAD + SWEEP_ANGLE_RAD * clamped;
    let (tx, ty) = arc_point(cx, cy, radius, tip_angle);
    let halo: Hsla = if p.is_dark {
        Hsla::from(rgb(0x0000_0000)).opacity(0.36)
    } else {
        Hsla::from(rgb(0x000F_172A)).opacity(0.10)
    };
    let outer_ring: Hsla = if p.is_dark {
        p.elevated_bg()
    } else {
        rgb(0x00FF_FFFF).into()
    };
    let inner_dot: Hsla = rgb(0x00FF_6400).into();

    paint_circle(tx, ty + 2.0 * scale, 17.5 * scale, halo, window);
    paint_circle(tx, ty, 15.5 * scale, outer_ring, window);
    paint_circle(tx, ty, 8.5 * scale, inner_dot, window);
}

fn render_circular_gauge(
    clock: String,
    status_label: &'static str,
    progress: f32,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let track_color = if p.is_dark {
        p.foreground.opacity(0.08)
    } else {
        rgb(0x00F1_F3F5).into()
    };

    let arc_canvas = canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, (), window, _| {
            let scale = (f32::from(bounds.size.width) / GAUGE_BOX_SIZE).max(0.25);
            let center_x = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
            let center_y = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
            paint_track_arc(center_x, center_y, scale, track_color, window);
            paint_progress_arc_and_knob(center_x, center_y, scale, progress, p, window);
        },
    )
    .size_full();

    div()
        .relative()
        .size(px(GAUGE_BOX_SIZE))
        .flex_shrink_0()
        .child(arc_canvas)
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(58.))
                        .font_weight(FontWeight::BOLD)
                        .line_height(px(64.))
                        .text_color(p.heading_fg())
                        .child(clock),
                )
                .child(
                    div()
                        .id("focus-center-status")
                        .px(px(12.))
                        .py(px(3.))
                        .rounded(px(999.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.wash()))
                        .on_click(cx.listener(|this, _, _, c| {
                            this.toggle_focus_running(c);
                        }))
                        .text_size(px(16.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.muted_fg)
                        .child(status_label),
                ),
        )
        .into_any_element()
}

fn render_focus_target_pill(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let fu = &shell.tasks_ui.focus_ui;
    let target_mins = (fu.target_seconds / 60).max(1);
    let mins_unit = if shell.locale == LocaleMode::Vi {
        "phút"
    } else {
        "min"
    };
    let pill_label = if fu.active_task_id.is_some() {
        format!("{} • {target_mins} {mins_unit}", fu.active_label)
    } else {
        format!("{} {target_mins} {mins_unit}", strings.focus_stay_prefix)
    };

    let mut stack = div()
        .mt(px(-22.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .id("focus-target-pill")
                .max_w(px(360.))
                .px(px(20.))
                .py(px(9.))
                .rounded(px(999.))
                .bg(p.muted)
                .border_1()
                .border_color(p.hairline)
                .flex()
                .items_center()
                .gap(px(7.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash_strong()))
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.focus_ui.duration_picker_open =
                        !this.tasks_ui.focus_ui.duration_picker_open;
                    c.notify();
                }))
                .when(fu.active_task_id.is_some(), |el| {
                    el.child(svg_icon("icons/target.svg", 14.0, p.orange()))
                })
                .child(
                    div()
                        .truncate()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.body_fg())
                        .child(pill_label),
                ),
        );

    if fu.duration_picker_open {
        let mut chips = div().flex().items_center().gap(px(6.));
        for mins in DURATION_PRESETS_MIN {
            let active = target_mins == mins;
            chips = chips.child(
                div()
                    .id(gpui::SharedString::from(format!("focus-dur-{mins}")))
                    .h(px(30.))
                    .px(px(12.))
                    .rounded(px(999.))
                    .bg(if active { p.orange() } else { p.muted })
                    .border_1()
                    .border_color(if active { p.orange() } else { p.hairline })
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .hover(move |s| if active { s } else { s.bg(p.wash_strong()) })
                    .on_click(cx.listener(move |this, _, _, c| {
                        this.set_focus_target_minutes(mins, c);
                    }))
                    .text_size(px(FS_XS))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if active {
                        rgb(0x00FF_FFFF).into()
                    } else {
                        p.body_fg()
                    })
                    .child(format!("{mins}m")),
            );
        }
        stack = stack.child(chips);
    }

    stack.into_any_element()
}

fn render_focus_control_dock(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_running = shell.tasks_ui.focus_ui.is_running;
    let play_bg: Hsla = if p.is_dark {
        p.primary
    } else {
        rgb(0x001E_2025).into()
    };
    let play_icon_col: Hsla = if p.is_dark {
        p.primary_fg
    } else {
        rgb(0x00FF_FFFF).into()
    };
    let side_btn_bg = if p.is_dark {
        p.elevated_bg()
    } else {
        rgb(0x00FF_FFFF).into()
    };

    div()
        .mt(px(28.))
        .p(px(7.))
        .rounded(px(999.))
        .bg(p.muted)
        .border_1()
        .border_color(p.hairline)
        .flex()
        .items_center()
        .gap(px(10.))
        .child(with_tooltip(
            div()
                .id("focus-reset-btn")
                .size(px(50.))
                .rounded(px(999.))
                .bg(side_btn_bg)
                .shadow(elev_menu(p))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash_strong()))
                .on_click(cx.listener(|this, _, _, c| {
                    this.reset_focus_timer(c);
                }))
                .child(svg_icon("icons/refresh.svg", 19.0, p.heading_fg())),
            strings.focus_reset_btn,
        ))
        .child(with_tooltip(
            div()
                .id("focus-play-pause")
                .size(px(58.))
                .rounded(px(999.))
                .bg(play_bg)
                .shadow(elev_menu(p))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.opacity(0.90))
                .on_click(cx.listener(|this, _, _, c| {
                    this.toggle_focus_running(c);
                }))
                .child(div().when(!is_running, |el| el.pl(px(2.))).child(svg_icon(
                    if is_running {
                        "icons/player-pause.svg"
                    } else {
                        "icons/player-play.svg"
                    },
                    22.0,
                    play_icon_col,
                ))),
            if is_running {
                strings.focus_pause_btn
            } else {
                strings.focus_start_btn
            },
        ))
        .child(with_tooltip(
            div()
                .id("focus-stop-save")
                .size(px(50.))
                .rounded(px(999.))
                .bg(side_btn_bg)
                .shadow(elev_menu(p))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash_strong()))
                .on_click(cx.listener(|this, _, _, c| {
                    this.stop_and_save_focus_session(c);
                }))
                .child(svg_icon(
                    "icons/player-skip-forward.svg",
                    19.0,
                    p.heading_fg(),
                )),
            strings.focus_stop_save_btn,
        ))
        .into_any_element()
}

fn render_focus_top_bar(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let fu = &shell.tasks_ui.focus_ui;
    let mode_seg = arke_segmented_track(p)
        .child(
            arke_segment_item(
                "focus-mode-pomo",
                None,
                strings.focus_mode_pomo,
                fu.mode == FocusMode::Pomodoro,
                p,
            )
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.focus_ui.mode = FocusMode::Pomodoro;
                c.notify();
            })),
        )
        .child(
            arke_segment_item(
                "focus-mode-sw",
                None,
                strings.focus_mode_stopwatch,
                fu.mode == FocusMode::Stopwatch,
                p,
            )
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.focus_ui.mode = FocusMode::Stopwatch;
                c.notify();
            })),
        );

    div()
        .w_full()
        .h(px(54.))
        .px(px(20.))
        .flex()
        .items_center()
        .gap(px(10.))
        .flex_shrink_0()
        .child(mode_seg)
        .child(window_drag_spacer())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(with_tooltip(
                    arke_icon_btn("focus-ticking-toggle", 30.0, fu.ticking_sound, p)
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.focus_ui.ticking_sound =
                                !this.tasks_ui.focus_ui.ticking_sound;
                            c.notify();
                        }))
                        .child(svg_icon(
                            "icons/bell.svg",
                            15.0,
                            if fu.ticking_sound {
                                p.readable_accent
                            } else {
                                p.muted_fg
                            },
                        )),
                    strings.focus_ticking_label,
                ))
                .child(with_tooltip(
                    arke_icon_btn(
                        "focus-drawer-tasks",
                        30.0,
                        fu.side_panel == FocusSidePanel::Tasks,
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, c| {
                        this.tasks_ui.focus_ui.side_panel =
                            if this.tasks_ui.focus_ui.side_panel == FocusSidePanel::Tasks {
                                FocusSidePanel::None
                            } else {
                                FocusSidePanel::Tasks
                            };
                        c.notify();
                    }))
                    .child(svg_icon(
                        "icons/list.svg",
                        15.0,
                        if fu.side_panel == FocusSidePanel::Tasks {
                            p.readable_accent
                        } else {
                            p.muted_fg
                        },
                    )),
                    strings.focus_tasks_heading,
                ))
                .child(with_tooltip(
                    arke_icon_btn(
                        "focus-drawer-stats",
                        30.0,
                        fu.side_panel == FocusSidePanel::Stats,
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, c| {
                        this.tasks_ui.focus_ui.side_panel =
                            if this.tasks_ui.focus_ui.side_panel == FocusSidePanel::Stats {
                                FocusSidePanel::None
                            } else {
                                FocusSidePanel::Stats
                            };
                        c.notify();
                    }))
                    .child(svg_icon(
                        "icons/chart-pie.svg",
                        15.0,
                        if fu.side_panel == FocusSidePanel::Stats {
                            p.readable_accent
                        } else {
                            p.muted_fg
                        },
                    )),
                    strings.focus_overview_heading,
                )),
        )
        .into_any_element()
}

fn render_overview_tile(
    label: &'static str,
    value: String,
    pct_bar: Option<u32>,
    p: NotoPalette,
) -> AnyElement {
    div()
        .flex_1()
        .min_w(px(136.))
        .p(px(12.))
        .rounded(px(10.))
        .bg(p.elevated_bg())
        .border_1()
        .border_color(p.hairline)
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(label),
                )
                .when_some(pct_bar, |el, pct| {
                    el.child(
                        div()
                            .text_size(px(FS_XS))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.readable_accent)
                            .child(format!("{pct}%")),
                    )
                }),
        )
        .child(
            div()
                .text_size(px(20.))
                .font_weight(FontWeight::BOLD)
                .text_color(p.heading_fg())
                .child(value),
        )
        .when_some(pct_bar, |el, pct| {
            let ratio =
                (f32::from(u16::try_from(pct.min(100)).unwrap_or(100)) / 100.0).clamp(0.0, 1.0);
            el.child(
                div()
                    .w_full()
                    .h(px(3.))
                    .rounded(px(999.))
                    .bg(p.muted)
                    .overflow_hidden()
                    .child(div().h_full().w(gpui::relative(ratio)).bg(p.primary)),
            )
        })
        .into_any_element()
}

fn render_focus_record_timeline(
    shell: &NotoShell,
    today: chrono::NaiveDate,
    by_day: BTreeMap<chrono::NaiveDate, Vec<&FocusSessionRecord>>,
    strings: &DesktopStrings,
    p: NotoPalette,
) -> AnyElement {
    let mut timeline = div().flex().flex_col().gap(px(10.)).child(
        div()
            .pt(px(8.))
            .text_size(px(FS_15))
            .font_weight(FontWeight::BOLD)
            .text_color(p.heading_fg())
            .child(strings.focus_record_heading),
    );

    if by_day.is_empty() {
        return timeline
            .child(
                div()
                    .py(px(24.))
                    .text_size(px(FS_XS))
                    .text_color(p.muted_fg)
                    .child(strings.focus_record_empty),
            )
            .into_any_element();
    }

    for (day, day_sessions) in by_day.into_iter().rev().take(14) {
        let day_label = if day == today {
            strings.smart_today.to_string()
        } else {
            shell.prefs.date_format.format_short_day_month(day)
        };
        let mut day_grp = div().flex().flex_col().gap(px(6.)).child(
            div()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(day_label),
        );
        for s in day_sessions.into_iter().rev() {
            let (sh, sm) = local_hh_mm(s.started_at_ms);
            let (eh, em) = local_hh_mm(s.ended_at_ms);
            day_grp = day_grp.child(
                div()
                    .pl(px(4.))
                    .py(px(5.))
                    .border_b_1()
                    .border_color(p.hairline)
                    .flex()
                    .items_start()
                    .gap(px(10.))
                    .child(
                        div()
                            .mt(px(2.))
                            .child(svg_icon("icons/target.svg", 14.0, p.orange())),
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
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(FS_XS))
                                            .text_color(p.muted_fg)
                                            .child(format!("{sh:02}:{sm:02} – {eh:02}:{em:02}")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(FS_XS))
                                            .text_color(p.muted_fg)
                                            .child(format_focus_minutes(s.duration_minutes)),
                                    ),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(FS_SM))
                                    .text_color(p.foreground)
                                    .child(s.label.clone()),
                            ),
                    ),
            );
        }
        timeline = timeline.child(day_grp);
    }
    timeline.into_any_element()
}

fn render_focus_stats_drawer(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
) -> AnyElement {
    let today = Local::now().date_naive();
    let sessions = &shell.prefs.focus_sessions;
    let mut today_count = 0_u32;
    let mut today_mins = 0_u32;
    let mut total_mins = 0_u32;
    let mut by_day: BTreeMap<chrono::NaiveDate, Vec<&FocusSessionRecord>> = BTreeMap::new();

    for s in sessions {
        total_mins = total_mins.saturating_add(s.duration_minutes);
        let d = local_ms_to_naive_date(s.ended_at_ms);
        if d == today {
            today_count = today_count.saturating_add(1);
            today_mins = today_mins.saturating_add(s.duration_minutes);
        }
        by_day.entry(d).or_default().push(s);
    }

    let goal = shell.prefs.focus_daily_goal_minutes.max(1);
    let goal_pct = ((today_mins.saturating_mul(100)) / goal).min(100);

    div()
        .id("fern-focus-right-scroll")
        .w(px(360.))
        .flex_shrink_0()
        .h_full()
        .border_l_1()
        .border_color(p.border)
        .bg(p.lists_bg())
        .overflow_y_scroll()
        .px(px(18.))
        .py(px(16.))
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    div()
                        .text_size(px(FS_15))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.heading_fg())
                        .child(strings.focus_overview_heading),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(10.))
                        .child(render_overview_tile(
                            strings.focus_today_pomo,
                            today_count.to_string(),
                            None,
                            p,
                        ))
                        .child(render_overview_tile(
                            strings.focus_today_duration,
                            format_focus_minutes(today_mins),
                            Some(goal_pct),
                            p,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(10.))
                        .child(render_overview_tile(
                            strings.focus_total_pomo,
                            sessions.len().to_string(),
                            None,
                            p,
                        ))
                        .child(render_overview_tile(
                            strings.focus_total_duration,
                            format_focus_minutes(total_mins),
                            None,
                            p,
                        )),
                )
                .child(render_focus_record_timeline(
                    shell, today, by_day, strings, p,
                )),
        )
        .into_any_element()
}

fn render_focus_preset_row(
    shell: &NotoShell,
    preset: &notoplus_domain::models::FocusPresetRecord,
    idx: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let col = hsla_from_hex(&preset.color_hex);
    let logged: u32 = shell
        .prefs
        .focus_sessions
        .iter()
        .filter(|s| s.label == preset.name)
        .map(|s| s.duration_minutes)
        .sum();
    let pname = preset.name.clone();
    let dur_secs = preset.duration_minutes.max(1) * 60;
    let pid_arch = preset.id.clone();

    div()
        .id(("focus-preset-row", idx))
        .h(px(44.))
        .px(px(6.))
        .border_b_1()
        .border_color(p.hairline)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .hover(move |s| s.bg(p.wash()))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(9.))
                .child(
                    div()
                        .size(px(24.))
                        .rounded(px(999.))
                        .bg(col.opacity(if p.is_dark { 0.25 } else { 0.16 }))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg_icon("icons/target.svg", 13.0, col)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(preset.name.clone()),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(format_focus_minutes(logged)),
                )
                .child(
                    arke_icon_btn(("focus-preset-arch", idx), 26.0, false, p)
                        .on_click(cx.listener(move |this, _, _, c| {
                            this.toggle_focus_preset_archive(&pid_arch, c);
                        }))
                        .child(svg_icon("icons/archive.svg", 13.0, p.muted_fg)),
                )
                .child(
                    arke_icon_btn(("focus-preset-play", idx), 28.0, false, p)
                        .on_click(cx.listener(move |this, _, _, c| {
                            this.start_focus_session(pname.clone(), None, dur_secs, c);
                        }))
                        .child(svg_icon("icons/player-play.svg", 14.0, p.orange())),
                ),
        )
        .into_any_element()
}

fn render_focus_today_tasks(
    shell: &NotoShell,
    today: chrono::NaiveDate,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Vec<AnyElement> {
    let today_tasks: Vec<_> = shell
        .snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.completed
                && !t.is_cancelled()
                && !t.is_trashed()
                && (task_appears_on_date(t, today) || t.due_date.is_none())
        })
        .take(15)
        .collect();
    if today_tasks.is_empty() {
        return Vec::new();
    }

    let mut out = vec![
        div()
            .pt(px(14.))
            .pb(px(6.))
            .px(px(6.))
            .text_size(px(FS_XS))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.muted_fg)
            .child(strings.focus_tasks_heading)
            .into_any_element(),
    ];
    for (idx, task) in today_tasks.into_iter().enumerate() {
        let tid = task.id.clone();
        let ttitle = task.title.clone();
        let dur_secs = u32::try_from(task.duration.unwrap_or(25).clamp(5, 180)).unwrap_or(25) * 60;
        let logged: u32 = shell
            .prefs
            .focus_sessions
            .iter()
            .filter(|s| s.task_id.as_deref() == Some(task.id.as_str()))
            .map(|s| s.duration_minutes)
            .sum();
        out.push(
            div()
                .id(("focus-task-row", idx))
                .h(px(40.))
                .px(px(6.))
                .border_b_1()
                .border_color(p.hairline)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .hover(move |s| s.bg(p.wash()))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap(px(9.))
                        .child(svg_icon("icons/target.svg", 14.0, p.orange()))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .truncate()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(task.title.clone()),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.muted_fg)
                                .child(format_focus_minutes(logged)),
                        )
                        .child(
                            arke_icon_btn(("focus-task-play", idx), 28.0, false, p)
                                .on_click(cx.listener(move |this, _, _, c| {
                                    this.start_focus_session(
                                        ttitle.clone(),
                                        Some(tid.clone()),
                                        dur_secs,
                                        c,
                                    );
                                }))
                                .child(svg_icon("icons/player-play.svg", 14.0, p.orange())),
                        ),
                )
                .into_any_element(),
        );
    }
    out
}

fn render_focus_tasks_drawer(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let fu = &shell.tasks_ui.focus_ui;
    let today = Local::now().date_naive();
    let want_archived = fu.tab == FocusTab::Archived;

    let tab_seg = arke_segmented_track(p)
        .child(
            arke_segment_item(
                "focus-tab-active",
                None,
                strings.focus_tab_active,
                fu.tab == FocusTab::Active,
                p,
            )
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.focus_ui.tab = FocusTab::Active;
                c.notify();
            })),
        )
        .child(
            arke_segment_item(
                "focus-tab-archived",
                None,
                strings.focus_tab_archived,
                fu.tab == FocusTab::Archived,
                p,
            )
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.focus_ui.tab = FocusTab::Archived;
                c.notify();
            })),
        );

    let add_preset_row = fu.adding_preset.then(|| {
        div()
            .pb(px(10.))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(Input::new(&shell.tasks_ui.focus_ui.new_preset_input)),
            )
            .child(
                arke_primary_btn("focus-save-preset", p)
                    .h(px(32.))
                    .on_click(cx.listener(|this, _, win, c| {
                        this.add_focus_preset_from_input(win, c);
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.primary_fg)
                            .child(strings.task_quick_add_btn),
                    ),
            )
    });

    let mut stack = div().w_full().flex().flex_col();
    for (idx, preset) in shell
        .prefs
        .focus_presets
        .iter()
        .filter(|pr| pr.archived == want_archived)
        .enumerate()
    {
        stack = stack.child(render_focus_preset_row(shell, preset, idx, p, cx));
    }
    if !want_archived {
        stack = stack.children(render_focus_today_tasks(shell, today, strings, p, cx));
    }

    div()
        .w(px(350.))
        .flex_shrink_0()
        .h_full()
        .border_l_1()
        .border_color(p.border)
        .bg(p.lists_bg())
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(16.))
                .py(px(14.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(tab_seg)
                .child(
                    arke_icon_btn("focus-add-preset-btn", 28.0, fu.adding_preset, p)
                        .on_click(cx.listener(|this, _, win, c| {
                            this.tasks_ui.focus_ui.adding_preset =
                                !this.tasks_ui.focus_ui.adding_preset;
                            if this.tasks_ui.focus_ui.adding_preset {
                                this.tasks_ui
                                    .focus_ui
                                    .new_preset_input
                                    .update(c, |st, ic| st.focus(win, ic));
                            }
                            c.notify();
                        }))
                        .child(svg_icon("icons/plus.svg", 15.0, p.body_fg())),
                ),
        )
        .child(
            div()
                .id("fern-focus-left-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .px(px(16.))
                .pb(px(16.))
                .children(add_preset_row)
                .child(stack),
        )
        .into_any_element()
}

/// Minimalist full-page circular Pomodoro Focus Timer stage with 270° orange-gradient arc gauge,
/// centered countdown, target pill with quick duration presets, 3-button pill dock, and
/// on-demand collapsible Tasks / Statistics drawers.
pub(crate) fn render_focus_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let fu = &shell.tasks_ui.focus_ui;

    let (display_secs, progress) = match fu.mode {
        FocusMode::Pomodoro => {
            let target = fu.target_seconds.max(1);
            let rem = target.saturating_sub(fu.elapsed_seconds);
            let ratio = f32::from(u16::try_from(rem).unwrap_or(0))
                / f32::from(u16::try_from(target).unwrap_or(1)).max(1.0);
            (rem, ratio.clamp(0.0, 1.0))
        }
        FocusMode::Stopwatch => {
            let elapsed = fu.elapsed_seconds;
            let cycle = elapsed % 3600;
            let ratio = f32::from(u16::try_from(cycle).unwrap_or(0)) / 3600.0;
            (elapsed, ratio.clamp(0.0, 1.0))
        }
    };
    let clock = format!("{:02}:{:02}", display_secs / 60, display_secs % 60);
    let status_label = if fu.is_running {
        strings.focus_status_running
    } else if fu.elapsed_seconds > 0 {
        strings.focus_status_paused
    } else {
        strings.focus_start_btn
    };

    let side_drawer = match fu.side_panel {
        FocusSidePanel::None => None,
        FocusSidePanel::Tasks => Some(render_focus_tasks_drawer(shell, strings, p, cx)),
        FocusSidePanel::Stats => Some(render_focus_stats_drawer(shell, strings, p)),
    };

    let stage = div()
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .bg(p.paper())
        .flex()
        .flex_col()
        .child(render_focus_top_bar(shell, strings, p, cx))
        .child(
            div()
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .pb(px(24.))
                .child(render_circular_gauge(clock, status_label, progress, p, cx))
                .child(render_focus_target_pill(shell, strings, p, cx))
                .child(render_focus_control_dock(shell, strings, p, cx)),
        );

    div()
        .size_full()
        .flex()
        .child(stage)
        .children(side_drawer)
        .into_any_element()
}
