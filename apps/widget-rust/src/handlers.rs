use crate::actions::{ActiveOverlay, WidgetAction, WidgetInput};
use crate::app_state::{AppState, DetailDraft, ReminderPreset};
use crate::delegate::WidgetApp;
use crate::quick_add::{QaSubPopover, shift_naive_month};
use chrono::{Days, Local};
use notoplus_d2d::backend::window::WindowHandle;
use notoplus_domain::filters::active_projects;
use notoplus_domain::models::{
    GLASS_TINT_MAX, GLASS_TINT_MIN, UI_ZOOM_MAX, UI_ZOOM_MIN, WidgetViewMode,
};
use notoplus_domain::tasks_ops::{
    add_attachment_to_task_in_snapshot, parse_task_description_display,
};
use notoplus_platform as platform;
use notoplus_storage::{
    delete_attachment_file, store_attachment_bytes, store_attachment_from_path,
};
use std::path::{Path, PathBuf};

fn widget_vault_dir(app: &WidgetApp) -> PathBuf {
    app.state.workspace.tasks_path.parent().map_or_else(
        || app.state.workspace.base_local_data_dir.clone(),
        Path::to_path_buf,
    )
}

pub(crate) fn sync_bufs_to_quick_add(app: &mut WidgetApp) {
    app.quick_add.title = app.buf(WidgetInput::QaTitle).text().to_string();
    app.quick_add.description = app.buf(WidgetInput::QaDesc).text().to_string();
    app.quick_add.new_subtask_title = app.buf(WidgetInput::QaSubtask).text().to_string();
    app.quick_add.duration_custom_input = app.buf(WidgetInput::QaDurationCustom).text().to_string();
    app.quick_add.tag_search = app.buf(WidgetInput::QaTagSearch).text().to_string();
    app.quick_add.project_search = app.buf(WidgetInput::QaProjSearch).text().to_string();
}

pub(crate) fn sync_quick_add_to_bufs(app: &mut WidgetApp) {
    let title = app.quick_add.title.clone();
    let desc = app.quick_add.description.clone();
    let sub = app.quick_add.new_subtask_title.clone();
    let dur_s = app.quick_add.duration_custom_input.clone();
    let tag_s = app.quick_add.tag_search.clone();
    let proj_s = app.quick_add.project_search.clone();
    app.buf_mut(WidgetInput::QaTitle).set_text(title);
    app.buf_mut(WidgetInput::QaDesc).set_text(desc);
    app.buf_mut(WidgetInput::QaSubtask).set_text(sub);
    app.buf_mut(WidgetInput::QaDurationCustom).set_text(dur_s);
    app.buf_mut(WidgetInput::QaTagSearch).set_text(tag_s);
    app.buf_mut(WidgetInput::QaProjSearch).set_text(proj_s);
}

pub(crate) fn open_task_detail(app: &mut WidgetApp, task_id: &str) {
    let Some(task) = app
        .state
        .snapshot
        .tasks
        .iter()
        .find(|t| t.id == task_id)
        .cloned()
    else {
        return;
    };
    app.state.active_detail_id = Some(task.id.clone());
    app.state.show_delete_confirm = false;
    let (d_str, t_str) = AppState::task_date_time_strings(&task);
    let desc = task
        .description
        .as_deref()
        .map_or_default(parse_task_description_display);
    app.buf_mut(WidgetInput::DetailTitle)
        .set_text(task.title.clone());
    app.buf_mut(WidgetInput::DetailDesc).set_text(desc);
    app.buf_mut(WidgetInput::DetailDate).set_text(d_str);
    app.buf_mut(WidgetInput::DetailTime).set_text(t_str);
    app.buf_mut(WidgetInput::DetailSubtask)
        .set_text(String::new());
    app.detail_priority = task.priority.unwrap_or_default();
    app.detail_project_id.clone_from(&task.project_id);
    app.detail_reminder = ReminderPreset::from_task(&task);
    app.detail_repeat_unit = task.repeat_config.as_ref().map(|r| r.repeat_unit);
    app.detail_repeat_interval = task
        .repeat_config
        .as_ref()
        .map_or(1, |r| r.repeat_interval.max(1));
    app.detail_is_lunar = task
        .repeat_config
        .as_ref()
        .and_then(|r| r.calendar_type.as_deref())
        .is_some_and(|c| c.eq_ignore_ascii_case("lunar"));
    app.overlay = ActiveOverlay::Detail;
    app.focus_input(Some(WidgetInput::DetailTitle));
}

pub(crate) fn apply_action(app: &mut WidgetApp, action: &WidgetAction, handle: &WindowHandle) {
    let now_ms = Local::now().timestamp_millis();
    match action {
        WidgetAction::None => {}
        WidgetAction::DismissOverlay => {
            app.overlay = ActiveOverlay::None;
            app.state.active_detail_id = None;
            app.state.show_delete_confirm = false;
            app.focus_input(None);
        }
        WidgetAction::FocusInput(target) => app.focus_input(Some(*target)),
        WidgetAction::ToggleModeMenu => {
            app.quick_add.modal_open = false;
            app.overlay = if app.overlay == ActiveOverlay::ModeMenu {
                ActiveOverlay::None
            } else {
                ActiveOverlay::ModeMenu
            };
            app.focus_input(None);
        }
        WidgetAction::ToggleSettings => {
            app.quick_add.modal_open = false;
            app.overlay = if app.overlay == ActiveOverlay::Settings {
                ActiveOverlay::None
            } else {
                ActiveOverlay::Settings
            };
            app.focus_input(None);
        }
        WidgetAction::SelectViewMode(mode) => {
            app.state.config.view_mode = *mode;
            if *mode != WidgetViewMode::Project {
                app.state.config.selected_project_id = None;
            }
            app.overlay = ActiveOverlay::None;
            app.queue_save_config();
        }
        WidgetAction::SelectProjectView(pid) => {
            app.state.config.view_mode = WidgetViewMode::Project;
            app.state.config.selected_project_id = Some(pid.clone());
            app.overlay = ActiveOverlay::None;
            app.queue_save_config();
        }
        WidgetAction::SelectDate(d) => {
            app.state.selected_date = *d;
            app.state.next_task_index = 0;
        }
        WidgetAction::ShiftWeek(delta_days) => {
            if *delta_days >= 0 {
                let d = u64::try_from(*delta_days).unwrap_or(7);
                if let Some(next) = app.state.selected_date.checked_add_days(Days::new(d)) {
                    app.state.selected_date = next;
                }
            } else {
                let d = delta_days.unsigned_abs();
                if let Some(next) = app.state.selected_date.checked_sub_days(Days::new(d)) {
                    app.state.selected_date = next;
                }
            }
            app.state.next_task_index = 0;
        }
        WidgetAction::ShiftMonth(delta_months) => {
            app.state.selected_date = shift_naive_month(app.state.selected_date, *delta_months);
            app.state.next_task_index = 0;
        }
        WidgetAction::StepNextTask(delta) => {
            if *delta >= 0 {
                app.state.next_task_index = app
                    .state
                    .next_task_index
                    .wrapping_add(usize::try_from(*delta).unwrap_or(1));
            } else {
                app.state.next_task_index = app
                    .state
                    .next_task_index
                    .saturating_sub(delta.unsigned_abs());
            }
        }
        WidgetAction::JumpToday => app.state.selected_date = Local::now().date_naive(),
        WidgetAction::ToggleCompletedSection => {
            app.state.is_completed_expanded = !app.state.is_completed_expanded;
        }
        WidgetAction::ToggleTask(id) => {
            if app.state.toggle_task(id, now_ms).is_ok() {
                app.queue_save_tasks();
            }
        }
        WidgetAction::OpenDetail(id) => open_task_detail(app, id),
        WidgetAction::ToggleHabit(id) => {
            if app.state.toggle_habit(id, now_ms).is_ok() {
                app.queue_save_tasks();
            }
        }
        WidgetAction::IncrementHabit(id, delta) => {
            if app.state.increment_habit(id, *delta, now_ms).is_ok() {
                app.queue_save_tasks();
            }
        }
        WidgetAction::SkipHabit(id) => {
            if app.state.skip_habit(id, now_ms).is_ok() {
                app.queue_save_tasks();
            }
        }
        _ => {
            if !apply_detail_action(app, action, now_ms)
                && !apply_quick_add_action(app, action, now_ms)
            {
                apply_settings_action(app, action, handle);
            }
        }
    }
}

fn apply_detail_action(app: &mut WidgetApp, action: &WidgetAction, now_ms: i64) -> bool {
    match action {
        WidgetAction::DetailSetPriority(prio) => app.detail_priority = *prio,
        WidgetAction::DetailCycleProject => {
            let projects = active_projects(&app.state.snapshot);
            if projects.is_empty() {
                app.detail_project_id = None;
            } else {
                let cur_idx = app
                    .detail_project_id
                    .as_deref()
                    .and_then(|pid| projects.iter().position(|p| p.id == pid));
                app.detail_project_id = match cur_idx {
                    None => Some(projects[0].id.clone()),
                    Some(i) if i + 1 < projects.len() => Some(projects[i + 1].id.clone()),
                    Some(_) => None,
                };
            }
        }
        WidgetAction::DetailSetDatePreset(kind) => {
            let today = Local::now().date_naive();
            let next = match kind {
                0 => Some(today),
                1 => today.checked_add_days(Days::new(1)),
                2 => today.checked_add_days(Days::new(7)),
                _ => None,
            };
            let s = next.map_or_else(String::new, |d| d.format("%Y-%m-%d").to_string());
            app.buf_mut(WidgetInput::DetailDate).set_text(s);
            if next.is_none() {
                app.buf_mut(WidgetInput::DetailTime).set_text(String::new());
            }
        }
        WidgetAction::DetailSetReminder(rem) => app.detail_reminder = *rem,
        WidgetAction::DetailSetRepeatUnit(unit) => app.detail_repeat_unit = *unit,
        WidgetAction::DetailToggleLunar => app.detail_is_lunar = !app.detail_is_lunar,
        WidgetAction::DetailToggleSubtask(id) => {
            if app.state.toggle_subtask(id, now_ms).is_ok() {
                app.queue_save_tasks();
            }
        }
        WidgetAction::DetailDeleteSubtask(id) => {
            if app.state.delete_subtask(id, now_ms).is_ok() {
                app.queue_save_tasks();
            }
        }
        WidgetAction::DetailAddSubtask => {
            if let Some(pid) = app.state.active_detail_id.clone() {
                let txt = app.buf(WidgetInput::DetailSubtask).text().to_string();
                if app.state.add_subtask(&pid, &txt, now_ms) {
                    app.buf_mut(WidgetInput::DetailSubtask)
                        .set_text(String::new());
                    app.queue_save_tasks();
                }
            }
        }
        WidgetAction::DetailRequestDelete => app.state.show_delete_confirm = true,
        WidgetAction::DetailCancelDelete => app.state.show_delete_confirm = false,
        WidgetAction::DetailConfirmDelete(series) => {
            if app.state.delete_active_detail(*series, now_ms).is_ok() {
                app.overlay = ActiveOverlay::None;
                app.focus_input(None);
                app.queue_save_tasks();
            }
        }
        WidgetAction::DetailSave => {
            if let Some(task_id) = app.state.active_detail_id.clone() {
                let draft = DetailDraft {
                    task_id,
                    title: app.buf(WidgetInput::DetailTitle).text().to_string(),
                    description: app.buf(WidgetInput::DetailDesc).text().to_string(),
                    date_str: app.buf(WidgetInput::DetailDate).text().to_string(),
                    time_str: app.buf(WidgetInput::DetailTime).text().to_string(),
                    priority: app.detail_priority,
                    project_id: app.detail_project_id.clone(),
                    reminder_preset: app.detail_reminder,
                    repeat_unit: app.detail_repeat_unit,
                    repeat_interval: app.detail_repeat_interval,
                    is_lunar: app.detail_is_lunar,
                };
                if app.state.save_task_detail(&draft, now_ms).is_ok() {
                    app.overlay = ActiveOverlay::None;
                    app.state.active_detail_id = None;
                    app.focus_input(None);
                    app.queue_save_tasks();
                }
            }
        }
        _ => return false,
    }
    true
}

fn apply_quick_add_action(app: &mut WidgetApp, action: &WidgetAction, now_ms: i64) -> bool {
    if apply_qa_schedule_and_time(app, action) {
        return true;
    }
    apply_qa_props_and_submit(app, action, now_ms)
}

fn apply_qa_schedule_and_time(app: &mut WidgetApp, action: &WidgetAction) -> bool {
    match action {
        WidgetAction::QaToggleOpen => {
            if app.quick_add.modal_open {
                app.quick_add.modal_open = false;
                app.quick_add.active_sub = QaSubPopover::None;
                app.focus_input(None);
            } else {
                app.overlay = ActiveOverlay::None;
                app.quick_add.open_for_context(
                    app.state.config.view_mode,
                    app.state.selected_date,
                    app.state.config.selected_project_id.as_deref(),
                );
                sync_quick_add_to_bufs(app);
                app.focus_input(Some(WidgetInput::QaTitle));
            }
        }
        WidgetAction::QaClose => {
            app.quick_add.modal_open = false;
            app.quick_add.active_sub = QaSubPopover::None;
            app.focus_input(None);
        }
        WidgetAction::QaToggleSub(sub) => {
            app.quick_add.toggle_sub(*sub);
            match app.quick_add.active_sub {
                QaSubPopover::Duration => app.focus_input(Some(WidgetInput::QaDurationCustom)),
                QaSubPopover::Tags => app.focus_input(Some(WidgetInput::QaTagSearch)),
                QaSubPopover::Project => app.focus_input(Some(WidgetInput::QaProjSearch)),
                QaSubPopover::None => app.focus_input(Some(WidgetInput::QaTitle)),
                _ => app.focus_input(None),
            }
        }
        WidgetAction::QaCloseSub => {
            app.quick_add.active_sub = QaSubPopover::None;
            app.focus_input(Some(WidgetInput::QaTitle));
        }
        WidgetAction::QaApplyTokenHint { kind, value, id } => {
            sync_bufs_to_quick_add(app);
            app.quick_add.apply_token_hint(*kind, value, id);
            sync_quick_add_to_bufs(app);
            app.focus_input(Some(WidgetInput::QaTitle));
        }
        WidgetAction::QaDateShortcut(kind) => app.quick_add.apply_date_shortcut(*kind),
        WidgetAction::QaCalShiftMonth(delta) => {
            app.quick_add.cal_anchor_month =
                shift_naive_month(app.quick_add.cal_anchor_month, *delta);
        }
        WidgetAction::QaSelectDate(d) => app.quick_add.select_calendar_day(*d),
        WidgetAction::QaToggleMultiDay => app.quick_add.toggle_multi_day(),
        WidgetAction::QaClearDate => app.quick_add.clear_date(),
        WidgetAction::QaTimeSelectMinutes(v) => app.quick_add.time_selecting_minutes = *v,
        WidgetAction::QaTimeSetPm(pm) => app.quick_add.set_time_am_pm(*pm),
        WidgetAction::QaTimePickHour12(h12) => app.quick_add.pick_time_hour12(*h12),
        WidgetAction::QaTimePickMinute(min) => app.quick_add.pick_time_minute(*min),
        WidgetAction::QaTimeToggleKeyboard => {
            if app.quick_add.time_keyboard_mode {
                let (cur_h, _) = app.quick_add.time_hhmm.unwrap_or((9, 0));
                let hh_txt = app.buf(WidgetInput::QaTimeHh).text().to_string();
                let mm_txt = app.buf(WidgetInput::QaTimeMm).text().to_string();
                if let Some(parsed) = notoplus_d2d::clock_dial::parse_manual_time_inputs(
                    &hh_txt,
                    &mm_txt,
                    cur_h >= 12,
                ) {
                    app.quick_add.time_hhmm = Some(parsed);
                }
                app.quick_add.time_keyboard_mode = false;
                app.focus_input(None);
            } else {
                let (cur_h, cur_m) = app.quick_add.time_hhmm.unwrap_or((9, 0));
                let (h12, _) = notoplus_d2d::clock_dial::h24_to_12(cur_h);
                app.buf_mut(WidgetInput::QaTimeHh)
                    .set_text(format!("{h12:02}"));
                app.buf_mut(WidgetInput::QaTimeMm)
                    .set_text(format!("{cur_m:02}"));
                app.quick_add.time_keyboard_mode = true;
                app.focus_input(Some(WidgetInput::QaTimeHh));
            }
        }
        WidgetAction::QaTimeConfirm => {
            let (cur_h, cur_m) = app.quick_add.time_hhmm.unwrap_or((9, 0));
            if app.quick_add.time_keyboard_mode {
                let hh_txt = app.buf(WidgetInput::QaTimeHh).text().to_string();
                let mm_txt = app.buf(WidgetInput::QaTimeMm).text().to_string();
                let parsed = notoplus_d2d::clock_dial::parse_manual_time_inputs(
                    &hh_txt,
                    &mm_txt,
                    cur_h >= 12,
                )
                .unwrap_or((cur_h, cur_m));
                app.quick_add.time_hhmm = Some(parsed);
            } else if app.quick_add.time_hhmm.is_none() {
                app.quick_add.time_hhmm = Some((cur_h, cur_m));
            }
            app.quick_add.time_keyboard_mode = false;
            app.quick_add.active_sub = QaSubPopover::None;
            app.focus_input(Some(WidgetInput::QaTitle));
        }
        WidgetAction::QaClearTime => {
            app.quick_add.time_hhmm = None;
            app.quick_add.time_keyboard_mode = false;
            app.quick_add.active_sub = QaSubPopover::None;
        }
        WidgetAction::QaSetDuration(mins) => {
            app.quick_add.duration_mins = *mins;
            if mins.is_none() {
                app.quick_add.active_sub = QaSubPopover::None;
            }
        }
        WidgetAction::QaSetDurationUnit(unit) => app.quick_add.duration_unit = *unit,
        WidgetAction::QaApplyCustomDuration => {
            sync_bufs_to_quick_add(app);
            app.quick_add.apply_custom_duration();
            app.focus_input(Some(WidgetInput::QaTitle));
        }
        _ => return false,
    }
    true
}

fn apply_qa_props_and_submit(app: &mut WidgetApp, action: &WidgetAction, now_ms: i64) -> bool {
    match action {
        WidgetAction::QaSetPriority(prio) => {
            app.quick_add.priority = *prio;
            app.quick_add.active_sub = QaSubPopover::None;
        }
        WidgetAction::QaToggleReminderOffset(off) => app.quick_add.toggle_reminder_offset(*off),
        WidgetAction::QaToggleReminderConstant => {
            app.quick_add.reminder_constant = !app.quick_add.reminder_constant;
        }
        WidgetAction::QaClearReminders => {
            app.quick_add.reminder_offsets.clear();
            app.quick_add.reminder_constant = false;
        }
        WidgetAction::QaToggleTag(name) => app.quick_add.toggle_tag(name),
        WidgetAction::QaCreateTag => {
            sync_bufs_to_quick_add(app);
            if app.quick_add.create_tag_in_state(&mut app.state, now_ms) {
                sync_quick_add_to_bufs(app);
                app.queue_save_tasks();
            }
        }
        WidgetAction::QaSelectRepeatPreset(idx) => {
            app.quick_add.apply_repeat_preset(*idx);
            if *idx == 0 {
                app.quick_add.active_sub = QaSubPopover::None;
            }
        }
        WidgetAction::QaAdjustRepeatInterval(delta) => {
            let cur = i32::try_from(app.quick_add.repeat_interval).unwrap_or(1);
            app.quick_add.repeat_interval = u32::try_from((cur + delta).clamp(1, 99)).unwrap_or(1);
        }
        WidgetAction::QaSetRepeatLunar(v) => app.quick_add.repeat_is_lunar = *v,
        WidgetAction::QaToggleSubtasksArea => {
            let has_text = !app.buf(WidgetInput::QaSubtask).text().trim().is_empty();
            if app.quick_add.show_subtasks_area && !has_text {
                app.quick_add.show_subtasks_area = false;
            } else {
                app.quick_add.show_subtasks_area = true;
                app.focus_input(Some(WidgetInput::QaSubtask));
            }
        }
        WidgetAction::QaAddSubtask => {
            sync_bufs_to_quick_add(app);
            app.quick_add.add_subtask_draft();
            sync_quick_add_to_bufs(app);
        }
        WidgetAction::QaToggleSubtask(id) => app.quick_add.toggle_subtask_draft(id),
        WidgetAction::QaRemoveSubtask(id) => app.quick_add.remove_subtask_draft(id),
        WidgetAction::QaPickAttachments => {
            let is_vi = app.state.config.locale == notoplus_domain::models::LocaleMode::Vi;
            let title = if is_vi {
                "Chọn tệp đính kèm"
            } else {
                "Select attachment files"
            };
            if let Ok(paths) = platform::pick_attachment_files(title, None) {
                let vault = widget_vault_dir(app);
                for src in paths {
                    match store_attachment_from_path(&vault, &src, now_ms) {
                        Ok((rec, _)) => app.quick_add.attachments.push(rec),
                        Err(err) => log::warn!("Widget failed storing attachment: {err}"),
                    }
                }
            }
        }
        WidgetAction::QaRemoveAttachment(att_id) => {
            if let Some(pos) = app
                .quick_add
                .attachments
                .iter()
                .position(|a| a.id == *att_id)
            {
                let rem = app.quick_add.attachments.remove(pos);
                let _ = delete_attachment_file(&widget_vault_dir(app), &rem);
            }
        }
        WidgetAction::PasteClipboardAttachment => {
            paste_clipboard_attachments(app, now_ms);
        }
        WidgetAction::QaToggleNlp => app.quick_add.nlp_enabled = !app.quick_add.nlp_enabled,
        WidgetAction::QaSelectProject(pid) => {
            app.quick_add.project_id.clone_from(pid);
            app.quick_add.active_sub = QaSubPopover::None;
            app.focus_input(Some(WidgetInput::QaTitle));
        }
        WidgetAction::QaPickNewProjectColor(hex) => {
            app.quick_add.new_project_color.clone_from(hex);
        }
        WidgetAction::QaCreateProject => {
            sync_bufs_to_quick_add(app);
            if app
                .quick_add
                .create_project_in_state(&mut app.state, now_ms)
            {
                sync_quick_add_to_bufs(app);
                app.focus_input(Some(WidgetInput::QaTitle));
                app.queue_save_tasks();
            }
        }
        WidgetAction::QaReset => {
            let vault = widget_vault_dir(app);
            for att in &app.quick_add.attachments {
                let _ = delete_attachment_file(&vault, att);
            }
            app.quick_add.reset(true);
            sync_quick_add_to_bufs(app);
            app.focus_input(Some(WidgetInput::QaTitle));
        }
        WidgetAction::QaSubmit => {
            sync_bufs_to_quick_add(app);
            if app.quick_add.submit_into_state(&mut app.state, now_ms) {
                sync_quick_add_to_bufs(app);
                app.focus_input(None);
                app.queue_save_tasks();
            }
        }
        _ => return false,
    }
    true
}

fn paste_clipboard_attachments(app: &mut WidgetApp, now_ms: i64) {
    let to_qa = app.quick_add.modal_open;
    let detail_tid = (!to_qa && app.overlay == ActiveOverlay::Detail)
        .then(|| app.state.active_detail_id.clone())
        .flatten();
    if !to_qa && detail_tid.is_none() {
        return;
    }
    let vault = widget_vault_dir(app);
    let records = if let Some(img) = platform::read_clipboard_image_png() {
        match store_attachment_bytes(
            &vault,
            &img.file_name,
            Some("image/png"),
            &img.png_bytes,
            now_ms,
        ) {
            Ok((rec, _)) => vec![rec],
            Err(err) => {
                log::warn!("Widget failed storing clipboard image: {err}");
                Vec::new()
            }
        }
    } else {
        let mut out = Vec::new();
        for src in platform::read_clipboard_file_paths() {
            match store_attachment_from_path(&vault, &src, now_ms) {
                Ok((rec, _)) => out.push(rec),
                Err(err) => log::warn!("Widget failed storing clipboard file: {err}"),
            }
        }
        out
    };
    if records.is_empty() {
        return;
    }
    if to_qa {
        app.quick_add.attachments.extend(records);
    } else if let Some(tid) = detail_tid {
        let mut added = false;
        for rec in records {
            if add_attachment_to_task_in_snapshot(
                &mut app.state.snapshot,
                &tid,
                rec.clone(),
                now_ms,
            )
            .is_ok()
            {
                added = true;
            } else {
                let _ = delete_attachment_file(&vault, &rec);
            }
        }
        if added {
            app.queue_save_tasks();
        }
    }
}

fn apply_settings_action(app: &mut WidgetApp, action: &WidgetAction, handle: &WindowHandle) {
    match action {
        WidgetAction::SetTheme(theme) => {
            app.state.config.theme = *theme;
            if let Some(hwnd) = handle.raw_hwnd() {
                platform::set_window_theme(hwnd, app.is_dark());
            }
            app.queue_save_config();
        }
        WidgetAction::SetDarkShade(shade) => {
            app.state.config.dark_shade = *shade;
            app.queue_save_config();
        }
        WidgetAction::SetGlassMode(mode) => {
            app.state.config.glass_mode = *mode;
            app.queue_save_config();
        }
        WidgetAction::SetGlassTint(tint) => {
            app.state.config.glass_tint = tint.clamp(GLASS_TINT_MIN, GLASS_TINT_MAX);
            app.queue_save_config();
        }
        WidgetAction::SetMotionMode(mot) => {
            app.state.config.motion_mode = *mot;
            app.queue_save_config();
        }
        WidgetAction::ToggleAccentFromWallpaper => {
            app.state.config.accent_from_wallpaper = !app.state.config.accent_from_wallpaper;
            if app.state.config.accent_from_wallpaper {
                app.refresh_wallpaper_accent();
            }
            app.queue_save_config();
        }
        WidgetAction::SetAccentPreset(preset) => {
            app.state.config.accent_from_wallpaper = false;
            app.state.config.accent_color = *preset;
            app.queue_save_config();
        }
        WidgetAction::SetUiZoom(zoom) => {
            app.state.config.ui_zoom = zoom.clamp(UI_ZOOM_MIN, UI_ZOOM_MAX);
            app.queue_save_config();
        }
        WidgetAction::SetLayoutStyle(style) => {
            app.state.config.layout_style = *style;
            app.state.next_task_index = 0;
            app.queue_save_config();
        }
        WidgetAction::SetCardStyle(style) => {
            app.state.config.card_style = *style;
            app.queue_save_config();
        }
        WidgetAction::ToggleShowLunar => {
            app.state.config.show_lunar = !app.state.config.show_lunar;
            app.queue_save_config();
        }
        WidgetAction::ToggleHideCompleted => {
            app.state.config.hide_completed = !app.state.config.hide_completed;
            app.queue_save_config();
        }
        WidgetAction::TogglePinDesktop => {
            app.state.config.always_on_top = !app.state.config.always_on_top;
            if let Some(hwnd) = handle.raw_hwnd() {
                platform::set_window_pin(hwnd, app.state.config.always_on_top);
            }
            app.queue_save_config();
        }
        WidgetAction::ToggleRunOnStartup => {
            let next = !app.state.config.run_on_startup;
            if platform::set_startup_enabled(next).is_ok() {
                app.state.config.run_on_startup = next;
                if let Some(tray) = &app.tray {
                    tray.sync_labels(app.state.config.locale, next);
                }
                app.queue_save_config();
            }
        }
        WidgetAction::SetLocale(locale) => {
            app.state.config.locale = *locale;
            if let Some(tray) = &app.tray {
                tray.sync_labels(*locale, app.state.config.run_on_startup);
            }
            app.queue_save_config();
        }
        WidgetAction::OpenDesktopApp => {
            if let Err(err) =
                platform::launch_tasks_app(Some(&app.state.workspace.base_local_data_dir))
            {
                log::warn!("Widget failed launching NotoTasks desktop app: {err}");
            }
            app.overlay = ActiveOverlay::None;
        }
        WidgetAction::HideWidget => {
            app.overlay = ActiveOverlay::None;
            if let Some(hwnd) = handle.raw_hwnd() {
                platform::hide_window(hwnd);
            } else {
                handle.hide();
            }
        }
        _ => {}
    }
}
