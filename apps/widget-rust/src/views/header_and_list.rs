use crate::actions::{ActiveOverlay, WidgetAction};
use crate::delegate::WidgetApp;
use crate::views::{parse_hex_color, priority_color};
use chrono::{Datelike, Local, NaiveDate};
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, badge_chip, checkbox_circle, checkbox_square, icon_button, pill_button,
};
use notoplus_domain::filters::{
    ProjectedTaskRow, active_projects, build_week_strip, filter_tasks_for_view,
};
use notoplus_domain::habits_ops::list_habits_for_date;
use notoplus_domain::i18n::strings_for;
use notoplus_domain::models::{HabitGoalType, LocaleMode, WidgetViewMode};

fn mode_header_title(app: &WidgetApp) -> (String, Option<Color>) {
    let strings = strings_for(app.state.config.locale);
    match app.state.config.view_mode {
        WidgetViewMode::Timeline => (strings.mode_timeline.to_string(), None),
        WidgetViewMode::Inbox => (strings.mode_inbox.to_string(), None),
        WidgetViewMode::Overdue => (strings.mode_overdue.to_string(), None),
        WidgetViewMode::Habits => (strings.mode_habits.to_string(), None),
        WidgetViewMode::Project => {
            let pid = app.state.config.selected_project_id.as_deref();
            if let Some(proj) = pid.and_then(|id| {
                active_projects(&app.state.snapshot)
                    .into_iter()
                    .find(|p| p.id == id)
            }) {
                let col = parse_hex_color(proj.color.as_deref(), Color::rgb_u8(71, 114, 250));
                (proj.name, Some(col))
            } else {
                (strings.projects_heading.to_string(), None)
            }
        }
    }
}

fn format_month_short(date: NaiveDate, locale: LocaleMode) -> String {
    match locale {
        LocaleMode::Vi => format!("Thg {}, {}", date.month(), date.year()),
        LocaleMode::En => date.format("%b %Y").to_string(),
    }
}

pub(crate) fn render_header(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, mut r: Rect) {
    let p = ui.palette;
    let strings = strings_for(app.state.config.locale);
    let today = Local::now().date_naive();

    // Right controls: Settings gear, Quick Add / Today pill if off today.
    let set_r = r.cut_right(32.0).center(30.0, 30.0);
    icon_button(
        ui,
        widget_id("w-hdr-settings"),
        set_r,
        icons::SETTINGS,
        15.0,
        app.overlay == ActiveOverlay::Settings,
        strings.settings_title,
        WidgetAction::ToggleSettings,
    );
    let _ = r.cut_right(4.0);

    let pin_r = r.cut_right(30.0).center(28.0, 28.0);
    icon_button(
        ui,
        widget_id("w-hdr-pin"),
        pin_r,
        icons::PIN,
        13.5,
        app.state.config.always_on_top,
        strings.pin_desktop_label,
        WidgetAction::TogglePinDesktop,
    );
    let _ = r.cut_right(4.0);

    let show_today_jump = matches!(
        app.state.config.view_mode,
        WidgetViewMode::Timeline | WidgetViewMode::Habits
    ) && app.state.selected_date != today;
    if show_today_jump {
        let lbl = strings.today;
        let tw = (ui.measure(lbl, 11.5, FontWeight::SemiBold, false) + 18.0).clamp(54.0, 82.0);
        let jump_r = r.cut_right(tw).center(tw, 26.0);
        pill_button(
            ui,
            widget_id("w-hdr-today"),
            jump_r,
            None,
            lbl,
            ButtonTone::Secondary,
            WidgetAction::JumpToday,
        );
        let _ = r.cut_right(6.0);
    }

    // Left: Mode selector pill (`Timeline ▾` / `Project ▾`).
    let (title, proj_dot) = mode_header_title(app);
    let text_w = ui.measure(&title, 15.0, FontWeight::SemiBold, false);
    let dot_w = if proj_dot.is_some() { 14.0 } else { 0.0 };
    let mode_w = (dot_w + text_w + 32.0).min(r.w).max(84.0);
    let mode_r = r.cut_left(mode_w).center(mode_w, 32.0);
    let mode_id = widget_id("w-hdr-mode");
    let mode_open = app.overlay == ActiveOverlay::ModeMenu;
    if mode_open {
        ui.out.draw.fill_rect(mode_r, 9.0, p.accent_soft);
    } else if ui.is_hovered(mode_id) {
        ui.out.draw.fill_rect(mode_r, 9.0, p.glow);
    }
    let mut inner = mode_r.inset(8.0, 0.0);
    if let Some(col) = proj_dot {
        let d = inner.cut_left(12.0);
        ui.out.draw.circle(
            Point::new(d.cx(), d.cy()),
            4.5,
            Some(p.badge_tint(col)),
            None,
        );
        let _ = inner.cut_left(4.0);
    }
    let chev = inner.cut_right(16.0);
    ui.out.draw.icon(
        chev,
        if mode_open {
            icons::CHEVRON_UP
        } else {
            icons::CHEVRON_DOWN
        },
        10.5,
        p.muted,
    );
    ui.out.draw.text(
        inner,
        &title,
        TextStyle::new(
            15.0,
            FontWeight::SemiBold,
            if mode_open { p.accent } else { p.text },
        ),
    );
    ui.click_spot(
        mode_id,
        mode_r,
        WidgetAction::ToggleModeMenu,
        CursorKind::Hand,
        None,
    );

    // Remaining empty space in header acts as drag caption only when unlocked.
    if !app.state.config.always_on_top && r.w > 10.0 {
        ui.add_caption(r);
    }
}

pub(crate) fn render_week_strip(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, mut r: Rect) {
    let p = ui.palette;
    let strings = strings_for(app.state.config.locale);
    let today = Local::now().date_naive();

    // Top mini-row: Month/Year + prev/next week arrows.
    let mut top = r.cut_top(22.0);
    let next_r = top.cut_right(22.0);
    let prev_r = top.cut_right(22.0);
    icon_button(
        ui,
        widget_id("w-week-next"),
        next_r,
        icons::CHEVRON_RIGHT,
        10.5,
        false,
        "",
        WidgetAction::ShiftWeek(7),
    );
    icon_button(
        ui,
        widget_id("w-week-prev"),
        prev_r,
        icons::CHEVRON_LEFT,
        10.5,
        false,
        "",
        WidgetAction::ShiftWeek(-7),
    );
    let month_lbl = format_month_short(app.state.selected_date, app.state.config.locale);
    ui.out.draw.text(
        top.inset(4.0, 0.0),
        &month_lbl,
        TextStyle::new(11.5, FontWeight::Medium, p.muted).tabular(),
    );

    let _ = r.cut_top(2.0);
    let cells = build_week_strip(&app.state.snapshot, app.state.selected_date, today, strings);
    let gap = 3.0;
    let col_w = ((r.w - gap * 6.0) / 7.0).max(24.0);
    for (idx, cell) in cells.iter().enumerate() {
        let x = r.x + f32::from(u16::try_from(idx).unwrap_or(0)) * (col_w + gap);
        let cell_r = Rect::new(x, r.y, col_w, r.h);
        let cid = widget_id(("w-day", idx));
        let hovered = ui.is_hovered(cid);
        if cell.is_selected {
            ui.out.draw.fill_rect(cell_r, 9.0, p.accent);
        } else if cell.is_today {
            ui.out
                .draw
                .fill_rect(cell_r, 9.0, if hovered { p.glow } else { p.accent_soft });
            ui.out.draw.stroke_rect(cell_r, 9.0, 1.2, p.accent);
        } else if hovered {
            ui.out.draw.fill_rect(cell_r, 9.0, p.glow);
        }

        let wd_col = if cell.is_selected {
            p.on_accent.alpha(0.82)
        } else {
            p.dim
        };
        let solar_col = if cell.is_selected {
            p.on_accent
        } else if cell.is_today {
            p.accent
        } else {
            p.text
        };
        let lunar_highlight = cell.lunar_label.contains('/');
        let lunar_col = if cell.is_selected {
            p.on_accent.alpha(0.86)
        } else if lunar_highlight {
            p.accent
        } else {
            p.dim
        };

        ui.out.draw.text(
            Rect::new(cell_r.x, cell_r.y + 1.0, cell_r.w, 12.0),
            cell.weekday_label,
            TextStyle::new(9.5, FontWeight::Medium, wd_col).align(TextAlign::Center),
        );
        ui.out.draw.text(
            Rect::new(cell_r.x, cell_r.y + 13.0, cell_r.w, 16.0),
            cell.solar_day.to_string(),
            TextStyle::new(12.5, FontWeight::SemiBold, solar_col)
                .align(TextAlign::Center)
                .tabular(),
        );
        if app.state.config.show_lunar {
            ui.out.draw.text(
                Rect::new(cell_r.x, cell_r.y + 28.0, cell_r.w, 12.0),
                &cell.lunar_label,
                TextStyle::new(9.5, FontWeight::Medium, lunar_col)
                    .align(TextAlign::Center)
                    .tabular(),
            );
        }
        if cell.has_tasks {
            let dot_col = if cell.is_selected {
                p.on_accent
            } else {
                p.accent
            };
            ui.out.draw.circle(
                Point::new(cell_r.right() - 5.5, cell_r.y + 5.5),
                2.2,
                Some(dot_col),
                None,
            );
        }
        ui.click_spot(
            cid,
            cell_r,
            WidgetAction::SelectDate(cell.date),
            CursorKind::Hand,
            None,
        );
    }
}

pub(crate) fn render_tasks_list(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, area: Rect) {
    let p = ui.palette;
    let strings = strings_for(app.state.config.locale);
    let today = Local::now().date_naive();
    let now_ms = Local::now().timestamp_millis();

    let view = filter_tasks_for_view(
        &app.state.snapshot,
        app.state.config.view_mode,
        app.state.selected_date,
        app.state.config.selected_project_id.as_deref(),
        app.state.config.hide_completed,
        today,
        now_ms,
        strings,
    );

    if view.active.is_empty() && view.completed.is_empty() {
        let mid = area.center(area.w.min(240.0), 86.0);
        ui.out.draw.icon(
            Rect::new(mid.x, mid.y, mid.w, 28.0),
            icons::CHECK_CIRCLE,
            24.0,
            p.accent.alpha(0.65),
        );
        ui.out.draw.text(
            Rect::new(mid.x, mid.y + 34.0, mid.w, 22.0),
            strings.no_tasks_title,
            TextStyle::new(14.0, FontWeight::SemiBold, p.text).align(TextAlign::Center),
        );
        ui.out.draw.text(
            Rect::new(mid.x, mid.y + 56.0, mid.w, 20.0),
            strings.no_tasks_subtitle,
            TextStyle::new(12.0, FontWeight::Regular, p.muted).align(TextAlign::Center),
        );
        return;
    }

    let row_h = 52.0;
    let comp_hdr_h = if view.completed.is_empty() { 0.0 } else { 30.0 };
    let comp_rows_h = if app.state.is_completed_expanded {
        f32::from(u16::try_from(view.completed.len()).unwrap_or(0)) * row_h
    } else {
        0.0
    };
    let active_h = f32::from(u16::try_from(view.active.len()).unwrap_or(0)) * row_h;
    let total_h = active_h + comp_hdr_h + comp_rows_h + 62.0; // bottom clearance for FAB

    let scroll_y = ui.register_scroll(widget_id("w-tasks-scroll"), area, total_h);
    ui.push_clip(area, 0.0);
    let mut y = area.y - scroll_y;

    let vault_dir =
        notoplus_storage::attachments_dir_for_tasks_path(&app.state.workspace.tasks_path)
            .parent()
            .map_or_default(std::path::Path::to_path_buf);

    let card_style = app.state.config.card_style;
    for (idx, row) in view.active.iter().enumerate() {
        let row_r = Rect::new(area.x, y, area.w, row_h);
        if row_r.bottom() >= area.y - row_h && row_r.y <= area.bottom() + row_h {
            render_task_row(ui, row, row_r, idx, &vault_dir, card_style);
        }
        y += row_h;
    }

    if !view.completed.is_empty() {
        let hdr_r = Rect::new(area.x, y, area.w, 30.0);
        let hid = widget_id("w-comp-hdr");
        if ui.is_hovered(hid) {
            ui.out.draw.fill_rect(hdr_r, 8.0, p.glow);
        }
        let mut hi = hdr_r.inset(6.0, 0.0);
        ui.out.draw.icon(
            hi.cut_left(16.0),
            if app.state.is_completed_expanded {
                icons::CHEVRON_DOWN
            } else {
                icons::CHEVRON_RIGHT
            },
            10.5,
            p.dim,
        );
        let _ = hi.cut_left(4.0);
        ui.out.draw.text(
            hi,
            format!("{} ({})", strings.completed_section, view.completed.len()),
            TextStyle::new(12.0, FontWeight::SemiBold, p.muted).tabular(),
        );
        ui.click_spot(
            hid,
            hdr_r,
            WidgetAction::ToggleCompletedSection,
            CursorKind::Hand,
            None,
        );
        y += 30.0;

        if app.state.is_completed_expanded {
            for (idx, row) in view.completed.iter().enumerate() {
                let row_r = Rect::new(area.x, y, area.w, row_h);
                if row_r.bottom() >= area.y - row_h && row_r.y <= area.bottom() + row_h {
                    render_task_row(ui, row, row_r, 10_000 + idx, &vault_dir, card_style);
                }
                y += row_h;
            }
        }
    }

    ui.pop_clip();
}

fn render_task_row(
    ui: &mut Ui<'_, WidgetAction>,
    row: &ProjectedTaskRow,
    r: Rect,
    idx: usize,
    vault_dir: &std::path::Path,
    card_style: notoplus_domain::models::WidgetCardStyle,
) {
    let p = ui.palette;
    let card = r.inset(0.0, 2.0);
    let rid = widget_id(("w-task-row", idx, &row.id));
    crate::views::layouts::draw_row_card_style(ui, card, row, card_style, ui.is_hovered(rid));

    let mut inner = card.inset(6.0, 0.0);
    let chk_r = inner.cut_left(28.0).center(26.0, 26.0);
    let ring_col = if row.is_overdue() && !row.completed {
        p.danger
    } else {
        priority_color(row.priority, &p)
    };
    let toggle_id = row.source_task_id.clone();
    checkbox_square(
        ui,
        widget_id(("w-task-chk", idx, &row.id)),
        chk_r,
        row.completed,
        ring_col,
        WidgetAction::ToggleTask(toggle_id),
    );
    let _ = inner.cut_left(6.0);

    if !row.attachments.is_empty() && inner.w > 96.0 {
        let used_w = notoplus_d2d::attachment_badge::draw_task_row_attachments_trail(
            &mut ui.out.draw,
            inner.right(),
            inner.cy(),
            &row.attachments,
            vault_dir,
            &p,
        );
        if used_w > 0.0 {
            let _ = inner.cut_right(used_w + 8.0);
        }
    }

    // Build compact metadata items.
    let mut meta: Vec<String> = Vec::new();
    if !row.time_label.is_empty() {
        meta.push(row.time_label.clone());
    } else if !row.date_label.is_empty() {
        meta.push(row.date_label.clone());
    }
    if !row.project_name.is_empty() {
        meta.push(row.project_name.clone());
    }
    if !row.subtask_summary.is_empty() {
        meta.push(row.subtask_summary.clone());
    }
    if row.has_repeat {
        meta.push("↻".to_string());
    }

    let title_col = if row.completed { p.dim } else { p.text };
    if meta.is_empty() {
        ui.out.draw.text(
            inner,
            &row.title,
            TextStyle::new(13.5, FontWeight::Medium, title_col),
        );
    } else {
        ui.out.draw.text(
            Rect::new(inner.x, inner.y + 5.0, inner.w, 20.0),
            &row.title,
            TextStyle::new(13.5, FontWeight::Medium, title_col),
        );
        let mut mr = Rect::new(inner.x, inner.y + 26.0, inner.w, 16.0);
        if !row.project_color.is_empty() {
            let col = parse_hex_color(Some(&row.project_color), p.accent);
            let dot = mr.cut_left(10.0);
            ui.out.draw.circle(
                Point::new(dot.x + 3.5, dot.cy()),
                3.0,
                Some(p.badge_tint(col)),
                None,
            );
            let _ = mr.cut_left(2.0);
        }
        let meta_col = if row.is_overdue() && !row.completed {
            p.danger
        } else {
            p.muted
        };
        ui.out.draw.text(
            mr,
            meta.join(" · "),
            TextStyle::new(11.5, FontWeight::Regular, meta_col).tabular(),
        );
    }

    // Subtle hairline divider at bottom of row.
    ui.out.draw.line(
        Point::new(r.x + 36.0, r.bottom() - 0.5),
        Point::new(r.right() - 6.0, r.bottom() - 0.5),
        0.5,
        p.hairline,
    );

    // Click anywhere on row right of checkbox opens Task Detail popover.
    let detail_hit = Rect::new(inner.x, card.y, (card.right() - inner.x).max(20.0), card.h);
    ui.click_spot(
        rid,
        detail_hit,
        WidgetAction::OpenDetail(row.source_task_id.clone()),
        CursorKind::Hand,
        None,
    );
}

pub(crate) fn render_habits_list(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, area: Rect) {
    let p = ui.palette;
    let is_vi = app.state.config.locale == LocaleMode::Vi;
    let rows = list_habits_for_date(&app.state.snapshot, app.state.selected_date, false);
    if rows.is_empty() {
        let mid = area.center(area.w.min(240.0), 70.0);
        ui.out.draw.icon(
            Rect::new(mid.x, mid.y, mid.w, 26.0),
            icons::FLAME,
            22.0,
            p.accent.alpha(0.65),
        );
        ui.out.draw.text(
            Rect::new(mid.x, mid.y + 32.0, mid.w, 22.0),
            if is_vi {
                "Chưa có thói quen hôm nay"
            } else {
                "No habits today"
            },
            TextStyle::new(13.5, FontWeight::SemiBold, p.text).align(TextAlign::Center),
        );
        return;
    }

    let row_h = 56.0;
    let total_h = f32::from(u16::try_from(rows.len()).unwrap_or(0)) * row_h + 24.0;
    let scroll_y = ui.register_scroll(widget_id("w-habits-scroll"), area, total_h);
    ui.push_clip(area, 0.0);
    let mut y = area.y - scroll_y;

    for (idx, item) in rows.iter().enumerate() {
        let r = Rect::new(area.x, y, area.w, row_h).inset(0.0, 2.0);
        let hid = widget_id(("w-habit-row", idx, &item.habit.id));
        if ui.is_hovered(hid) {
            ui.out.draw.fill_rect(r, 10.0, p.glow);
        }
        let tint = p.badge_tint(parse_hex_color(Some(&item.habit.color), p.accent));
        let mut inner = r.inset(8.0, 0.0);

        let chk_r = inner.cut_left(28.0).center(26.0, 26.0);
        checkbox_circle(
            ui,
            widget_id(("w-habit-chk", idx, &item.habit.id)),
            chk_r,
            item.is_done,
            tint,
            WidgetAction::ToggleHabit(item.habit.id.clone()),
        );
        let _ = inner.cut_left(8.0);

        let is_counter = item.habit.goal_type == HabitGoalType::Count;
        if is_counter && !item.is_done {
            let step = i32::try_from(item.habit.step_value.max(1)).unwrap_or(1);
            let plus_r = inner.cut_right(30.0).center(28.0, 28.0);
            icon_button(
                ui,
                widget_id(("w-habit-inc", idx, &item.habit.id)),
                plus_r,
                icons::ADD,
                13.0,
                false,
                "",
                WidgetAction::IncrementHabit(item.habit.id.clone(), step),
            );
            let _ = inner.cut_right(4.0);
        }

        if item.stats.current_streak > 0 {
            let lbl = format!("{}d", item.stats.current_streak);
            let bw = ui.measure(&lbl, 11.0, FontWeight::SemiBold, true) + 14.0;
            let br = inner.cut_right(bw).center(bw, 22.0);
            badge_chip(ui, br, &lbl, tint);
            let _ = inner.cut_right(6.0);
        }

        let skip_r = inner.cut_right(26.0).center(24.0, 24.0);
        icon_button(
            ui,
            widget_id(("w-habit-skip", idx, &item.habit.id)),
            skip_r,
            icons::MINUS,
            11.0,
            item.is_skipped,
            if is_vi { "Bỏ qua" } else { "Skip" },
            WidgetAction::SkipHabit(item.habit.id.clone()),
        );

        let sub = if is_counter {
            let unit = if item.habit.unit.is_empty() {
                String::new()
            } else {
                format!(" {}", item.habit.unit)
            };
            format!("{}/{}{unit}", item.value, item.target)
        } else if item.is_skipped {
            if is_vi { "Đã bỏ qua" } else { "Skipped" }.to_string()
        } else {
            String::new()
        };

        let name_col = if item.is_done { p.dim } else { p.text };
        if sub.is_empty() {
            ui.out.draw.text(
                inner,
                &item.habit.name,
                TextStyle::new(13.5, FontWeight::Medium, name_col),
            );
        } else {
            ui.out.draw.text(
                Rect::new(inner.x, inner.y + 6.0, inner.w, 20.0),
                &item.habit.name,
                TextStyle::new(13.5, FontWeight::Medium, name_col),
            );
            ui.out.draw.text(
                Rect::new(inner.x, inner.y + 27.0, inner.w, 16.0),
                sub,
                TextStyle::new(11.5, FontWeight::Regular, p.muted).tabular(),
            );
        }
        y += row_h;
    }

    ui.pop_clip();
}
