//! Floating 48px Circular Quick Add FAB + Floating 640px Rich Quick Add Glass Popover
//! matching GPUI `views/tasks/quick_add.rs` 1:1 on Smooth frosted glass.

use crate::actions::Action;
use crate::copy::copy_for;
use crate::modal_state::PickerOwner;
use crate::state::{AppState, InputTarget, NavSection, QuickAddSubPopover};
use crate::views::count_f32;
use crate::views::detail_drawer::DETAIL_PANEL_WIDTH;
use crate::views::pickers::{
    format_duration_badge, format_smart_date_label, render_duration_popover,
    render_priority_popover, render_project_popover, render_reminder_popover,
    render_repeat_popover, render_schedule_calendar_popover, render_tags_popover,
    render_time_picker_popover,
};
use crate::views::rail::FERN_RAIL_WIDTH;
use crate::views::tasks_list::priority_ring_color;
use chrono::Local;
use notoplus_d2d::attachment_badge::draw_attachment_thumb_or_badge;
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, borderless_multiline_height, checkbox_square, draw_popover_surface, pill_button,
    text_input_styled,
};
use notoplus_domain::filters::active_projects;
use notoplus_domain::models::{LocaleMode, Priority};
use notoplus_domain::nlp_parser::{KnownProjectRef, parse_natural_task_command};
use notoplus_domain::recurrence::{
    format_repeat_summary, has_explicit_time, local_hh_mm, local_ms_to_naive_date,
};

fn fab_right_offset(state: &AppState, viewport_w: f32) -> f32 {
    if state.detail_panel_allowed() && state.detail_draft.is_some() {
        let sb_w = if state.is_secondary_sidebar_visible(viewport_w) {
            state.secondary_sidebar_width(viewport_w)
        } else {
            0.0
        };
        let avail = (viewport_w - FERN_RAIL_WIDTH - sb_w).max(0.0);
        let dw = DETAIL_PANEL_WIDTH.min((avail * 0.48).max(260.0));
        dw + 24.0
    } else {
        24.0
    }
}

/// Floating circular 48x48 primary FAB anchored at bottom-right (1:1 GPUI `render_floating_quick_add_fab`).
pub(crate) fn render_floating_quick_add_fab(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    viewport: Rect,
) {
    if state.settings_open || state.search_modal_open || state.active_section == NavSection::Habits
    {
        return;
    }
    let is_open = state.quick_add.modal_open;
    if !is_open && !state.selected_task_ids.is_empty() {
        return;
    }
    let p = ui.palette;
    let right_px = fab_right_offset(state, viewport.w);
    let fab = Rect::new(
        viewport.right() - right_px - 48.0,
        viewport.bottom() - 24.0 - 48.0,
        48.0,
        48.0,
    );
    let id = widget_id("floating-quick-add-fab");
    let bg = if ui.is_pressed(id) {
        p.accent.mix(Color::BLACK, 0.14)
    } else if ui.is_hovered(id) {
        p.accent.mix(Color::WHITE, 0.10)
    } else {
        p.accent
    };
    ui.out.draw.shadow(
        fab,
        24.0,
        8.0,
        4.0,
        Color::BLACK.alpha(if p.is_dark { 0.42 } else { 0.20 }),
    );
    ui.out.draw.circle(
        Point::new(fab.cx(), fab.cy()),
        24.0,
        Some(bg),
        Some((1.0, p.on_accent.alpha(0.16))),
    );
    ui.out.draw.icon(
        fab,
        if is_open { icons::CLOSE } else { icons::ADD },
        if is_open { 18.0 } else { 20.0 },
        p.on_accent,
    );
    let tip = match (is_open, state.prefs.locale) {
        (true, LocaleMode::Vi) => "Đóng (Esc)",
        (true, LocaleMode::En) => "Close (Esc)",
        (false, LocaleMode::Vi) => "Thêm công việc mới (Ctrl+N)",
        (false, LocaleMode::En) => "New task (Ctrl+N)",
    };
    ui.click_spot(
        id,
        fab,
        Action::ToggleQuickAddModal,
        CursorKind::Hand,
        Some(tip.to_string()),
    );
}

fn measure_quick_add_subtasks_metrics(
    qr: &crate::state::QuickAddRichState,
) -> (bool, bool, f32, f32) {
    let has_sub_list = !qr.subtasks.is_empty();
    let show_sub_input = qr.show_subtasks_area || !qr.subtask_input.text().trim().is_empty();
    let sub_list_raw_h: f32 = qr
        .subtasks
        .iter()
        .enumerate()
        .map(|(idx, s)| {
            26.0 + count_f32(s.children.len()) * 24.0
                + if qr.adding_child_for == Some(idx) {
                    28.0
                } else {
                    0.0
                }
        })
        .sum();
    let sub_list_h = sub_list_raw_h.min(144.0);
    let sub_h = sub_list_h
        + if show_sub_input {
            if has_sub_list { 32.0 } else { 30.0 }
        } else {
            0.0
        };
    (has_sub_list, show_sub_input, sub_list_raw_h, sub_h)
}

/// Floating 640px Rich Quick Add Popover directly above FAB with NO dark scrim.
pub(crate) fn render_rich_quick_add_modal(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    viewport: Rect,
) {
    if !state.quick_add.modal_open {
        return;
    }
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let qr = &state.quick_add;
    let is_vi = state.prefs.locale == LocaleMode::Vi;

    // Transparent backdrop closes active sub-popover first, else closes modal
    ui.click_spot(
        widget_id("qa-backdrop"),
        viewport,
        if let Some(sub) = qr.active_sub_popover {
            Action::QuickAddToggleSubPopover(sub)
        } else {
            Action::ToggleQuickAddModal
        },
        CursorKind::Arrow,
        None,
    );

    let card_w = (viewport.w - 32.0).clamp(340.0, 640.0);
    let right_px = fab_right_offset(state, viewport.w);
    let hints = collect_inline_autocomplete_hints(state);
    let nlp_chips = collect_nlp_chips(state);
    let desc_lines = qr.desc.text().split('\n').count().clamp(1, 4);
    let desc_h = borderless_multiline_height(desc_lines, 13.0).clamp(26.0, 86.0);
    let (has_sub_list, show_sub_input, sub_list_raw_h, sub_h) =
        measure_quick_add_subtasks_metrics(qr);
    let hint_h = if hints.is_empty() { 0.0 } else { 28.0 };
    let nlp_h = if nlp_chips.is_empty() { 0.0 } else { 28.0 };
    let att_h = if qr.attachments.is_empty() { 0.0 } else { 32.0 };
    let prop_rows_h = estimate_prop_bar_height(ui, state, card_w - 32.0);
    let card_h = (122.0 + desc_h + prop_rows_h + sub_h + att_h + hint_h + nlp_h)
        .min((viewport.h - 96.0).max(200.0));
    let card = Rect::new(
        (viewport.right() - right_px - card_w).max(16.0),
        (viewport.bottom() - 84.0 - card_h).max(viewport.y + 12.0),
        card_w,
        card_h,
    );
    draw_popover_surface(ui, card);

    let mut inner = card.inset(16.0, 14.0);
    // 18px SemiBold borderless Title input
    text_input_styled(
        ui,
        widget_id(("input", InputTarget::QuickAddTitle)),
        inner.cut_top(34.0),
        &qr.title,
        if is_vi {
            "Thêm công việc mới... (VD: Họp 9h mai #work !1)"
        } else {
            "Add new task... (e.g. Sync 9am tomorrow #work !1)"
        },
        17.5,
        FontWeight::SemiBold,
        false,
        Action::FocusInput(InputTarget::QuickAddTitle),
    );
    let _ = inner.cut_top(4.0);

    if !hints.is_empty() {
        render_hint_chips_row(ui, inner.cut_top(24.0), &hints);
        let _ = inner.cut_top(4.0);
    }
    if !nlp_chips.is_empty() {
        render_nlp_chips_row(ui, inner.cut_top(24.0), &nlp_chips);
        let _ = inner.cut_top(4.0);
    }

    text_input_styled(
        ui,
        widget_id(("input", InputTarget::QuickAddDesc)),
        inner.cut_top(desc_h),
        &qr.desc,
        copy.detail_desc,
        13.0,
        FontWeight::Regular,
        false,
        Action::FocusInput(InputTarget::QuickAddDesc),
    );
    let _ = inner.cut_top(6.0);

    if sub_h > 0.0 {
        render_quick_add_subtasks_area(
            ui,
            state,
            inner.cut_top(sub_h),
            has_sub_list,
            show_sub_input,
            sub_list_raw_h,
        );
        let _ = inner.cut_top(6.0);
    }

    if att_h > 0.0 {
        render_quick_add_attachments_strip(ui, state, inner.cut_top(26.0));
        let _ = inner.cut_top(6.0);
    }

    let prop_r = inner.cut_top(prop_rows_h);
    let mut active_anchor = render_properties_bar(ui, state, prop_r);
    let _ = inner.cut_top(8.0);
    ui.out.draw.line(
        Point::new(inner.x, inner.y),
        Point::new(inner.right(), inner.y),
        1.0,
        p.hairline,
    );
    let _ = inner.cut_top(8.0);
    let proj_anchor = render_quick_add_footer(ui, state, inner.cut_top(34.0));
    if qr.active_sub_popover == Some(QuickAddSubPopover::Project) {
        active_anchor = Some(proj_anchor);
    }

    if let Some(sub) = qr.active_sub_popover {
        let anchor = active_anchor.unwrap_or_else(|| Rect::new(card.x + 16.0, card.y, 36.0, 34.0));
        render_quick_add_sub_popover(ui, state, sub, anchor, viewport);
    }
}

fn render_quick_add_attachments_strip(ui: &mut Ui<'_, Action>, state: &AppState, rect: Rect) {
    let p = ui.palette;
    let mut cx = rect.x;
    for (idx, att) in state.quick_add.attachments.iter().enumerate() {
        let name_w = ui
            .measure(&att.name, 11.5, FontWeight::Medium, false)
            .min(118.0);
        let chip_w = (22.0 + 6.0 + name_w + 20.0).min(rect.right() - cx);
        if chip_w < 56.0 {
            break;
        }
        let chip_r = Rect::new(cx, rect.y, chip_w, 26.0);
        ui.out.draw.fill_rect(chip_r, 7.0, p.card);
        ui.out.draw.stroke_rect(chip_r, 7.0, 1.0, p.hairline);
        let mut ci = chip_r.inset(4.0, 3.0);
        let thumb_r = ci.cut_left(20.0).center(20.0, 20.0);
        draw_attachment_thumb_or_badge(&mut ui.out.draw, thumb_r, att, &state.vault_dir, &p);
        let _ = ci.cut_left(5.0);
        let rm_r = ci.cut_right(16.0);
        ui.out.draw.icon(rm_r, icons::CLOSE, 8.5, p.muted);
        ui.click_spot(
            widget_id(("qa-att-rm", idx)),
            rm_r,
            Action::QuickAddRemoveAttachment(att.id.clone()),
            CursorKind::Hand,
            None,
        );
        ui.out.draw.text(
            ci,
            &att.name,
            TextStyle::new(11.5, FontWeight::Medium, p.text),
        );
        cx += chip_w + 6.0;
    }
}

fn collect_inline_autocomplete_hints(state: &AppState) -> Vec<(String, String)> {
    let raw = state.quick_add.title.text();
    let Some(tok) = raw.split_whitespace().last() else {
        return Vec::new();
    };
    if let Some(q) = tok.strip_prefix('#') {
        let ql = q.to_lowercase();
        return state
            .snapshot
            .tags
            .iter()
            .filter(|t| ql.is_empty() || t.name.to_lowercase().contains(&ql))
            .take(5)
            .map(|t| (format!("#{}", t.name), format!("#{}", t.name)))
            .collect();
    }
    if let Some(q) = tok.strip_prefix('@') {
        let ql = q.to_lowercase();
        return active_projects(&state.snapshot)
            .into_iter()
            .filter(|pr| ql.is_empty() || pr.name.to_lowercase().contains(&ql))
            .take(5)
            .map(|pr| (format!("@{}", pr.name), format!("@{}", pr.name)))
            .collect();
    }
    Vec::new()
}

fn render_hint_chips_row(ui: &mut Ui<'_, Action>, rect: Rect, hints: &[(String, String)]) {
    let p = ui.palette;
    let mut cx = rect.x;
    for (idx, (lbl, tok)) in hints.iter().enumerate() {
        let cw = (ui.measure(lbl, 11.5, FontWeight::Medium, false) + 18.0).min(150.0);
        if cx + cw > rect.right() {
            break;
        }
        let r = Rect::new(cx, rect.y + 1.0, cw, 22.0);
        let id = widget_id(("qa-hint", idx));
        ui.out.draw.fill_rect(
            r,
            11.0,
            if ui.is_hovered(id) {
                p.accent_soft
            } else {
                p.card
            },
        );
        ui.out.draw.stroke_rect(r, 11.0, 1.0, p.hairline);
        ui.out.draw.text(
            r.inset(6.0, 0.0),
            lbl,
            TextStyle::new(11.5, FontWeight::Medium, p.accent).align(TextAlign::Center),
        );
        ui.click_spot(
            id,
            r,
            Action::QuickAddInsertHint(tok.clone()),
            CursorKind::Hand,
            None,
        );
        cx += cw + 6.0;
    }
}

fn render_nlp_chips_row(ui: &mut Ui<'_, Action>, rect: Rect, chips: &[(String, Color)]) {
    let mut cx = rect.x;
    for (lbl, col) in chips {
        let cw = (ui.measure(lbl, 11.0, FontWeight::Medium, false) + 16.0).min(176.0);
        if cx + cw > rect.right() {
            break;
        }
        let r = Rect::new(cx, rect.y + 1.0, cw, 21.0);
        ui.out.draw.fill_rect(r, 10.5, col.alpha(0.18));
        ui.out.draw.stroke_rect(r, 10.5, 1.0, col.alpha(0.38));
        ui.out.draw.text(
            r.inset(6.0, 0.0),
            lbl,
            TextStyle::new(11.0, FontWeight::Medium, *col).align(TextAlign::Center),
        );
        cx += cw + 6.0;
    }
}

fn collect_nlp_chips(state: &AppState) -> Vec<(String, Color)> {
    if !state.prefs.nlp_quick_add_enabled {
        return Vec::new();
    }
    let raw = state.quick_add.title.text();
    if raw.trim().is_empty() {
        return Vec::new();
    }
    let pal = state.palette();
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let known: Vec<KnownProjectRef> = active_projects(&state.snapshot)
        .into_iter()
        .map(|pr| KnownProjectRef {
            id: pr.id,
            name: pr.name,
        })
        .collect();
    let parsed = parse_natural_task_command(raw, Local::now().timestamp_millis(), &known);
    let mut out = Vec::new();
    if let Some(ms) = parsed.scheduled_date {
        let day = local_ms_to_naive_date(ms);
        let mut date_str = state.prefs.date_format.format_short_day_month(day);
        if parsed.has_time || has_explicit_time(ms) {
            let (hour, min) = local_hh_mm(ms);
            date_str = format!("{date_str} {hour:02}:{min:02}");
        }
        out.push((date_str, pal.accent));
    }
    if parsed.priority != Priority::None {
        let lbl = match parsed.priority {
            Priority::Urgent => copy.prio_urgent,
            Priority::High => copy.prio_high,
            Priority::Medium => copy.prio_medium,
            Priority::Low => copy.prio_low,
            Priority::None => copy.prio_none,
        };
        out.push((lbl.to_string(), priority_ring_color(&pal, parsed.priority)));
    }
    if let Some(pname) = parsed.project_name.as_deref() {
        let lbl = if parsed.is_new_project {
            if is_vi {
                format!("+ Dự án mới: {pname}")
            } else {
                format!("+ New Project: {pname}")
            }
        } else {
            format!("@{pname}")
        };
        out.push((lbl, pal.success));
    }
    if let Some(cfg) = &parsed.repeat_config {
        out.push((format_repeat_summary(cfg, state.prefs.locale), pal.info));
    }
    if !parsed.reminders.is_empty() {
        let lbl = if parsed.is_alarm {
            format!("{} ({})", copy.alarm_badge, parsed.reminders.len())
        } else {
            format!("{} ({})", copy.detail_reminder, parsed.reminders.len())
        };
        out.push((lbl, pal.warning));
    }
    for tag in &parsed.tags {
        out.push((format!("#{tag}"), pal.info));
    }
    out
}

fn render_quick_add_subtasks_area(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    mut rect: Rect,
    has_sub_list: bool,
    show_sub_input: bool,
    sub_list_raw_h: f32,
) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let qr = &state.quick_add;

    if show_sub_input {
        let mut add_sr = rect.cut_bottom(30.0);
        if has_sub_list {
            let _ = rect.cut_bottom(2.0);
        }
        let plus_r = add_sr.cut_right(32.0);
        let _ = add_sr.cut_right(6.0);
        text_input_styled(
            ui,
            widget_id(("input", InputTarget::QuickAddSubtask)),
            add_sr,
            &qr.subtask_input,
            copy.subtask_placeholder,
            13.0,
            FontWeight::Regular,
            false,
            Action::FocusInput(InputTarget::QuickAddSubtask),
        );
        pill_button(
            ui,
            widget_id("qa-sub-add"),
            plus_r,
            Some(icons::ADD),
            "",
            ButtonTone::Secondary,
            Action::QuickAddAddSubtask,
        );
    }

    if !has_sub_list {
        return;
    }

    let sy = ui.register_scroll(widget_id("qa-sub-scroll"), rect, sub_list_raw_h);
    ui.push_clip(rect, 4.0);
    let mut y = rect.y - sy;
    for (idx, sub) in qr.subtasks.iter().enumerate() {
        let mut sr = Rect::new(rect.x, y, rect.w, 24.0);
        checkbox_square(
            ui,
            widget_id(("qa-sub-chk", idx)),
            sr.cut_left(22.0),
            sub.completed,
            p.none_prio,
            Action::QuickAddToggleSubtask(idx),
        );
        let rm = sr.cut_right(22.0);
        ui.out.draw.icon(rm, icons::CLOSE, 10.0, p.muted);
        ui.click_spot(
            widget_id(("qa-sub-rm", idx)),
            rm,
            Action::QuickAddRemoveSubtask(idx),
            CursorKind::Hand,
            None,
        );
        let nest = sr.cut_right(22.0);
        ui.out.draw.icon(nest, icons::ADD, 10.5, p.muted);
        ui.click_spot(
            widget_id(("qa-sub-nest", idx)),
            nest,
            Action::QuickAddStartNestedSub(idx),
            CursorKind::Hand,
            Some(
                if is_vi {
                    "Thêm việc con"
                } else {
                    "Add child subtask"
                }
                .to_string(),
            ),
        );
        ui.out.draw.text(
            sr.inset(4.0, 0.0),
            &sub.title,
            TextStyle::new(12.5, FontWeight::Regular, p.text).strike(sub.completed),
        );
        y += 26.0;
        y = render_quick_add_nested_children(ui, qr, sub, idx, rect, y, is_vi);
    }
    ui.pop_clip();
}

fn render_quick_add_nested_children(
    ui: &mut Ui<'_, Action>,
    qr: &crate::state::QuickAddRichState,
    sub: &crate::modal_state::QuickAddSubtaskDraft,
    idx: usize,
    rect: Rect,
    mut y: f32,
    is_vi: bool,
) -> f32 {
    let pal = ui.palette;
    for (cidx, (ctitle, cdone)) in sub.children.iter().enumerate() {
        let mut cr = Rect::new(rect.x + 22.0, y, (rect.w - 22.0).max(40.0), 22.0);
        checkbox_square(
            ui,
            widget_id(("qa-nsub-chk", idx, cidx)),
            cr.cut_left(20.0),
            *cdone,
            pal.none_prio,
            Action::QuickAddToggleNestedSub(idx, cidx),
        );
        let crm = cr.cut_right(20.0);
        ui.out.draw.icon(crm, icons::CLOSE, 9.5, pal.muted);
        ui.click_spot(
            widget_id(("qa-nsub-rm", idx, cidx)),
            crm,
            Action::QuickAddRemoveNestedSub(idx, cidx),
            CursorKind::Hand,
            None,
        );
        ui.out.draw.text(
            cr.inset(4.0, 0.0),
            ctitle,
            TextStyle::new(12.0, FontWeight::Regular, pal.dim).strike(*cdone),
        );
        y += 24.0;
    }
    if qr.adding_child_for == Some(idx) {
        let mut nr = Rect::new(rect.x + 22.0, y, (rect.w - 22.0).max(60.0), 26.0);
        let ok_r = nr.cut_right(28.0);
        let _ = nr.cut_right(4.0);
        text_input_styled(
            ui,
            widget_id(("input", InputTarget::QuickAddNestedSub)),
            nr,
            &qr.nested_sub_input,
            if is_vi {
                "Việc con..."
            } else {
                "Child subtask..."
            },
            12.5,
            FontWeight::Regular,
            false,
            Action::FocusInput(InputTarget::QuickAddNestedSub),
        );
        pill_button(
            ui,
            widget_id(("qa-nsub-ok", idx)),
            ok_r,
            Some(icons::ADD),
            "",
            ButtonTone::Secondary,
            Action::QuickAddAddNestedSub(idx),
        );
        y += 28.0;
    }
    y
}

struct PropBtnSpec<'a> {
    key: &'a str,
    glyph: &'a str,
    active_lbl: Option<String>,
    accent_square: bool,
    is_open: bool,
    tip: &'a str,
    action: Action,
    clear_action: Option<Action>,
    sub_kind: Option<QuickAddSubPopover>,
}

fn measure_prop_btn(ui: &Ui<'_, Action>, spec: &PropBtnSpec<'_>) -> f32 {
    if let Some(lbl) = &spec.active_lbl {
        let extra = if spec.clear_action.is_some() {
            54.0
        } else {
            38.0
        };
        (ui.measure(lbl, 12.0, FontWeight::Medium, true) + extra).min(168.0)
    } else {
        36.0
    }
}

fn build_prop_specs(state: &AppState) -> Vec<PropBtnSpec<'_>> {
    let qr = &state.quick_add;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let open = qr.active_sub_popover;
    let mut specs = Vec::with_capacity(9);

    let date_lbl = qr.date_val.map(|d| {
        format_smart_date_label(
            d,
            qr.end_date_val,
            state.prefs.locale,
            state.prefs.date_format,
        )
    });
    specs.push(PropBtnSpec {
        key: "date",
        glyph: icons::CALENDAR,
        active_lbl: date_lbl,
        accent_square: false,
        is_open: open == Some(QuickAddSubPopover::Schedule),
        tip: copy.detail_date,
        action: Action::QuickAddToggleSubPopover(QuickAddSubPopover::Schedule),
        clear_action: qr.date_val.map(|_| Action::QuickAddClearDate),
        sub_kind: Some(QuickAddSubPopover::Schedule),
    });
    // Hide Time button when date_val is None (1:1 GPUI)
    if qr.date_val.is_some() {
        let time_lbl = qr.time_hm.map(|(h, m)| format!("{h:02}:{m:02}"));
        specs.push(PropBtnSpec {
            key: "time",
            glyph: icons::CLOCK,
            active_lbl: time_lbl,
            accent_square: false,
            is_open: open == Some(QuickAddSubPopover::Time),
            tip: copy.sort_time,
            action: Action::QuickAddToggleSubPopover(QuickAddSubPopover::Time),
            clear_action: qr.time_hm.map(|_| Action::QuickAddClearTime),
            sub_kind: Some(QuickAddSubPopover::Time),
        });
    }
    specs.push(PropBtnSpec {
        key: "dur",
        glyph: icons::HOURGLASS,
        active_lbl: qr.duration_mins.map(format_duration_badge),
        accent_square: false,
        is_open: open == Some(QuickAddSubPopover::Duration),
        tip: if is_vi { "Thời lượng" } else { "Duration" },
        action: Action::QuickAddToggleSubPopover(QuickAddSubPopover::Duration),
        clear_action: None,
        sub_kind: Some(QuickAddSubPopover::Duration),
    });
    let prio_lbl = match qr.priority {
        Priority::None => None,
        Priority::Low => Some(copy.prio_low.to_string()),
        Priority::Medium => Some(copy.prio_medium.to_string()),
        Priority::High => Some(copy.prio_high.to_string()),
        Priority::Urgent => Some(copy.prio_urgent.to_string()),
    };
    specs.push(PropBtnSpec {
        key: "prio",
        glyph: icons::FLAG,
        active_lbl: prio_lbl,
        accent_square: false,
        is_open: open == Some(QuickAddSubPopover::Priority),
        tip: copy.detail_priority,
        action: Action::QuickAddToggleSubPopover(QuickAddSubPopover::Priority),
        clear_action: None,
        sub_kind: Some(QuickAddSubPopover::Priority),
    });
    push_secondary_prop_specs(state, &mut specs);
    specs
}

fn push_secondary_prop_specs(state: &AppState, specs: &mut Vec<PropBtnSpec<'_>>) {
    let qr = &state.quick_add;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let open = qr.active_sub_popover;
    let rem_cnt = qr.reminder_offsets.len();
    specs.push(PropBtnSpec {
        key: "rem",
        glyph: if qr.is_alarm {
            icons::ALARM
        } else {
            icons::BELL
        },
        active_lbl: (rem_cnt > 0).then(|| rem_cnt.to_string()),
        accent_square: false,
        is_open: open == Some(QuickAddSubPopover::Reminder),
        tip: copy.detail_reminder,
        action: Action::QuickAddToggleSubPopover(QuickAddSubPopover::Reminder),
        clear_action: None,
        sub_kind: Some(QuickAddSubPopover::Reminder),
    });
    specs.push(PropBtnSpec {
        key: "tags",
        glyph: icons::TAG,
        active_lbl: (!qr.tags.is_empty()).then(|| qr.tags.len().to_string()),
        accent_square: false,
        is_open: open == Some(QuickAddSubPopover::Tags),
        tip: copy.nav_tags,
        action: Action::QuickAddToggleSubPopover(QuickAddSubPopover::Tags),
        clear_action: None,
        sub_kind: Some(QuickAddSubPopover::Tags),
    });
    // Repeat stays 36x36 square icon button (1:1 GPUI)
    specs.push(PropBtnSpec {
        key: "rep",
        glyph: icons::REPEAT,
        active_lbl: None,
        accent_square: qr.repeat_config.is_some(),
        is_open: open == Some(QuickAddSubPopover::Repeat),
        tip: copy.detail_repeat,
        action: Action::QuickAddToggleSubPopover(QuickAddSubPopover::Repeat),
        clear_action: None,
        sub_kind: Some(QuickAddSubPopover::Repeat),
    });
    let total_subs: usize = qr.subtasks.iter().map(|s| 1 + s.children.len()).sum();
    specs.push(PropBtnSpec {
        key: "subs",
        glyph: icons::LIST,
        active_lbl: (total_subs > 0).then(|| total_subs.to_string()),
        accent_square: qr.show_subtasks_area,
        is_open: qr.show_subtasks_area,
        tip: copy.detail_subtasks,
        action: Action::QuickAddToggleSubtasksArea,
        clear_action: None,
        sub_kind: None,
    });
    specs.push(PropBtnSpec {
        key: "attach",
        glyph: icons::ATTACH,
        active_lbl: (!qr.attachments.is_empty()).then(|| qr.attachments.len().to_string()),
        accent_square: false,
        is_open: false,
        tip: if is_vi {
            "Đính kèm tệp"
        } else {
            "Add attachment"
        },
        action: Action::QuickAddPickAttachments,
        clear_action: None,
        sub_kind: None,
    });
    // Slot 10: NLP Smart Parsing toggle
    specs.push(PropBtnSpec {
        key: "nlp",
        glyph: icons::BOLT,
        active_lbl: None,
        accent_square: state.prefs.nlp_quick_add_enabled,
        is_open: state.prefs.nlp_quick_add_enabled,
        tip: if is_vi {
            "Phân tích ngôn ngữ tự nhiên (NLP)"
        } else {
            "Smart NLP parsing"
        },
        action: Action::ToggleNlpQuickAdd,
        clear_action: None,
        sub_kind: None,
    });
}

fn estimate_prop_bar_height(ui: &Ui<'_, Action>, state: &AppState, max_w: f32) -> f32 {
    let specs = build_prop_specs(state);
    let mut x = 0.0_f32;
    let mut rows = 1_u32;
    for s in &specs {
        let bw = measure_prop_btn(ui, s);
        if x > 0.0 && x + bw > max_w {
            rows += 1;
            x = bw + 6.0;
        } else {
            x += bw + 6.0;
        }
    }
    count_f32(usize::try_from(rows).unwrap_or(1)) * 40.0
}

fn render_properties_bar(ui: &mut Ui<'_, Action>, state: &AppState, rect: Rect) -> Option<Rect> {
    let pal = ui.palette;
    let specs = build_prop_specs(state);
    let open = state.quick_add.active_sub_popover;
    let mut cur_x = rect.x;
    let mut cur_y = rect.y + 2.0;
    let mut active_anchor = None;

    for spec in specs {
        let bw = measure_prop_btn(ui, &spec);
        if cur_x > rect.x && cur_x + bw > rect.right() {
            cur_x = rect.x;
            cur_y += 40.0;
        }
        let box_r = Rect::new(cur_x, cur_y, bw, 34.0);
        if open.is_some() && spec.sub_kind == open {
            active_anchor = Some(box_r);
        }
        let id = widget_id(("qa-prop", spec.key));
        if let Some(lbl) = spec.active_lbl {
            ui.out.draw.fill_rect(box_r, 8.0, pal.accent);
            let mut inner = box_r.inset(8.0, 0.0);
            ui.out
                .draw
                .icon(inner.cut_left(16.0), spec.glyph, 13.5, pal.on_accent);
            let _ = inner.cut_left(4.0);
            if let Some(clear_act) = spec.clear_action {
                let clr_r = inner.cut_right(16.0);
                ui.out
                    .draw
                    .icon(clr_r, icons::CLOSE, 9.0, pal.on_accent.alpha(0.88));
                ui.click_spot(
                    widget_id(("qa-prop-clr", spec.key)),
                    clr_r,
                    clear_act,
                    CursorKind::Hand,
                    None,
                );
            }
            ui.out.draw.text(
                inner,
                lbl,
                TextStyle::new(12.0, FontWeight::Medium, pal.on_accent).tabular(),
            );
            ui.click_spot(
                id,
                box_r,
                spec.action,
                CursorKind::Hand,
                Some(spec.tip.to_string()),
            );
        } else {
            let bg = if spec.accent_square || spec.is_open {
                pal.accent_soft
            } else if ui.is_hovered(id) {
                pal.card_hover
            } else {
                pal.card
            };
            let fg = if spec.accent_square || spec.is_open {
                pal.accent
            } else {
                pal.dim
            };
            ui.out.draw.fill_rect(box_r, 8.0, bg);
            ui.out.draw.icon(box_r, spec.glyph, 15.0, fg);
            ui.click_spot(
                id,
                box_r,
                spec.action,
                CursorKind::Hand,
                Some(spec.tip.to_string()),
            );
        }
        cur_x += bw + 6.0;
    }
    active_anchor
}

fn render_quick_add_footer(ui: &mut Ui<'_, Action>, state: &AppState, mut rect: Rect) -> Rect {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let proj = state
        .quick_add
        .project_id
        .as_deref()
        .and_then(|pid| state.snapshot.projects.iter().find(|pr| pr.id == pid));
    let proj_name = proj.map_or(copy.no_project, |pr| pr.name.as_str());
    let proj_icon = proj.map_or(icons::INBOX, |pr| {
        icons::project_icon_glyph(pr.icon.as_deref())
    });

    let proj_r = rect.cut_left(174.0);
    pill_button(
        ui,
        widget_id("qa-proj-btn"),
        proj_r,
        Some(proj_icon),
        proj_name,
        ButtonTone::Secondary,
        Action::QuickAddToggleSubPopover(QuickAddSubPopover::Project),
    );

    let can_submit = !state.quick_add.title.text().trim().is_empty();
    let add_r = rect.cut_right(82.0);
    let add_id = widget_id("qa-submit-btn");
    let add_bg = if can_submit {
        if ui.is_hovered(add_id) {
            p.accent.mix(Color::WHITE, 0.08)
        } else {
            p.accent
        }
    } else {
        p.accent.alpha(0.45)
    };
    ui.out.draw.fill_rect(add_r, 8.0, add_bg);
    ui.out.draw.text(
        add_r,
        copy.add_btn,
        TextStyle::new(
            12.5,
            FontWeight::SemiBold,
            if can_submit {
                p.on_accent
            } else {
                p.on_accent.alpha(0.70)
            },
        )
        .align(TextAlign::Center),
    );
    if can_submit {
        ui.click_spot(
            add_id,
            add_r,
            Action::SubmitQuickAdd,
            CursorKind::Hand,
            None,
        );
    }
    let _ = rect.cut_right(6.0);
    let cancel_r = rect.cut_right(68.0);
    pill_button(
        ui,
        widget_id("qa-cancel-btn"),
        cancel_r,
        None,
        copy.cancel,
        ButtonTone::Secondary,
        Action::ToggleQuickAddModal,
    );
    let _ = rect.cut_right(6.0);
    // Borderless text Clear button (1:1 GPUI — NO red trash button!)
    let clr_lbl = if is_vi { "Xoá trắng" } else { "Clear" };
    let clr_w = (ui.measure(clr_lbl, 12.5, FontWeight::SemiBold, false) + 28.0).clamp(64.0, 112.0);
    let clr_r = rect.cut_right(clr_w);
    pill_button(
        ui,
        widget_id("qa-clear-btn"),
        clr_r,
        None,
        clr_lbl,
        ButtonTone::Ghost,
        Action::QuickAddClear,
    );
    proj_r
}

fn render_quick_add_sub_popover(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    sub: QuickAddSubPopover,
    anchor: Rect,
    viewport: Rect,
) {
    match sub {
        QuickAddSubPopover::Schedule => {
            render_schedule_calendar_popover(
                ui,
                state,
                PickerOwner::QuickAdd,
                anchor,
                viewport,
                true,
            );
        }
        QuickAddSubPopover::Time => {
            render_time_picker_popover(ui, state, PickerOwner::QuickAdd, anchor, viewport, true);
        }
        QuickAddSubPopover::Duration => {
            render_duration_popover(ui, state, PickerOwner::QuickAdd, anchor, viewport, true);
        }
        QuickAddSubPopover::Priority => {
            render_priority_popover(ui, state, PickerOwner::QuickAdd, anchor, viewport, true);
        }
        QuickAddSubPopover::Reminder => {
            render_reminder_popover(ui, state, PickerOwner::QuickAdd, anchor, viewport, true);
        }
        QuickAddSubPopover::Repeat => {
            render_repeat_popover(ui, state, PickerOwner::QuickAdd, anchor, viewport, true);
        }
        QuickAddSubPopover::Tags => {
            render_tags_popover(ui, state, PickerOwner::QuickAdd, anchor, viewport, true);
        }
        QuickAddSubPopover::Project => {
            render_project_popover(ui, state, PickerOwner::QuickAdd, anchor, viewport, true);
        }
    }
}
