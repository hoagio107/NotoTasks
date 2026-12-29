//! Floating Direct2D Quick Add card + circular (+) FAB + all 8 frosted glass sub-popovers
//! (Schedule solar/lunar calendar, Time clock grid, Duration, Priority, Reminders, Tags, Repeat, Project).

use crate::actions::{WidgetAction, WidgetInput};
use crate::delegate::WidgetApp;
use crate::quick_add::{QaDurationUnit, QaPreviewChip, QaSubPopover, QaTokenHint};
use crate::views::{parse_hex_color, priority_color, render_scrim};
use chrono::{Datelike, Days, Local, NaiveDate};
use notoplus_d2d::attachment_badge::draw_attachment_thumb_or_badge;
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, badge_chip, checkbox_square, draw_popover_surface, icon_button, pill_button,
    segmented_control, switch_control, text_input_box, text_input_styled,
};
use notoplus_domain::filters::active_projects;
use notoplus_domain::i18n::strings_for;
use notoplus_domain::models::{LocaleMode, Priority};

const PROJ_COLORS: [&str; 6] = [
    "#4772FA", "#10B981", "#F59E0B", "#EC4899", "#8B5CF6", "#EF4444",
];

pub(crate) fn render_fab(ui: &mut Ui<'_, WidgetAction>, vp: Rect, is_open: bool) {
    let p = ui.palette;
    let fab = Rect::new(vp.right() - 56.0, vp.bottom() - 56.0, 44.0, 44.0);
    let fid = widget_id("w-qa-fab");
    let hovered = ui.is_hovered(fid);
    let bg = if hovered {
        p.accent.mix(Color::WHITE, 0.12)
    } else {
        p.accent
    };
    ui.out.draw.shadow(
        fab,
        22.0,
        8.0,
        4.0,
        Color::BLACK.alpha(if p.is_dark { 0.45 } else { 0.22 }),
    );
    ui.out
        .draw
        .circle(Point::new(fab.cx(), fab.cy()), 22.0, Some(bg), None);
    ui.out.draw.icon(
        fab,
        if is_open { icons::CLOSE } else { icons::ADD },
        17.0,
        p.on_accent,
    );
    ui.click_spot(fid, fab, WidgetAction::QaToggleOpen, CursorKind::Hand, None);
}

pub(crate) fn render_quick_add_overlay(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, vp: Rect) {
    render_scrim(ui, vp, WidgetAction::QaClose);
    render_fab(ui, vp, true);

    let qa = &app.quick_add;
    let hints = qa.build_token_hints(&app.state.snapshot);
    let chips = qa.build_nlp_chips(&app.state.snapshot, app.state.config.locale);

    let has_sub_list = !qa.subtasks.is_empty();
    let show_sub_input =
        qa.show_subtasks_area || !app.buf(WidgetInput::QaSubtask).text().trim().is_empty();
    let sub_h = if has_sub_list || show_sub_input {
        let list_h = f32::from(u16::try_from(qa.subtasks.len().min(4)).unwrap_or(0)) * 24.0;
        let input_h = if show_sub_input {
            if has_sub_list { 30.0 } else { 28.0 }
        } else {
            0.0
        };
        10.0 + list_h + input_h
    } else {
        0.0
    };
    let att_h = if qa.attachments.is_empty() { 0.0 } else { 30.0 };
    let card_h = (182.0
        + if hints.is_empty() { 0.0 } else { 28.0 }
        + if chips.is_empty() { 0.0 } else { 26.0 }
        + sub_h
        + att_h)
        .min(vp.h - 76.0);
    let card_w = (vp.w - 20.0).max(260.0);
    let card_r =
        Rect::new(vp.x + 10.0, vp.bottom() - 62.0 - card_h, card_w, card_h).clamp_to(vp, 8.0);
    draw_popover_surface(ui, card_r);

    let p = ui.palette;
    let strings = strings_for(app.state.config.locale);
    let is_vi = app.state.config.locale == LocaleMode::Vi;
    let mut r = card_r.inset(12.0, 10.0);

    // 1. Borderless Title Input
    text_input_styled(
        ui,
        widget_id(("input", WidgetInput::QaTitle)),
        r.cut_top(30.0),
        app.buf(WidgetInput::QaTitle),
        strings.quick_add_placeholder,
        14.5,
        FontWeight::SemiBold,
        false,
        WidgetAction::FocusInput(WidgetInput::QaTitle),
    );
    let _ = r.cut_top(4.0);

    render_qa_hints_and_chips(ui, &hints, &chips, &mut r);

    // 2. Borderless Description Input
    text_input_styled(
        ui,
        widget_id(("input", WidgetInput::QaDesc)),
        r.cut_top(26.0),
        app.buf(WidgetInput::QaDesc),
        strings.detail_desc_placeholder,
        12.5,
        FontWeight::Regular,
        false,
        WidgetAction::FocusInput(WidgetInput::QaDesc),
    );
    let _ = r.cut_top(6.0);

    // 3. Collapsible Borderless Subtasks Draft Area (identical to Desktop & Smooth!)
    if has_sub_list || show_sub_input {
        render_qa_subtasks_draft(ui, app, strings, has_sub_list, show_sub_input, &mut r);
    }

    // 3b. Draft Attachments Strip (thumbnails / file badges + remove)
    if !qa.attachments.is_empty() {
        render_qa_attachments_strip(ui, app, r.cut_top(26.0));
        let _ = r.cut_top(4.0);
    }

    // 4. Compact Property Icon Toolbar (Schedule, Time, Duration, Priority, Reminder, Tags, Repeat, Subtasks, Attach, NLP)
    render_qa_toolbar(ui, app, r.cut_top(30.0));
    let _ = r.cut_top(8.0);
    ui.out.draw.line(
        Point::new(r.x, r.y),
        Point::new(r.right(), r.y),
        1.0,
        p.hairline,
    );
    let _ = r.cut_top(8.0);

    // 5. Footer: Project picker pill + Clear + Cancel + Add
    render_qa_footer(ui, app, strings, is_vi, r.cut_top(32.0));

    // 6. Active Sub-Popover floating directly above the Quick Add card!
    if qa.active_sub != QaSubPopover::None {
        render_qa_sub_popover(ui, app, vp, card_r);
    }
}

fn render_qa_hints_and_chips(
    ui: &mut Ui<'_, WidgetAction>,
    hints: &[QaTokenHint],
    chips: &[QaPreviewChip],
    r: &mut Rect,
) {
    let p = ui.palette;
    if !hints.is_empty() {
        let row = r.cut_top(24.0);
        let mut x = row.x;
        for (i, h) in hints.iter().enumerate() {
            let bw = ui.measure(&h.display, 11.5, FontWeight::Medium, false) + 14.0;
            if x + bw > row.right() {
                break;
            }
            let pr = Rect::new(x, row.y, bw, 22.0);
            ui.out.draw.fill_rect(pr, 11.0, p.accent_soft);
            ui.out.draw.text(
                pr,
                &h.display,
                TextStyle::new(11.5, FontWeight::Medium, p.accent).align(TextAlign::Center),
            );
            ui.click_spot(
                widget_id(("w-qa-hint", i)),
                pr,
                WidgetAction::QaApplyTokenHint {
                    kind: h.kind,
                    value: h.value.clone(),
                    id: h.id.clone(),
                },
                CursorKind::Hand,
                None,
            );
            x += bw + 4.0;
        }
        let _ = r.cut_top(4.0);
    }

    if !chips.is_empty() {
        let row = r.cut_top(22.0);
        let mut x = row.x;
        for chip in chips {
            let bw = ui.measure(&chip.label, 11.0, FontWeight::Medium, false) + 14.0;
            if x + bw > row.right() {
                break;
            }
            let tint = match chip.tone {
                2 => p.danger,
                1 => p.warning,
                3 => p.muted,
                _ => p.accent,
            };
            badge_chip(ui, Rect::new(x, row.y, bw, 20.0), &chip.label, tint);
            x += bw + 4.0;
        }
        let _ = r.cut_top(4.0);
    }
}

fn render_qa_subtasks_draft(
    ui: &mut Ui<'_, WidgetAction>,
    app: &WidgetApp,
    strings: &notoplus_domain::i18n::WidgetStrings,
    has_sub_list: bool,
    show_sub_input: bool,
    r: &mut Rect,
) {
    let p = ui.palette;
    ui.out.draw.line(
        Point::new(r.x, r.y),
        Point::new(r.right(), r.y),
        1.0,
        p.hairline,
    );
    let _ = r.cut_top(4.0);
    for (idx, sub) in app.quick_add.subtasks.iter().take(4).enumerate() {
        let mut sr = r.cut_top(24.0);
        checkbox_square(
            ui,
            widget_id(("w-qa-sub-chk", idx, &sub.id)),
            sr.cut_left(22.0).center(18.0, 18.0),
            sub.completed,
            p.muted,
            WidgetAction::QaToggleSubtask(sub.id.clone()),
        );
        icon_button(
            ui,
            widget_id(("w-qa-sub-rm", idx, &sub.id)),
            sr.cut_right(22.0),
            icons::CLOSE,
            10.0,
            false,
            "",
            WidgetAction::QaRemoveSubtask(sub.id.clone()),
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
    }
    if show_sub_input {
        if has_sub_list {
            let _ = r.cut_top(2.0);
        }
        let mut add_sub_r = r.cut_top(28.0);
        icon_button(
            ui,
            widget_id("w-qa-sub-add"),
            add_sub_r.cut_right(26.0),
            icons::ADD,
            12.0,
            false,
            strings.add_btn,
            WidgetAction::QaAddSubtask,
        );
        let _ = add_sub_r.cut_right(4.0);
        text_input_styled(
            ui,
            widget_id(("input", WidgetInput::QaSubtask)),
            add_sub_r,
            app.buf(WidgetInput::QaSubtask),
            strings.detail_subtask_placeholder,
            12.5,
            FontWeight::Regular,
            false,
            WidgetAction::FocusInput(WidgetInput::QaSubtask),
        );
    }
    let _ = r.cut_top(6.0);
}

fn render_qa_attachments_strip(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, rect: Rect) {
    let p = ui.palette;
    let vault_dir = app
        .state
        .workspace
        .tasks_path
        .parent()
        .unwrap_or(&app.state.workspace.base_local_data_dir);
    let mut cx = rect.x;
    for (idx, att) in app.quick_add.attachments.iter().enumerate() {
        let name_w = ui
            .measure(&att.name, 11.0, FontWeight::Medium, false)
            .min(96.0);
        let chip_w = (20.0 + 5.0 + name_w + 18.0).min(rect.right() - cx);
        if chip_w < 50.0 {
            break;
        }
        let chip_r = Rect::new(cx, rect.y, chip_w, 24.0);
        ui.out.draw.fill_rect(chip_r, 6.0, p.card);
        ui.out.draw.stroke_rect(chip_r, 6.0, 1.0, p.hairline);
        let mut ci = chip_r.inset(3.0, 2.0);
        let thumb_r = ci.cut_left(18.0).center(18.0, 18.0);
        draw_attachment_thumb_or_badge(&mut ui.out.draw, thumb_r, att, vault_dir, &p);
        let _ = ci.cut_left(4.0);
        let rm_r = ci.cut_right(15.0);
        ui.out.draw.icon(rm_r, icons::CLOSE, 8.0, p.muted);
        ui.click_spot(
            widget_id(("w-qa-att-rm", idx)),
            rm_r,
            WidgetAction::QaRemoveAttachment(att.id.clone()),
            CursorKind::Hand,
            None,
        );
        ui.out.draw.text(
            ci,
            &att.name,
            TextStyle::new(11.0, FontWeight::Medium, p.text),
        );
        cx += chip_w + 4.0;
    }
}

fn render_qa_footer(
    ui: &mut Ui<'_, WidgetAction>,
    app: &WidgetApp,
    strings: &notoplus_domain::i18n::WidgetStrings,
    is_vi: bool,
    mut foot: Rect,
) {
    let qa = &app.quick_add;
    pill_button(
        ui,
        widget_id("w-qa-submit"),
        foot.cut_right(76.0),
        Some(icons::CHECK),
        strings.add_btn,
        ButtonTone::Primary,
        WidgetAction::QaSubmit,
    );
    let _ = foot.cut_right(4.0);
    icon_button(
        ui,
        widget_id("w-qa-cancel"),
        foot.cut_right(30.0),
        icons::CLOSE,
        13.0,
        false,
        strings.cancel,
        WidgetAction::QaClose,
    );
    let _ = foot.cut_right(2.0);
    icon_button(
        ui,
        widget_id("w-qa-reset"),
        foot.cut_right(30.0),
        icons::DELETE,
        13.0,
        false,
        if is_vi { "Xoá nháp" } else { "Clear all" },
        WidgetAction::QaReset,
    );
    let _ = foot.cut_right(6.0);

    let proj_lbl = qa
        .project_id
        .as_deref()
        .and_then(|pid| {
            active_projects(&app.state.snapshot)
                .into_iter()
                .find(|pr| pr.id == pid)
                .map(|pr| pr.name)
        })
        .unwrap_or_else(|| {
            if is_vi {
                "Không có dự án"
            } else {
                "No project"
            }
            .to_string()
        });
    pill_button(
        ui,
        widget_id("w-qa-proj-btn"),
        foot,
        Some(icons::FOLDER),
        &proj_lbl,
        if qa.active_sub == QaSubPopover::Project {
            ButtonTone::Primary
        } else {
            ButtonTone::Secondary
        },
        WidgetAction::QaToggleSub(QaSubPopover::Project),
    );
}

fn render_qa_date_trigger(
    ui: &mut Ui<'_, WidgetAction>,
    qa: &crate::quick_add::QuickAddDraft,
    date_lbl: &str,
    is_vi: bool,
    row: &mut Rect,
) {
    if date_lbl.is_empty() {
        icon_button(
            ui,
            widget_id("w-qa-date"),
            row.cut_left(28.0),
            icons::CALENDAR,
            13.5,
            qa.active_sub == QaSubPopover::Schedule,
            if is_vi { "Ngày" } else { "Schedule" },
            WidgetAction::QaToggleSub(QaSubPopover::Schedule),
        );
    } else {
        let dw = (ui.measure(date_lbl, 13.0, FontWeight::SemiBold, false) + 44.0)
            .clamp(74.0, (row.w - 236.0).max(80.0));
        pill_button(
            ui,
            widget_id("w-qa-date"),
            row.cut_left(dw),
            Some(icons::CALENDAR),
            date_lbl,
            ButtonTone::Primary,
            WidgetAction::QaToggleSub(QaSubPopover::Schedule),
        );
    }
    let _ = row.cut_left(4.0);
}

fn render_qa_toolbar(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, mut row: Rect) {
    let qa = &app.quick_add;
    let locale = app.state.config.locale;
    let is_vi = locale == LocaleMode::Vi;
    let date_lbl = qa.format_date_label(locale);
    let time_lbl = qa.format_time_label();
    let dur_lbl = qa.format_duration_label(locale);

    render_qa_date_trigger(ui, qa, &date_lbl, is_vi, &mut row);

    let btns: [(&str, &str, bool, &str, WidgetAction); 9] = [
        (
            "time",
            icons::CLOCK,
            !time_lbl.is_empty() || qa.active_sub == QaSubPopover::Time,
            if time_lbl.is_empty() {
                if is_vi { "Giờ" } else { "Time" }
            } else {
                &time_lbl
            },
            WidgetAction::QaToggleSub(QaSubPopover::Time),
        ),
        (
            "dur",
            icons::HOURGLASS,
            !dur_lbl.is_empty() || qa.active_sub == QaSubPopover::Duration,
            if dur_lbl.is_empty() {
                if is_vi { "Thời lượng" } else { "Duration" }
            } else {
                &dur_lbl
            },
            WidgetAction::QaToggleSub(QaSubPopover::Duration),
        ),
        (
            "prio",
            icons::FLAG,
            qa.priority != Priority::None || qa.active_sub == QaSubPopover::Priority,
            if is_vi { "Ưu tiên" } else { "Priority" },
            WidgetAction::QaToggleSub(QaSubPopover::Priority),
        ),
        (
            "rem",
            icons::BELL,
            !qa.reminder_offsets.is_empty() || qa.active_sub == QaSubPopover::Reminder,
            if is_vi { "Nhắc nhở" } else { "Reminders" },
            WidgetAction::QaToggleSub(QaSubPopover::Reminder),
        ),
        (
            "tags",
            icons::TAG,
            !qa.tags.is_empty() || qa.active_sub == QaSubPopover::Tags,
            if is_vi { "Thẻ" } else { "Tags" },
            WidgetAction::QaToggleSub(QaSubPopover::Tags),
        ),
        (
            "rep",
            icons::REPEAT,
            qa.repeat_unit.is_some() || qa.active_sub == QaSubPopover::Repeat,
            if is_vi { "Lặp lại" } else { "Repeat" },
            WidgetAction::QaToggleSub(QaSubPopover::Repeat),
        ),
        (
            "sub",
            icons::LIST,
            qa.show_subtasks_area || !qa.subtasks.is_empty(),
            if is_vi { "Việc con" } else { "Subtasks" },
            WidgetAction::QaToggleSubtasksArea,
        ),
        (
            "attach",
            icons::ATTACH,
            !qa.attachments.is_empty(),
            if is_vi { "Đính kèm" } else { "Attach" },
            WidgetAction::QaPickAttachments,
        ),
        (
            "nlp",
            icons::BOLT,
            qa.nlp_enabled,
            if is_vi {
                "Tự động phân tích"
            } else {
                "Smart NLP"
            },
            WidgetAction::QaToggleNlp,
        ),
    ];

    let btn_w = ((row.w - 16.0) / 9.0).clamp(22.0, 28.0);
    for (key, glyph, active, tip, act) in btns {
        if row.w < 22.0 {
            break;
        }
        icon_button(
            ui,
            widget_id(("w-qa-tb", key)),
            row.cut_left(btn_w),
            glyph,
            13.5,
            active,
            tip,
            act,
        );
        let _ = row.cut_left(2.0);
    }
}

fn render_qa_sub_popover(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, vp: Rect, card_r: Rect) {
    let qa = &app.quick_add;
    let sub_h: f32 = match qa.active_sub {
        QaSubPopover::Schedule => 340.0,
        QaSubPopover::Time => {
            notoplus_d2d::clock_dial::recommended_clock_height(qa.time_keyboard_mode, true)
        }
        QaSubPopover::Duration => 218.0,
        QaSubPopover::Priority => 186.0,
        QaSubPopover::Reminder | QaSubPopover::Project => 256.0,
        QaSubPopover::Tags => 236.0,
        QaSubPopover::Repeat => 248.0,
        QaSubPopover::None => return,
    };
    let sub_w = (card_r.w - 8.0).clamp(240.0, 324.0);
    let max_h = (card_r.y - vp.y - 14.0).max(160.0);
    let h = sub_h.min(max_h);
    let pop_r = Rect::new(
        card_r.x + 4.0,
        (card_r.y - h - 6.0).max(vp.y + 8.0),
        sub_w,
        h,
    )
    .clamp_to(vp, 8.0);

    // Dismiss backdrop over card when clicking outside sub-popover.
    ui.click_spot(
        widget_id("w-qa-sub-dismiss"),
        vp,
        WidgetAction::QaCloseSub,
        CursorKind::Arrow,
        None,
    );
    draw_popover_surface(ui, pop_r);
    let inner = pop_r.inset(10.0, 10.0);

    match qa.active_sub {
        QaSubPopover::Schedule => render_sub_schedule(ui, app, inner),
        QaSubPopover::Time => render_sub_time(ui, app, inner),
        QaSubPopover::Duration => render_sub_duration(ui, app, inner),
        QaSubPopover::Priority => render_sub_priority(ui, app, inner),
        QaSubPopover::Reminder => render_sub_reminder(ui, app, inner),
        QaSubPopover::Tags => render_sub_tags(ui, app, inner),
        QaSubPopover::Repeat => render_sub_repeat(ui, app, inner),
        QaSubPopover::Project => render_sub_project(ui, app, inner),
        QaSubPopover::None => {}
    }
}

fn render_sub_schedule_shortcuts(
    ui: &mut Ui<'_, WidgetAction>,
    qa: &crate::quick_add::QuickAddDraft,
    sc: Rect,
    is_vi: bool,
) {
    let today = Local::now().date_naive();
    let next_month_first = {
        let next = crate::quick_add::shift_naive_month(today, 1);
        NaiveDate::from_ymd_opt(next.year(), next.month(), 1).unwrap_or(next)
    };
    let col_w = sc.w / 4.0;
    let presets: [(&str, &str, i32, NaiveDate); 4] = [
        (
            icons::SUN,
            if is_vi { "Hôm nay" } else { "Today" },
            0,
            today,
        ),
        (
            icons::CALENDAR_DAY,
            if is_vi { "Ngày mai" } else { "Tomorrow" },
            1,
            today + Days::new(1),
        ),
        (
            icons::CALENDAR,
            if is_vi { "Tuần sau" } else { "Next week" },
            2,
            today + Days::new(7),
        ),
        (
            icons::MOON,
            if is_vi { "Tháng sau" } else { "Next month" },
            3,
            next_month_first,
        ),
    ];
    for (idx, (glyph, tip, kind, target_day)) in presets.into_iter().enumerate() {
        let col = f32::from(u16::try_from(idx).unwrap_or(0));
        let slot = Rect::new(sc.x + col * col_w, sc.y, col_w, sc.h);
        let active = qa.date_val == Some(target_day) && !qa.multi_day;
        icon_button(
            ui,
            widget_id(("w-qa-sc", kind)),
            slot.center(32.0, 32.0),
            glyph,
            15.0,
            active,
            tip,
            WidgetAction::QaDateShortcut(kind),
        );
    }
}

fn render_sub_schedule(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, mut r: Rect) {
    let p = ui.palette;
    let qa = &app.quick_add;
    let is_vi = app.state.config.locale == LocaleMode::Vi;

    render_sub_schedule_shortcuts(ui, qa, r.cut_top(34.0), is_vi);
    let _ = r.cut_top(4.0);
    ui.out.draw.line(
        Point::new(r.x, r.y),
        Point::new(r.right(), r.y),
        1.0,
        p.hairline,
    );
    let _ = r.cut_top(4.0);

    // Multi-day toggle row (lunar calendar is always enabled by default)
    let mut md_row = r.cut_top(26.0);
    let sw = md_row.cut_right(38.0).center(38.0, 20.0);
    switch_control(
        ui,
        widget_id("w-qa-multiday"),
        sw,
        qa.multi_day,
        WidgetAction::QaToggleMultiDay,
    );
    let _ = md_row.cut_right(6.0);
    ui.out.draw.text(
        md_row,
        if is_vi {
            "Công việc nhiều ngày"
        } else {
            "Multi-day"
        },
        TextStyle::new(12.0, FontWeight::Medium, p.text),
    );
    ui.click_spot(
        widget_id("w-qa-multiday-lbl"),
        md_row,
        WidgetAction::QaToggleMultiDay,
        CursorKind::Hand,
        None,
    );
    let _ = r.cut_top(4.0);

    // Month nav (lunar always enabled; no lunar toggle button)
    let mut mh = r.cut_top(24.0);
    icon_button(
        ui,
        widget_id("w-qa-cal-prev"),
        mh.cut_left(24.0),
        icons::CHEVRON_LEFT,
        10.5,
        false,
        "",
        WidgetAction::QaCalShiftMonth(-1),
    );
    icon_button(
        ui,
        widget_id("w-qa-cal-next"),
        mh.cut_right(24.0),
        icons::CHEVRON_RIGHT,
        10.5,
        false,
        "",
        WidgetAction::QaCalShiftMonth(1),
    );
    let m_lbl = format!(
        "{} {}",
        crate::quick_add::month_short_label(qa.cal_anchor_month.month(), app.state.config.locale),
        qa.cal_anchor_month.year()
    );
    ui.out.draw.text(
        mh,
        m_lbl,
        TextStyle::new(12.5, FontWeight::SemiBold, p.text)
            .align(TextAlign::Center)
            .tabular(),
    );
    let _ = r.cut_top(4.0);

    // Reserve footer at bottom: Clear + Done (no Time button)
    let mut foot = r.cut_bottom(28.0);
    let _ = r.cut_bottom(4.0);

    // 6×7 solar + lunar calendar cells
    render_sub_schedule_grid(ui, app, r);

    pill_button(
        ui,
        widget_id("w-qa-cal-clear"),
        foot.cut_left(76.0),
        None,
        if is_vi { "Xoá ngày" } else { "Clear" },
        ButtonTone::Ghost,
        WidgetAction::QaClearDate,
    );
    pill_button(
        ui,
        widget_id("w-qa-cal-done"),
        foot.cut_right(68.0),
        None,
        if is_vi { "Xong" } else { "Done" },
        ButtonTone::Primary,
        WidgetAction::QaCloseSub,
    );
}

fn render_sub_schedule_grid(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, r: Rect) {
    let p = ui.palette;
    let qa = &app.quick_add;
    let cells = qa.build_calendar_cells(&app.state.snapshot, app.state.config.locale);
    let cw = r.w / 7.0;
    let ch = (r.h / 6.0).clamp(24.0, 32.0);
    for (idx, cell) in cells.iter().take(42).enumerate() {
        let col = f32::from(u16::try_from(idx % 7).unwrap_or(0));
        let row = f32::from(u16::try_from(idx / 7).unwrap_or(0));
        let cr = Rect::new(r.x + col * cw, r.y + row * ch, cw, ch).inset(1.0, 1.0);
        if cell.is_selected {
            ui.out.draw.fill_rect(cr, 6.0, p.accent);
        } else if cell.is_in_range {
            ui.out.draw.fill_rect(cr, 6.0, p.accent_soft);
        } else if cell.is_today {
            ui.out.draw.stroke_rect(cr, 6.0, 1.0, p.accent);
        }
        let fg = if cell.is_selected {
            p.on_accent
        } else if !cell.is_current_month {
            p.dim
        } else {
            p.text
        };
        ui.out.draw.text(
            Rect::new(cr.x, cr.y + 1.0, cr.w, 13.0),
            cell.solar_day.to_string(),
            TextStyle::new(10.5, FontWeight::SemiBold, fg)
                .align(TextAlign::Center)
                .tabular(),
        );
        ui.out.draw.text(
            Rect::new(cr.x, cr.y + 13.0, cr.w, 10.0),
            &cell.lunar_label,
            TextStyle::new(
                8.5,
                FontWeight::Regular,
                if cell.is_selected {
                    p.on_accent.alpha(0.85)
                } else {
                    p.dim
                },
            )
            .align(TextAlign::Center)
            .tabular(),
        );
        if let Ok(d) = NaiveDate::parse_from_str(&cell.date_key, "%Y-%m-%d") {
            ui.click_spot(
                widget_id(("w-qa-cal-d", idx)),
                cr,
                WidgetAction::QaSelectDate(d),
                CursorKind::Hand,
                None,
            );
        }
    }
}

fn render_sub_time(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, r: Rect) {
    let qa = &app.quick_add;
    let is_vi = app.state.config.locale == LocaleMode::Vi;
    let (h24, min) = qa.time_hhmm.unwrap_or((9, 0));

    notoplus_d2d::clock_dial::render_radial_clock_picker(
        ui,
        r,
        notoplus_d2d::clock_dial::ClockDialState {
            scope_key: "w-qa-time",
            hour24: h24,
            minute: min,
            picking_minutes: qa.time_selecting_minutes,
            keyboard_mode: qa.time_keyboard_mode,
            hh_buf: app.buf(WidgetInput::QaTimeHh),
            mm_buf: app.buf(WidgetInput::QaTimeMm),
        },
        notoplus_d2d::clock_dial::ClockDialLabels {
            title: if is_vi { "Chọn giờ" } else { "Select Time" },
            hour_hint: if is_vi { "Giờ" } else { "Hour" },
            minute_hint: if is_vi { "Phút" } else { "Minute" },
            keyboard_tip: if is_vi {
                "Nhập bằng bàn phím"
            } else {
                "Keyboard input"
            },
            dial_tip: if is_vi {
                "Chọn bằng đồng hồ"
            } else {
                "Clock dial"
            },
            clear_label: if is_vi { "Xoá giờ" } else { "Clear" },
            confirm_label: "OK",
        },
        notoplus_d2d::clock_dial::ClockDialActions {
            on_select_hours: WidgetAction::QaTimeSelectMinutes(false),
            on_select_minutes: WidgetAction::QaTimeSelectMinutes(true),
            on_set_am: WidgetAction::QaTimeSetPm(false),
            on_set_pm: WidgetAction::QaTimeSetPm(true),
            on_pick_hour12: WidgetAction::QaTimePickHour12,
            on_pick_minute: WidgetAction::QaTimePickMinute,
            on_focus_hh: WidgetAction::FocusInput(WidgetInput::QaTimeHh),
            on_focus_mm: WidgetAction::FocusInput(WidgetInput::QaTimeMm),
            on_toggle_keyboard: WidgetAction::QaTimeToggleKeyboard,
            on_clear: WidgetAction::QaClearTime,
            on_confirm: WidgetAction::QaTimeConfirm,
        },
    );
}

fn render_sub_duration(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, mut r: Rect) {
    let qa = &app.quick_add;
    let is_vi = app.state.config.locale == LocaleMode::Vi;
    let presets = [
        ("15m", 15_i64),
        ("30m", 30),
        ("45m", 45),
        ("1h", 60),
        ("2h", 120),
        ("4h", 240),
    ];
    let cw = (r.w - 8.0) / 3.0;
    for (idx, (lbl, mins)) in presets.iter().enumerate() {
        let c = f32::from(u16::try_from(idx % 3).unwrap_or(0));
        let rw = f32::from(u16::try_from(idx / 3).unwrap_or(0));
        let br = Rect::new(r.x + c * (cw + 4.0), r.y + rw * 36.0, cw, 30.0);
        let selected = qa.duration_mins == Some(*mins);
        pill_button(
            ui,
            widget_id(("w-qa-dur", idx)),
            br,
            None,
            lbl,
            if selected {
                ButtonTone::Primary
            } else {
                ButtonTone::Secondary
            },
            WidgetAction::QaSetDuration(Some(*mins)),
        );
    }
    let _ = r.cut_top(76.0);
    let unit_idx = match qa.duration_unit {
        QaDurationUnit::Min => 0,
        QaDurationUnit::Hour => 1,
        QaDurationUnit::Day => 2,
        QaDurationUnit::Week => 3,
    };
    segmented_control(
        ui,
        widget_id("w-qa-dur-unit"),
        r.cut_top(26.0),
        &[
            (
                if is_vi { "Phút" } else { "Min" },
                WidgetAction::QaSetDurationUnit(QaDurationUnit::Min),
            ),
            (
                if is_vi { "Giờ" } else { "Hr" },
                WidgetAction::QaSetDurationUnit(QaDurationUnit::Hour),
            ),
            (
                if is_vi { "Ngày" } else { "Day" },
                WidgetAction::QaSetDurationUnit(QaDurationUnit::Day),
            ),
            (
                if is_vi { "Tuần" } else { "Wk" },
                WidgetAction::QaSetDurationUnit(QaDurationUnit::Week),
            ),
        ],
        unit_idx,
    );
    let _ = r.cut_top(6.0);
    let mut custom_r = r.cut_top(28.0);
    pill_button(
        ui,
        widget_id("w-qa-dur-apply"),
        custom_r.cut_right(62.0),
        None,
        if is_vi { "Đặt" } else { "Set" },
        ButtonTone::Primary,
        WidgetAction::QaApplyCustomDuration,
    );
    let _ = custom_r.cut_right(4.0);
    text_input_box(
        ui,
        widget_id(("input", WidgetInput::QaDurationCustom)),
        custom_r,
        app.buf(WidgetInput::QaDurationCustom),
        if is_vi {
            "Số lượng..."
        } else {
            "Amount..."
        },
        WidgetAction::FocusInput(WidgetInput::QaDurationCustom),
    );
    let foot = r.cut_bottom(28.0);
    pill_button(
        ui,
        widget_id("w-qa-dur-clr"),
        foot,
        None,
        if is_vi {
            "Xoá thời lượng"
        } else {
            "Clear duration"
        },
        ButtonTone::Ghost,
        WidgetAction::QaSetDuration(None),
    );
}

fn render_sub_priority(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, mut r: Rect) {
    let p = ui.palette;
    let strings = strings_for(app.state.config.locale);
    let items = [
        (Priority::Urgent, strings.priority_urgent),
        (Priority::High, strings.priority_high),
        (Priority::Medium, strings.priority_medium),
        (Priority::Low, strings.priority_low),
        (Priority::None, strings.priority_none),
    ];
    for (idx, (prio, lbl)) in items.iter().enumerate() {
        let row = r.cut_top(30.0);
        let id = widget_id(("w-qa-pr", idx));
        let sel = app.quick_add.priority == *prio;
        if sel {
            ui.out.draw.fill_rect(row, 8.0, p.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row, 8.0, p.glow);
        }
        let mut ir = row.inset(8.0, 0.0);
        ui.out.draw.icon(
            ir.cut_left(18.0),
            icons::FLAG,
            13.0,
            priority_color(*prio, &p),
        );
        let _ = ir.cut_left(8.0);
        ui.out.draw.text(
            ir,
            *lbl,
            TextStyle::new(
                12.5,
                FontWeight::Medium,
                if sel { p.accent } else { p.text },
            ),
        );
        ui.click_spot(
            id,
            row,
            WidgetAction::QaSetPriority(*prio),
            CursorKind::Hand,
            None,
        );
        let _ = r.cut_top(2.0);
    }
}

fn render_sub_reminder(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, mut r: Rect) {
    let p = ui.palette;
    let qa = &app.quick_add;
    let is_vi = app.state.config.locale == LocaleMode::Vi;
    let opts = qa.build_reminder_options(app.state.config.locale);

    for (idx, opt) in opts.iter().take(5).enumerate() {
        let row = r.cut_top(28.0);
        let id = widget_id(("w-qa-rem-opt", idx));
        if opt.selected {
            ui.out.draw.fill_rect(row, 7.0, p.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row, 7.0, p.glow);
        }
        let mut ir = row.inset(8.0, 0.0);
        if opt.selected {
            ui.out
                .draw
                .icon(ir.cut_right(16.0), icons::CHECK, 11.5, p.accent);
        }
        ui.out.draw.text(
            ir,
            &opt.label,
            TextStyle::new(
                12.0,
                FontWeight::Medium,
                if opt.selected { p.accent } else { p.text },
            ),
        );
        ui.click_spot(
            id,
            row,
            WidgetAction::QaToggleReminderOffset(opt.offset_minutes),
            CursorKind::Hand,
            None,
        );
        let _ = r.cut_top(2.0);
    }

    let _ = r.cut_top(4.0);
    let mut const_r = r.cut_top(28.0);
    switch_control(
        ui,
        widget_id("w-qa-rem-const"),
        const_r.cut_right(40.0).center(38.0, 20.0),
        qa.reminder_constant,
        WidgetAction::QaToggleReminderConstant,
    );
    ui.out.draw.text(
        const_r,
        if is_vi {
            "Nhắc liên tục"
        } else {
            "Constant reminder"
        },
        TextStyle::new(12.0, FontWeight::Medium, p.text),
    );

    if !qa.reminder_offsets.is_empty() {
        pill_button(
            ui,
            widget_id("w-qa-rem-clr"),
            r.cut_bottom(26.0),
            None,
            if is_vi {
                "Xoá nhắc nhở"
            } else {
                "Clear reminders"
            },
            ButtonTone::Ghost,
            WidgetAction::QaClearReminders,
        );
    }
}

fn render_sub_tags(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, mut r: Rect) {
    let p = ui.palette;
    let is_vi = app.state.config.locale == LocaleMode::Vi;

    text_input_box(
        ui,
        widget_id(("input", WidgetInput::QaTagSearch)),
        r.cut_top(30.0),
        app.buf(WidgetInput::QaTagSearch),
        if is_vi {
            "Tìm hoặc tạo thẻ..."
        } else {
            "Search or create tag..."
        },
        WidgetAction::FocusInput(WidgetInput::QaTagSearch),
    );
    let _ = r.cut_top(6.0);

    let can_create = app.quick_add.can_create_tag_name(&app.state.snapshot);
    if !can_create.is_empty() {
        pill_button(
            ui,
            widget_id("w-qa-tag-create"),
            r.cut_top(28.0),
            Some(icons::ADD),
            &format!("+#{can_create}"),
            ButtonTone::Primary,
            WidgetAction::QaCreateTag,
        );
        let _ = r.cut_top(4.0);
    }

    let opts = app.quick_add.build_tag_options(&app.state.snapshot);
    for (idx, opt) in opts.iter().take(5).enumerate() {
        let row = r.cut_top(28.0);
        let id = widget_id(("w-qa-tag-opt", idx));
        if opt.selected {
            ui.out.draw.fill_rect(row, 7.0, p.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row, 7.0, p.glow);
        }
        let mut ir = row.inset(8.0, 0.0);
        let col = parse_hex_color(Some(&opt.color_hex), p.accent);
        let dr = ir.cut_left(12.0);
        ui.out.draw.circle(
            Point::new(dr.cx(), dr.cy()),
            4.0,
            Some(p.badge_tint(col)),
            None,
        );
        let _ = ir.cut_left(6.0);
        if opt.selected {
            ui.out
                .draw
                .icon(ir.cut_right(16.0), icons::CHECK, 11.5, p.accent);
        }
        ui.out.draw.text(
            ir,
            format!("#{}", opt.name),
            TextStyle::new(
                12.0,
                FontWeight::Medium,
                if opt.selected { p.accent } else { p.text },
            ),
        );
        ui.click_spot(
            id,
            row,
            WidgetAction::QaToggleTag(opt.name.clone()),
            CursorKind::Hand,
            None,
        );
        let _ = r.cut_top(2.0);
    }
}

fn render_sub_repeat(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, mut r: Rect) {
    let p = ui.palette;
    let qa = &app.quick_add;
    let is_vi = app.state.config.locale == LocaleMode::Vi;
    let labels = qa.repeat_preset_labels(app.state.config.locale);
    let active_idx = qa.repeat_preset_idx();

    for (i, lbl) in labels.iter().enumerate() {
        let idx = i32::try_from(i).unwrap_or(0);
        let row = r.cut_top(26.0);
        let id = widget_id(("w-qa-rep", idx));
        let sel = active_idx == idx;
        if sel {
            ui.out.draw.fill_rect(row, 7.0, p.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row, 7.0, p.glow);
        }
        let mut ir = row.inset(8.0, 0.0);
        if sel {
            ui.out
                .draw
                .icon(ir.cut_right(16.0), icons::CHECK, 11.0, p.accent);
        }
        ui.out.draw.text(
            ir,
            lbl.as_str(),
            TextStyle::new(
                12.0,
                FontWeight::Medium,
                if sel { p.accent } else { p.text },
            ),
        );
        ui.click_spot(
            id,
            row,
            WidgetAction::QaSelectRepeatPreset(idx),
            CursorKind::Hand,
            None,
        );
        let _ = r.cut_top(2.0);
    }

    if qa.repeat_unit.is_some() {
        let _ = r.cut_top(4.0);
        let mut foot = r.cut_bottom(28.0);
        segmented_control(
            ui,
            widget_id("w-qa-rep-cal"),
            foot.cut_right(112.0),
            &[
                (
                    if is_vi { "Dương" } else { "Solar" },
                    WidgetAction::QaSetRepeatLunar(false),
                ),
                (
                    if is_vi { "Âm" } else { "Lunar" },
                    WidgetAction::QaSetRepeatLunar(true),
                ),
            ],
            usize::from(qa.repeat_is_lunar),
        );
        icon_button(
            ui,
            widget_id("w-qa-rep-dec"),
            foot.cut_left(24.0),
            icons::MINUS,
            10.5,
            false,
            "",
            WidgetAction::QaAdjustRepeatInterval(-1),
        );
        ui.out.draw.text(
            foot.cut_left(28.0),
            format!("×{}", qa.repeat_interval),
            TextStyle::new(12.0, FontWeight::SemiBold, p.text)
                .align(TextAlign::Center)
                .tabular(),
        );
        icon_button(
            ui,
            widget_id("w-qa-rep-inc"),
            foot.cut_left(24.0),
            icons::ADD,
            10.5,
            false,
            "",
            WidgetAction::QaAdjustRepeatInterval(1),
        );
    }
}

fn render_sub_project(ui: &mut Ui<'_, WidgetAction>, app: &WidgetApp, mut r: Rect) {
    let p = ui.palette;
    let qa = &app.quick_add;
    let is_vi = app.state.config.locale == LocaleMode::Vi;

    text_input_box(
        ui,
        widget_id(("input", WidgetInput::QaProjSearch)),
        r.cut_top(30.0),
        app.buf(WidgetInput::QaProjSearch),
        if is_vi {
            "Tìm hoặc tạo dự án..."
        } else {
            "Search or create project..."
        },
        WidgetAction::FocusInput(WidgetInput::QaProjSearch),
    );
    let _ = r.cut_top(6.0);

    let can_create = qa.can_create_project_name(&app.state.snapshot);
    if !can_create.is_empty() {
        let mut cr_row = r.cut_top(26.0);
        pill_button(
            ui,
            widget_id("w-qa-proj-create"),
            cr_row.cut_right(82.0),
            Some(icons::ADD),
            if is_vi { "Tạo" } else { "Create" },
            ButtonTone::Primary,
            WidgetAction::QaCreateProject,
        );
        for (i, hex) in PROJ_COLORS.iter().enumerate() {
            let sr = cr_row.cut_left(22.0);
            let col = parse_hex_color(Some(hex), p.accent);
            let sel = qa.new_project_color.eq_ignore_ascii_case(hex);
            ui.out.draw.circle(
                Point::new(sr.cx(), sr.cy()),
                7.0,
                Some(col),
                sel.then_some((1.6, p.text)),
            );
            ui.click_spot(
                widget_id(("w-qa-pcol", i)),
                sr,
                WidgetAction::QaPickNewProjectColor((*hex).to_string()),
                CursorKind::Hand,
                None,
            );
        }
        let _ = r.cut_top(6.0);
    }

    // "No project" row
    let none_r = r.cut_top(28.0);
    let none_sel = qa.project_id.is_none();
    if none_sel {
        ui.out.draw.fill_rect(none_r, 7.0, p.accent_soft);
    }
    ui.out.draw.text(
        none_r.inset(8.0, 0.0),
        if is_vi {
            "Không có dự án"
        } else {
            "No project"
        },
        TextStyle::new(
            12.0,
            FontWeight::Medium,
            if none_sel { p.accent } else { p.text },
        ),
    );
    ui.click_spot(
        widget_id("w-qa-proj-none"),
        none_r,
        WidgetAction::QaSelectProject(None),
        CursorKind::Hand,
        None,
    );
    let _ = r.cut_top(2.0);

    let list = qa.filtered_projects(&app.state.snapshot);
    for (idx, proj) in list.iter().take(5).enumerate() {
        let row = r.cut_top(28.0);
        let id = widget_id(("w-qa-proj", idx, &proj.id));
        let sel = qa.project_id.as_deref() == Some(proj.id.as_str());
        if sel {
            ui.out.draw.fill_rect(row, 7.0, p.accent_soft);
        } else if ui.is_hovered(id) {
            ui.out.draw.fill_rect(row, 7.0, p.glow);
        }
        let mut ir = row.inset(8.0, 0.0);
        let col = parse_hex_color(proj.color.as_deref(), p.accent);
        let dr = ir.cut_left(12.0);
        ui.out.draw.circle(
            Point::new(dr.cx(), dr.cy()),
            4.0,
            Some(p.badge_tint(col)),
            None,
        );
        let _ = ir.cut_left(6.0);
        ui.out.draw.text(
            ir,
            &proj.name,
            TextStyle::new(
                12.0,
                FontWeight::Medium,
                if sel { p.accent } else { p.text },
            ),
        );
        ui.click_spot(
            id,
            row,
            WidgetAction::QaSelectProject(Some(proj.id.clone())),
            CursorKind::Hand,
            None,
        );
        let _ = r.cut_top(2.0);
    }
}
