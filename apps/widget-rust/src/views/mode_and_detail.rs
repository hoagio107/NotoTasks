//! Floating Mode Switcher popover & scrollable Task Detail overlay for Direct2D Desktop Widget.

use crate::actions::{WidgetAction, WidgetInput};
use crate::app_state::ReminderPreset;
use crate::delegate::WidgetApp;
use crate::views::{parse_hex_color, priority_color};
use chrono::Local;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, checkbox_square, draw_popover_surface, icon_button, pill_button, segmented_control,
    text_input_box, text_input_styled,
};
use notoplus_domain::filters::{active_projects, filter_tasks_for_view};
use notoplus_domain::i18n::strings_for;
use notoplus_domain::models::{LocaleMode, Priority, RepeatUnit, WidgetViewMode};

fn project_open_count(app: &WidgetApp, pid: &str) -> usize {
    app.state
        .snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.completed
                && !t.is_cancelled()
                && !t.is_trashed()
                && t.project_id.as_deref() == Some(pid)
        })
        .count()
}

pub(crate) fn render_mode_menu(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, vp: Rect) {
    let p = ui.palette;
    let strings = strings_for(app.state.config.locale);
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();

    let counts = filter_tasks_for_view(
        &app.state.snapshot,
        app.state.config.view_mode,
        app.state.selected_date,
        app.state.config.selected_project_id.as_deref(),
        app.state.config.hide_completed,
        today,
        now_ms,
        strings,
    );
    let projects = active_projects(&app.state.snapshot);

    let pop_w = (vp.w - 24.0).clamp(220.0, 268.0);
    let rows_h = 4.0 * 34.0
        + 18.0
        + 22.0
        + f32::from(u16::try_from(projects.len().min(8)).unwrap_or(0)) * 34.0;
    let pop_h = (rows_h + 20.0).min(vp.h - 68.0).max(180.0);
    let pop_r = Rect::new(vp.x + 10.0, vp.y + 48.0, pop_w, pop_h).clamp_to(vp, 8.0);
    draw_popover_surface(ui, pop_r);

    let inner = pop_r.inset(8.0, 8.0);
    let content_h = 4.0 * 34.0
        + 18.0
        + 22.0
        + f32::from(u16::try_from(projects.len()).unwrap_or(0)) * 34.0
        + 8.0;
    let scroll_y = ui.register_scroll(widget_id("w-mode-scroll"), inner, content_h);
    ui.push_clip(inner, 0.0);
    let mut y = inner.y - scroll_y;

    let smart_modes = [
        (
            "timeline",
            icons::CALENDAR,
            strings.mode_timeline,
            counts.timeline_today_count,
            WidgetViewMode::Timeline,
        ),
        (
            "inbox",
            icons::INBOX,
            strings.mode_inbox,
            counts.inbox_count,
            WidgetViewMode::Inbox,
        ),
        (
            "overdue",
            icons::WARNING,
            strings.mode_overdue,
            counts.overdue_count,
            WidgetViewMode::Overdue,
        ),
        (
            "habits",
            icons::FLAME,
            strings.mode_habits,
            0,
            WidgetViewMode::Habits,
        ),
    ];

    for (key, glyph, lbl, cnt, mode) in smart_modes {
        let row = Rect::new(inner.x, y, inner.w, 32.0);
        let id = widget_id(("w-mode-item", key));
        let sel = app.state.config.view_mode == mode;
        if sel {
            ui.out.draw.fill_rect(row, 8.0, p.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row, 8.0, p.glow);
        }
        let mut ir = row.inset(8.0, 0.0);
        let ico_col = if mode == WidgetViewMode::Overdue && cnt > 0 {
            p.danger
        } else if sel {
            p.accent
        } else {
            p.muted
        };
        ui.out.draw.icon(ir.cut_left(18.0), glyph, 14.0, ico_col);
        let _ = ir.cut_left(8.0);
        render_count_badge(ui, &mut ir, usize::try_from(cnt).unwrap_or(0));
        ui.out.draw.text(
            ir,
            lbl,
            TextStyle::new(
                13.0,
                if sel {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                if sel { p.accent } else { p.text },
            ),
        );
        ui.click_spot(
            id,
            row,
            WidgetAction::SelectViewMode(mode),
            CursorKind::Hand,
            None,
        );
        y += 34.0;
    }

    render_mode_projects_list(ui, app, &projects, strings.projects_heading, inner, y);
    ui.pop_clip();
}

fn render_count_badge(ui: &mut Ui<'_, WidgetAction>, ir: &mut Rect, cnt: usize) {
    if cnt == 0 {
        return;
    }
    let cnt_str = cnt.to_string();
    let cw = ui.measure(&cnt_str, 11.5, FontWeight::SemiBold, true) + 12.0;
    let cr = ir.cut_right(cw).center(cw, 20.0);
    ui.out.draw.fill_rect(cr, 10.0, ui.palette.track);
    ui.out.draw.text(
        cr,
        cnt_str,
        TextStyle::new(11.0, FontWeight::SemiBold, ui.palette.muted)
            .align(TextAlign::Center)
            .tabular(),
    );
}

fn render_mode_projects_list(
    ui: &mut Ui<'_, WidgetAction>,
    app: &WidgetApp,
    projects: &[notoplus_domain::models::ProjectRecord],
    heading: &str,
    inner: Rect,
    mut y: f32,
) {
    let p = ui.palette;
    y += 5.0;
    ui.out.draw.line(
        Point::new(inner.x + 6.0, y),
        Point::new(inner.right() - 6.0, y),
        1.0,
        p.hairline,
    );
    y += 8.0;

    ui.out.draw.text(
        Rect::new(inner.x + 8.0, y, inner.w - 16.0, 18.0),
        heading,
        TextStyle::new(11.0, FontWeight::SemiBold, p.muted),
    );
    y += 22.0;

    for (idx, proj) in projects.iter().enumerate() {
        let row = Rect::new(inner.x, y, inner.w, 32.0);
        let id = widget_id(("w-mode-proj", idx, &proj.id));
        let sel = app.state.config.view_mode == WidgetViewMode::Project
            && app.state.config.selected_project_id.as_deref() == Some(proj.id.as_str());
        if sel {
            ui.out.draw.fill_rect(row, 8.0, p.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row, 8.0, p.glow);
        }
        let mut ir = row.inset(8.0, 0.0);
        let dot_r = ir.cut_left(14.0);
        let col = parse_hex_color(proj.color.as_deref(), p.accent);
        ui.out.draw.circle(
            Point::new(dot_r.cx(), dot_r.cy()),
            4.5,
            Some(p.badge_tint(col)),
            None,
        );
        let _ = ir.cut_left(8.0);
        render_count_badge(ui, &mut ir, project_open_count(app, &proj.id));
        ui.out.draw.text(
            ir,
            &proj.name,
            TextStyle::new(
                13.0,
                if sel {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                if sel { p.accent } else { p.text },
            ),
        );
        ui.click_spot(
            id,
            row,
            WidgetAction::SelectProjectView(proj.id.clone()),
            CursorKind::Hand,
            None,
        );
        y += 34.0;
    }
}

pub(crate) fn render_detail_popover(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, vp: Rect) {
    let Some(task_id) = app.state.active_detail_id.as_deref() else {
        return;
    };
    let p = ui.palette;
    let strings = strings_for(app.state.config.locale);
    let is_vi = app.state.config.locale == LocaleMode::Vi;

    let pop_w = (vp.w - 18.0).clamp(270.0, 388.0);
    let pop_h = (vp.h - 24.0).clamp(320.0, 560.0);
    let pop_r = vp.center(pop_w, pop_h).clamp_to(vp, 8.0);
    draw_popover_surface(ui, pop_r);

    let mut inner = pop_r.inset(12.0, 10.0);

    // Header: Back / Title / Close
    let mut head = inner.cut_top(30.0);
    icon_button(
        ui,
        widget_id("w-det-close"),
        head.cut_right(26.0),
        icons::CLOSE,
        12.5,
        false,
        strings.cancel,
        WidgetAction::DismissOverlay,
    );
    ui.out.draw.text(
        head,
        if is_vi {
            "Chi tiết công việc"
        } else {
            "Task details"
        },
        TextStyle::new(14.0, FontWeight::SemiBold, p.text),
    );
    let _ = inner.cut_top(6.0);

    // Footer pinned to bottom of detail modal: Delete (or Confirm) + Cancel + Save
    let foot_r = inner.cut_bottom(34.0);
    let _ = inner.cut_bottom(8.0);
    ui.out.draw.line(
        Point::new(inner.x, inner.bottom() + 4.0),
        Point::new(inner.right(), inner.bottom() + 4.0),
        1.0,
        p.hairline,
    );

    render_detail_footer(ui, app, foot_r, task_id);

    // Scrollable detail form body
    let subtasks: Vec<_> = app
        .state
        .snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id.as_deref() == Some(task_id) && !t.is_trashed() && !t.is_cancelled())
        .collect();
    let sub_h = f32::from(u16::try_from(subtasks.len()).unwrap_or(0)) * 30.0;
    let content_h = 460.0 + sub_h;
    let scroll_y = ui.register_scroll(widget_id("w-det-scroll"), inner, content_h);
    ui.push_clip(inner, 0.0);
    let mut y = inner.y - scroll_y;
    let x = inner.x;
    let w = inner.w;

    y = render_detail_title_and_date(ui, app, strings, is_vi, x, y, w);
    y = render_detail_props_section(ui, app, strings, x, y, w);
    render_detail_subtasks_section(ui, app, &subtasks, strings, x, y, w);

    ui.pop_clip();
}

fn render_detail_title_and_date(
    ui: &mut Ui<'_, WidgetAction>,
    app: &WidgetApp,
    strings: &notoplus_domain::i18n::WidgetStrings,
    is_vi: bool,
    x: f32,
    mut y: f32,
    w: f32,
) -> f32 {
    text_input_styled(
        ui,
        widget_id(("input", WidgetInput::DetailTitle)),
        Rect::new(x, y, w, 30.0),
        app.buf(WidgetInput::DetailTitle),
        strings.detail_title_label,
        14.5,
        FontWeight::SemiBold,
        false,
        WidgetAction::FocusInput(WidgetInput::DetailTitle),
    );
    y += 34.0;
    text_input_styled(
        ui,
        widget_id(("input", WidgetInput::DetailDesc)),
        Rect::new(x, y, w, 28.0),
        app.buf(WidgetInput::DetailDesc),
        strings.detail_desc_placeholder,
        12.5,
        FontWeight::Regular,
        false,
        WidgetAction::FocusInput(WidgetInput::DetailDesc),
    );
    y += 36.0;

    let mut preset_r = Rect::new(x, y, w, 26.0);
    let btn_w = ((w - 12.0) / 4.0).max(52.0);
    for (lbl, kind) in [
        (strings.today, 0),
        (strings.tomorrow, 1),
        ("+7d", 2),
        (if is_vi { "Xoá" } else { "Clear" }, -1),
    ] {
        pill_button(
            ui,
            widget_id(("w-det-dp", kind)),
            preset_r.cut_left(btn_w),
            None,
            lbl,
            ButtonTone::Secondary,
            WidgetAction::DetailSetDatePreset(kind),
        );
        let _ = preset_r.cut_left(4.0);
    }
    y += 32.0;

    let half_w = (w - 8.0) * 0.5;
    text_input_box(
        ui,
        widget_id(("input", WidgetInput::DetailDate)),
        Rect::new(x, y, half_w, 30.0),
        app.buf(WidgetInput::DetailDate),
        "YYYY-MM-DD",
        WidgetAction::FocusInput(WidgetInput::DetailDate),
    );
    text_input_box(
        ui,
        widget_id(("input", WidgetInput::DetailTime)),
        Rect::new(x + half_w + 8.0, y, half_w, 30.0),
        app.buf(WidgetInput::DetailTime),
        "HH:MM",
        WidgetAction::FocusInput(WidgetInput::DetailTime),
    );
    y + 38.0
}

fn render_detail_props_section(
    ui: &mut Ui<'_, WidgetAction>,
    app: &WidgetApp,
    strings: &notoplus_domain::i18n::WidgetStrings,
    x: f32,
    mut y: f32,
    w: f32,
) -> f32 {
    let p = ui.palette;
    ui.out.draw.text(
        Rect::new(x, y, w, 18.0),
        strings.detail_priority_label,
        TextStyle::new(11.0, FontWeight::SemiBold, p.muted),
    );
    y += 20.0;
    let prio_idx = match app.detail_priority {
        Priority::None => 0,
        Priority::Low => 1,
        Priority::Medium => 2,
        Priority::High => 3,
        Priority::Urgent => 4,
    };
    segmented_control(
        ui,
        widget_id("w-det-prio"),
        Rect::new(x, y, w, 28.0),
        &[
            ("—", WidgetAction::DetailSetPriority(Priority::None)),
            ("L", WidgetAction::DetailSetPriority(Priority::Low)),
            ("M", WidgetAction::DetailSetPriority(Priority::Medium)),
            ("H", WidgetAction::DetailSetPriority(Priority::High)),
            ("!", WidgetAction::DetailSetPriority(Priority::Urgent)),
        ],
        prio_idx,
    );
    y += 36.0;

    let proj_name = app
        .detail_project_id
        .as_deref()
        .and_then(|pid| {
            active_projects(&app.state.snapshot)
                .into_iter()
                .find(|pr| pr.id == pid)
                .map(|pr| pr.name)
        })
        .unwrap_or_else(|| strings.inbox.to_string());
    let mut pr_row = Rect::new(x, y, w, 30.0);
    pill_button(
        ui,
        widget_id("w-det-proj"),
        pr_row.cut_right(168.0),
        Some(icons::FOLDER),
        &proj_name,
        ButtonTone::Secondary,
        WidgetAction::DetailCycleProject,
    );
    ui.out.draw.text(
        pr_row,
        strings.detail_project_label,
        TextStyle::new(12.0, FontWeight::Medium, p.muted),
    );
    y += 36.0;

    let rem_lbl = match app.detail_reminder {
        ReminderPreset::None => strings.reminder_none,
        ReminderPreset::AtTime => strings.reminder_at_time,
        ReminderPreset::Before5m => strings.reminder_5m,
        ReminderPreset::Before15m => strings.reminder_15m,
        ReminderPreset::Before30m => strings.reminder_30m,
        ReminderPreset::Before1h => strings.reminder_1h,
        ReminderPreset::Morning9am => strings.reminder_morning_9am,
    };
    let next_rem = ReminderPreset::from_index((app.detail_reminder.to_index() + 1) % 7);
    let mut rem_row = Rect::new(x, y, w, 30.0);
    pill_button(
        ui,
        widget_id("w-det-rem"),
        rem_row.cut_right(168.0),
        Some(icons::BELL),
        rem_lbl,
        ButtonTone::Secondary,
        WidgetAction::DetailSetReminder(next_rem),
    );
    ui.out.draw.text(
        rem_row,
        strings.detail_reminder_label,
        TextStyle::new(12.0, FontWeight::Medium, p.muted),
    );
    y += 36.0;
    render_detail_repeat_section(ui, app, strings, x, y, w)
}

fn render_detail_repeat_section(
    ui: &mut Ui<'_, WidgetAction>,
    app: &WidgetApp,
    strings: &notoplus_domain::i18n::WidgetStrings,
    x: f32,
    mut y: f32,
    w: f32,
) -> f32 {
    let p = ui.palette;
    let mut rep_hdr = Rect::new(x, y, w, 20.0);
    if app.detail_repeat_unit.is_some() {
        pill_button(
            ui,
            widget_id("w-det-lunar"),
            rep_hdr.cut_right(86.0),
            Some(if app.detail_is_lunar {
                icons::MOON
            } else {
                icons::SUN
            }),
            if app.detail_is_lunar {
                strings.calendar_lunar
            } else {
                strings.calendar_solar
            },
            ButtonTone::Ghost,
            WidgetAction::DetailToggleLunar,
        );
    }
    ui.out.draw.text(
        rep_hdr,
        strings.detail_repeat_label,
        TextStyle::new(11.0, FontWeight::SemiBold, p.muted),
    );
    y += 22.0;
    let rep_idx = match app.detail_repeat_unit {
        None => 0,
        Some(RepeatUnit::Day) => 1,
        Some(RepeatUnit::Week) => 2,
        Some(RepeatUnit::Month) => 3,
        Some(RepeatUnit::Year) => 4,
    };
    segmented_control(
        ui,
        widget_id("w-det-rep"),
        Rect::new(x, y, w, 28.0),
        &[
            (strings.repeat_none, WidgetAction::DetailSetRepeatUnit(None)),
            (
                strings.repeat_day,
                WidgetAction::DetailSetRepeatUnit(Some(RepeatUnit::Day)),
            ),
            (
                strings.repeat_week,
                WidgetAction::DetailSetRepeatUnit(Some(RepeatUnit::Week)),
            ),
            (
                strings.repeat_month,
                WidgetAction::DetailSetRepeatUnit(Some(RepeatUnit::Month)),
            ),
            (
                strings.repeat_year,
                WidgetAction::DetailSetRepeatUnit(Some(RepeatUnit::Year)),
            ),
        ],
        rep_idx,
    );
    y + 38.0
}

fn render_detail_subtasks_section(
    ui: &mut Ui<'_, WidgetAction>,
    app: &WidgetApp,
    subtasks: &[&notoplus_domain::models::TaskRecord],
    strings: &notoplus_domain::i18n::WidgetStrings,
    x: f32,
    mut y: f32,
    w: f32,
) {
    let p = ui.palette;
    ui.out.draw.text(
        Rect::new(x, y, w, 18.0),
        format!("{} ({})", strings.detail_subtasks_label, subtasks.len()),
        TextStyle::new(11.0, FontWeight::SemiBold, p.muted).tabular(),
    );
    y += 22.0;
    for (idx, sub) in subtasks.iter().enumerate() {
        let mut sr = Rect::new(x, y, w, 28.0);
        let chk = sr.cut_left(24.0).center(22.0, 22.0);
        checkbox_square(
            ui,
            widget_id(("w-det-sub-chk", idx, &sub.id)),
            chk,
            sub.completed,
            priority_color(sub.priority.unwrap_or(Priority::None), &p),
            WidgetAction::DetailToggleSubtask(sub.id.clone()),
        );
        icon_button(
            ui,
            widget_id(("w-det-sub-del", idx, &sub.id)),
            sr.cut_right(24.0),
            icons::CLOSE,
            10.5,
            false,
            "",
            WidgetAction::DetailDeleteSubtask(sub.id.clone()),
        );
        let _ = sr.cut_left(4.0);
        ui.out.draw.text(
            sr,
            &sub.title,
            TextStyle::new(
                12.5,
                FontWeight::Regular,
                if sub.completed { p.dim } else { p.text },
            ),
        );
        y += 30.0;
    }

    let mut add_sub_r = Rect::new(x, y, w, 30.0);
    icon_button(
        ui,
        widget_id("w-det-sub-add"),
        add_sub_r.cut_right(28.0),
        icons::ADD,
        12.5,
        false,
        strings.add_btn,
        WidgetAction::DetailAddSubtask,
    );
    let _ = add_sub_r.cut_right(4.0);
    text_input_styled(
        ui,
        widget_id(("input", WidgetInput::DetailSubtask)),
        add_sub_r,
        app.buf(WidgetInput::DetailSubtask),
        strings.detail_subtask_placeholder,
        12.5,
        FontWeight::Regular,
        false,
        WidgetAction::FocusInput(WidgetInput::DetailSubtask),
    );
}

fn render_detail_footer(
    ui: &mut Ui<'_, WidgetAction>,
    app: &WidgetApp,
    mut foot: Rect,
    task_id: &str,
) {
    let strings = strings_for(app.state.config.locale);
    let is_recurring = app
        .state
        .snapshot
        .tasks
        .iter()
        .find(|t| t.id == task_id)
        .is_some_and(|t| t.repeat_config.is_some() || t.series_id.is_some());

    if app.state.show_delete_confirm {
        pill_button(
            ui,
            widget_id("w-det-del-cancel"),
            foot.cut_right(68.0),
            None,
            strings.cancel,
            ButtonTone::Ghost,
            WidgetAction::DetailCancelDelete,
        );
        let _ = foot.cut_right(4.0);
        if is_recurring {
            pill_button(
                ui,
                widget_id("w-det-del-series"),
                foot.cut_right(94.0),
                None,
                strings.confirm_delete_series,
                ButtonTone::Danger,
                WidgetAction::DetailConfirmDelete(true),
            );
            let _ = foot.cut_right(4.0);
        }
        pill_button(
            ui,
            widget_id("w-det-del-one"),
            foot.cut_right(92.0),
            None,
            strings.confirm_delete_single,
            ButtonTone::Danger,
            WidgetAction::DetailConfirmDelete(false),
        );
        return;
    }

    let is_vi = app.state.config.locale == LocaleMode::Vi;
    let del_lbl = if is_vi { "Xoá" } else { "Delete" };
    let save_lbl = if is_vi { "Lưu" } else { "Save" };
    let del_w = (ui.measure(del_lbl, 13.0, FontWeight::SemiBold, false) + 42.0).max(74.0);
    let save_w = (ui.measure(save_lbl, 13.0, FontWeight::SemiBold, false) + 44.0).max(78.0);
    let cancel_w = (ui.measure(strings.cancel, 13.0, FontWeight::SemiBold, false) + 26.0).max(62.0);

    pill_button(
        ui,
        widget_id("w-det-del"),
        foot.cut_left(del_w),
        Some(icons::DELETE),
        del_lbl,
        ButtonTone::Danger,
        WidgetAction::DetailRequestDelete,
    );
    pill_button(
        ui,
        widget_id("w-det-save"),
        foot.cut_right(save_w),
        Some(icons::CHECK),
        save_lbl,
        ButtonTone::Primary,
        WidgetAction::DetailSave,
    );
    let _ = foot.cut_right(6.0);
    pill_button(
        ui,
        widget_id("w-det-cancel"),
        foot.cut_right(cancel_w),
        None,
        strings.cancel,
        ButtonTone::Secondary,
        WidgetAction::DismissOverlay,
    );
}
