use crate::shell::NotoShell;
use crate::shell::tasks_state::HabitFreqKind;
use chrono::{Days, Local, NaiveDate};
use gpui::{Context, Window};
use notoplus_domain::habits_ops::{
    HabitUpsertInput, create_habit_in_snapshot, delete_habit_in_snapshot,
    increment_habit_log_in_snapshot, toggle_archive_habit_in_snapshot,
    toggle_habit_checkin_in_snapshot, toggle_habit_skip_in_snapshot, update_habit_in_snapshot,
    update_habit_log_note_in_snapshot,
};
use notoplus_domain::models::{
    HabitFrequency, HabitGoalType, HabitReminderConfig, HabitTimeOfDay, format_date_ymd,
    habit_log_id,
};

impl NotoShell {
    pub(crate) fn select_habit(
        &mut self,
        habit_id: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.tasks_ui.habits_ui.selected_habit_id = habit_id;
        self.sync_habit_day_note_input(window, cx);
        cx.notify();
    }

    pub(crate) fn set_habit_selected_date(
        &mut self,
        date: NaiveDate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.tasks_ui.habits_ui.selected_date = date;
        self.tasks_ui.habits_ui.detail_cal_month = date;
        self.sync_habit_day_note_input(window, cx);
        cx.notify();
    }

    pub(crate) fn shift_habit_week(
        &mut self,
        forward: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cur = self.tasks_ui.habits_ui.selected_date;
        let next = if forward {
            cur.checked_add_days(Days::new(7)).unwrap_or(cur)
        } else {
            cur.checked_sub_days(Days::new(7)).unwrap_or(cur)
        };
        self.set_habit_selected_date(next, window, cx);
    }

    pub(crate) fn sync_habit_day_note_input(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let note = self
            .tasks_ui
            .habits_ui
            .selected_habit_id
            .as_deref()
            .and_then(|hid| {
                let ymd = format_date_ymd(self.tasks_ui.habits_ui.selected_date);
                let lid = habit_log_id(hid, &ymd);
                self.snapshot
                    .habit_logs
                    .iter()
                    .find(|l| l.id == lid)
                    .and_then(|l| l.note.clone())
            })
            .unwrap_or_default();
        let inp = self.tasks_ui.habits_ui.day_note_input.clone();
        inp.update(cx, |s, c| s.set_value(note, window, c));
    }

    pub(crate) fn open_new_habit_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let h = &mut self.tasks_ui.habits_ui;
        h.editor_open = true;
        h.editing_habit_id = None;
        h.editor_goal_type = HabitGoalType::Check;
        h.editor_freq_kind = HabitFreqKind::Daily;
        h.editor_specific_days = vec![1, 2, 3, 4, 5];
        h.editor_weekly_target = 3;
        h.editor_time_of_day = HabitTimeOfDay::Anytime;
        h.editor_color = "#4772FA".to_string();
        h.editor_icon = "flame".to_string();
        h.editor_reminder_enabled = false;
        h.editor_reminder_is_alarm = false;
        let name_inp = h.name_input.clone();
        let desc_inp = h.desc_input.clone();
        let target_inp = h.target_input.clone();
        let unit_inp = h.unit_input.clone();
        let time_inp = h.reminder_time_input.clone();
        name_inp.update(cx, |s, c| {
            s.set_value("", window, c);
            s.focus(window, c);
        });
        desc_inp.update(cx, |s, c| s.set_value("", window, c));
        target_inp.update(cx, |s, c| s.set_value("8", window, c));
        unit_inp.update(cx, |s, c| s.set_value("", window, c));
        time_inp.update(cx, |s, c| s.set_value("09:00", window, c));
        cx.notify();
    }

    pub(crate) fn open_edit_habit_modal(
        &mut self,
        habit_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(rec) = self
            .snapshot
            .habits
            .iter()
            .find(|h| h.id == habit_id)
            .cloned()
        else {
            return;
        };
        let h = &mut self.tasks_ui.habits_ui;
        h.editor_open = true;
        h.editing_habit_id = Some(rec.id.clone());
        h.editor_goal_type = rec.goal_type;
        match &rec.frequency {
            HabitFrequency::Daily => h.editor_freq_kind = HabitFreqKind::Daily,
            HabitFrequency::SpecificDays { days } => {
                h.editor_freq_kind = HabitFreqKind::SpecificDays;
                h.editor_specific_days.clone_from(days);
            }
            HabitFrequency::TimesPerWeek { target_per_week } => {
                h.editor_freq_kind = HabitFreqKind::TimesPerWeek;
                h.editor_weekly_target = *target_per_week;
            }
        }
        h.editor_time_of_day = rec.time_of_day;
        h.editor_color.clone_from(&rec.color);
        h.editor_icon.clone_from(&rec.icon);
        let (rem_en, rem_alarm, rem_hhmm) = rec.reminder.as_ref().map_or_else(
            || (false, false, "09:00".to_string()),
            |r| (r.enabled, r.is_alarm, r.time_hhmm.clone()),
        );
        h.editor_reminder_enabled = rem_en;
        h.editor_reminder_is_alarm = rem_alarm;

        let name_inp = h.name_input.clone();
        let desc_inp = h.desc_input.clone();
        let target_inp = h.target_input.clone();
        let unit_inp = h.unit_input.clone();
        let time_inp = h.reminder_time_input.clone();
        name_inp.update(cx, |s, c| {
            s.set_value(rec.name, window, c);
            s.focus(window, c);
        });
        desc_inp.update(cx, |s, c| {
            s.set_value(rec.description.unwrap_or_default(), window, c);
        });
        target_inp.update(cx, |s, c| {
            s.set_value(rec.target_value.to_string(), window, c);
        });
        unit_inp.update(cx, |s, c| s.set_value(rec.unit, window, c));
        time_inp.update(cx, |s, c| s.set_value(rem_hhmm, window, c));
        cx.notify();
    }

    pub(crate) fn submit_habit_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let h = &self.tasks_ui.habits_ui;
        let name = h.name_input.read(cx).value().trim().to_string();
        if name.is_empty() {
            return;
        }
        let desc = h.desc_input.read(cx).value().trim().to_string();
        let target = h
            .target_input
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(1)
            .max(1);
        let unit = h.unit_input.read(cx).value().trim().to_string();
        let hhmm = h.reminder_time_input.read(cx).value().trim().to_string();
        let frequency = match h.editor_freq_kind {
            HabitFreqKind::Daily => HabitFrequency::Daily,
            HabitFreqKind::SpecificDays => HabitFrequency::SpecificDays {
                days: h.editor_specific_days.clone(),
            },
            HabitFreqKind::TimesPerWeek => HabitFrequency::TimesPerWeek {
                target_per_week: h.editor_weekly_target.clamp(1, 7),
            },
        };
        let reminder = h.editor_reminder_enabled.then(|| HabitReminderConfig {
            enabled: true,
            time_hhmm: if hhmm.is_empty() {
                "09:00".to_string()
            } else {
                hhmm
            },
            is_alarm: h.editor_reminder_is_alarm,
        });
        let input = HabitUpsertInput {
            name,
            description: (!desc.is_empty()).then_some(desc),
            icon: h.editor_icon.clone(),
            color: h.editor_color.clone(),
            goal_type: h.editor_goal_type,
            target_value: target,
            step_value: 1,
            unit,
            frequency,
            time_of_day: h.editor_time_of_day,
            reminder,
        };
        let editing_id = h.editing_habit_id.clone();
        let now_ms = Local::now().timestamp_millis();
        if let Some(hid) = editing_id {
            if update_habit_in_snapshot(&mut self.snapshot, &hid, input, now_ms).is_ok() {
                self.tasks_ui.habits_ui.editor_open = false;
                self.tasks_ui.habits_ui.editing_habit_id = None;
                self.persist_snapshot_change(cx);
            }
        } else if let Ok(new_id) = create_habit_in_snapshot(&mut self.snapshot, input, now_ms) {
            self.tasks_ui.habits_ui.editor_open = false;
            self.tasks_ui.habits_ui.selected_habit_id = Some(new_id);
            self.sync_habit_day_note_input(window, cx);
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn toggle_habit_checkin(
        &mut self,
        habit_id: &str,
        date: NaiveDate,
        cx: &mut Context<Self>,
    ) {
        let now_ms = Local::now().timestamp_millis();
        if toggle_habit_checkin_in_snapshot(&mut self.snapshot, habit_id, date, now_ms).is_ok() {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn increment_habit_progress(
        &mut self,
        habit_id: &str,
        date: NaiveDate,
        delta: i32,
        cx: &mut Context<Self>,
    ) {
        let now_ms = Local::now().timestamp_millis();
        if increment_habit_log_in_snapshot(&mut self.snapshot, habit_id, date, delta, now_ms)
            .is_ok()
        {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn toggle_habit_skip(
        &mut self,
        habit_id: &str,
        date: NaiveDate,
        cx: &mut Context<Self>,
    ) {
        let now_ms = Local::now().timestamp_millis();
        if toggle_habit_skip_in_snapshot(&mut self.snapshot, habit_id, date, None, now_ms).is_ok() {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn save_selected_habit_day_note(&mut self, cx: &mut Context<Self>) {
        let Some(hid) = self.tasks_ui.habits_ui.selected_habit_id.clone() else {
            return;
        };
        let date = self.tasks_ui.habits_ui.selected_date;
        let note = self
            .tasks_ui
            .habits_ui
            .day_note_input
            .read(cx)
            .value()
            .to_string();
        let now_ms = Local::now().timestamp_millis();
        if update_habit_log_note_in_snapshot(&mut self.snapshot, &hid, date, &note, now_ms).is_ok()
        {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn toggle_archive_habit(&mut self, habit_id: &str, cx: &mut Context<Self>) {
        let now_ms = Local::now().timestamp_millis();
        if toggle_archive_habit_in_snapshot(&mut self.snapshot, habit_id, now_ms).is_ok() {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn confirm_delete_habit(&mut self, habit_id: &str, cx: &mut Context<Self>) {
        let now_ms = Local::now().timestamp_millis();
        if delete_habit_in_snapshot(&mut self.snapshot, habit_id, now_ms).is_ok() {
            if self.tasks_ui.habits_ui.selected_habit_id.as_deref() == Some(habit_id) {
                self.tasks_ui.habits_ui.selected_habit_id = None;
            }
            self.tasks_ui.habits_ui.confirm_delete_habit_id = None;
            self.persist_snapshot_change(cx);
        }
    }
}
