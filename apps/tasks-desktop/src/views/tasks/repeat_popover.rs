use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::{DetailPopoverKind, RepeatSubView};
use crate::shell::ui_kit::{
    arke_icon_btn, arke_primary_btn, arke_quiet_btn, arke_segment_item, arke_segmented_track,
    arke_standard_btn, tauri_checkbox_visual, tauri_menu_divider,
};
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use crate::views::tasks::calendar_picker::month_short_label;
use chrono::{Datelike as _, Local, NaiveDate};
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, div,
};
use gpui_component::input::Input;
use notoplus_domain::i18n::{DesktopStrings, WidgetStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::{
    LocaleMode, RepeatConfig, RepeatPositionRow, RepeatUnit, RepeatYearEachRow, TaskRecord,
};
use notoplus_domain::recurrence::{
    format_repeat_summary, local_ms_to_naive_date, naive_date_to_local_midnight_ms,
};
use std::collections::BTreeMap;

pub(crate) fn base_repeat_config(unit: RepeatUnit, anchor_ms: Option<i64>) -> RepeatConfig {
    RepeatConfig {
        repeat_unit: unit,
        repeat_interval: 1,
        start_date: anchor_ms,
        selected_week_days: None,
        selected_month_days: None,
        skip_weekends: None,
        calendar_type: Some("solar".to_string()),
        end_mode: Some("never".to_string()),
        end_date: None,
        end_occurrences: None,
        month_repeat_mode: Some("each".to_string()),
        month_on_the_rows: None,
        year_repeat_mode: Some("each".to_string()),
        year_each_rows: None,
        year_on_the_rows: None,
        missing_day_strategy: Some("skip".to_string()),
        excluded_dates: None,
        extra: BTreeMap::new(),
    }
}

fn mutate_draft_repeat<F>(
    shell: &mut NotoShell,
    anchor_ms: Option<i64>,
    cx: &mut Context<NotoShell>,
    f: F,
) where
    F: FnOnce(&mut RepeatConfig),
{
    let cfg = shell
        .tasks_ui
        .detail_popovers
        .draft_repeat
        .get_or_insert_with(|| base_repeat_config(RepeatUnit::Day, anchor_ms));
    f(cfg);
    cx.notify();
}

pub(crate) fn weekday_long_name(weekday_sun0: i32, locale: LocaleMode) -> &'static str {
    if locale == LocaleMode::Vi {
        match weekday_sun0 {
            0 => "Chủ nhật",
            1 => "Thứ 2",
            2 => "Thứ 3",
            3 => "Thứ 4",
            4 => "Thứ 5",
            5 => "Thứ 6",
            _ => "Thứ 7",
        }
    } else {
        match weekday_sun0 {
            0 => "Sunday",
            1 => "Monday",
            2 => "Tuesday",
            3 => "Wednesday",
            4 => "Thursday",
            5 => "Friday",
            _ => "Saturday",
        }
    }
}

pub(crate) fn ordinal_suffix_en(day: u32) -> &'static str {
    match day {
        11..=13 => "th",
        _ => match day % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    }
}

pub(crate) fn preset_matches_daily(cfg: Option<&RepeatConfig>) -> bool {
    cfg.is_some_and(|c| {
        c.repeat_unit == RepeatUnit::Day
            && c.repeat_interval == 1
            && !c.skip_weekends.unwrap_or(false)
            && c.end_mode.as_deref().unwrap_or("never") == "never"
    })
}

pub(crate) fn preset_matches_weekdays(cfg: Option<&RepeatConfig>) -> bool {
    cfg.is_some_and(|c| {
        c.repeat_unit == RepeatUnit::Day
            && c.repeat_interval == 1
            && c.skip_weekends.unwrap_or(false)
            && c.end_mode.as_deref().unwrap_or("never") == "never"
    })
}

pub(crate) fn preset_matches_weekly(cfg: Option<&RepeatConfig>, wd: i32) -> bool {
    cfg.is_some_and(|c| {
        c.repeat_unit == RepeatUnit::Week
            && c.repeat_interval == 1
            && c.selected_week_days
                .as_deref()
                .is_none_or(|d| d.is_empty() || d == [wd])
            && c.end_mode.as_deref().unwrap_or("never") == "never"
    })
}

pub(crate) fn preset_matches_monthly(cfg: Option<&RepeatConfig>, day: i32) -> bool {
    cfg.is_some_and(|c| {
        c.repeat_unit == RepeatUnit::Month
            && c.repeat_interval == 1
            && c.month_repeat_mode.as_deref().unwrap_or("each") == "each"
            && c.selected_month_days
                .as_deref()
                .is_none_or(|d| d.is_empty() || d == [day])
            && c.calendar_type.as_deref().unwrap_or("solar") == "solar"
            && c.end_mode.as_deref().unwrap_or("never") == "never"
    })
}

pub(crate) fn preset_matches_yearly(cfg: Option<&RepeatConfig>) -> bool {
    cfg.is_some_and(|c| {
        c.repeat_unit == RepeatUnit::Year
            && c.repeat_interval == 1
            && c.year_repeat_mode.as_deref().unwrap_or("each") == "each"
            && c.calendar_type.as_deref().unwrap_or("solar") == "solar"
            && c.end_mode.as_deref().unwrap_or("never") == "never"
    })
}

fn build_detail_repeat_presets(
    anchor_ms: Option<i64>,
    cfg_opt: Option<&RepeatConfig>,
    locale: LocaleMode,
) -> Vec<(&'static str, String, bool, Option<RepeatConfig>)> {
    let is_vi = locale == LocaleMode::Vi;
    let anchor_d = anchor_ms.map_or_else(|| Local::now().date_naive(), local_ms_to_naive_date);
    let wd_sun0 = i32::try_from(anchor_d.weekday().num_days_from_sunday()).unwrap_or(1);
    let day_num = anchor_d.day();
    let day_i32 = i32::try_from(day_num).unwrap_or(1);
    let month_i32 = i32::try_from(anchor_d.month()).unwrap_or(1);

    let weekly_lbl = if is_vi {
        format!("Hàng tuần ({})", weekday_long_name(wd_sun0, locale))
    } else {
        format!("Weekly ({})", weekday_long_name(wd_sun0, locale))
    };
    let monthly_lbl = if is_vi {
        format!("Hàng tháng (Ngày {day_num})")
    } else {
        format!("Monthly ({day_num}{})", ordinal_suffix_en(day_num))
    };
    let yearly_lbl = if is_vi {
        format!(
            "Hàng năm ({day_num} {})",
            month_short_label(anchor_d.month(), locale)
        )
    } else {
        format!(
            "Yearly ({} {day_num})",
            month_short_label(anchor_d.month(), locale)
        )
    };

    let mut weekly_cfg = base_repeat_config(RepeatUnit::Week, anchor_ms);
    weekly_cfg.selected_week_days = Some(vec![wd_sun0]);
    let mut monthly_cfg = base_repeat_config(RepeatUnit::Month, anchor_ms);
    monthly_cfg.selected_month_days = Some(vec![day_i32]);
    let mut yearly_cfg = base_repeat_config(RepeatUnit::Year, anchor_ms);
    yearly_cfg.year_each_rows = Some(vec![RepeatYearEachRow {
        id: uuid::Uuid::new_v4().to_string(),
        month: month_i32,
        days: vec![day_i32],
        extra: BTreeMap::new(),
    }]);
    let mut weekdays_cfg = base_repeat_config(RepeatUnit::Day, anchor_ms);
    weekdays_cfg.skip_weekends = Some(true);

    vec![
        (
            "none",
            if is_vi {
                "Không lặp lại".to_string()
            } else {
                "Does not repeat".to_string()
            },
            cfg_opt.is_none(),
            None,
        ),
        (
            "daily",
            if is_vi {
                "Hàng ngày".to_string()
            } else {
                "Daily".to_string()
            },
            preset_matches_daily(cfg_opt),
            Some(base_repeat_config(RepeatUnit::Day, anchor_ms)),
        ),
        (
            "weekly",
            weekly_lbl,
            preset_matches_weekly(cfg_opt, wd_sun0),
            Some(weekly_cfg),
        ),
        (
            "monthly",
            monthly_lbl,
            preset_matches_monthly(cfg_opt, day_i32),
            Some(monthly_cfg),
        ),
        (
            "yearly",
            yearly_lbl,
            preset_matches_yearly(cfg_opt),
            Some(yearly_cfg),
        ),
        (
            "weekdays",
            if is_vi {
                "Các ngày trong tuần (T2 - T6)".to_string()
            } else {
                "Every Weekday (Mon - Fri)".to_string()
            },
            preset_matches_weekdays(cfg_opt),
            Some(weekdays_cfg),
        ),
    ]
}

/// View 1 (`RepeatPresetList.tsx`): 6 dynamic presets + divider + `Custom >`.
fn render_repeat_presets_view(
    task: &TaskRecord,
    locale: LocaleMode,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = locale == LocaleMode::Vi;
    let anchor_ms = task.scheduled_date.or(task.due_date);
    let presets = build_detail_repeat_presets(anchor_ms, task.repeat_config.as_ref(), locale);

    let mut list = div().p(px(10.)).flex().flex_col().gap(px(2.));
    for (key, lbl, active, next_cfg) in presets {
        list = list.child(
            div()
                .id(SharedString::from(format!("rp-pre-{key}")))
                .w_full()
                .h(px(32.))
                .px(px(8.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.set_selected_task_repeat_config(next_cfg.clone(), c);
                    this.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(if active {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(p.foreground)
                        .child(lbl),
                )
                .child(if active {
                    svg_icon("icons/check.svg", 16.0, p.primary)
                } else {
                    div().w(px(16.)).into_any_element()
                }),
        );
    }

    list = list.child(tauri_menu_divider(p)).child(
        div()
            .id("rp-open-custom")
            .w_full()
            .h(px(32.))
            .px(px(8.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_between()
            .cursor_pointer()
            .hover(move |s| s.bg(p.wash()))
            .on_click(cx.listener(move |this, _, _, c| {
                let dpm = &mut this.tasks_ui.detail_popovers;
                if dpm.draft_repeat.is_none() {
                    dpm.draft_repeat = Some(base_repeat_config(RepeatUnit::Day, anchor_ms));
                }
                dpm.repeat_sub_view = RepeatSubView::Custom;
                c.notify();
            }))
            .child(
                div()
                    .text_size(px(FS_SM))
                    .text_color(p.foreground)
                    .child(if is_vi { "Tuỳ chỉnh..." } else { "Custom" }),
            )
            .child(svg_icon("icons/chevron-right.svg", 15.0, p.muted_fg)),
    );

    list.into_any_element()
}

fn render_calendar_type_pill(
    id: &'static str,
    cfg: &RepeatConfig,
    anchor_ms: Option<i64>,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_lunar = cfg.calendar_type.as_deref() == Some("lunar");
    div()
        .id(id)
        .h(px(28.))
        .px(px(10.))
        .rounded(px(999.))
        .bg(if is_lunar { p.primary_soft() } else { p.muted })
        .border_1()
        .border_color(if is_lunar { p.primary_ring() } else { p.border })
        .flex()
        .items_center()
        .gap(px(5.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash_strong()))
        .on_click(cx.listener(move |this, _, _, c| {
            mutate_draft_repeat(this, anchor_ms, c, |rep| {
                let next = if rep.calendar_type.as_deref() == Some("lunar") {
                    "solar"
                } else {
                    "lunar"
                };
                rep.calendar_type = Some(next.to_string());
            });
        }))
        .child(svg_icon(
            if is_lunar {
                "icons/moon.svg"
            } else {
                "icons/sun.svg"
            },
            14.0,
            if is_lunar { p.primary } else { p.body_fg() },
        ))
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if is_lunar { p.primary } else { p.body_fg() })
                .child(if is_lunar {
                    wstrings.calendar_lunar
                } else {
                    wstrings.calendar_solar
                }),
        )
        .into_any_element()
}

fn render_week_circles(
    cfg: &RepeatConfig,
    anchor_ms: Option<i64>,
    locale: LocaleMode,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    // Tauri Sunday-first circles: S M T W T F S
    let days: [(i32, &str); 7] = if locale == LocaleMode::Vi {
        [
            (0, "CN"),
            (1, "T2"),
            (2, "T3"),
            (3, "T4"),
            (4, "T5"),
            (5, "T6"),
            (6, "T7"),
        ]
    } else {
        [
            (0, "S"),
            (1, "M"),
            (2, "T"),
            (3, "W"),
            (4, "T"),
            (5, "F"),
            (6, "S"),
        ]
    };
    let selected = cfg.selected_week_days.as_deref().unwrap_or(&[]);
    let mut row = div().w_full().flex().items_center().justify_between();
    for (val, lbl) in days {
        let active = selected.contains(&val);
        row = row.child(
            div()
                .id(SharedString::from(format!("rp-wd-c-{val}")))
                .size(px(34.))
                .rounded(px(999.))
                .bg(if active { p.primary } else { p.muted })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| if active { s } else { s.bg(p.wash_strong()) })
                .on_click(cx.listener(move |this, _, _, c| {
                    mutate_draft_repeat(this, anchor_ms, c, |rep| {
                        let list = rep.selected_week_days.get_or_insert_with(Vec::new);
                        if let Some(pos) = list.iter().position(|&d| d == val) {
                            list.remove(pos);
                        } else {
                            list.push(val);
                        }
                    });
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if active { p.primary_fg } else { p.foreground })
                        .child(lbl),
                ),
        );
    }
    row.into_any_element()
}

fn render_skip_weekends_checkbox(
    id: &'static str,
    checked: bool,
    anchor_ms: Option<i64>,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(8.))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, c| {
            mutate_draft_repeat(this, anchor_ms, c, |rep| {
                rep.skip_weekends = Some(!rep.skip_weekends.unwrap_or(false));
            });
        }))
        .child(tauri_checkbox_visual(checked, p))
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.foreground)
                .child(strings.detail_repeat_skip_weekends),
        )
        .into_any_element()
}

fn ordinal_label(pos: i32, locale: LocaleMode) -> &'static str {
    if locale == LocaleMode::Vi {
        match pos {
            1 => "Thứ nhất",
            2 => "Thứ hai",
            3 => "Thứ ba",
            4 => "Thứ tư",
            5 => "Thứ năm",
            _ => "Cuối cùng",
        }
    } else {
        match pos {
            1 => "First",
            2 => "Second",
            3 => "Third",
            4 => "Fourth",
            5 => "Fifth",
            _ => "Last",
        }
    }
}

fn next_ordinal(pos: i32) -> i32 {
    match pos {
        1 => 2,
        2 => 3,
        3 => 4,
        4 => 5,
        5 => -1,
        _ => 1,
    }
}

fn render_single_on_the_row(
    idx: usize,
    row: &RepeatPositionRow,
    flags: (bool, bool),
    anchor_ms: Option<i64>,
    locale: LocaleMode,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let (is_year, can_remove) = flags;
    let cur_m = row.month.unwrap_or(1);
    let cur_pos = row.position;
    let cur_dw = row.day;

    let mut line = div().flex().items_center().gap(px(6.));
    if is_year {
        line = line.child(
            arke_standard_btn(SharedString::from(format!("rp-ot-m-{idx}")), false, p)
                .h(px(28.))
                .px(px(8.))
                .on_click(cx.listener(move |this, _, _, c| {
                    mutate_draft_repeat(this, anchor_ms, c, |rep| {
                        if let Some(list) = rep.year_on_the_rows.as_mut()
                            && let Some(r) = list.get_mut(idx)
                        {
                            r.month = Some(if cur_m >= 12 { 1 } else { cur_m + 1 });
                        }
                    });
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(month_short_label(u32::try_from(cur_m).unwrap_or(1), locale)),
                ),
        );
    }

    line = line
        .child(
            arke_standard_btn(SharedString::from(format!("rp-ot-pos-{idx}")), false, p)
                .flex_1()
                .h(px(28.))
                .px(px(8.))
                .on_click(cx.listener(move |this, _, _, c| {
                    mutate_draft_repeat(this, anchor_ms, c, |rep| {
                        let list = if is_year {
                            rep.year_on_the_rows.as_mut()
                        } else {
                            rep.month_on_the_rows.as_mut()
                        };
                        if let Some(l) = list
                            && let Some(r) = l.get_mut(idx)
                        {
                            r.position = next_ordinal(cur_pos);
                        }
                    });
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(ordinal_label(cur_pos, locale)),
                ),
        )
        .child(
            arke_standard_btn(SharedString::from(format!("rp-ot-dw-{idx}")), false, p)
                .flex_1()
                .h(px(28.))
                .px(px(8.))
                .on_click(cx.listener(move |this, _, _, c| {
                    mutate_draft_repeat(this, anchor_ms, c, |rep| {
                        let list = if is_year {
                            rep.year_on_the_rows.as_mut()
                        } else {
                            rep.month_on_the_rows.as_mut()
                        };
                        if let Some(l) = list
                            && let Some(r) = l.get_mut(idx)
                        {
                            r.day = (cur_dw + 1) % 7;
                        }
                    });
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(weekday_long_name(cur_dw, locale)),
                ),
        );

    if can_remove {
        line = line.child(
            arke_icon_btn(
                SharedString::from(format!("rp-ot-del-{idx}")),
                28.0,
                false,
                p,
            )
            .on_click(cx.listener(move |this, _, _, c| {
                mutate_draft_repeat(this, anchor_ms, c, |rep| {
                    let list = if is_year {
                        rep.year_on_the_rows.as_mut()
                    } else {
                        rep.month_on_the_rows.as_mut()
                    };
                    if let Some(l) = list
                        && idx < l.len()
                    {
                        l.remove(idx);
                    }
                });
            }))
            .child(svg_icon("icons/trash.svg", 13.0, p.destructive)),
        );
    }
    line.into_any_element()
}

fn render_on_the_rows(
    is_year: bool,
    rows: &[RepeatPositionRow],
    anchor_ms: Option<i64>,
    locale: LocaleMode,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = locale == LocaleMode::Vi;
    let can_remove = rows.len() > 1;
    let mut col = div().flex().flex_col().gap(px(6.));

    for (idx, row) in rows.iter().enumerate() {
        col = col.child(render_single_on_the_row(
            idx,
            row,
            (is_year, can_remove),
            anchor_ms,
            locale,
            p,
            cx,
        ));
    }

    col.child(
        arke_quiet_btn(
            if is_year {
                "rp-ot-add-y"
            } else {
                "rp-ot-add-m"
            },
            false,
            p,
        )
        .h(px(28.))
        .justify_start()
        .on_click(cx.listener(move |this, _, _, c| {
            mutate_draft_repeat(this, anchor_ms, c, |rep| {
                let row = RepeatPositionRow {
                    id: uuid::Uuid::new_v4().to_string(),
                    month: is_year.then_some(1),
                    position: 1,
                    day: 1,
                    extra: BTreeMap::new(),
                };
                if is_year {
                    rep.year_on_the_rows.get_or_insert_with(Vec::new).push(row);
                } else {
                    rep.month_on_the_rows.get_or_insert_with(Vec::new).push(row);
                }
            });
        }))
        .child(svg_icon("icons/plus.svg", 13.0, p.primary))
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.primary)
                .child(if is_vi { "Thêm quy tắc" } else { "Add rule" }),
        ),
    )
    .into_any_element()
}

fn render_day_7col_grid(
    id_prefix: &'static str,
    max_day: i32,
    selected: &[i32],
    p: NotoPalette,
    on_toggle_day: impl Fn(&mut NotoShell, i32, &mut Context<NotoShell>) + Clone + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let days: Vec<i32> = (1..=max_day).collect();
    let mut grid = div().flex().flex_col().gap(px(4.));
    for chunk in days.chunks(7) {
        let mut r = div().flex().gap(px(4.));
        for &d in chunk {
            let active = selected.contains(&d);
            let cb = on_toggle_day.clone();
            r = r.child(
                div()
                    .id(SharedString::from(format!("{id_prefix}-d-{d}")))
                    .flex_1()
                    .h(px(28.))
                    .rounded(px(6.))
                    .bg(if active { p.primary } else { p.muted })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| if active { s } else { s.bg(p.wash_strong()) })
                    .on_click(cx.listener(move |this, _, _, c| cb(this, d, c)))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active { p.primary_fg } else { p.foreground })
                            .child(d.to_string()),
                    ),
            );
        }
        for _ in chunk.len()..7 {
            r = r.child(div().flex_1());
        }
        grid = grid.child(r);
    }
    grid.into_any_element()
}

fn render_month_rules(
    cfg: &RepeatConfig,
    anchor_ms: Option<i64>,
    locale: LocaleMode,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = locale == LocaleMode::Vi;
    let is_on_the = cfg.month_repeat_mode.as_deref() == Some("on_the");
    let max_day = if cfg.calendar_type.as_deref() == Some("lunar") {
        30
    } else {
        31
    };

    let tabs = arke_segmented_track(p)
        .w_full()
        .child(
            arke_segment_item("rp-rm-each", None, strings.repeat_month_each, !is_on_the, p)
                .flex_1()
                .on_click(cx.listener(move |this, _, _, c| {
                    mutate_draft_repeat(this, anchor_ms, c, |rep| {
                        rep.month_repeat_mode = Some("each".to_string());
                    });
                })),
        )
        .child(
            arke_segment_item("rp-rm-ot", None, strings.repeat_month_on_the, is_on_the, p)
                .flex_1()
                .on_click(cx.listener(move |this, _, _, c| {
                    mutate_draft_repeat(this, anchor_ms, c, |rep| {
                        rep.month_repeat_mode = Some("on_the".to_string());
                        if rep.month_on_the_rows.as_ref().is_none_or(Vec::is_empty) {
                            rep.month_on_the_rows = Some(vec![RepeatPositionRow {
                                id: uuid::Uuid::new_v4().to_string(),
                                month: None,
                                position: 1,
                                day: 1,
                                extra: BTreeMap::new(),
                            }]);
                        }
                    });
                })),
        );

    let sub_hdr = div()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(if is_on_the {
                    if is_vi {
                        "Quy tắc cụ thể"
                    } else {
                        "Specific rules"
                    }
                } else if is_vi {
                    "Ngày trong tháng"
                } else {
                    "Days of the month"
                }),
        )
        .child(render_calendar_type_pill(
            "rp-rm-cal",
            cfg,
            anchor_ms,
            wstrings,
            p,
            cx,
        ));

    let body = if is_on_the {
        let rows = cfg.month_on_the_rows.as_deref().unwrap_or(&[]);
        render_on_the_rows(false, rows, anchor_ms, locale, p, cx)
    } else {
        let sel = cfg.selected_month_days.as_deref().unwrap_or(&[]);
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(render_day_7col_grid(
                "rp-rm",
                max_day,
                sel,
                p,
                move |this, d, c| {
                    mutate_draft_repeat(this, anchor_ms, c, |rep| {
                        let list = rep.selected_month_days.get_or_insert_with(Vec::new);
                        if let Some(pos) = list.iter().position(|&x| x == d) {
                            list.remove(pos);
                        } else {
                            list.push(d);
                            list.sort_unstable();
                        }
                    });
                },
                cx,
            ))
            .child(render_skip_weekends_checkbox(
                "rp-rm-skipwk",
                cfg.skip_weekends.unwrap_or(false),
                anchor_ms,
                strings,
                p,
                cx,
            ))
            .into_any_element()
    };

    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(tabs)
        .child(sub_hdr)
        .child(body)
        .into_any_element()
}

fn render_year_each_grids(
    cfg: &RepeatConfig,
    anchor_ms: Option<i64>,
    locale: LocaleMode,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let active_month = cfg
        .year_each_rows
        .as_ref()
        .and_then(|r| r.first())
        .map_or(1, |r| r.month);
    let active_days = cfg
        .year_each_rows
        .as_ref()
        .and_then(|r| r.first())
        .map_or(&[][..], |r| r.days.as_slice());
    let max_day = if cfg.calendar_type.as_deref() == Some("lunar") {
        30
    } else {
        31
    };

    let months: Vec<i32> = (1..=12).collect();
    let mut m_grid = div().flex().flex_col().gap(px(4.));
    for chunk in months.chunks(4) {
        let mut r = div().flex().gap(px(4.));
        for &m in chunk {
            let active = active_month == m;
            r = r.child(
                div()
                    .id(SharedString::from(format!("rp-ry-m-{m}")))
                    .flex_1()
                    .h(px(28.))
                    .rounded(px(6.))
                    .bg(if active { p.primary } else { p.muted })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| if active { s } else { s.bg(p.wash_strong()) })
                    .on_click(cx.listener(move |this, _, _, c| {
                        mutate_draft_repeat(this, anchor_ms, c, |rep| {
                            let rows = rep.year_each_rows.get_or_insert_with(Vec::new);
                            if rows.is_empty() {
                                rows.push(RepeatYearEachRow {
                                    id: uuid::Uuid::new_v4().to_string(),
                                    month: m,
                                    days: vec![1],
                                    extra: BTreeMap::new(),
                                });
                            } else {
                                rows[0].month = m;
                            }
                        });
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active { p.primary_fg } else { p.foreground })
                            .child(month_short_label(u32::try_from(m).unwrap_or(1), locale)),
                    ),
            );
        }
        m_grid = m_grid.child(r);
    }

    let d_grid = render_day_7col_grid(
        "rp-ry",
        max_day,
        active_days,
        p,
        move |this, d, c| {
            mutate_draft_repeat(this, anchor_ms, c, |rep| {
                let rows = rep.year_each_rows.get_or_insert_with(Vec::new);
                if rows.is_empty() {
                    rows.push(RepeatYearEachRow {
                        id: uuid::Uuid::new_v4().to_string(),
                        month: active_month,
                        days: vec![d],
                        extra: BTreeMap::new(),
                    });
                } else if let Some(pos) = rows[0].days.iter().position(|&x| x == d) {
                    if rows[0].days.len() > 1 {
                        rows[0].days.remove(pos);
                    }
                } else {
                    rows[0].days.push(d);
                    rows[0].days.sort_unstable();
                }
            });
        },
        cx,
    );

    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(m_grid)
        .child(d_grid)
        .into_any_element()
}

fn render_year_rules(
    cfg: &RepeatConfig,
    anchor_ms: Option<i64>,
    locale: LocaleMode,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = locale == LocaleMode::Vi;
    let is_on_the = cfg.year_repeat_mode.as_deref() == Some("on_the");

    let tabs = arke_segmented_track(p)
        .w_full()
        .child(
            arke_segment_item("rp-ry-each", None, strings.repeat_year_each, !is_on_the, p)
                .flex_1()
                .on_click(cx.listener(move |this, _, _, c| {
                    mutate_draft_repeat(this, anchor_ms, c, |rep| {
                        rep.year_repeat_mode = Some("each".to_string());
                        if rep.year_each_rows.as_ref().is_none_or(Vec::is_empty) {
                            rep.year_each_rows = Some(vec![RepeatYearEachRow {
                                id: uuid::Uuid::new_v4().to_string(),
                                month: 1,
                                days: vec![1],
                                extra: BTreeMap::new(),
                            }]);
                        }
                    });
                })),
        )
        .child(
            arke_segment_item("rp-ry-ot", None, strings.repeat_month_on_the, is_on_the, p)
                .flex_1()
                .on_click(cx.listener(move |this, _, _, c| {
                    mutate_draft_repeat(this, anchor_ms, c, |rep| {
                        rep.year_repeat_mode = Some("on_the".to_string());
                        if rep.year_on_the_rows.as_ref().is_none_or(Vec::is_empty) {
                            rep.year_on_the_rows = Some(vec![RepeatPositionRow {
                                id: uuid::Uuid::new_v4().to_string(),
                                month: Some(1),
                                position: 1,
                                day: 1,
                                extra: BTreeMap::new(),
                            }]);
                        }
                    });
                })),
        );

    let sub_hdr = div()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(if is_on_the {
                    if is_vi {
                        "Quy tắc cụ thể"
                    } else {
                        "Specific rules"
                    }
                } else if is_vi {
                    "Tháng & ngày"
                } else {
                    "Months & days"
                }),
        )
        .child(render_calendar_type_pill(
            "rp-ry-cal",
            cfg,
            anchor_ms,
            wstrings,
            p,
            cx,
        ));

    let body = if is_on_the {
        let rows = cfg.year_on_the_rows.as_deref().unwrap_or(&[]);
        render_on_the_rows(true, rows, anchor_ms, locale, p, cx)
    } else {
        render_year_each_grids(cfg, anchor_ms, locale, p, cx)
    };

    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(tabs)
        .child(sub_hdr)
        .child(body)
        .into_any_element()
}

fn render_repeat_end_mode_panel(
    shell: &NotoShell,
    end_mode: &str,
    anchor_ms: Option<i64>,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let dp = &shell.tasks_ui.detail_popovers;
    let is_vi = shell.locale == LocaleMode::Vi;
    let mut to_panel = div()
        .p(px(8.))
        .rounded(px(8.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            arke_segmented_track(p)
                .w_full()
                .child(
                    arke_segment_item(
                        "rp-end-never",
                        None,
                        if is_vi { "Mãi mãi" } else { "Forever" },
                        end_mode == "never",
                        p,
                    )
                    .flex_1()
                    .on_click(cx.listener(move |this, _, _, c| {
                        mutate_draft_repeat(this, anchor_ms, c, |rep| {
                            rep.end_mode = Some("never".to_string());
                        });
                    })),
                )
                .child(
                    arke_segment_item(
                        "rp-end-occ",
                        None,
                        strings.repeat_end_after_n,
                        end_mode == "occurrences",
                        p,
                    )
                    .flex_1()
                    .on_click(cx.listener(move |this, _, _, c| {
                        mutate_draft_repeat(this, anchor_ms, c, |rep| {
                            rep.end_mode = Some("occurrences".to_string());
                            if rep.end_occurrences.is_none() {
                                rep.end_occurrences = Some(5);
                            }
                        });
                    })),
                )
                .child(
                    arke_segment_item(
                        "rp-end-date",
                        None,
                        strings.repeat_end_until_date,
                        end_mode == "date",
                        p,
                    )
                    .flex_1()
                    .on_click(cx.listener(move |this, _, _, c| {
                        mutate_draft_repeat(this, anchor_ms, c, |rep| {
                            rep.end_mode = Some("date".to_string());
                        });
                    })),
                ),
        );
    if end_mode == "occurrences" {
        to_panel = to_panel.child(
            div()
                .w(px(120.))
                .child(Input::new(&dp.repeat_end_count_input)),
        );
    } else if end_mode == "date" {
        to_panel = to_panel.child(Input::new(&dp.repeat_end_date_input));
    }
    to_panel.into_any_element()
}

fn render_from_to_section(
    shell: &NotoShell,
    cfg: &RepeatConfig,
    anchor_ms: Option<i64>,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let dp = &shell.tasks_ui.detail_popovers;
    let is_vi = shell.locale == LocaleMode::Vi;
    let end_mode = cfg.end_mode.as_deref().unwrap_or("never");
    let to_summary = match end_mode {
        "occurrences" => {
            let n = cfg.end_occurrences.unwrap_or(5);
            if is_vi {
                format!("Sau {n} lần")
            } else {
                format!("After {n} times")
            }
        }
        "date" => {
            let v = dp.repeat_end_date_input.read(cx).value().trim().to_string();
            if v.is_empty() {
                strings.repeat_end_until_date.to_string()
            } else {
                v
            }
        }
        _ => {
            if is_vi {
                "Mãi mãi".to_string()
            } else {
                "Forever".to_string()
            }
        }
    };

    let mut box_el = div().flex().flex_col().gap(px(8.)).child(
        div()
            .flex()
            .gap(px(10.))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.muted_fg)
                            .child(if is_vi { "Từ" } else { "From" }),
                    )
                    .child(Input::new(&dp.repeat_start_date_input)),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.muted_fg)
                            .child(if is_vi { "Đến" } else { "To" }),
                    )
                    .child(
                        arke_standard_btn("rp-to-toggle", dp.repeat_to_menu_open, p)
                            .w_full()
                            .justify_between()
                            .on_click(cx.listener(|this, _, _, c| {
                                this.tasks_ui.detail_popovers.repeat_to_menu_open =
                                    !this.tasks_ui.detail_popovers.repeat_to_menu_open;
                                c.notify();
                            }))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(FS_XS))
                                    .text_color(p.foreground)
                                    .child(to_summary),
                            )
                            .child(svg_icon("icons/chevron-down.svg", 13.0, p.muted_fg)),
                    ),
            ),
    );

    if dp.repeat_to_menu_open {
        box_el = box_el.child(render_repeat_end_mode_panel(
            shell, end_mode, anchor_ms, strings, p, cx,
        ));
    }

    box_el.into_any_element()
}

fn commit_draft_repeat(shell: &mut NotoShell, cx: &mut Context<NotoShell>) {
    let dp = &shell.tasks_ui.detail_popovers;
    let iv = dp
        .repeat_interval_input
        .read(cx)
        .value()
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|&v| v > 0);
    let end_cnt = dp
        .repeat_end_count_input
        .read(cx)
        .value()
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|&v| v > 0);
    let start_ms = NaiveDate::parse_from_str(
        dp.repeat_start_date_input.read(cx).value().trim(),
        "%Y-%m-%d",
    )
    .ok()
    .map(naive_date_to_local_midnight_ms);
    let end_ms =
        NaiveDate::parse_from_str(dp.repeat_end_date_input.read(cx).value().trim(), "%Y-%m-%d")
            .ok()
            .map(naive_date_to_local_midnight_ms);

    let mut final_cfg = shell.tasks_ui.detail_popovers.draft_repeat.clone();
    if let Some(cfg) = final_cfg.as_mut() {
        if let Some(n) = iv {
            cfg.repeat_interval = n;
        }
        if let Some(sd) = start_ms {
            cfg.start_date = Some(sd);
        }
        if cfg.end_mode.as_deref() == Some("occurrences")
            && let Some(cnt) = end_cnt
        {
            cfg.end_occurrences = Some(cnt);
        }
        if cfg.end_mode.as_deref() == Some("date")
            && let Some(ed) = end_ms
        {
            cfg.end_date = Some(ed);
        }
    }
    shell.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
    shell.set_selected_task_repeat_config(final_cfg, cx);
}

fn render_repeat_interval_row(
    shell: &NotoShell,
    unit: RepeatUnit,
    anchor_ms: Option<i64>,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let unit_seg = arke_segmented_track(p)
        .flex_1()
        .child(
            arke_segment_item(
                "rp-u-d",
                None,
                wstrings.repeat_day,
                unit == RepeatUnit::Day,
                p,
            )
            .flex_1()
            .on_click(cx.listener(move |this, _, _, c| {
                mutate_draft_repeat(this, anchor_ms, c, |r| r.repeat_unit = RepeatUnit::Day);
            })),
        )
        .child(
            arke_segment_item(
                "rp-u-w",
                None,
                wstrings.repeat_week,
                unit == RepeatUnit::Week,
                p,
            )
            .flex_1()
            .on_click(cx.listener(move |this, _, _, c| {
                mutate_draft_repeat(this, anchor_ms, c, |r| r.repeat_unit = RepeatUnit::Week);
            })),
        )
        .child(
            arke_segment_item(
                "rp-u-m",
                None,
                wstrings.repeat_month,
                unit == RepeatUnit::Month,
                p,
            )
            .flex_1()
            .on_click(cx.listener(move |this, _, _, c| {
                mutate_draft_repeat(this, anchor_ms, c, |r| r.repeat_unit = RepeatUnit::Month);
            })),
        )
        .child(
            arke_segment_item(
                "rp-u-y",
                None,
                wstrings.repeat_year,
                unit == RepeatUnit::Year,
                p,
            )
            .flex_1()
            .on_click(cx.listener(move |this, _, _, c| {
                mutate_draft_repeat(this, anchor_ms, c, |r| r.repeat_unit = RepeatUnit::Year);
            })),
        );

    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(FS_SM))
                .text_color(p.body_fg())
                .child(if is_vi { "Mỗi" } else { "Every" }),
        )
        .child(div().w(px(54.)).child(Input::new(
            &shell.tasks_ui.detail_popovers.repeat_interval_input,
        )))
        .child(unit_seg)
        .into_any_element()
}

fn render_repeat_missing_day_row(
    cfg: &RepeatConfig,
    anchor_ms: Option<i64>,
    locale: LocaleMode,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = locale == LocaleMode::Vi;
    let is_lunar = cfg.calendar_type.as_deref() == Some("lunar");
    let cur = cfg.missing_day_strategy.as_deref().unwrap_or("skip");
    let strat_lbl = match cur {
        "notify" => strings.repeat_missing_notify,
        "both" if is_lunar => strings.repeat_missing_both,
        _ => strings.repeat_missing_skip,
    };
    div()
        .px(px(10.))
        .py(px(8.))
        .rounded(px(6.))
        .bg(p.muted)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.body_fg())
                .child(if is_vi {
                    "Nếu thiếu ngày:"
                } else {
                    "If day missing:"
                }),
        )
        .child(
            arke_standard_btn("rp-missing-strat", false, p)
                .h(px(28.))
                .px(px(8.))
                .on_click(cx.listener(move |this, _, _, c| {
                    mutate_draft_repeat(this, anchor_ms, c, |rep| {
                        let lunar = rep.calendar_type.as_deref() == Some("lunar");
                        let next = match rep.missing_day_strategy.as_deref().unwrap_or("skip") {
                            "skip" => "notify",
                            "notify" if lunar => "both",
                            _ => "skip",
                        };
                        rep.missing_day_strategy = Some(next.to_string());
                    });
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(strat_lbl),
                ),
        )
        .into_any_element()
}

fn render_repeat_custom_view(
    shell: &NotoShell,
    task: &TaskRecord,
    strings: &DesktopStrings,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let anchor_ms = task.scheduled_date.or(task.due_date);
    let cfg = shell
        .tasks_ui
        .detail_popovers
        .draft_repeat
        .clone()
        .unwrap_or_else(|| base_repeat_config(RepeatUnit::Day, anchor_ms));

    let header = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            arke_icon_btn("rp-cust-back", 32.0, false, p)
                .rounded(px(999.))
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.detail_popovers.repeat_sub_view = RepeatSubView::Presets;
                    c.notify();
                }))
                .child(svg_icon("icons/chevron-left.svg", 16.0, p.body_fg())),
        )
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(if is_vi {
                    "Tuỳ chỉnh lặp lại"
                } else {
                    "Custom Repeat"
                }),
        );

    let unit_rules = match cfg.repeat_unit {
        RepeatUnit::Day => render_skip_weekends_checkbox(
            "rp-d-skipwk",
            cfg.skip_weekends.unwrap_or(false),
            anchor_ms,
            strings,
            p,
            cx,
        ),
        RepeatUnit::Week => render_week_circles(&cfg, anchor_ms, shell.locale, p, cx),
        RepeatUnit::Month => {
            render_month_rules(&cfg, anchor_ms, shell.locale, strings, wstrings, p, cx)
        }
        RepeatUnit::Year => {
            render_year_rules(&cfg, anchor_ms, shell.locale, strings, wstrings, p, cx)
        }
    };

    let mut form = div()
        .p(px(10.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(header)
        .child(render_from_to_section(
            shell, &cfg, anchor_ms, strings, p, cx,
        ))
        .child(render_repeat_interval_row(
            shell,
            cfg.repeat_unit,
            anchor_ms,
            wstrings,
            p,
            cx,
        ))
        .child(unit_rules);

    if matches!(cfg.repeat_unit, RepeatUnit::Month | RepeatUnit::Year) {
        form = form.child(render_repeat_missing_day_row(
            &cfg,
            anchor_ms,
            shell.locale,
            strings,
            p,
            cx,
        ));
    }

    let preview = div()
        .p(px(12.))
        .rounded(px(8.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .text_size(px(FS_SM))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.heading_fg())
        .child(format_repeat_summary(&cfg, shell.locale));

    let footer = div()
        .flex()
        .justify_end()
        .gap(px(8.))
        .child(
            arke_standard_btn("rp-cust-cancel", false, p)
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.detail_popovers.repeat_sub_view = RepeatSubView::Presets;
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(strings.common_cancel_btn),
                ),
        )
        .child(
            arke_primary_btn("rp-cust-save", p)
                .on_click(cx.listener(|this, _, _, c| commit_draft_repeat(this, c)))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.primary_fg)
                        .child(strings.detail_save_btn),
                ),
        );

    form.child(preview).child(footer).into_any_element()
}

pub(crate) fn render_repeat_popover(
    shell: &NotoShell,
    task: &TaskRecord,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    match shell.tasks_ui.detail_popovers.repeat_sub_view {
        RepeatSubView::Presets => render_repeat_presets_view(task, shell.locale, p, cx),
        RepeatSubView::Custom => render_repeat_custom_view(shell, task, strings, wstrings, p, cx),
    }
}
