//! Column 4: Seamless 384px Right Task Detail Panel matching GPUI `views/tasks/detail_panel.rs` 1:1
//! (48px header with checkbox/date-range + drag spacer + 32px duration/reminder/priority/close,
//! auto-saved borderless title & auto-grow desc, 2-level inline-renamable/reorderable subtasks,
//! tag chips + popover trigger, 46px footer with Project + Repeat + More Menu, full anchored popovers).

use crate::actions::Action;
use crate::copy::copy_for;
use crate::modal_state::PickerOwner;
use crate::state::{AppState, DetailDraft, DetailPopoverKind, InputTarget};
use crate::views::count_f32;
use crate::views::pickers::{
    format_smart_date_label, render_duration_popover, render_priority_popover,
    render_project_popover, render_reminder_popover, render_repeat_popover,
    render_schedule_calendar_popover, render_tags_popover, render_time_picker_popover,
};
use crate::views::tasks_list::{priority_ring_color, resolve_tag_color};
use notoplus_d2d::attachment_badge::draw_attachment_thumb_or_badge;
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, borderless_multiline_height, checkbox_square, draw_popover_surface, icon_button,
    pill_button, text_input_styled,
};
use notoplus_domain::attachments::format_file_size;
use notoplus_domain::models::{LocaleMode, Priority, TaskRecord};
use notoplus_domain::recurrence::{
    format_repeat_summary, has_explicit_time, local_hh_mm, local_ms_to_naive_date,
};
use notoplus_storage::existing_local_attachment_path;

pub(crate) const DETAIL_PANEL_WIDTH: f32 = 384.0;

struct DetailAnchors {
    date: Rect,
    time: Rect,
    duration: Rect,
    reminder: Rect,
    priority: Rect,
    project: Rect,
    repeat: Rect,
    more: Rect,
    tags: Rect,
}

fn format_date_pill(state: &AppState, task: &TaskRecord) -> (String, bool) {
    let start_ms = task.scheduled_date.or(task.due_date);
    let Some(ms) = start_ms else {
        let lbl = if state.prefs.locale == LocaleMode::Vi {
            "Chưa đặt ngày"
        } else {
            "No date"
        };
        return (lbl.to_string(), false);
    };
    let start_d = local_ms_to_naive_date(ms);
    let end_d = task
        .due_date
        .map(local_ms_to_naive_date)
        .filter(|&e| e > start_d);
    let mut s =
        format_smart_date_label(start_d, end_d, state.prefs.locale, state.prefs.date_format);
    if task.has_time.unwrap_or(false) || has_explicit_time(ms) {
        let (h, m) = local_hh_mm(ms);
        s = format!("{s} {h:02}:{m:02}");
    }
    (s, true)
}

fn sorted_children<'a>(
    snapshot: &'a notoplus_domain::models::TasksFileSnapshot,
    parent_id: &str,
) -> Vec<&'a TaskRecord> {
    let mut list: Vec<&TaskRecord> = snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.as_deref() == Some(parent_id) && !t.is_trashed() && !t.is_cancelled()
        })
        .collect();
    list.sort_by(|a, b| {
        a.order
            .unwrap_or(f64::MAX)
            .partial_cmp(&b.order.unwrap_or(f64::MAX))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.created_at.cmp(&b.created_at))
    });
    list
}

pub(crate) fn render_detail_panel(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    rect: Rect,
    viewport: Rect,
) {
    let Some(draft) = &state.detail_draft else {
        return;
    };
    let Some(task) = state.snapshot.tasks.iter().find(|t| t.id == draft.task_id) else {
        return;
    };
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);

    ui.out.draw.fill_rect(rect, 0.0, p.detail_bg);
    ui.out.draw.line(
        Point::new(rect.x, rect.y),
        Point::new(rect.x, rect.bottom()),
        1.0,
        p.hairline,
    );

    let mut col = rect;
    let hdr_r = col.cut_top(48.0);
    let (date_r, time_r, dur_r, rem_r, prio_r) = render_detail_header(ui, state, task, hdr_r);

    let ftr_r = col.cut_bottom(46.0);
    let (proj_r, repeat_r, more_r) = render_detail_footer(ui, state, task, ftr_r);

    let subtasks = sorted_children(&state.snapshot, &task.id);
    let nested_cnt: usize = subtasks
        .iter()
        .map(|s| sorted_children(&state.snapshot, &s.id).len())
        .sum();
    let desc_lines = draft.description.text().split('\n').count().clamp(1, 10);
    let desc_h = borderless_multiline_height(desc_lines, 13.0);
    let tag_rows = task.tags.as_deref().map_or(1, |t| (t.len() / 3).max(1) + 1);
    let att_cnt = task.attachments.as_deref().map_or(0, <[_]>::len);
    let content_h = 196.0
        + desc_h
        + count_f32(subtasks.len()) * 34.0
        + count_f32(nested_cnt) * 28.0
        + count_f32(tag_rows) * 30.0
        + count_f32(att_cnt) * 40.0
        + if draft.adding_child_for.is_some() {
            34.0
        } else {
            0.0
        };

    let scroll_vp = col.inset(16.0, 12.0);
    let scroll_y = ui.register_scroll(widget_id("task-detail-scroll"), scroll_vp, content_h);
    ui.push_clip(scroll_vp, 0.0);
    let mut y = scroll_vp.y - scroll_y;
    let x = scroll_vp.x;
    let w = scroll_vp.w;

    // Borderless 18px Bold Title (auto-saved via 550ms debounce & blur — NO manual Save button!)
    text_input_styled(
        ui,
        widget_id(("input", InputTarget::DetailTitle)),
        Rect::new(x, y, w, 34.0),
        &draft.title,
        copy.detail_title,
        17.5,
        FontWeight::Bold,
        false,
        Action::FocusInput(InputTarget::DetailTitle),
    );
    y += 40.0;

    // Borderless auto-growing Description
    text_input_styled(
        ui,
        widget_id(("input", InputTarget::DetailDesc)),
        Rect::new(x, y, w, desc_h),
        &draft.description,
        copy.detail_desc,
        13.0,
        FontWeight::Regular,
        false,
        Action::FocusInput(InputTarget::DetailDesc),
    );
    y += desc_h + 14.0;

    y = render_detail_subtasks_section(ui, state, draft, &subtasks, x, y, w);
    let tags_anchor = render_detail_tags_section(ui, state, task, x, y, w);
    let att_y = tags_anchor.bottom() + 16.0;
    render_detail_attachments_section(ui, state, task, x, att_y, w);
    ui.pop_clip();

    if let Some(kind) = state.detail_popover {
        let anchors = DetailAnchors {
            date: date_r,
            time: time_r,
            duration: dur_r,
            reminder: rem_r,
            priority: prio_r,
            project: proj_r,
            repeat: repeat_r,
            more: more_r,
            tags: tags_anchor,
        };
        ui.set_layer(2);
        // Click-outside transparent backdrop closes any open Detail popover (1:1 GPUI)
        ui.click_spot(
            widget_id("dp-pop-backdrop"),
            viewport,
            Action::ToggleDetailPopover(kind),
            CursorKind::Arrow,
            None,
        );
        render_detail_popover(ui, state, task, kind, &anchors, viewport);
        ui.set_layer(0);
    }
}

fn render_detail_subtasks_section(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    draft: &DetailDraft,
    subtasks: &[&TaskRecord],
    x: f32,
    mut y: f32,
    w: f32,
) -> f32 {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;

    // Clean icon + title heading (NO extra divider & NO `(N)` suffix matching GPUI)
    let mut hdr = Rect::new(x, y, w, 22.0);
    ui.out
        .draw
        .icon(hdr.cut_left(16.0), icons::LIST, 12.5, p.muted);
    let _ = hdr.cut_left(6.0);
    ui.out.draw.text(
        hdr,
        copy.detail_subtasks,
        TextStyle::new(12.0, FontWeight::SemiBold, p.muted),
    );
    y += 26.0;

    for (idx, sub) in subtasks.iter().enumerate() {
        y = render_single_subtask_row(ui, state, draft, sub, idx, x, y, w, is_vi);
    }

    let mut add_sub = Rect::new(x, y + 4.0, w, 32.0);
    let sub_btn = add_sub.cut_right(32.0);
    let _ = add_sub.cut_right(6.0);
    text_input_styled(
        ui,
        widget_id(("input", InputTarget::SubtaskAdd)),
        add_sub,
        &draft.subtask_input,
        copy.subtask_placeholder,
        13.0,
        FontWeight::Regular,
        false,
        Action::FocusInput(InputTarget::SubtaskAdd),
    );
    pill_button(
        ui,
        widget_id("dp-sub-add"),
        sub_btn,
        Some(icons::ADD),
        "",
        ButtonTone::Secondary,
        Action::AddSubtaskToSelected,
    );
    y + 50.0
}

#[expect(
    clippy::too_many_arguments,
    reason = "Subtask row renders checkbox, inline rename, reorder drag-drop, nested children, and actions"
)]
fn render_single_subtask_row(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    draft: &DetailDraft,
    sub: &TaskRecord,
    idx: usize,
    x: f32,
    mut y: f32,
    w: f32,
    is_vi: bool,
) -> f32 {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let row_r = Rect::new(x, y, w, 30.0);
    let row_id = widget_id(("dp-sub-row", &sub.id));
    if ui.is_hovered(row_id) {
        ui.out.draw.fill_rect(row_r, 6.0, p.glow);
    }
    let mut sr = row_r;
    checkbox_square(
        ui,
        widget_id(("dp-sub-chk", idx)),
        sr.cut_left(24.0),
        sub.completed,
        p.none_prio,
        Action::ToggleSubtask(sub.id.clone()),
    );
    let is_renaming = draft
        .renaming_subtask
        .as_ref()
        .is_some_and(|(sid, _)| sid == &sub.id);
    if is_renaming && let Some((_, rbuf)) = &draft.renaming_subtask {
        let cancel_r = sr.cut_right(22.0);
        let ok_r = sr.cut_right(24.0);
        let _ = sr.cut_right(4.0);
        text_input_styled(
            ui,
            widget_id(("input", InputTarget::DetailSubtaskRename)),
            sr,
            rbuf,
            "",
            13.0,
            FontWeight::Regular,
            false,
            Action::FocusInput(InputTarget::DetailSubtaskRename),
        );
        icon_button(
            ui,
            widget_id("dp-sub-ren-ok"),
            ok_r,
            icons::CHECK,
            11.0,
            true,
            copy.save,
            Action::CommitRenameSubtask,
        );
        icon_button(
            ui,
            widget_id("dp-sub-ren-cancel"),
            cancel_r,
            icons::CLOSE,
            10.0,
            false,
            copy.cancel,
            Action::CancelRenameSubtask,
        );
    } else {
        let del = sr.cut_right(22.0);
        let nest = sr.cut_right(22.0);
        let edit = sr.cut_right(22.0);
        icon_button(
            ui,
            widget_id(("dp-sub-del", idx)),
            del,
            icons::CLOSE,
            10.0,
            false,
            copy.delete,
            Action::DeleteSubtask(sub.id.clone()),
        );
        icon_button(
            ui,
            widget_id(("dp-sub-nest", idx)),
            nest,
            icons::ADD,
            10.5,
            false,
            if is_vi {
                "Thêm việc con"
            } else {
                "Add child"
            },
            Action::StartAddNestedSubtask(sub.id.clone()),
        );
        icon_button(
            ui,
            widget_id(("dp-sub-edit", idx)),
            edit,
            icons::EDIT,
            10.5,
            false,
            if is_vi { "Đổi tên" } else { "Rename" },
            Action::StartRenameSubtask(sub.id.clone()),
        );
        ui.out.draw.text(
            sr.inset(4.0, 0.0),
            &sub.title,
            TextStyle::new(
                13.0,
                FontWeight::Regular,
                if sub.completed { p.muted } else { p.text },
            )
            .strike(sub.completed),
        );
        ui.add_spot(notoplus_d2d::ui::HitSpot {
            id: row_id,
            rect: sr,
            layer: 0,
            action: Some(Action::StartRenameSubtask(sub.id.clone())),
            alt_action: None,
            hover_action: None,
            cursor: CursorKind::Hand,
            tooltip: None,
            is_text_input: false,
            drag_source: Some(sub.id.clone()),
            drop_target: Some(format!("task-reorder:{}", sub.id)),
        });
    }
    y += 32.0;
    render_subtask_nested_children(ui, state, draft, sub, x, y, w, is_vi)
}

fn render_subtask_nested_children(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    draft: &DetailDraft,
    sub: &TaskRecord,
    x: f32,
    mut y: f32,
    w: f32,
    is_vi: bool,
) -> f32 {
    let pal = ui.palette;
    let copy = copy_for(state.prefs.locale);
    for (cidx, child) in sorted_children(&state.snapshot, &sub.id).iter().enumerate() {
        let mut cr = Rect::new(x + 22.0, y, (w - 22.0).max(60.0), 26.0);
        checkbox_square(
            ui,
            widget_id(("dp-nsub-chk", &sub.id, cidx)),
            cr.cut_left(22.0),
            child.completed,
            pal.none_prio,
            Action::ToggleSubtask(child.id.clone()),
        );
        icon_button(
            ui,
            widget_id(("dp-nsub-del", &sub.id, cidx)),
            cr.cut_right(22.0),
            icons::CLOSE,
            9.5,
            false,
            copy.delete,
            Action::DeleteSubtask(child.id.clone()),
        );
        ui.out.draw.text(
            cr.inset(4.0, 0.0),
            &child.title,
            TextStyle::new(
                12.5,
                FontWeight::Regular,
                if child.completed { pal.muted } else { pal.dim },
            )
            .strike(child.completed),
        );
        y += 28.0;
    }

    if let Some((pid, nbuf)) = &draft.adding_child_for
        && pid == &sub.id
    {
        let mut nr = Rect::new(x + 22.0, y, (w - 22.0).max(60.0), 28.0);
        let ok_r = nr.cut_right(28.0);
        let _ = nr.cut_right(4.0);
        text_input_styled(
            ui,
            widget_id(("input", InputTarget::DetailNestedSub)),
            nr,
            nbuf,
            if is_vi {
                "Việc con..."
            } else {
                "Child subtask..."
            },
            12.5,
            FontWeight::Regular,
            false,
            Action::FocusInput(InputTarget::DetailNestedSub),
        );
        pill_button(
            ui,
            widget_id("dp-nsub-add-ok"),
            ok_r,
            Some(icons::ADD),
            "",
            ButtonTone::Secondary,
            Action::CommitAddNestedSubtask,
        );
        y += 32.0;
    }
    y
}

fn render_detail_tags_section(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    task: &TaskRecord,
    x: f32,
    mut y: f32,
    w: f32,
) -> Rect {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;

    let mut hdr = Rect::new(x, y, w, 22.0);
    ui.out
        .draw
        .icon(hdr.cut_left(16.0), icons::TAG, 12.5, p.muted);
    let _ = hdr.cut_left(6.0);
    ui.out.draw.text(
        hdr,
        copy.nav_tags,
        TextStyle::new(12.0, FontWeight::SemiBold, p.muted),
    );
    y += 26.0;

    let tags = task.tags.as_deref().unwrap_or(&[]);
    if tags.is_empty() {
        // Empty-state [+ Add tag] pill opening DetailPopoverKind::Tags (NO inline text input!)
        let btn = Rect::new(x, y, 108.0, 26.0);
        pill_button(
            ui,
            widget_id("dp-tag-empty-add"),
            btn,
            Some(icons::ADD),
            if is_vi { "Thêm thẻ" } else { "Add tag" },
            ButtonTone::Secondary,
            Action::ToggleDetailPopover(DetailPopoverKind::Tags),
        );
        return btn;
    }

    let mut tx = x;
    for (idx, tag) in tags.iter().enumerate() {
        let clean = tag.trim().trim_start_matches('#');
        let display_tag = format!("#{clean}");
        let tw =
            (ui.measure(&display_tag, 11.5, FontWeight::Medium, false) + 42.0).clamp(56.0, 168.0);
        if tx > x && tx + tw > x + w {
            tx = x;
            y += 28.0;
        }
        let chip = Rect::new(tx, y, tw, 24.0);
        let tint = p.badge_tint(resolve_tag_color(state, clean));
        ui.out.draw.fill_rect(chip, 12.0, tint.alpha(0.16));
        let mut ci = chip.inset(9.0, 0.0);
        let rm = ci.cut_right(14.0);
        ui.out.draw.icon(rm, icons::CLOSE, 8.5, tint);
        ui.click_spot(
            widget_id(("dp-tag-rm", idx)),
            rm,
            Action::RemoveDetailTag(clean.to_string()),
            CursorKind::Hand,
            None,
        );
        let _ = ci.cut_right(4.0);
        ui.out.draw.text(
            ci,
            display_tag,
            TextStyle::new(11.5, FontWeight::Medium, tint),
        );
        tx += tw + 6.0;
    }
    // Trailing circular `+` button opening Tags popover (1:1 GPUI)
    if tx + 26.0 > x + w {
        tx = x;
        y += 28.0;
    }
    let plus_r = Rect::new(tx, y, 24.0, 24.0);
    let pid = widget_id("dp-tag-plus");
    ui.out.draw.circle(
        Point::new(plus_r.cx(), plus_r.cy()),
        12.0,
        Some(if ui.is_hovered(pid) {
            p.card_hover
        } else {
            p.card
        }),
        Some((1.0, p.hairline)),
    );
    ui.out.draw.icon(plus_r, icons::ADD, 10.5, p.dim);
    ui.click_spot(
        pid,
        plus_r,
        Action::ToggleDetailPopover(DetailPopoverKind::Tags),
        CursorKind::Hand,
        Some(if is_vi { "Thêm thẻ" } else { "Add tag" }.to_string()),
    );
    plus_r
}

fn render_detail_attachments_section(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    task: &TaskRecord,
    x: f32,
    mut y: f32,
    w: f32,
) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let atts = task.attachments.as_deref().unwrap_or(&[]);

    let mut hdr = Rect::new(x, y, w, 24.0);
    let add_btn = hdr.cut_right(if is_vi { 98.0 } else { 88.0 });
    ui.out
        .draw
        .icon(hdr.cut_left(16.0), icons::ATTACH, 12.5, p.muted);
    let _ = hdr.cut_left(6.0);
    let lbl = if atts.is_empty() {
        if is_vi {
            "Tệp đính kèm"
        } else {
            "Attachments"
        }
        .to_string()
    } else if is_vi {
        format!("Tệp đính kèm ({})", atts.len())
    } else {
        format!("Attachments ({})", atts.len())
    };
    ui.out.draw.text(
        hdr,
        lbl,
        TextStyle::new(12.0, FontWeight::SemiBold, p.muted),
    );
    pill_button(
        ui,
        widget_id("dp-att-add"),
        add_btn,
        Some(icons::ADD),
        if is_vi { "Thêm tệp" } else { "Add file" },
        ButtonTone::Secondary,
        Action::DetailPickAttachments,
    );
    y += 30.0;

    for (idx, att) in atts.iter().enumerate() {
        let row_r = Rect::new(x, y, w, 36.0);
        let row_id = widget_id(("dp-att-row", idx));
        let bg = if ui.is_hovered(row_id) {
            p.card_hover
        } else {
            p.card
        };
        ui.out.draw.fill_rect(row_r, 8.0, bg);
        ui.out.draw.stroke_rect(row_r, 8.0, 1.0, p.hairline);

        let mut inner = row_r.inset(6.0, 4.0);
        let thumb_r = inner.cut_left(28.0).center(28.0, 28.0);
        draw_attachment_thumb_or_badge(&mut ui.out.draw, thumb_r, att, &state.vault_dir, &p);
        let _ = inner.cut_left(8.0);

        let rm_r = inner.cut_right(22.0);
        icon_button(
            ui,
            widget_id(("dp-att-rm", idx)),
            rm_r,
            icons::CLOSE,
            10.0,
            false,
            if is_vi {
                "Xoá đính kèm"
            } else {
                "Remove attachment"
            },
            Action::DetailRemoveAttachment {
                task_id: task.id.clone(),
                attachment_id: att.id.clone(),
            },
        );
        let is_local = existing_local_attachment_path(&state.vault_dir, att).is_some();
        if !is_local && att.cloud_file_id.is_some() {
            let dl_r = inner.cut_right(20.0);
            ui.out
                .draw
                .icon(dl_r, icons::CLOUD_DOWNLOAD, 12.0, p.accent);
        }
        let name_r = inner.cut_top(16.0);
        ui.out.draw.text(
            name_r,
            &att.name,
            TextStyle::new(12.5, FontWeight::Medium, p.text),
        );
        let meta = if !is_local && att.cloud_file_id.is_some() {
            let hint = if is_vi {
                "Nhấn để tải"
            } else {
                "Click to download"
            };
            format!("{} · {hint}", format_file_size(att.size_bytes))
        } else {
            format_file_size(att.size_bytes)
        };
        ui.out.draw.text(
            inner,
            meta,
            TextStyle::new(10.5, FontWeight::Regular, p.muted),
        );

        ui.click_spot(
            row_id,
            Rect::new(row_r.x, row_r.y, (rm_r.x - row_r.x).max(20.0), row_r.h),
            Action::DetailOpenAttachment {
                task_id: task.id.clone(),
                attachment_id: att.id.clone(),
            },
            CursorKind::Hand,
            Some(att.name.clone()),
        );
        y += 40.0;
    }
}

fn render_detail_header(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    task: &TaskRecord,
    rect: Rect,
) -> (Rect, Rect, Rect, Rect, Rect) {
    let p = ui.palette;
    ui.out.draw.line(
        Point::new(rect.x, rect.bottom()),
        Point::new(rect.right(), rect.bottom()),
        1.0,
        p.hairline,
    );
    let mut row = rect.inset(12.0, 0.0);
    let chk = row.cut_left(24.0);
    checkbox_square(
        ui,
        widget_id("dp-hdr-chk"),
        chk,
        task.completed,
        priority_ring_color(&p, task.priority.unwrap_or(Priority::None)),
        Action::ToggleTaskComplete(task.id.clone()),
    );
    let _ = row.cut_left(6.0);

    let (date_lbl, has_date) = format_date_pill(state, task);
    let dw = (ui.measure(&date_lbl, 12.5, FontWeight::Medium, true) + 32.0).min(138.0);
    let date_r = row.cut_left(dw).center(dw, 30.0);
    let date_id = widget_id("dp-hdr-date");
    if state.detail_popover == Some(DetailPopoverKind::Date) || ui.is_hovered(date_id) {
        ui.out.draw.fill_rect(date_r, 6.0, p.glow);
    }
    let mut di = date_r.inset(6.0, 0.0);
    ui.out.draw.icon(
        di.cut_left(16.0),
        icons::CALENDAR,
        13.0,
        if has_date { p.accent } else { p.muted },
    );
    let _ = di.cut_left(4.0);
    ui.out.draw.text(
        di,
        date_lbl,
        TextStyle::new(
            12.5,
            FontWeight::Medium,
            if has_date { p.accent } else { p.muted },
        )
        .tabular(),
    );
    ui.click_spot(
        date_id,
        date_r,
        Action::ToggleDetailPopover(DetailPopoverKind::Date),
        CursorKind::Hand,
        None,
    );

    let _ = row.cut_left(2.0);
    let time_ms = task.scheduled_date.or(task.due_date);
    let has_time =
        time_ms.is_some_and(|ms| task.has_time.unwrap_or(false) || has_explicit_time(ms));
    let time_r = row.cut_left(30.0).center(30.0, 30.0);
    let time_tip = if let Some(ms) = time_ms.filter(|_| has_time) {
        let (h, m) = local_hh_mm(ms);
        format!("{h:02}:{m:02}")
    } else if state.prefs.locale == LocaleMode::Vi {
        "Chọn giờ".to_string()
    } else {
        "Select time".to_string()
    };
    icon_button(
        ui,
        widget_id("dp-hdr-time"),
        time_r,
        icons::CLOCK,
        13.5,
        has_time || state.detail_popover == Some(DetailPopoverKind::Time),
        &time_tip,
        Action::ToggleDetailPopover(DetailPopoverKind::Time),
    );

    let (dur_r, rem_r, prio_r) = render_detail_header_actions(ui, state, task, &mut row);

    // Remaining center gap acts as window drag caption (1:1 GPUI)
    if row.w > 8.0 {
        ui.add_caption(row);
    }
    (date_r, time_r, dur_r, rem_r, prio_r)
}

fn render_detail_header_actions(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    task: &TaskRecord,
    row: &mut Rect,
) -> (Rect, Rect, Rect) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let close_r = row.cut_right(32.0).center(32.0, 32.0);
    icon_button(
        ui,
        widget_id("dp-hdr-close"),
        close_r,
        icons::CLOSE,
        13.0,
        false,
        copy.cancel,
        Action::CloseDetailDrawer,
    );
    let _ = row.cut_right(2.0);
    let prio_r = row.cut_right(32.0).center(32.0, 32.0);
    let prio = task.priority.unwrap_or(Priority::None);
    let prio_id = widget_id("dp-hdr-prio");
    if state.detail_popover == Some(DetailPopoverKind::Priority) || ui.is_hovered(prio_id) {
        ui.out.draw.fill_rect(prio_r, 7.0, p.glow);
    }
    ui.out.draw.icon(
        prio_r,
        icons::FLAG,
        14.0,
        if prio == Priority::None {
            p.muted
        } else {
            priority_ring_color(&p, prio)
        },
    );
    ui.click_spot(
        prio_id,
        prio_r,
        Action::ToggleDetailPopover(DetailPopoverKind::Priority),
        CursorKind::Hand,
        Some(copy.detail_priority.to_string()),
    );
    let _ = row.cut_right(2.0);
    let rem_r = row.cut_right(32.0).center(32.0, 32.0);
    let has_rem = task.reminders.as_deref().is_some_and(|r| !r.is_empty());
    let has_alarm = task
        .reminders
        .as_deref()
        .is_some_and(|r| r.iter().any(|x| x.is_alarm.unwrap_or(false)));
    icon_button(
        ui,
        widget_id("dp-hdr-rem"),
        rem_r,
        if has_alarm { icons::ALARM } else { icons::BELL },
        14.0,
        has_rem || state.detail_popover == Some(DetailPopoverKind::Reminder),
        copy.detail_reminder,
        Action::ToggleDetailPopover(DetailPopoverKind::Reminder),
    );
    let _ = row.cut_right(2.0);
    let dur_r = row.cut_right(32.0).center(32.0, 32.0);
    icon_button(
        ui,
        widget_id("dp-hdr-dur"),
        dur_r,
        icons::HOURGLASS,
        14.0,
        task.duration.is_some() || state.detail_popover == Some(DetailPopoverKind::Duration),
        if state.prefs.locale == LocaleMode::Vi {
            "Thời lượng"
        } else {
            "Duration"
        },
        Action::ToggleDetailPopover(DetailPopoverKind::Duration),
    );
    (dur_r, rem_r, prio_r)
}

fn render_detail_footer(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    task: &TaskRecord,
    rect: Rect,
) -> (Rect, Rect, Rect) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    ui.out.draw.line(
        Point::new(rect.x, rect.y),
        Point::new(rect.right(), rect.y),
        1.0,
        p.hairline,
    );
    let mut row = rect.inset(14.0, 0.0);

    let proj = task
        .project_id
        .as_deref()
        .and_then(|pid| state.snapshot.projects.iter().find(|pr| pr.id == pid));
    let proj_lbl = proj.map_or(copy.no_project, |pr| pr.name.as_str());
    let proj_col = proj
        .and_then(|pr| pr.color.as_deref())
        .and_then(Color::from_hex)
        .map_or(p.muted, |c| p.badge_tint(c));
    let proj_ico = proj.map_or(icons::INBOX, |pr| {
        icons::project_icon_glyph(pr.icon.as_deref())
    });
    let pw = (ui.measure(proj_lbl, 12.5, FontWeight::Medium, false) + 46.0).min(192.0);
    let pr = row.cut_left(pw).center(pw, 30.0);
    ui.out.draw.fill_rect(
        pr,
        7.0,
        if proj.is_some() {
            proj_col.alpha(0.16)
        } else {
            p.card
        },
    );
    let mut pi = pr.inset(8.0, 0.0);
    ui.out
        .draw
        .icon(pi.cut_left(16.0), proj_ico, 13.0, proj_col);
    let _ = pi.cut_left(4.0);
    ui.out.draw.text(
        pi,
        proj_lbl,
        TextStyle::new(
            12.5,
            FontWeight::Medium,
            if proj.is_some() { p.text } else { p.muted },
        ),
    );
    ui.click_spot(
        widget_id("dp-ftr-proj"),
        pr,
        Action::ToggleDetailPopover(DetailPopoverKind::Project),
        CursorKind::Hand,
        None,
    );

    let more_r = row.cut_right(30.0).center(30.0, 30.0);
    icon_button(
        ui,
        widget_id("dp-ftr-more"),
        more_r,
        icons::MORE,
        15.0,
        state.detail_popover == Some(DetailPopoverKind::MoreMenu),
        copy.detail_title,
        Action::ToggleDetailPopover(DetailPopoverKind::MoreMenu),
    );
    let _ = row.cut_right(4.0);
    let rep_r = if let Some(cfg) = &task.repeat_config {
        let rep_s = format_repeat_summary(cfg, state.prefs.locale);
        let rw = (ui.measure(&rep_s, 11.5, FontWeight::Medium, false) + 38.0).min(148.0);
        let rr = row.cut_right(rw).center(rw, 28.0);
        ui.out.draw.fill_rect(rr, 7.0, p.accent_soft);
        let mut ri = rr.inset(6.0, 0.0);
        ui.out
            .draw
            .icon(ri.cut_left(14.0), icons::REPEAT, 12.0, p.accent);
        let _ = ri.cut_left(4.0);
        ui.out.draw.text(
            ri,
            rep_s,
            TextStyle::new(11.5, FontWeight::Medium, p.accent),
        );
        ui.click_spot(
            widget_id("dp-ftr-rep"),
            rr,
            Action::ToggleDetailPopover(DetailPopoverKind::Repeat),
            CursorKind::Hand,
            None,
        );
        rr
    } else {
        let rr = row.cut_right(30.0).center(30.0, 30.0);
        icon_button(
            ui,
            widget_id("dp-ftr-rep"),
            rr,
            icons::REPEAT,
            14.0,
            state.detail_popover == Some(DetailPopoverKind::Repeat),
            copy.detail_repeat,
            Action::ToggleDetailPopover(DetailPopoverKind::Repeat),
        );
        rr
    };
    (pr, rep_r, more_r)
}

fn render_detail_popover(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    task: &TaskRecord,
    kind: DetailPopoverKind,
    anchors: &DetailAnchors,
    viewport: Rect,
) {
    match kind {
        DetailPopoverKind::Date => {
            render_schedule_calendar_popover(
                ui,
                state,
                PickerOwner::Detail,
                anchors.date,
                viewport,
                false,
            );
        }
        DetailPopoverKind::Time => {
            render_time_picker_popover(
                ui,
                state,
                PickerOwner::Detail,
                anchors.time,
                viewport,
                false,
            );
        }
        DetailPopoverKind::Duration => {
            render_duration_popover(
                ui,
                state,
                PickerOwner::Detail,
                anchors.duration,
                viewport,
                false,
            );
        }
        DetailPopoverKind::Reminder => {
            render_reminder_popover(
                ui,
                state,
                PickerOwner::Detail,
                anchors.reminder,
                viewport,
                false,
            );
        }
        DetailPopoverKind::Priority => {
            render_priority_popover(
                ui,
                state,
                PickerOwner::Detail,
                anchors.priority,
                viewport,
                false,
            );
        }
        DetailPopoverKind::Repeat => {
            render_repeat_popover(
                ui,
                state,
                PickerOwner::Detail,
                anchors.repeat,
                viewport,
                true,
            );
        }
        DetailPopoverKind::Tags => {
            render_tags_popover(
                ui,
                state,
                PickerOwner::Detail,
                anchors.tags,
                viewport,
                false,
            );
        }
        DetailPopoverKind::Project => {
            render_project_popover(
                ui,
                state,
                PickerOwner::Detail,
                anchors.project,
                viewport,
                true,
            );
        }
        DetailPopoverKind::MoreMenu => {
            render_detail_more_menu(ui, state, task, anchors.more, viewport);
        }
    }
}

fn render_detail_more_menu(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    task: &TaskRecord,
    anchor: Rect,
    viewport: Rect,
) {
    let p = ui.palette;
    let copy = copy_for(state.prefs.locale);
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let cancel_lbl = if task.is_cancelled() {
        if is_vi { "Khôi phục" } else { "Restore" }
    } else {
        copy.nav_wont_do
    };
    let cancel_ico = if task.is_cancelled() {
        icons::UNDO
    } else {
        icons::CANCEL_CIRCLE
    };
    let top_items = [
        (
            icons::TAG,
            copy.nav_tags,
            true,
            Action::ToggleDetailPopover(DetailPopoverKind::Tags),
        ),
        (
            icons::COPY,
            copy.duplicate,
            false,
            Action::DuplicateTask(task.id.clone()),
        ),
        (
            cancel_ico,
            cancel_lbl,
            false,
            Action::ToggleTaskCancel(task.id.clone()),
        ),
    ];
    let h = 3.0 * 32.0 + 11.0 + 32.0 + 16.0;
    let pop =
        Rect::new(anchor.right() - 208.0, anchor.y - h - 8.0, 208.0, h).clamp_to(viewport, 12.0);
    draw_popover_surface(ui, pop);
    let mut inner = pop.inset(8.0, 8.0);
    for (idx, (ico, lbl, chevron, act)) in top_items.into_iter().enumerate() {
        let r = inner.cut_top(30.0);
        let id = widget_id(("dp-more-opt", idx));
        if ui.is_hovered(id) {
            ui.out.draw.fill_rect(r, 6.0, p.glow);
        }
        let mut ri = r.inset(8.0, 0.0);
        ui.out.draw.icon(ri.cut_left(18.0), ico, 13.0, p.dim);
        let _ = ri.cut_left(6.0);
        if chevron {
            ui.out
                .draw
                .icon(ri.cut_right(14.0), icons::CHEVRON_RIGHT, 10.0, p.muted);
        }
        ui.out
            .draw
            .text(ri, lbl, TextStyle::new(12.5, FontWeight::Regular, p.text));
        ui.click_spot(id, r, act, CursorKind::Hand, None);
        let _ = inner.cut_top(2.0);
    }
    let _ = inner.cut_top(3.0);
    ui.out.draw.line(
        Point::new(inner.x + 4.0, inner.y),
        Point::new(inner.right() - 4.0, inner.y),
        1.0,
        p.hairline,
    );
    let _ = inner.cut_top(6.0);
    let del_r = inner.cut_top(30.0);
    let del_id = widget_id("dp-more-del");
    if ui.is_hovered(del_id) {
        ui.out.draw.fill_rect(del_r, 6.0, p.danger.alpha(0.16));
    }
    let mut di = del_r.inset(8.0, 0.0);
    ui.out
        .draw
        .icon(di.cut_left(18.0), icons::DELETE, 13.0, p.danger);
    let _ = di.cut_left(6.0);
    ui.out.draw.text(
        di,
        copy.delete,
        TextStyle::new(12.5, FontWeight::Medium, p.danger),
    );
    ui.click_spot(
        del_id,
        del_r,
        Action::RequestDeleteTask(task.id.clone()),
        CursorKind::Hand,
        None,
    );
}
