use super::{combine_date_time_ms, parse_naive_date_opt};
use crate::shell::NotoShell;
use chrono::{Local, NaiveTime};
use gpui::{Context, Window};
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::models::{ReminderMode, ReminderRecord, RepeatConfig};
use notoplus_domain::recurrence::{
    compute_reminder_timestamp, local_ms_to_naive_date, naive_date_to_local_midnight_ms,
};
use notoplus_domain::tasks_ops::{TaskPatch, update_task_in_snapshot};

impl NotoShell {
    pub(crate) fn add_reminder_to_selected(
        &mut self,
        offset_minutes: i64,
        constant: bool,
        is_alarm: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(tid) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let Some(task) = self.snapshot.tasks.iter().find(|t| t.id == tid).cloned() else {
            return;
        };
        let has_time = task.has_time.unwrap_or(false);
        let signed_offset = if has_time && offset_minutes > 0 {
            -offset_minutes
        } else {
            offset_minutes
        };
        let base_ms = task
            .scheduled_date
            .or(task.due_date)
            .unwrap_or_else(|| naive_date_to_local_midnight_ms(Local::now().date_naive()));
        let trigger_ms = compute_reminder_timestamp(base_ms, signed_offset, has_time);
        let snooze = self
            .tasks_ui
            .detail_popovers
            .reminder_snooze_mins
            .clamp(1, 1440);
        let mut list = task.reminders.unwrap_or_default();
        list.push(ReminderRecord {
            id: uuid::Uuid::new_v4().to_string(),
            r#type: "once".to_string(),
            time: trigger_ms,
            reminder_mode: Some(ReminderMode::Relative),
            offset_minutes: Some(signed_offset),
            constant: constant.then_some(true),
            is_alarm: is_alarm.then_some(true),
            snooze_minutes: constant.then_some(snooze),
            ..ReminderRecord::default()
        });
        let now_ms = Local::now().timestamp_millis();
        if update_task_in_snapshot(
            &mut self.snapshot,
            &tid,
            TaskPatch {
                reminders: Some(Some(list)),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.tasks_ui.detail_popovers.reminder_error = None;
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn add_custom_reminder_from_inputs(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let raw_off = self
            .tasks_ui
            .detail_popovers
            .reminder_offset_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let raw_clock = self
            .tasks_ui
            .detail_popovers
            .reminder_clock_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let constant = self.tasks_ui.detail_popovers.reminder_constant;
        let is_alarm = self.tasks_ui.detail_popovers.reminder_is_alarm;
        let snooze = self
            .tasks_ui
            .detail_popovers
            .reminder_snooze_mins
            .clamp(1, 1440);
        if !raw_off.is_empty()
            && let Ok(mins) = raw_off.parse::<i64>()
        {
            self.add_reminder_to_selected(mins, constant, is_alarm, cx);
            self.tasks_ui
                .detail_popovers
                .reminder_offset_input
                .update(cx, |s, c| s.set_value("", window, c));
            return;
        }
        if !raw_clock.is_empty()
            && let Ok(clock) = NaiveTime::parse_from_str(&raw_clock, "%H:%M")
        {
            let Some(tid) = self.tasks_ui.selected_task_id.clone() else {
                return;
            };
            let Some(task) = self.snapshot.tasks.iter().find(|t| t.id == tid).cloned() else {
                return;
            };
            let day = task
                .scheduled_date
                .or(task.due_date)
                .map_or_else(|| Local::now().date_naive(), local_ms_to_naive_date);
            let abs_ms = combine_date_time_ms(day, Some(clock));
            let mut list = task.reminders.unwrap_or_default();
            list.push(ReminderRecord {
                id: uuid::Uuid::new_v4().to_string(),
                r#type: "once".to_string(),
                time: abs_ms,
                reminder_mode: Some(ReminderMode::Absolute),
                constant: constant.then_some(true),
                is_alarm: is_alarm.then_some(true),
                snooze_minutes: constant.then_some(snooze),
                ..ReminderRecord::default()
            });
            let now_ms = Local::now().timestamp_millis();
            if update_task_in_snapshot(
                &mut self.snapshot,
                &tid,
                TaskPatch {
                    reminders: Some(Some(list)),
                    ..TaskPatch::default()
                },
                now_ms,
            )
            .is_ok()
            {
                self.tasks_ui.detail_popovers.reminder_error = None;
                self.tasks_ui
                    .detail_popovers
                    .reminder_clock_input
                    .update(cx, |s, c| s.set_value("", window, c));
                self.persist_snapshot_change(cx);
            }
            return;
        }
        let strings = desktop_strings_for(self.locale);
        self.tasks_ui.detail_popovers.reminder_error =
            Some(strings.detail_reminder_invalid_err.to_string());
        cx.notify();
    }

    pub(crate) fn set_selected_task_repeat_config(
        &mut self,
        cfg: Option<RepeatConfig>,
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
                repeat_config: Some(cfg),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn mutate_selected_repeat<F>(&mut self, cx: &mut Context<Self>, f: F)
    where
        F: FnOnce(&mut RepeatConfig),
    {
        let Some(tid) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let Some(task) = self.snapshot.tasks.iter().find(|t| t.id == tid) else {
            return;
        };
        let Some(mut cfg) = task.repeat_config.clone() else {
            return;
        };
        f(&mut cfg);
        self.set_selected_task_repeat_config(Some(cfg), cx);
    }

    pub(crate) fn apply_repeat_inputs_from_popover(&mut self, cx: &mut Context<Self>) {
        let interval = self
            .tasks_ui
            .detail_popovers
            .repeat_interval_input
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|&v| v > 0);
        let end_count = self
            .tasks_ui
            .detail_popovers
            .repeat_end_count_input
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|&v| v > 0);
        let end_date = parse_naive_date_opt(
            &self
                .tasks_ui
                .detail_popovers
                .repeat_end_date_input
                .read(cx)
                .value(),
        )
        .map(naive_date_to_local_midnight_ms);
        let start_date = parse_naive_date_opt(
            &self
                .tasks_ui
                .detail_popovers
                .repeat_start_date_input
                .read(cx)
                .value(),
        )
        .map(naive_date_to_local_midnight_ms);
        self.mutate_selected_repeat(cx, |cfg| {
            if let Some(iv) = interval {
                cfg.repeat_interval = iv;
            }
            if let Some(sd) = start_date {
                cfg.start_date = Some(sd);
            }
            if cfg.end_mode.as_deref() == Some("occurrences")
                && let Some(cnt) = end_count
            {
                cfg.end_occurrences = Some(cnt);
            }
            if cfg.end_mode.as_deref() == Some("date")
                && let Some(ed) = end_date
            {
                cfg.end_date = Some(ed);
            }
        });
    }
}
