//! Shared Schedule, Time, Duration, Multi-Reminder, Repeat, Tags & Project picker mutators
//! for both Quick Add (`PickerOwner::QuickAdd`) and Right Detail Panel (`PickerOwner::Detail`).

use crate::actions::Action;
use crate::modal_state::{
    ContextSubmenuKind, ContextSubmenuState, DurationUnit, PickerOwner, RepeatCustomDraft,
};
use crate::mutators::{push_undo, shift_naive_month};
use crate::state::{AppState, DetailPopoverKind, InputTarget, SidebarCalSubView};
use chrono::{Datelike, Days, Local, NaiveDate};
use notoplus_d2d::text_edit::TextBuffer;
use notoplus_domain::models::{
    ReminderMode, ReminderRecord, RepeatConfig, RepeatPositionRow, RepeatUnit, RepeatYearEachRow,
    TaskRecord,
};
use notoplus_domain::recurrence::{
    compute_reminder_timestamp, has_explicit_time, local_hh_mm, local_ms_to_naive_date,
    naive_date_to_local_midnight_ms,
};
use notoplus_domain::tasks_ops::{
    create_project_in_snapshot, create_tag_in_snapshot, update_project_in_snapshot,
};
use std::collections::BTreeMap;

/// Anchor-aware preset repeat builder matching GPUI 1:1 (0=None, 1=Daily, 2=Weekly, 3=Monthly,
/// 4=Yearly, 5=Every weekday Mon–Fri).
#[must_use]
pub(crate) fn repeat_config_for_preset_with_anchor(
    preset: u8,
    anchor: NaiveDate,
) -> Option<RepeatConfig> {
    let mut cfg = RepeatConfig {
        repeat_unit: RepeatUnit::Day,
        repeat_interval: 1,
        start_date: None,
        selected_week_days: None,
        selected_month_days: None,
        skip_weekends: None,
        calendar_type: None,
        end_mode: None,
        end_date: None,
        end_occurrences: None,
        month_repeat_mode: None,
        month_on_the_rows: None,
        year_repeat_mode: None,
        year_each_rows: None,
        year_on_the_rows: None,
        missing_day_strategy: None,
        excluded_dates: None,
        extra: BTreeMap::new(),
    };
    let wd = i32::try_from(anchor.weekday().num_days_from_sunday()).unwrap_or(1);
    let dom = i32::try_from(anchor.day()).unwrap_or(1);
    let month = i32::try_from(anchor.month()).unwrap_or(1);
    match preset {
        1 => cfg.repeat_unit = RepeatUnit::Day,
        2 => {
            cfg.repeat_unit = RepeatUnit::Week;
            cfg.selected_week_days = Some(vec![wd]);
        }
        3 => {
            cfg.repeat_unit = RepeatUnit::Month;
            cfg.month_repeat_mode = Some("each".to_string());
            cfg.selected_month_days = Some(vec![dom]);
        }
        4 => {
            cfg.repeat_unit = RepeatUnit::Year;
            cfg.year_repeat_mode = Some("each".to_string());
            cfg.year_each_rows = Some(vec![RepeatYearEachRow {
                id: "y-preset".to_string(),
                month,
                days: vec![dom],
                extra: BTreeMap::new(),
            }]);
        }
        5 => {
            cfg.repeat_unit = RepeatUnit::Week;
            cfg.selected_week_days = Some(vec![1, 2, 3, 4, 5]);
            cfg.skip_weekends = Some(true);
        }
        _ => return None,
    }
    Some(cfg)
}

/// Builds real `ReminderRecord` entries with accurate timestamps via `compute_reminder_timestamp`.
#[must_use]
pub(crate) fn build_reminders_from_offsets(
    offsets: &[i64],
    base_ms: Option<i64>,
    has_time: bool,
    is_alarm: bool,
    constant: bool,
) -> Vec<ReminderRecord> {
    let anchor =
        base_ms.unwrap_or_else(|| naive_date_to_local_midnight_ms(Local::now().date_naive()));
    offsets
        .iter()
        .map(|&off| {
            let fire_ms = compute_reminder_timestamp(anchor, off, has_time);
            ReminderRecord {
                id: uuid::Uuid::new_v4().to_string(),
                r#type: "once".to_string(),
                time: fire_ms,
                reminder_mode: Some(ReminderMode::Relative),
                offset_minutes: Some(off),
                is_alarm: Some(is_alarm),
                constant: constant.then_some(true),
                snooze_minutes: constant.then_some(5),
                ..ReminderRecord::default()
            }
        })
        .collect()
}

/// Initializes `state.detail_picker` from the currently selected task whenever a Detail popover opens.
pub(crate) fn hydrate_detail_picker_for_popover(state: &mut AppState, kind: DetailPopoverKind) {
    let Some(tid) = state.detail_draft.as_ref().map(|d| d.task_id.clone()) else {
        return;
    };
    let Some(task) = state.snapshot.tasks.iter().find(|t| t.id == tid).cloned() else {
        return;
    };
    let today = Local::now().date_naive();
    let dp = &mut state.detail_picker;
    dp.search_buf.clear();
    dp.inline_create_open = false;
    dp.reminder_custom_open = false;
    dp.time_picking_minutes = false;
    dp.time_keyboard_mode = false;
    match kind {
        DetailPopoverKind::Date | DetailPopoverKind::Time => {
            let start = task.scheduled_date.map(local_ms_to_naive_date);
            let end = task.due_date.map(local_ms_to_naive_date);
            dp.draft_start = start.or(end);
            dp.draft_end = match (start, end) {
                (Some(s), Some(e)) if e > s => Some(e),
                _ => None,
            };
            dp.multi_day = dp.draft_end.is_some();
            let anchor = dp.draft_start.unwrap_or(today);
            dp.cal_month =
                NaiveDate::from_ymd_opt(anchor.year(), anchor.month(), 1).unwrap_or(today);
            dp.cal_sub_view = SidebarCalSubView::Date;
            let time_src = task.scheduled_date.or(task.due_date);
            dp.draft_time_hm = time_src
                .filter(|&ms| task.has_time.unwrap_or(false) || has_explicit_time(ms))
                .map(local_hh_mm);
        }
        DetailPopoverKind::Duration => {
            dp.dur_custom_buf.clear();
            dp.dur_unit = DurationUnit::Minutes;
        }
        DetailPopoverKind::Reminder => {
            dp.draft_reminders = task.reminders.unwrap_or_default();
            dp.reminder_is_alarm = dp
                .draft_reminders
                .first()
                .and_then(|r| r.is_alarm)
                .unwrap_or(false);
            dp.reminder_constant = dp
                .draft_reminders
                .first()
                .and_then(|r| r.constant)
                .unwrap_or(false);
        }
        DetailPopoverKind::Repeat => {
            dp.repeat_custom = repeat_custom_from_task(&task, today);
        }
        DetailPopoverKind::Tags => {
            dp.draft_tags = task.tags.unwrap_or_default();
            state.active_input = Some(InputTarget::DetailPickerSearch);
        }
        DetailPopoverKind::Project => {
            state.active_input = Some(InputTarget::DetailPickerSearch);
        }
        _ => {}
    }
}

fn repeat_custom_from_task(task: &TaskRecord, today: NaiveDate) -> RepeatCustomDraft {
    let mut d = RepeatCustomDraft::default();
    let anchor = task
        .scheduled_date
        .or(task.due_date)
        .map_or(today, local_ms_to_naive_date);
    d.start_date_buf = TextBuffer::from_text(anchor.format("%Y-%m-%d").to_string(), false);
    if let Some(cfg) = &task.repeat_config {
        d.unit = cfg.repeat_unit;
        d.interval_buf = TextBuffer::from_text(cfg.repeat_interval.max(1).to_string(), false);
        if let Some(sd_ms) = cfg.start_date {
            let sd = local_ms_to_naive_date(sd_ms);
            d.start_date_buf = TextBuffer::from_text(sd.format("%Y-%m-%d").to_string(), false);
        }
        d.end_mode = cfg.end_mode.clone().unwrap_or_else(|| "never".to_string());
        if let Some(occ) = cfg.end_occurrences {
            d.end_occurrences_buf = TextBuffer::from_text(occ.max(1).to_string(), false);
        }
        if let Some(ed_ms) = cfg.end_date {
            let ed = local_ms_to_naive_date(ed_ms);
            d.end_date_buf = TextBuffer::from_text(ed.format("%Y-%m-%d").to_string(), false);
        }
        d.skip_weekends = cfg.skip_weekends.unwrap_or(false);
        d.calendar_type = cfg
            .calendar_type
            .clone()
            .unwrap_or_else(|| "solar".to_string());
        if let Some(wd) = &cfg.selected_week_days
            && !wd.is_empty()
        {
            d.week_days.clone_from(wd);
        }
        if let Some(mm) = &cfg.month_repeat_mode {
            d.month_mode.clone_from(mm);
        }
        if let Some(md) = &cfg.selected_month_days
            && !md.is_empty()
        {
            d.month_days.clone_from(md);
        }
        if let Some(mo) = &cfg.month_on_the_rows
            && !mo.is_empty()
        {
            d.month_on_the.clone_from(mo);
        }
        if let Some(ym) = &cfg.year_repeat_mode {
            d.year_mode.clone_from(ym);
        }
        if let Some(ye) = &cfg.year_each_rows
            && !ye.is_empty()
        {
            d.year_each.clone_from(ye);
        }
        if let Some(yo) = &cfg.year_on_the_rows
            && !yo.is_empty()
        {
            d.year_on_the.clone_from(yo);
        }
        if let Some(ms) = &cfg.missing_day_strategy {
            d.missing_strategy.clone_from(ms);
        }
    }
    d
}

#[must_use]
pub(crate) fn repeat_config_from_custom_draft(d: &RepeatCustomDraft) -> RepeatConfig {
    let interval = d
        .interval_buf
        .text()
        .trim()
        .parse::<u32>()
        .unwrap_or(1)
        .clamp(1, 365);
    let start_ms = NaiveDate::parse_from_str(d.start_date_buf.text().trim(), "%Y-%m-%d")
        .ok()
        .map(naive_date_to_local_midnight_ms);
    let end_occ = d
        .end_occurrences_buf
        .text()
        .trim()
        .parse::<u32>()
        .ok()
        .map(|n| n.clamp(1, 999));
    let end_ms = (d.end_mode == "on_date")
        .then(|| {
            NaiveDate::parse_from_str(d.end_date_buf.text().trim(), "%Y-%m-%d")
                .ok()
                .map(naive_date_to_local_midnight_ms)
        })
        .flatten();
    RepeatConfig {
        repeat_unit: d.unit,
        repeat_interval: interval,
        start_date: start_ms,
        selected_week_days: (d.unit == RepeatUnit::Week && !d.week_days.is_empty())
            .then(|| d.week_days.clone()),
        selected_month_days: (d.unit == RepeatUnit::Month && d.month_mode == "each")
            .then(|| d.month_days.clone()),
        skip_weekends: d.skip_weekends.then_some(true),
        calendar_type: (d.calendar_type == "lunar").then(|| "lunar".to_string()),
        end_mode: (d.end_mode != "never").then(|| d.end_mode.clone()),
        end_date: end_ms,
        end_occurrences: (d.end_mode == "after").then_some(end_occ.unwrap_or(10)),
        month_repeat_mode: (d.unit == RepeatUnit::Month).then(|| d.month_mode.clone()),
        month_on_the_rows: (d.unit == RepeatUnit::Month && d.month_mode == "on_the")
            .then(|| d.month_on_the.clone()),
        year_repeat_mode: (d.unit == RepeatUnit::Year).then(|| d.year_mode.clone()),
        year_each_rows: (d.unit == RepeatUnit::Year && d.year_mode == "each")
            .then(|| d.year_each.clone()),
        year_on_the_rows: (d.unit == RepeatUnit::Year && d.year_mode == "on_the")
            .then(|| d.year_on_the.clone()),
        missing_day_strategy: (d.calendar_type == "lunar"
            || d.unit == RepeatUnit::Month
            || d.unit == RepeatUnit::Year)
            .then(|| d.missing_strategy.clone()),
        excluded_dates: None,
        extra: BTreeMap::new(),
    }
}

/// Handles all shared picker, custom repeat, subtask rename/nest, and context-submenu actions.
pub(crate) fn apply_picker_and_context_actions(
    state: &mut AppState,
    action: &Action,
) -> Option<(bool, bool)> {
    let now_ms = Local::now().timestamp_millis();
    match action {
        Action::PickerCalPreset(o, off) => Some(apply_cal_preset(state, *o, *off, now_ms)),
        Action::PickerCalToggleMultiDay(o) => Some(apply_cal_toggle_multi(state, *o)),
        Action::PickerCalShiftMonth(o, d) => Some(apply_cal_shift_month(state, *o, *d)),
        Action::PickerCalSetSubView(o, sv) => Some(apply_cal_sub_view(state, *o, *sv)),
        Action::PickerCalSelectMonth(o, m) => Some(apply_cal_select_month(state, *o, *m)),
        Action::PickerCalSelectYear(o, y) => Some(apply_cal_select_year(state, *o, *y)),
        Action::PickerCalSelectDay(o, d) => Some(apply_cal_select_day(state, *o, *d)),
        Action::PickerTimeSet(o, hm) => Some(apply_time_set(state, *o, *hm, now_ms)),
        Action::PickerTimeSelectMode(o, mins) => Some(apply_time_select_mode(state, *o, *mins)),
        Action::PickerTimeSetPm(o, pm) => Some(apply_time_set_pm(state, *o, *pm)),
        Action::PickerTimePickHour12(o, h12) => Some(apply_time_pick_hour12(state, *o, *h12)),
        Action::PickerTimePickMinute(o, m) => Some(apply_time_pick_minute(state, *o, *m)),
        Action::PickerTimeToggleKeyboard(o) => Some(apply_time_toggle_keyboard(state, *o)),
        Action::PickerTimeConfirm(o) => Some(apply_time_confirm(state, *o, now_ms)),
        Action::PickerDateCommit(o) => Some(apply_date_commit(state, *o, now_ms)),
        Action::PickerDurationPreset(o, mins) => Some(apply_dur_preset(state, *o, *mins, now_ms)),
        Action::PickerDurationSetUnit(o, u) => Some(apply_dur_unit(state, *o, *u)),
        Action::PickerDurationApplyCustom(o) => Some(apply_dur_custom(state, *o, now_ms)),
        _ => apply_rem_repeat_tag_context_actions(state, action, now_ms),
    }
}

fn apply_rem_repeat_tag_context_actions(
    state: &mut AppState,
    action: &Action,
    now_ms: i64,
) -> Option<(bool, bool)> {
    match action {
        Action::PickerReminderToggleOffset(o, off) => Some(apply_rem_toggle(state, *o, *off)),
        Action::PickerReminderClearAll(o) => Some(apply_rem_clear(state, *o, now_ms)),
        Action::PickerReminderSetAlarm(o, on) => Some(apply_rem_set_alarm(state, *o, *on)),
        Action::PickerReminderToggleConstant(o) => Some(apply_rem_toggle_const(state, *o)),
        Action::PickerReminderToggleCustom(o) => Some(apply_rem_toggle_custom(state, *o)),
        Action::PickerReminderSetCustomUnit(o, u) => Some(apply_rem_set_unit(state, *o, *u)),
        Action::PickerReminderAddCustom(o) => Some(apply_rem_add_custom(state, *o)),
        Action::PickerReminderCommit(o) => Some(apply_rem_commit(state, *o, now_ms)),
        Action::PickerRepeatPreset(o, k) => Some(apply_repeat_preset(state, *o, *k, now_ms)),
        Action::OpenRepeatCustomBuilder
        | Action::RepeatCustomSetUnit(_)
        | Action::RepeatCustomToggleSkipWeekends
        | Action::RepeatCustomSetEndMode(_)
        | Action::RepeatCustomSetCalType(_)
        | Action::RepeatCustomToggleWeekDay(_)
        | Action::RepeatCustomSetMonthMode(_)
        | Action::RepeatCustomToggleMonthDay(_)
        | Action::RepeatCustomCyclePosRow { .. }
        | Action::RepeatCustomSetYearMode(_)
        | Action::RepeatCustomSetMissingStrategy(_)
        | Action::RepeatCustomSave
        | Action::RepeatCustomCancel => Some(apply_repeat_custom_actions(state, action, now_ms)),
        Action::PickerTagToggle(o, tag) => Some(apply_tag_toggle(state, *o, tag)),
        Action::PickerTagCreateInline(o) => Some(apply_tag_create_inline(state, *o, now_ms)),
        Action::PickerTagSaveDetail => Some(apply_tag_save_detail(state, now_ms)),
        Action::PickerProjectSelect(o, pid) => {
            Some(apply_proj_select(state, *o, pid.as_deref(), now_ms))
        }
        Action::PickerToggleInlineCreate => {
            state.detail_picker.inline_create_open = !state.detail_picker.inline_create_open;
            Some((false, false))
        }
        Action::PickerInlineSetColor(c) => {
            state.detail_picker.inline_create_color.clone_from(c);
            Some((false, false))
        }
        Action::PickerInlineSetIcon(ic) => {
            state.detail_picker.inline_create_icon.clone_from(ic);
            Some((false, false))
        }
        Action::PickerProjectCreateInlineDetail => Some(apply_proj_create_inline(state, now_ms)),
        Action::OpenContextSubmenu(kind) => Some(open_context_submenu(state, *kind)),
        Action::ContextMoveTaskToProject(pid) => {
            Some(apply_context_move(state, pid.as_deref(), now_ms))
        }
        Action::ContextToggleDraftTag(tag) => Some(apply_context_toggle_tag(state, tag)),
        Action::ContextSaveDraftTags => Some(apply_context_save_tags(state, now_ms)),
        _ => None,
    }
}

fn apply_cal_preset(
    state: &mut AppState,
    owner: PickerOwner,
    off: i64,
    now_ms: i64,
) -> (bool, bool) {
    let today = Local::now().date_naive();
    let picked = if off < 0 {
        None
    } else if off == 30 {
        Some(shift_naive_month(today, 1))
    } else {
        Some(today + Days::new(off.unsigned_abs()))
    };
    match owner {
        PickerOwner::QuickAdd => {
            state.quick_add.date_val = picked;
            state.quick_add.end_date_val = None;
            state.quick_add.multi_day = false;
            if picked.is_none() {
                state.quick_add.time_hm = None;
            }
            state.quick_add.active_sub_popover = None;
            (false, false)
        }
        PickerOwner::Detail => {
            state.detail_picker.draft_start = picked;
            state.detail_picker.draft_end = None;
            state.detail_picker.multi_day = false;
            if picked.is_none() {
                state.detail_picker.draft_time_hm = None;
            }
            apply_date_commit(state, PickerOwner::Detail, now_ms)
        }
    }
}

fn apply_cal_toggle_multi(state: &mut AppState, owner: PickerOwner) -> (bool, bool) {
    match owner {
        PickerOwner::QuickAdd => {
            state.quick_add.multi_day = !state.quick_add.multi_day;
            if !state.quick_add.multi_day {
                state.quick_add.end_date_val = None;
            }
        }
        PickerOwner::Detail => {
            state.detail_picker.multi_day = !state.detail_picker.multi_day;
            if !state.detail_picker.multi_day {
                state.detail_picker.draft_end = None;
            }
        }
    }
    (false, false)
}

fn apply_cal_shift_month(state: &mut AppState, owner: PickerOwner, delta: i32) -> (bool, bool) {
    let m = match owner {
        PickerOwner::QuickAdd => &mut state.quick_add.cal_month,
        PickerOwner::Detail => &mut state.detail_picker.cal_month,
    };
    *m = shift_naive_month(*m, delta);
    (false, false)
}

fn apply_cal_sub_view(
    state: &mut AppState,
    owner: PickerOwner,
    sv: SidebarCalSubView,
) -> (bool, bool) {
    let cur = match owner {
        PickerOwner::QuickAdd => &mut state.quick_add.cal_sub_view,
        PickerOwner::Detail => &mut state.detail_picker.cal_sub_view,
    };
    *cur = if *cur == sv {
        SidebarCalSubView::Date
    } else {
        sv
    };
    (false, false)
}

fn apply_cal_select_month(state: &mut AppState, owner: PickerOwner, month: u32) -> (bool, bool) {
    let (m, sv) = match owner {
        PickerOwner::QuickAdd => (
            &mut state.quick_add.cal_month,
            &mut state.quick_add.cal_sub_view,
        ),
        PickerOwner::Detail => (
            &mut state.detail_picker.cal_month,
            &mut state.detail_picker.cal_sub_view,
        ),
    };
    *m = NaiveDate::from_ymd_opt(m.year(), month, 1).unwrap_or(*m);
    *sv = SidebarCalSubView::Date;
    (false, false)
}

fn apply_cal_select_year(state: &mut AppState, owner: PickerOwner, year: i32) -> (bool, bool) {
    let (m, sv) = match owner {
        PickerOwner::QuickAdd => (
            &mut state.quick_add.cal_month,
            &mut state.quick_add.cal_sub_view,
        ),
        PickerOwner::Detail => (
            &mut state.detail_picker.cal_month,
            &mut state.detail_picker.cal_sub_view,
        ),
    };
    *m = NaiveDate::from_ymd_opt(year, m.month(), 1).unwrap_or(*m);
    *sv = SidebarCalSubView::Date;
    (false, false)
}

fn apply_cal_select_day(state: &mut AppState, owner: PickerOwner, day: NaiveDate) -> (bool, bool) {
    match owner {
        PickerOwner::QuickAdd => {
            if state.quick_add.multi_day {
                match (state.quick_add.date_val, state.quick_add.end_date_val) {
                    (Some(s), None) if day >= s => state.quick_add.end_date_val = Some(day),
                    _ => {
                        state.quick_add.date_val = Some(day);
                        state.quick_add.end_date_val = None;
                    }
                }
            } else {
                state.quick_add.date_val = Some(day);
                state.quick_add.end_date_val = None;
                state.quick_add.active_sub_popover = None;
            }
        }
        PickerOwner::Detail => {
            if state.detail_picker.multi_day {
                match (
                    state.detail_picker.draft_start,
                    state.detail_picker.draft_end,
                ) {
                    (Some(s), None) if day >= s => state.detail_picker.draft_end = Some(day),
                    _ => {
                        state.detail_picker.draft_start = Some(day);
                        state.detail_picker.draft_end = None;
                    }
                }
            } else {
                state.detail_picker.draft_start = Some(day);
                state.detail_picker.draft_end = None;
            }
        }
    }
    (false, false)
}

fn apply_time_set(
    state: &mut AppState,
    owner: PickerOwner,
    hm: Option<(u32, u32)>,
    now_ms: i64,
) -> (bool, bool) {
    match owner {
        PickerOwner::QuickAdd => {
            state.quick_add.time_hm = hm;
            state.quick_add.time_keyboard_mode = false;
            if hm.is_some() && state.quick_add.date_val.is_none() {
                state.quick_add.date_val = Some(Local::now().date_naive());
            }
            state.quick_add.active_sub_popover = None;
            (false, false)
        }
        PickerOwner::Detail => {
            state.detail_picker.draft_time_hm = hm;
            state.detail_picker.time_keyboard_mode = false;
            if hm.is_some() && state.detail_picker.draft_start.is_none() {
                state.detail_picker.draft_start = Some(Local::now().date_naive());
            }
            apply_date_commit(state, PickerOwner::Detail, now_ms)
        }
    }
}

fn apply_time_toggle_keyboard(state: &mut AppState, owner: PickerOwner) -> (bool, bool) {
    let (slot, kb_mode, hh_buf, mm_buf, target_hh) = match owner {
        PickerOwner::QuickAdd => (
            &mut state.quick_add.time_hm,
            &mut state.quick_add.time_keyboard_mode,
            &mut state.quick_add.time_hh_buf,
            &mut state.quick_add.time_mm_buf,
            InputTarget::QuickAddTimeHh,
        ),
        PickerOwner::Detail => (
            &mut state.detail_picker.draft_time_hm,
            &mut state.detail_picker.time_keyboard_mode,
            &mut state.detail_picker.time_hh_buf,
            &mut state.detail_picker.time_mm_buf,
            InputTarget::DetailTimeHh,
        ),
    };
    if *kb_mode {
        let (cur_h, _) = slot.unwrap_or((9, 0));
        let is_pm = cur_h >= 12;
        if let Some(parsed) =
            notoplus_d2d::clock_dial::parse_manual_time_inputs(hh_buf.text(), mm_buf.text(), is_pm)
        {
            *slot = Some(parsed);
        }
        *kb_mode = false;
        state.active_input = None;
    } else {
        let (cur_h, cur_m) = slot.unwrap_or((9, 0));
        let (h12, _) = notoplus_d2d::clock_dial::h24_to_12(cur_h);
        hh_buf.set_text(format!("{h12:02}"));
        mm_buf.set_text(format!("{cur_m:02}"));
        *kb_mode = true;
        state.active_input = Some(target_hh);
    }
    (false, false)
}

fn apply_time_confirm(state: &mut AppState, owner: PickerOwner, now_ms: i64) -> (bool, bool) {
    let (cur_hm, kb_mode, hh_txt, mm_txt) = match owner {
        PickerOwner::QuickAdd => (
            state.quick_add.time_hm,
            state.quick_add.time_keyboard_mode,
            state.quick_add.time_hh_buf.text().to_string(),
            state.quick_add.time_mm_buf.text().to_string(),
        ),
        PickerOwner::Detail => (
            state.detail_picker.draft_time_hm,
            state.detail_picker.time_keyboard_mode,
            state.detail_picker.time_hh_buf.text().to_string(),
            state.detail_picker.time_mm_buf.text().to_string(),
        ),
    };
    let (h24, min) = cur_hm.unwrap_or((9, 0));
    let final_hm = if kb_mode {
        notoplus_d2d::clock_dial::parse_manual_time_inputs(&hh_txt, &mm_txt, h24 >= 12)
            .unwrap_or((h24, min))
    } else {
        (h24, min)
    };
    apply_time_set(state, owner, Some(final_hm), now_ms)
}

fn apply_time_select_mode(state: &mut AppState, owner: PickerOwner, mins: bool) -> (bool, bool) {
    match owner {
        PickerOwner::QuickAdd => state.quick_add.time_picking_minutes = mins,
        PickerOwner::Detail => state.detail_picker.time_picking_minutes = mins,
    }
    (false, false)
}

fn apply_time_set_pm(state: &mut AppState, owner: PickerOwner, pm: bool) -> (bool, bool) {
    let slot = match owner {
        PickerOwner::QuickAdd => &mut state.quick_add.time_hm,
        PickerOwner::Detail => &mut state.detail_picker.draft_time_hm,
    };
    let (h, m) = slot.unwrap_or((9, 0));
    let h12 = h % 12;
    *slot = Some((if pm { h12 + 12 } else { h12 }, m));
    (false, false)
}

fn apply_time_pick_hour12(state: &mut AppState, owner: PickerOwner, h12: u32) -> (bool, bool) {
    let (slot, pick_min) = match owner {
        PickerOwner::QuickAdd => (
            &mut state.quick_add.time_hm,
            &mut state.quick_add.time_picking_minutes,
        ),
        PickerOwner::Detail => (
            &mut state.detail_picker.draft_time_hm,
            &mut state.detail_picker.time_picking_minutes,
        ),
    };
    let (cur_h, cur_m) = slot.unwrap_or((9, 0));
    let is_pm = cur_h >= 12;
    let base = h12 % 12;
    let h24 = if is_pm { base + 12 } else { base };
    *slot = Some((h24, cur_m));
    *pick_min = true;
    (false, false)
}

fn apply_time_pick_minute(state: &mut AppState, owner: PickerOwner, min: u32) -> (bool, bool) {
    let slot = match owner {
        PickerOwner::QuickAdd => &mut state.quick_add.time_hm,
        PickerOwner::Detail => &mut state.detail_picker.draft_time_hm,
    };
    let (cur_h, _) = slot.unwrap_or((9, 0));
    *slot = Some((cur_h, min.min(59)));
    (false, false)
}

fn apply_date_commit(state: &mut AppState, owner: PickerOwner, now_ms: i64) -> (bool, bool) {
    match owner {
        PickerOwner::QuickAdd => {
            state.quick_add.active_sub_popover = None;
            (false, false)
        }
        PickerOwner::Detail => {
            let Some(tid) = state.detail_draft.as_ref().map(|d| d.task_id.clone()) else {
                return (false, false);
            };
            let start = state.detail_picker.draft_start;
            let end = state.detail_picker.draft_end;
            let hm = state.detail_picker.draft_time_hm;
            state.detail_popover = None;
            let sched_ms = start.map(|d| {
                let mid = naive_date_to_local_midnight_ms(d);
                if let Some((h, m)) = hm {
                    mid + i64::from(h) * 3_600_000 + i64::from(m) * 60_000
                } else {
                    mid
                }
            });
            let due_ms = end.map(naive_date_to_local_midnight_ms).or(sched_ms);
            let has_time = start.is_some() && hm.is_some();
            push_undo(state);
            if let Some(t) = state.snapshot.tasks.iter_mut().find(|t| t.id == tid) {
                t.scheduled_date = sched_ms;
                t.due_date = due_ms;
                t.has_time = Some(has_time);
                // Recompute relative reminders so they stay aligned with the new schedule
                if let Some(rems) = t.reminders.as_mut()
                    && let Some(base) = sched_ms
                {
                    for r in rems.iter_mut() {
                        if let Some(off) = r.offset_minutes {
                            r.time = compute_reminder_timestamp(base, off, has_time);
                        }
                    }
                }
                t.updated_at = now_ms;
                state.snapshot.updated_at = now_ms;
                return (true, false);
            }
            (false, false)
        }
    }
}

fn apply_dur_preset(
    state: &mut AppState,
    owner: PickerOwner,
    mins: Option<u32>,
    now_ms: i64,
) -> (bool, bool) {
    match owner {
        PickerOwner::QuickAdd => {
            state.quick_add.duration_mins = mins;
            state.quick_add.active_sub_popover = None;
            (false, false)
        }
        PickerOwner::Detail => {
            state.detail_popover = None;
            commit_detail_duration(state, mins, now_ms)
        }
    }
}

fn apply_dur_unit(state: &mut AppState, owner: PickerOwner, u: DurationUnit) -> (bool, bool) {
    match owner {
        PickerOwner::QuickAdd => state.quick_add.dur_unit = u,
        PickerOwner::Detail => state.detail_picker.dur_unit = u,
    }
    (false, false)
}

fn apply_dur_custom(state: &mut AppState, owner: PickerOwner, now_ms: i64) -> (bool, bool) {
    let (txt, unit) = match owner {
        PickerOwner::QuickAdd => (
            state.quick_add.dur_custom_buf.text().trim().to_string(),
            state.quick_add.dur_unit,
        ),
        PickerOwner::Detail => (
            state.detail_picker.dur_custom_buf.text().trim().to_string(),
            state.detail_picker.dur_unit,
        ),
    };
    let Ok(val) = txt.parse::<u32>() else {
        return (false, false);
    };
    if val == 0 {
        return (false, false);
    }
    let mins = val
        .saturating_mul(unit.to_minutes_multiplier())
        .min(525_600);
    apply_dur_preset(state, owner, Some(mins), now_ms)
}

fn commit_detail_duration(state: &mut AppState, mins: Option<u32>, now_ms: i64) -> (bool, bool) {
    let Some(tid) = state.detail_draft.as_ref().map(|d| d.task_id.clone()) else {
        return (false, false);
    };
    push_undo(state);
    if let Some(t) = state.snapshot.tasks.iter_mut().find(|t| t.id == tid) {
        t.duration = mins.map(i64::from);
        t.updated_at = now_ms;
        state.snapshot.updated_at = now_ms;
        return (true, false);
    }
    (false, false)
}

fn apply_rem_toggle(state: &mut AppState, owner: PickerOwner, off: i64) -> (bool, bool) {
    match owner {
        PickerOwner::QuickAdd => {
            let v = &mut state.quick_add.reminder_offsets;
            if let Some(pos) = v.iter().position(|&x| x == off) {
                v.remove(pos);
            } else {
                v.push(off);
                if state.quick_add.date_val.is_none() {
                    state.quick_add.date_val = Some(Local::now().date_naive());
                }
            }
        }
        PickerOwner::Detail => {
            let rems = &mut state.detail_picker.draft_reminders;
            if let Some(pos) = rems.iter().position(|r| r.offset_minutes == Some(off)) {
                rems.remove(pos);
            } else {
                rems.push(ReminderRecord {
                    id: uuid::Uuid::new_v4().to_string(),
                    r#type: "once".to_string(),
                    time: 0,
                    reminder_mode: Some(ReminderMode::Relative),
                    offset_minutes: Some(off),
                    is_alarm: Some(state.detail_picker.reminder_is_alarm),
                    constant: state.detail_picker.reminder_constant.then_some(true),
                    snooze_minutes: state.detail_picker.reminder_constant.then_some(5),
                    ..ReminderRecord::default()
                });
            }
        }
    }
    (false, false)
}

fn apply_rem_clear(state: &mut AppState, owner: PickerOwner, now_ms: i64) -> (bool, bool) {
    match owner {
        PickerOwner::QuickAdd => {
            state.quick_add.reminder_offsets.clear();
            state.quick_add.is_alarm = false;
            state.quick_add.reminder_constant = false;
            state.quick_add.active_sub_popover = None;
            (false, false)
        }
        PickerOwner::Detail => {
            state.detail_picker.draft_reminders.clear();
            state.detail_picker.reminder_is_alarm = false;
            state.detail_picker.reminder_constant = false;
            apply_rem_commit(state, PickerOwner::Detail, now_ms)
        }
    }
}

fn apply_rem_set_alarm(state: &mut AppState, owner: PickerOwner, on: bool) -> (bool, bool) {
    match owner {
        PickerOwner::QuickAdd => {
            state.quick_add.is_alarm = on;
            if on && state.quick_add.reminder_offsets.is_empty() {
                let default_off = if state.quick_add.time_hm.is_some() {
                    0
                } else {
                    540
                };
                state.quick_add.reminder_offsets.push(default_off);
                if state.quick_add.date_val.is_none() {
                    state.quick_add.date_val = Some(Local::now().date_naive());
                }
            }
        }
        PickerOwner::Detail => {
            state.detail_picker.reminder_is_alarm = on;
            for r in &mut state.detail_picker.draft_reminders {
                r.is_alarm = Some(on);
            }
        }
    }
    (false, false)
}

fn apply_rem_toggle_const(state: &mut AppState, owner: PickerOwner) -> (bool, bool) {
    match owner {
        PickerOwner::QuickAdd => {
            state.quick_add.reminder_constant = !state.quick_add.reminder_constant;
        }
        PickerOwner::Detail => {
            state.detail_picker.reminder_constant = !state.detail_picker.reminder_constant;
            let on = state.detail_picker.reminder_constant;
            for r in &mut state.detail_picker.draft_reminders {
                r.constant = on.then_some(true);
                r.snooze_minutes = on.then_some(5);
            }
        }
    }
    (false, false)
}

fn apply_rem_toggle_custom(state: &mut AppState, owner: PickerOwner) -> (bool, bool) {
    match owner {
        PickerOwner::QuickAdd => {
            state.quick_add.reminder_custom_open = !state.quick_add.reminder_custom_open;
        }
        PickerOwner::Detail => {
            state.detail_picker.reminder_custom_open = !state.detail_picker.reminder_custom_open;
        }
    }
    (false, false)
}

fn apply_rem_set_unit(state: &mut AppState, owner: PickerOwner, u: DurationUnit) -> (bool, bool) {
    match owner {
        PickerOwner::QuickAdd => state.quick_add.reminder_custom_unit = u,
        PickerOwner::Detail => state.detail_picker.reminder_custom_unit = u,
    }
    (false, false)
}

fn parse_hhmm_minutes(raw: &str) -> Option<i64> {
    let (h_s, m_s) = raw.trim().split_once(':')?;
    let h = h_s.parse::<i64>().ok()?;
    let m = m_s.parse::<i64>().ok()?;
    ((0..24).contains(&h) && (0..60).contains(&m)).then_some(h * 60 + m)
}

fn apply_rem_add_custom(state: &mut AppState, owner: PickerOwner) -> (bool, bool) {
    let has_time = match owner {
        PickerOwner::QuickAdd => state.quick_add.time_hm.is_some(),
        PickerOwner::Detail => state
            .detail_draft
            .as_ref()
            .and_then(|d| state.snapshot.tasks.iter().find(|t| t.id == d.task_id))
            .is_some_and(|t| t.has_time.unwrap_or(false)),
    };
    let (val_s, unit, time_s) = match owner {
        PickerOwner::QuickAdd => (
            state
                .quick_add
                .reminder_custom_val
                .text()
                .trim()
                .to_string(),
            state.quick_add.reminder_custom_unit,
            state
                .quick_add
                .reminder_custom_time
                .text()
                .trim()
                .to_string(),
        ),
        PickerOwner::Detail => (
            state
                .detail_picker
                .reminder_custom_val
                .text()
                .trim()
                .to_string(),
            state.detail_picker.reminder_custom_unit,
            state
                .detail_picker
                .reminder_custom_time
                .text()
                .trim()
                .to_string(),
        ),
    };
    let signed_off = if has_time {
        let Ok(n) = val_s.parse::<i64>() else {
            return (false, false);
        };
        -(n.max(0) * i64::from(unit.to_minutes_multiplier()))
    } else {
        let days_before = val_s.parse::<i64>().unwrap_or(0).max(0);
        let clock_mins = parse_hhmm_minutes(&time_s).unwrap_or(540);
        clock_mins - days_before * 1440
    };
    let _ = apply_rem_toggle(state, owner, signed_off);
    match owner {
        PickerOwner::QuickAdd => state.quick_add.reminder_custom_open = false,
        PickerOwner::Detail => state.detail_picker.reminder_custom_open = false,
    }
    (false, false)
}

fn apply_rem_commit(state: &mut AppState, owner: PickerOwner, now_ms: i64) -> (bool, bool) {
    match owner {
        PickerOwner::QuickAdd => {
            state.quick_add.active_sub_popover = None;
            (false, false)
        }
        PickerOwner::Detail => {
            let Some(tid) = state.detail_draft.as_ref().map(|d| d.task_id.clone()) else {
                return (false, false);
            };
            let offsets: Vec<i64> = state
                .detail_picker
                .draft_reminders
                .iter()
                .filter_map(|r| r.offset_minutes)
                .collect();
            let is_alarm = state.detail_picker.reminder_is_alarm;
            let constant = state.detail_picker.reminder_constant;
            state.detail_popover = None;
            push_undo(state);
            if let Some(t) = state.snapshot.tasks.iter_mut().find(|t| t.id == tid) {
                if offsets.is_empty() {
                    t.reminders = None;
                } else {
                    if t.scheduled_date.is_none() && t.due_date.is_none() {
                        let today_ms = naive_date_to_local_midnight_ms(Local::now().date_naive());
                        t.scheduled_date = Some(today_ms);
                        t.due_date = Some(today_ms);
                    }
                    let base = t.scheduled_date.or(t.due_date);
                    let has_time = t.has_time.unwrap_or(false);
                    t.reminders = Some(build_reminders_from_offsets(
                        &offsets, base, has_time, is_alarm, constant,
                    ));
                }
                t.updated_at = now_ms;
                state.snapshot.updated_at = now_ms;
                return (true, false);
            }
            (false, false)
        }
    }
}

fn apply_repeat_preset(
    state: &mut AppState,
    owner: PickerOwner,
    preset: u8,
    now_ms: i64,
) -> (bool, bool) {
    let today = Local::now().date_naive();
    match owner {
        PickerOwner::QuickAdd => {
            let anchor = state.quick_add.date_val.unwrap_or(today);
            state.quick_add.repeat_config = repeat_config_for_preset_with_anchor(preset, anchor);
            state.quick_add.active_sub_popover = None;
            (false, false)
        }
        PickerOwner::Detail => {
            let Some(tid) = state.detail_draft.as_ref().map(|d| d.task_id.clone()) else {
                return (false, false);
            };
            let anchor = state
                .snapshot
                .tasks
                .iter()
                .find(|t| t.id == tid)
                .and_then(|t| t.scheduled_date.or(t.due_date))
                .map_or(today, local_ms_to_naive_date);
            let cfg = repeat_config_for_preset_with_anchor(preset, anchor);
            state.detail_popover = None;
            commit_detail_repeat(state, &tid, cfg, now_ms)
        }
    }
}

fn commit_detail_repeat(
    state: &mut AppState,
    tid: &str,
    cfg: Option<RepeatConfig>,
    now_ms: i64,
) -> (bool, bool) {
    push_undo(state);
    if let Some(t) = state.snapshot.tasks.iter_mut().find(|t| t.id == tid) {
        t.repeat_config = cfg;
        if t.repeat_config.is_some() && t.series_id.is_none() {
            t.series_id = Some(t.id.clone());
        }
        t.updated_at = now_ms;
        state.snapshot.updated_at = now_ms;
        return (true, false);
    }
    (false, false)
}

fn apply_repeat_custom_actions(state: &mut AppState, action: &Action, now_ms: i64) -> (bool, bool) {
    let rc = &mut state.detail_picker.repeat_custom;
    match action {
        Action::OpenRepeatCustomBuilder => rc.open = true,
        Action::RepeatCustomSetUnit(u) => rc.unit = *u,
        Action::RepeatCustomToggleSkipWeekends => rc.skip_weekends = !rc.skip_weekends,
        Action::RepeatCustomSetEndMode(m) => rc.end_mode.clone_from(m),
        Action::RepeatCustomSetCalType(c) => rc.calendar_type.clone_from(c),
        Action::RepeatCustomToggleWeekDay(d) => {
            if let Some(pos) = rc.week_days.iter().position(|x| x == d) {
                if rc.week_days.len() > 1 {
                    rc.week_days.remove(pos);
                }
            } else {
                rc.week_days.push(*d);
                rc.week_days.sort_unstable();
            }
        }
        Action::RepeatCustomSetMonthMode(m) => rc.month_mode.clone_from(m),
        Action::RepeatCustomToggleMonthDay(d) => {
            if let Some(pos) = rc.month_days.iter().position(|x| x == d) {
                if rc.month_days.len() > 1 {
                    rc.month_days.remove(pos);
                }
            } else {
                rc.month_days.push(*d);
                rc.month_days.sort_unstable();
            }
        }
        Action::RepeatCustomCyclePosRow { is_year, field } => {
            let row: &mut RepeatPositionRow = if *is_year {
                rc.year_on_the.first_mut()
            } else {
                rc.month_on_the.first_mut()
            }
            .unwrap_or_else(|| unreachable!());
            match field {
                0 => {
                    row.position = match row.position {
                        1 => 2,
                        2 => 3,
                        3 => 4,
                        4 => -1,
                        _ => 1,
                    };
                }
                1 => row.day = (row.day + 1) % 7,
                2 => {
                    let cur = row.month.unwrap_or(1);
                    row.month = Some(if cur >= 12 { 1 } else { cur + 1 });
                }
                _ => {}
            }
        }
        Action::RepeatCustomSetYearMode(m) => rc.year_mode.clone_from(m),
        Action::RepeatCustomSetMissingStrategy(s) => rc.missing_strategy.clone_from(s),
        Action::RepeatCustomCancel => rc.open = false,
        Action::RepeatCustomSave => {
            let cfg = repeat_config_from_custom_draft(rc);
            rc.open = false;
            state.detail_popover = None;
            if let Some(tid) = state.detail_draft.as_ref().map(|d| d.task_id.clone()) {
                return commit_detail_repeat(state, &tid, Some(cfg), now_ms);
            }
        }
        _ => {}
    }
    (false, false)
}

fn apply_tag_toggle(state: &mut AppState, owner: PickerOwner, tag: &str) -> (bool, bool) {
    let list = match owner {
        PickerOwner::QuickAdd => &mut state.quick_add.tags,
        PickerOwner::Detail => &mut state.detail_picker.draft_tags,
    };
    if let Some(pos) = list.iter().position(|t| t.eq_ignore_ascii_case(tag)) {
        list.remove(pos);
    } else {
        list.push(tag.to_string());
    }
    (false, false)
}

fn apply_tag_create_inline(state: &mut AppState, owner: PickerOwner, now_ms: i64) -> (bool, bool) {
    let (raw, color) = match owner {
        PickerOwner::QuickAdd => (
            state
                .quick_add
                .search_buf
                .text()
                .trim()
                .trim_start_matches('#')
                .to_string(),
            "#4772FA".to_string(),
        ),
        PickerOwner::Detail => (
            state
                .detail_picker
                .search_buf
                .text()
                .trim()
                .trim_start_matches('#')
                .to_string(),
            state
                .detail_picker
                .inline_create_color
                .clone()
                .unwrap_or_else(|| "#4772FA".to_string()),
        ),
    };
    if raw.is_empty() {
        return (false, false);
    }
    push_undo(state);
    let _ = create_tag_in_snapshot(&mut state.snapshot, &raw, &color, now_ms);
    let _ = apply_tag_toggle(state, owner, &raw);
    match owner {
        PickerOwner::QuickAdd => state.quick_add.search_buf.clear(),
        PickerOwner::Detail => {
            state.detail_picker.search_buf.clear();
            state.detail_picker.inline_create_open = false;
        }
    }
    (true, false)
}

fn apply_tag_save_detail(state: &mut AppState, now_ms: i64) -> (bool, bool) {
    let Some(tid) = state.detail_draft.as_ref().map(|d| d.task_id.clone()) else {
        return (false, false);
    };
    let next = state.detail_picker.draft_tags.clone();
    state.detail_popover = None;
    push_undo(state);
    if let Some(t) = state.snapshot.tasks.iter_mut().find(|t| t.id == tid) {
        t.tags = (!next.is_empty()).then_some(next);
        t.updated_at = now_ms;
        state.snapshot.updated_at = now_ms;
        return (true, false);
    }
    (false, false)
}

fn apply_proj_select(
    state: &mut AppState,
    owner: PickerOwner,
    pid: Option<&str>,
    now_ms: i64,
) -> (bool, bool) {
    match owner {
        PickerOwner::QuickAdd => {
            state.quick_add.project_id = pid.map(str::to_string);
            state.quick_add.active_sub_popover = None;
            (false, false)
        }
        PickerOwner::Detail => {
            state.detail_popover = None;
            let Some(tid) = state.detail_draft.as_ref().map(|d| d.task_id.clone()) else {
                return (false, false);
            };
            push_undo(state);
            if let Some(t) = state.snapshot.tasks.iter_mut().find(|t| t.id == tid) {
                t.project_id = pid.map(str::to_string);
                t.section_id = None;
                t.updated_at = now_ms;
                state.snapshot.updated_at = now_ms;
                return (true, false);
            }
            (false, false)
        }
    }
}

fn apply_proj_create_inline(state: &mut AppState, now_ms: i64) -> (bool, bool) {
    let name = state.detail_picker.search_buf.text().trim().to_string();
    if name.is_empty() {
        return (false, false);
    }
    let col = state
        .detail_picker
        .inline_create_color
        .clone()
        .unwrap_or_else(|| "#4772FA".to_string());
    let icon = state.detail_picker.inline_create_icon.clone();
    push_undo(state);
    if let Ok(pid) = create_project_in_snapshot(&mut state.snapshot, &name, &col, now_ms) {
        let _ = update_project_in_snapshot(
            &mut state.snapshot,
            &pid,
            &name,
            &col,
            icon.as_deref(),
            now_ms,
        );
        state.detail_picker.search_buf.clear();
        state.detail_picker.inline_create_open = false;
        return apply_proj_select(state, PickerOwner::Detail, Some(&pid), now_ms);
    }
    (false, false)
}

fn open_context_submenu(state: &mut AppState, kind: ContextSubmenuKind) -> (bool, bool) {
    let Some(ctx) = &state.context_menu else {
        return (false, false);
    };
    let real_id = notoplus_domain::recurrence::parse_virtual_task_id(&ctx.task_id)
        .map_or(ctx.task_id.as_str(), |(src, _)| src);
    let draft_tags = state
        .snapshot
        .tasks
        .iter()
        .find(|t| t.id == real_id)
        .and_then(|t| t.tags.clone())
        .unwrap_or_default();
    state.context_submenu = Some(ContextSubmenuState {
        kind,
        search_buf: TextBuffer::new(false),
        draft_tags,
    });
    state.active_input = Some(InputTarget::ContextSubmenuSearch);
    (false, false)
}

fn apply_context_move(state: &mut AppState, pid: Option<&str>, now_ms: i64) -> (bool, bool) {
    let Some(tid) = state.context_menu.as_ref().map(|c| c.task_id.clone()) else {
        return (false, false);
    };
    let real_id = notoplus_domain::recurrence::parse_virtual_task_id(&tid)
        .map_or(tid.as_str(), |(src, _)| src)
        .to_string();
    state.context_menu = None;
    state.context_submenu = None;
    push_undo(state);
    if let Some(t) = state.snapshot.tasks.iter_mut().find(|t| t.id == real_id) {
        t.project_id = pid.map(str::to_string);
        t.section_id = None;
        t.updated_at = now_ms;
        state.snapshot.updated_at = now_ms;
        return (true, false);
    }
    (false, false)
}

fn apply_context_toggle_tag(state: &mut AppState, tag: &str) -> (bool, bool) {
    if let Some(sub) = state.context_submenu.as_mut() {
        if let Some(pos) = sub
            .draft_tags
            .iter()
            .position(|t| t.eq_ignore_ascii_case(tag))
        {
            sub.draft_tags.remove(pos);
        } else {
            sub.draft_tags.push(tag.to_string());
        }
    }
    (false, false)
}

fn apply_context_save_tags(state: &mut AppState, now_ms: i64) -> (bool, bool) {
    let Some(tid) = state.context_menu.as_ref().map(|c| c.task_id.clone()) else {
        return (false, false);
    };
    let Some(sub) = state.context_submenu.take() else {
        return (false, false);
    };
    let real_id = notoplus_domain::recurrence::parse_virtual_task_id(&tid)
        .map_or(tid.as_str(), |(src, _)| src)
        .to_string();
    state.context_menu = None;
    push_undo(state);
    if let Some(t) = state.snapshot.tasks.iter_mut().find(|t| t.id == real_id) {
        t.tags = (!sub.draft_tags.is_empty()).then_some(sub.draft_tags);
        t.updated_at = now_ms;
        state.snapshot.updated_at = now_ms;
        return (true, false);
    }
    (false, false)
}
