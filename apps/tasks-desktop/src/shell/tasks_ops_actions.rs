mod projects_tags_ops;
mod quick_add_and_inputs;
mod reminders_repeat_ops;

use crate::shell::NotoShell;
use crate::shell::sidebar::NavSection;
use crate::shell::tasks_actions::build_draft_for_task;
use crate::shell::tasks_state::{
    DatePopoverSubView, DeleteConfirmState, DetailPopoverKind, DurationUnit,
    PendingRepeatEditAction, PickerSubView, ReminderSubView, RepeatSubView,
};
use chrono::{Local, NaiveDate, NaiveTime, Timelike as _};
use gpui::{Context, Window};
use notoplus_domain::models::{ReminderMode, ReminderRecord};
use notoplus_domain::recurrence::{
    auto_spawn_missed_tasks, cancel_task_with_recurrence, compute_reminder_timestamp,
    has_explicit_time, local_hh_mm, local_ms_to_naive_date, naive_date_to_local_midnight_ms,
    parse_virtual_task_id, split_recurring_task,
};
use notoplus_domain::tasks_ops::{
    TaskPatch, create_project_in_snapshot, create_tag_in_snapshot, duplicate_task_in_snapshot,
    update_project_in_snapshot, update_task_in_snapshot,
};

const DETAIL_AUTOSAVE_DEBOUNCE_MS: u64 = 550;

pub(super) fn parse_naive_date_opt(raw: &str) -> Option<NaiveDate> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").ok()
}

pub(super) fn combine_date_time_ms(date: NaiveDate, time: Option<NaiveTime>) -> i64 {
    if let Some(t) = time {
        let dt = date.and_time(t);
        dt.and_local_timezone(Local).earliest().map_or_else(
            || naive_date_to_local_midnight_ms(date),
            |d| d.timestamp_millis(),
        )
    } else {
        naive_date_to_local_midnight_ms(date)
    }
}

impl NotoShell {
    pub(crate) fn open_detail_popover(
        &mut self,
        kind: DetailPopoverKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.tasks_ui.detail_popovers.kind == kind {
            self.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
            cx.notify();
            return;
        }
        self.tasks_ui.detail_popovers.kind = kind;
        let Some(tid) = self.tasks_ui.selected_task_id.clone() else {
            cx.notify();
            return;
        };
        let Some(task) = self.snapshot.tasks.iter().find(|t| t.id == tid).cloned() else {
            cx.notify();
            return;
        };
        let dp = &mut self.tasks_ui.detail_popovers;
        match kind {
            DetailPopoverKind::Date => {
                let s_date = task.scheduled_date.map(local_ms_to_naive_date);
                let d_date = task.due_date.map(local_ms_to_naive_date);
                dp.date_sub_view = DatePopoverSubView::Date;
                dp.time_selecting_minutes = false;
                dp.draft_start_date = s_date.or(d_date);
                dp.draft_due_date = d_date;
                dp.draft_time_hhmm = task
                    .scheduled_date
                    .or(task.due_date)
                    .filter(|&ms| task.has_time.unwrap_or(false) || has_explicit_time(ms))
                    .map(local_hh_mm);
                dp.cal_anchor_month = s_date
                    .or(d_date)
                    .unwrap_or_else(|| Local::now().date_naive());
                dp.multi_day_mode = s_date.is_some() && d_date.is_some() && d_date != s_date;
                let due_str = d_date.map_or_else(String::new, |d| d.format("%Y-%m-%d").to_string());
                self.tasks_ui.syncing_detail_inputs = true;
                self.tasks_ui
                    .detail_popovers
                    .due_date_input
                    .update(cx, |s, c| s.set_value(due_str, window, c));
                self.tasks_ui.syncing_detail_inputs = false;
            }
            DetailPopoverKind::Duration => {
                dp.draft_duration_mins = task.duration;
                let (val_str, unit) = match task.duration {
                    Some(m) if m >= 10_080 && m % 10_080 == 0 => {
                        ((m / 10_080).to_string(), DurationUnit::Week)
                    }
                    Some(m) if m >= 1440 && m % 1440 == 0 => {
                        ((m / 1440).to_string(), DurationUnit::Day)
                    }
                    Some(m) if m >= 60 && m % 60 == 0 => ((m / 60).to_string(), DurationUnit::Hour),
                    Some(m) => (m.to_string(), DurationUnit::Min),
                    None => (String::new(), DurationUnit::Min),
                };
                dp.draft_duration_unit = unit;
                dp.duration_input
                    .update(cx, |s, c| s.set_value(val_str, window, c));
            }
            DetailPopoverKind::Reminder => {
                dp.reminder_sub_view = ReminderSubView::Main;
                dp.custom_rem_unit = DurationUnit::Min;
                dp.draft_reminders = task.reminders.clone().unwrap_or_default();
                dp.reminder_constant = dp
                    .draft_reminders
                    .iter()
                    .any(|r| r.constant.unwrap_or(false));
                dp.reminder_is_alarm = dp
                    .draft_reminders
                    .iter()
                    .any(|r| r.is_alarm.unwrap_or(false));
                dp.reminder_error = None;
                dp.reminder_offset_input
                    .update(cx, |s, c| s.set_value("15", window, c));
                dp.reminder_clock_input
                    .update(cx, |s, c| s.set_value("09:00", window, c));
            }
            DetailPopoverKind::Repeat => {
                self.seed_repeat_popover_inputs(&task, window, cx);
            }
            DetailPopoverKind::Project => {
                dp.project_sub_view = PickerSubView::List;
                dp.project_create_color = "#3B82F6".to_string();
                dp.project_create_icon = "folder".to_string();
                dp.project_create_sub_picker = None;
                dp.project_search_query.clear();
                dp.project_search_input
                    .update(cx, |s, c| s.set_value("", window, c));
            }
            DetailPopoverKind::Tags => {
                dp.tags_sub_view = PickerSubView::List;
                dp.draft_tags = task.tags.clone().unwrap_or_default();
                dp.tag_create_color = "#3B82F6".to_string();
                dp.tag_create_color_open = false;
                self.tasks_ui
                    .detail_tag_input
                    .update(cx, |s, c| s.set_value("", window, c));
            }
            DetailPopoverKind::None
            | DetailPopoverKind::Priority
            | DetailPopoverKind::MoreMenu
            | DetailPopoverKind::RepeatEditScope => {}
        }
        cx.notify();
    }

    fn seed_repeat_popover_inputs(
        &mut self,
        task: &notoplus_domain::models::TaskRecord,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let dp = &mut self.tasks_ui.detail_popovers;
        dp.repeat_sub_view = RepeatSubView::Presets;
        dp.repeat_to_menu_open = false;
        dp.draft_repeat.clone_from(&task.repeat_config);
        if let Some(cfg) = &task.repeat_config {
            dp.repeat_lunar = cfg.calendar_type.as_deref() == Some("lunar");
            dp.repeat_interval_input.update(cx, |s, c| {
                s.set_value(cfg.repeat_interval.to_string(), window, c);
            });
            dp.repeat_end_count_input.update(cx, |s, c| {
                s.set_value(cfg.end_occurrences.unwrap_or(10).to_string(), window, c);
            });
            let end_ymd = cfg.end_date.map_or_else(String::new, |ms| {
                local_ms_to_naive_date(ms).format("%Y-%m-%d").to_string()
            });
            dp.repeat_end_date_input
                .update(cx, |s, c| s.set_value(end_ymd, window, c));
            let start_ymd = cfg.start_date.map_or_else(String::new, |ms| {
                local_ms_to_naive_date(ms).format("%Y-%m-%d").to_string()
            });
            dp.repeat_start_date_input
                .update(cx, |s, c| s.set_value(start_ymd, window, c));
        } else {
            dp.repeat_lunar = false;
            dp.repeat_interval_input
                .update(cx, |s, c| s.set_value("1", window, c));
            dp.repeat_end_count_input
                .update(cx, |s, c| s.set_value("10", window, c));
            dp.repeat_end_date_input
                .update(cx, |s, c| s.set_value("", window, c));
            let start_ymd = task
                .scheduled_date
                .or(task.due_date)
                .map_or_else(String::new, |ms| {
                    local_ms_to_naive_date(ms).format("%Y-%m-%d").to_string()
                });
            dp.repeat_start_date_input
                .update(cx, |s, c| s.set_value(start_ymd, window, c));
        }
    }

    pub(crate) fn commit_detail_date_popover(&mut self, cx: &mut Context<Self>) {
        let dp = &self.tasks_ui.detail_popovers;
        let start = dp.draft_start_date;
        let due = if dp.multi_day_mode {
            dp.draft_due_date.or(start)
        } else {
            None
        };
        let time_str = dp
            .draft_time_hhmm
            .map_or_default(|(h, m)| format!("{h:02}:{m:02}"));
        self.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
        self.apply_selected_task_schedule_range(start, due, Some(time_str.as_str()), cx);
    }

    pub(crate) fn commit_detail_duration_popover(&mut self, cx: &mut Context<Self>) {
        let raw = self
            .tasks_ui
            .detail_popovers
            .duration_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let mult = self
            .tasks_ui
            .detail_popovers
            .draft_duration_unit
            .multiplier_minutes();
        let mins = raw
            .parse::<i64>()
            .ok()
            .filter(|&v| v > 0)
            .map(|v| v.saturating_mul(mult))
            .or(self.tasks_ui.detail_popovers.draft_duration_mins);
        self.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
        self.set_selected_task_duration(mins, cx);
    }

    pub(crate) fn commit_detail_reminders_popover(&mut self, cx: &mut Context<Self>) {
        let Some(tid) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let is_const = self.tasks_ui.detail_popovers.reminder_constant;
        let is_alarm = self.tasks_ui.detail_popovers.reminder_is_alarm;
        let snooze = self
            .tasks_ui
            .detail_popovers
            .reminder_snooze_mins
            .clamp(1, 1440);
        let mut list = self.tasks_ui.detail_popovers.draft_reminders.clone();
        for rem in &mut list {
            rem.constant = is_const.then_some(true);
            rem.is_alarm = is_alarm.then_some(true);
            rem.snooze_minutes = is_const.then_some(snooze);
        }
        let next = (!list.is_empty()).then_some(list);
        self.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
        let now_ms = Local::now().timestamp_millis();
        if update_task_in_snapshot(
            &mut self.snapshot,
            &tid,
            TaskPatch {
                reminders: Some(next),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn toggle_draft_reminder_preset(
        &mut self,
        offset_minutes: i64,
        cx: &mut Context<Self>,
    ) {
        let Some(tid) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let Some(task) = self.snapshot.tasks.iter().find(|t| t.id == tid).cloned() else {
            return;
        };
        let has_time = task.has_time.unwrap_or(false)
            || task
                .scheduled_date
                .or(task.due_date)
                .is_some_and(has_explicit_time);
        let signed = if has_time && offset_minutes > 0 {
            -offset_minutes
        } else {
            offset_minutes
        };
        let dp = &mut self.tasks_ui.detail_popovers;
        if let Some(pos) = dp.draft_reminders.iter().position(|r| {
            r.reminder_mode == Some(ReminderMode::Relative) && r.offset_minutes == Some(signed)
        }) {
            dp.draft_reminders.remove(pos);
        } else {
            let base_ms = task
                .scheduled_date
                .or(task.due_date)
                .unwrap_or_else(|| naive_date_to_local_midnight_ms(Local::now().date_naive()));
            let trigger_ms = compute_reminder_timestamp(base_ms, signed, has_time);
            dp.draft_reminders.push(ReminderRecord {
                id: uuid::Uuid::new_v4().to_string(),
                r#type: "once".to_string(),
                time: trigger_ms,
                reminder_mode: Some(ReminderMode::Relative),
                offset_minutes: Some(signed),
                constant: dp.reminder_constant.then_some(true),
                is_alarm: dp.reminder_is_alarm.then_some(true),
                snooze_minutes: dp.reminder_constant.then_some(dp.reminder_snooze_mins),
                ..ReminderRecord::default()
            });
        }
        cx.notify();
    }

    pub(crate) fn add_draft_custom_reminder(&mut self, cx: &mut Context<Self>) {
        let Some(tid) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let Some(task) = self.snapshot.tasks.iter().find(|t| t.id == tid).cloned() else {
            return;
        };
        let dp = &self.tasks_ui.detail_popovers;
        let val = dp
            .reminder_offset_input
            .read(cx)
            .value()
            .trim()
            .parse::<i64>()
            .ok()
            .filter(|&v| v >= 0)
            .unwrap_or(15);
        let unit = dp.custom_rem_unit;
        let has_time = task.has_time.unwrap_or(false)
            || task
                .scheduled_date
                .or(task.due_date)
                .is_some_and(has_explicit_time);
        let clock =
            NaiveTime::parse_from_str(dp.reminder_clock_input.read(cx).value().trim(), "%H:%M")
                .unwrap_or_else(|_| NaiveTime::from_hms_opt(9, 0, 0).unwrap_or_default());
        let mins_in_day = i64::from(clock.hour() * 60 + clock.minute());
        let offset = match unit {
            DurationUnit::Min => {
                if has_time {
                    -val
                } else {
                    mins_in_day - val
                }
            }
            DurationUnit::Hour => {
                if has_time {
                    -val.saturating_mul(60)
                } else {
                    mins_in_day - val.saturating_mul(60)
                }
            }
            DurationUnit::Day | DurationUnit::Week => {
                let days = if unit == DurationUnit::Week {
                    val.saturating_mul(7)
                } else {
                    val
                };
                if has_time {
                    -days.saturating_mul(1440)
                } else {
                    mins_in_day - days.saturating_mul(1440)
                }
            }
        };
        let base_ms = task
            .scheduled_date
            .or(task.due_date)
            .unwrap_or_else(|| naive_date_to_local_midnight_ms(Local::now().date_naive()));
        let trigger_ms = compute_reminder_timestamp(base_ms, offset, has_time);
        let dp_mut = &mut self.tasks_ui.detail_popovers;
        dp_mut.draft_reminders.push(ReminderRecord {
            id: uuid::Uuid::new_v4().to_string(),
            r#type: "once".to_string(),
            time: trigger_ms,
            reminder_mode: Some(ReminderMode::Relative),
            offset_minutes: Some(offset),
            constant: dp_mut.reminder_constant.then_some(true),
            is_alarm: dp_mut.reminder_is_alarm.then_some(true),
            snooze_minutes: dp_mut
                .reminder_constant
                .then_some(dp_mut.reminder_snooze_mins),
            ..ReminderRecord::default()
        });
        dp_mut.reminder_sub_view = ReminderSubView::Main;
        dp_mut.reminder_error = None;
        cx.notify();
    }

    pub(crate) fn commit_detail_create_project_inline(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = self
            .tasks_ui
            .detail_popovers
            .quick_project_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if name.is_empty() {
            return;
        }
        let color = self.tasks_ui.detail_popovers.project_create_color.clone();
        let icon = self.tasks_ui.detail_popovers.project_create_icon.clone();
        let now_ms = Local::now().timestamp_millis();
        if let Ok(pid) = create_project_in_snapshot(&mut self.snapshot, &name, &color, now_ms) {
            let _ = update_project_in_snapshot(
                &mut self.snapshot,
                &pid,
                &name,
                &color,
                Some(icon.as_str()),
                now_ms,
            );
            self.tasks_ui
                .detail_popovers
                .quick_project_input
                .update(cx, |s, c| s.set_value("", window, c));
            self.tasks_ui.detail_popovers.project_sub_view = PickerSubView::List;
            self.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
            if let Some(tid) = self.tasks_ui.selected_task_id.clone() {
                self.assign_task_project(&tid, Some(pid), cx);
            } else {
                self.persist_snapshot_change(cx);
            }
        }
    }

    pub(crate) fn commit_detail_create_tag_inline(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = self
            .tasks_ui
            .detail_tag_input
            .read(cx)
            .value()
            .trim()
            .trim_start_matches('#')
            .to_string();
        if name.is_empty() {
            return;
        }
        let color = self.tasks_ui.detail_popovers.tag_create_color.clone();
        let now_ms = Local::now().timestamp_millis();
        let _ = create_tag_in_snapshot(&mut self.snapshot, &name, &color, now_ms);
        if !self
            .tasks_ui
            .detail_popovers
            .draft_tags
            .iter()
            .any(|t| t.eq_ignore_ascii_case(&name))
        {
            self.tasks_ui.detail_popovers.draft_tags.push(name);
        }
        self.tasks_ui.detail_popovers.tags_sub_view = PickerSubView::List;
        self.tasks_ui.detail_popovers.tag_create_color_open = false;
        self.tasks_ui
            .detail_tag_input
            .update(cx, |s, c| s.set_value("", window, c));
        self.persist_snapshot_change(cx);
    }

    pub(crate) fn duplicate_task_by_id(&mut self, task_id: &str, cx: &mut Context<Self>) {
        let now_ms = Local::now().timestamp_millis();
        if duplicate_task_in_snapshot(&mut self.snapshot, task_id, now_ms).is_ok() {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn request_delete_task_by_id(&mut self, task_id: &str, cx: &mut Context<Self>) {
        let is_recurring = if let Some((src_id, _)) = parse_virtual_task_id(task_id) {
            self.snapshot
                .tasks
                .iter()
                .find(|t| t.id == src_id)
                .is_some_and(|t| t.repeat_config.is_some() || t.series_id.is_some())
        } else {
            self.snapshot
                .tasks
                .iter()
                .find(|t| t.id == task_id)
                .is_some_and(|t| t.repeat_config.is_some() || t.series_id.is_some())
        };
        self.tasks_ui.delete_confirm = DeleteConfirmState::Pending {
            task_id: task_id.to_string(),
            is_recurring,
        };
        cx.notify();
    }

    pub(crate) fn run_auto_spawn_if_needed(&mut self, cx: &mut Context<Self>) {
        if self.active_account.is_none() {
            return;
        }
        let today = Local::now().date_naive();
        if self.tasks_ui.last_auto_spawn_date == Some(today) {
            return;
        }
        self.tasks_ui.last_auto_spawn_date = Some(today);
        let now_ms = Local::now().timestamp_millis();
        if auto_spawn_missed_tasks(&mut self.snapshot, now_ms) {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn persist_task_view_prefs(&mut self, cx: &mut Context<Self>) {
        let vp = self.prefs.task_view_prefs.clone();
        self.tasks_ui.sync_from_task_view_prefs(&vp);
        self.refresh_view_cache();
        self.persist_prefs_async(cx);
        cx.notify();
    }

    fn detail_inputs_differ_from_stored(&self, task_id: &str, cx: &Context<Self>) -> bool {
        let Some(draft) = build_draft_for_task(&self.snapshot, task_id) else {
            return false;
        };
        let ui = &self.tasks_ui;
        ui.detail_title_input.read(cx).value().as_ref() != draft.title
            || ui.detail_desc_input.read(cx).value().as_ref() != draft.desc
            || ui.detail_date_input.read(cx).value().as_ref() != draft.date_ymd
            || ui.detail_time_input.read(cx).value().as_ref() != draft.time_hhmm
    }

    pub(crate) fn schedule_detail_auto_save(&mut self, cx: &mut Context<Self>) {
        if self.tasks_ui.syncing_detail_inputs || self.tasks_ui.pending_detail_sync.is_some() {
            return;
        }
        let Some(tid) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        if !self.detail_inputs_differ_from_stored(&tid, cx) {
            return;
        }
        self.tasks_ui.detail_dirty = true;
        if self.needs_recurring_edit_scope(&tid) {
            cx.notify();
            return;
        }
        self.tasks_ui.detail_auto_save_seq = self.tasks_ui.detail_auto_save_seq.wrapping_add(1);
        let seq = self.tasks_ui.detail_auto_save_seq;
        cx.spawn(async move |this, async_cx| {
            async_cx
                .background_executor()
                .timer(std::time::Duration::from_millis(
                    DETAIL_AUTOSAVE_DEBOUNCE_MS,
                ))
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                if shell.tasks_ui.detail_dirty && shell.tasks_ui.detail_auto_save_seq == seq {
                    shell.flush_detail_auto_save(inner_cx);
                }
            });
        })
        .detach();
    }

    pub(crate) fn flush_detail_auto_save(&mut self, cx: &mut Context<Self>) {
        if !self.tasks_ui.detail_dirty {
            return;
        }
        self.tasks_ui.detail_dirty = false;
        self.request_recurring_aware_save(cx);
    }

    pub(crate) fn toggle_task_cancelled(&mut self, task_id: &str, cx: &mut Context<Self>) {
        let before = self.snapshot.clone();
        let now_ms = Local::now().timestamp_millis();
        if cancel_task_with_recurrence(&mut self.snapshot, task_id, now_ms).is_ok() {
            self.undo_stack.record_before("Won't Do", &before);
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn is_selected_recurring_series(&self, task_id: &str) -> bool {
        if self.active_section == NavSection::Recurring {
            return false;
        }
        self.snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .is_some_and(|t| t.repeat_config.is_some() && !t.completed)
    }

    fn needs_recurring_edit_scope(&self, task_id: &str) -> bool {
        self.is_selected_recurring_series(task_id)
            && self
                .tasks_ui
                .detail_popovers
                .repeat_edit_confirmed_for_task
                .as_deref()
                != Some(task_id)
    }

    pub(crate) fn request_recurring_aware_save(&mut self, cx: &mut Context<Self>) {
        let Some(tid) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        if self.needs_recurring_edit_scope(&tid)
            && self
                .tasks_ui
                .detail_popovers
                .pending_repeat_action
                .is_none()
        {
            self.tasks_ui.detail_popovers.pending_repeat_action =
                Some(PendingRepeatEditAction::UpdateDetails);
            self.tasks_ui.detail_popovers.kind = DetailPopoverKind::RepeatEditScope;
            cx.notify();
            return;
        }
        self.save_selected_task_details(cx);
    }

    pub(crate) fn apply_pending_repeat_edit_scope(
        &mut self,
        single_only: bool,
        cx: &mut Context<Self>,
    ) {
        let action = self.tasks_ui.detail_popovers.pending_repeat_action.take();
        self.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
        let Some(tid) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        self.tasks_ui.detail_popovers.repeat_edit_confirmed_for_task = Some(tid.clone());
        if single_only {
            let now_ms = Local::now().timestamp_millis();
            let _ = split_recurring_task(&mut self.snapshot, &tid, now_ms);
        }
        match action {
            Some(PendingRepeatEditAction::UpdateDetails) => self.save_selected_task_details(cx),
            None => self.persist_snapshot_change(cx),
        }
    }

    pub(crate) fn set_selected_task_duration(
        &mut self,
        minutes: Option<i64>,
        cx: &mut Context<Self>,
    ) {
        let Some(tid) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let now_ms = Local::now().timestamp_millis();
        if update_task_in_snapshot(
            &mut self.snapshot,
            &tid,
            TaskPatch {
                duration: Some(minutes.filter(|&m| m > 0)),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn apply_custom_duration_from_input(
        &mut self,
        multiplier: i64,
        cx: &mut Context<Self>,
    ) {
        let raw = self
            .tasks_ui
            .detail_popovers
            .duration_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if let Ok(val) = raw.parse::<i64>()
            && val > 0
        {
            self.set_selected_task_duration(Some(val.saturating_mul(multiplier)), cx);
        }
    }

    pub(crate) fn apply_selected_task_schedule_range(
        &mut self,
        start_date: Option<NaiveDate>,
        due_date: Option<NaiveDate>,
        time_hhmm: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let Some(tid) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let existing_time = self
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == tid)
            .and_then(|t| {
                let ms = t.scheduled_date.or(t.due_date)?;
                if t.has_time.unwrap_or(false) {
                    let (h, m) = local_hh_mm(ms);
                    NaiveTime::from_hms_opt(h, m, 0)
                } else {
                    None
                }
            });
        let parsed_time = match time_hhmm {
            Some(s) if s.trim().is_empty() => None,
            Some(s) => NaiveTime::parse_from_str(s.trim(), "%H:%M").ok(),
            None => existing_time,
        };
        let (norm_start, norm_due) = match (start_date, due_date) {
            (Some(s), Some(d)) if d < s => (Some(d), Some(s)),
            other => other,
        };
        let has_time = parsed_time.is_some();
        let sched_ms = norm_start.map(|d| combine_date_time_ms(d, parsed_time));
        let due_ms = norm_due
            .or(norm_start)
            .map(|d| combine_date_time_ms(d, parsed_time));
        let now_ms = Local::now().timestamp_millis();
        if update_task_in_snapshot(
            &mut self.snapshot,
            &tid,
            TaskPatch {
                scheduled_date: Some(sched_ms),
                due_date: Some(due_ms),
                has_time: Some(has_time),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            if let Some(draft) = build_draft_for_task(&self.snapshot, &tid) {
                self.tasks_ui.pending_schedule_sync =
                    Some((draft.date_ymd, draft.due_ymd, draft.time_hhmm));
            }
            self.persist_snapshot_change(cx);
        }
    }
}
