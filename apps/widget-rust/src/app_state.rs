use crate::error::WidgetResult;
use chrono::{Days, Local, NaiveDate, NaiveTime, TimeZone};
use notoplus_domain::DomainError;
use notoplus_domain::dedup::sanitize_and_deduplicate_tasks;
use notoplus_domain::models::{
    LocaleMode, Priority, ReminderMode, ReminderRecord, RepeatConfig, RepeatUnit, TaskRecord,
    TasksFileSnapshot, ThemeMode, WidgetConfig, WidgetViewMode,
};
use notoplus_domain::recurrence::{
    compute_reminder_timestamp, delete_task_with_cascade, local_hh_mm, local_ms_to_naive_date,
    naive_date_to_local_midnight_ms, toggle_task_completion,
};
use notoplus_storage::ResolvedWorkspace;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum QuickDatePreset {
    Today,
    Tomorrow,
    Inbox,
}

impl QuickDatePreset {
    pub(crate) const fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::Tomorrow,
            2 => Self::Inbox,
            _ => Self::Today,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReminderPreset {
    None,
    AtTime,
    Before5m,
    Before15m,
    Before30m,
    Before1h,
    Morning9am,
}

impl ReminderPreset {
    pub(crate) const fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::AtTime,
            2 => Self::Before5m,
            3 => Self::Before15m,
            4 => Self::Before30m,
            5 => Self::Before1h,
            6 => Self::Morning9am,
            _ => Self::None,
        }
    }

    pub(crate) const fn to_index(self) -> i32 {
        match self {
            Self::None => 0,
            Self::AtTime => 1,
            Self::Before5m => 2,
            Self::Before15m => 3,
            Self::Before30m => 4,
            Self::Before1h => 5,
            Self::Morning9am => 6,
        }
    }

    pub(crate) fn from_task(task: &TaskRecord) -> Self {
        let Some(first) = task.reminders.as_ref().and_then(|r| r.first()) else {
            return Self::None;
        };
        match first.offset_minutes {
            Some(0) => Self::AtTime,
            Some(-5) => Self::Before5m,
            Some(-15) => Self::Before15m,
            Some(-30) => Self::Before30m,
            Some(-60) => Self::Before1h,
            Some(540) => Self::Morning9am,
            _ => {
                if task.has_time.unwrap_or(false) {
                    Self::AtTime
                } else {
                    Self::Morning9am
                }
            }
        }
    }

    const fn offset_minutes(self) -> Option<i64> {
        match self {
            Self::None => None,
            Self::AtTime => Some(0),
            Self::Before5m => Some(-5),
            Self::Before15m => Some(-15),
            Self::Before30m => Some(-30),
            Self::Before1h => Some(-60),
            Self::Morning9am => Some(540),
        }
    }
}

pub(crate) struct DetailDraft {
    pub(crate) task_id: String,
    pub(crate) title: String,
    pub(crate) description: String,
    pub(crate) date_str: String,
    pub(crate) time_str: String,
    pub(crate) priority: Priority,
    pub(crate) project_id: Option<String>,
    pub(crate) reminder_preset: ReminderPreset,
    pub(crate) repeat_unit: Option<RepeatUnit>,
    pub(crate) repeat_interval: u32,
    pub(crate) is_lunar: bool,
}

pub(crate) struct AppState {
    pub(crate) workspace: ResolvedWorkspace,
    pub(crate) snapshot: TasksFileSnapshot,
    pub(crate) config: WidgetConfig,
    pub(crate) selected_date: NaiveDate,
    pub(crate) is_completed_expanded: bool,
    pub(crate) active_detail_id: Option<String>,
    pub(crate) show_delete_confirm: bool,
}

impl AppState {
    pub(crate) fn new(
        workspace: ResolvedWorkspace,
        snapshot: TasksFileSnapshot,
        config: WidgetConfig,
    ) -> Self {
        Self {
            workspace,
            snapshot,
            config,
            selected_date: Local::now().date_naive(),
            is_completed_expanded: false,
            active_detail_id: None,
            show_delete_confirm: false,
        }
    }

    pub(crate) fn effective_is_dark(&self, system_dark: bool) -> bool {
        match self.config.theme {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => system_dark,
        }
    }

    pub(crate) fn apply_external_snapshot(&mut self, mut next: TasksFileSnapshot) {
        sanitize_and_deduplicate_tasks(&mut next);
        self.snapshot = next;
        if let Some(detail_id) = &self.active_detail_id
            && !self.snapshot.tasks.iter().any(|t| &t.id == detail_id)
        {
            self.active_detail_id = None;
            self.show_delete_confirm = false;
        }
    }

    pub(crate) fn apply_manifest_preferences(
        &mut self,
        manifest_theme: Option<ThemeMode>,
        manifest_locale: Option<LocaleMode>,
    ) {
        if let Some(theme) = manifest_theme {
            self.config.theme = theme;
        }
        if let Some(locale) = manifest_locale {
            self.config.locale = locale;
        }
    }

    pub(crate) fn add_quick_task(
        &mut self,
        title: &str,
        date_preset: QuickDatePreset,
        priority: Priority,
        project_id: Option<String>,
        now_ms: i64,
    ) -> bool {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return false;
        }
        let today = Local::now().date_naive();
        let target_date = match date_preset {
            QuickDatePreset::Today => {
                if self.config.view_mode == WidgetViewMode::Timeline {
                    Some(self.selected_date)
                } else {
                    Some(today)
                }
            }
            QuickDatePreset::Tomorrow => Some(today + Days::new(1)),
            QuickDatePreset::Inbox => None,
        };
        let due_date = target_date.map(naive_date_to_local_midnight_ms);
        let effective_project = project_id.or_else(|| {
            if self.config.view_mode == WidgetViewMode::Project {
                self.config.selected_project_id.clone()
            } else {
                None
            }
        });

        let task = TaskRecord {
            id: uuid::Uuid::new_v4().to_string(),
            title: trimmed.to_string(),
            created_at: now_ms,
            updated_at: now_ms,
            due_date,
            scheduled_date: due_date,
            has_time: Some(false),
            project_id: effective_project,
            priority: Some(priority),
            ..TaskRecord::default()
        };
        self.snapshot.tasks.push(task);
        self.snapshot.updated_at = now_ms;
        true
    }

    pub(crate) fn toggle_task(&mut self, task_id: &str, now_ms: i64) -> WidgetResult<()> {
        let _completed = toggle_task_completion(&mut self.snapshot, task_id, now_ms)?;
        sanitize_and_deduplicate_tasks(&mut self.snapshot);
        Ok(())
    }

    pub(crate) fn toggle_subtask(&mut self, subtask_id: &str, now_ms: i64) -> WidgetResult<()> {
        self.toggle_task(subtask_id, now_ms)
    }

    pub(crate) fn add_subtask(&mut self, parent_id: &str, title: &str, now_ms: i64) -> bool {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return false;
        }
        if !self.snapshot.tasks.iter().any(|t| t.id == parent_id) {
            return false;
        }
        let sub = TaskRecord {
            id: format!("{parent_id}__sub__{}", uuid::Uuid::new_v4()),
            title: trimmed.to_string(),
            parent_id: Some(parent_id.to_string()),
            created_at: now_ms,
            updated_at: now_ms,
            ..TaskRecord::default()
        };
        self.snapshot.tasks.push(sub);
        self.snapshot.updated_at = now_ms;
        true
    }

    pub(crate) fn delete_subtask(&mut self, subtask_id: &str, now_ms: i64) -> WidgetResult<()> {
        delete_task_with_cascade(&mut self.snapshot, subtask_id, false, now_ms)?;
        Ok(())
    }

    pub(crate) fn save_task_detail(
        &mut self,
        draft: &DetailDraft,
        now_ms: i64,
    ) -> WidgetResult<()> {
        let idx = self
            .snapshot
            .tasks
            .iter()
            .position(|t| t.id == draft.task_id)
            .ok_or_else(|| DomainError::TaskNotFound(draft.task_id.clone()))?;

        let (new_due_ms, has_time) = parse_detail_due_date(&draft.date_str, &draft.time_str);
        let existing = &mut self.snapshot.tasks[idx];
        let trimmed_title = draft.title.trim();
        if !trimmed_title.is_empty() {
            existing.title = trimmed_title.to_string();
        }
        let trimmed_desc = draft.description.trim();
        existing.description = (!trimmed_desc.is_empty()).then(|| trimmed_desc.to_string());
        existing.due_date = new_due_ms;
        existing.scheduled_date = new_due_ms;
        existing.has_time = Some(has_time);
        existing.priority = Some(draft.priority);
        existing.project_id.clone_from(&draft.project_id);
        existing.updated_at = now_ms;

        apply_detail_reminder(existing, draft, new_due_ms, has_time);
        apply_detail_repeat(existing, draft, new_due_ms);

        self.snapshot.updated_at = now_ms;
        Ok(())
    }

    pub(crate) fn delete_active_detail(
        &mut self,
        delete_series: bool,
        now_ms: i64,
    ) -> WidgetResult<()> {
        let Some(task_id) = self.active_detail_id.clone() else {
            return Ok(());
        };
        delete_task_with_cascade(&mut self.snapshot, &task_id, delete_series, now_ms)?;
        self.active_detail_id = None;
        self.show_delete_confirm = false;
        Ok(())
    }

    pub(crate) fn task_date_time_strings(task: &TaskRecord) -> (String, String) {
        let Some(ms) = task.due_date.or(task.scheduled_date) else {
            return (String::new(), String::new());
        };
        let d = local_ms_to_naive_date(ms).format("%Y-%m-%d").to_string();
        let t = if task.has_time.unwrap_or(false) {
            let (h, m) = local_hh_mm(ms);
            format!("{h:02}:{m:02}")
        } else {
            String::new()
        };
        (d, t)
    }
}

fn parse_detail_due_date(date_str: &str, time_str: &str) -> (Option<i64>, bool) {
    let parsed_date = if date_str.trim().is_empty() {
        None
    } else {
        NaiveDate::parse_from_str(date_str.trim(), "%Y-%m-%d").ok()
    };
    let parsed_time = if time_str.trim().is_empty() {
        None
    } else {
        NaiveTime::parse_from_str(time_str.trim(), "%H:%M").ok()
    };

    match (parsed_date, parsed_time) {
        (Some(d), Some(t)) => {
            let dt = d.and_time(t);
            let ms = match Local.from_local_datetime(&dt) {
                chrono::LocalResult::Single(l) | chrono::LocalResult::Ambiguous(l, _) => {
                    l.timestamp_millis()
                }
                chrono::LocalResult::None => dt.and_utc().timestamp_millis(),
            };
            (Some(ms), true)
        }
        (Some(d), None) => (Some(naive_date_to_local_midnight_ms(d)), false),
        (None, _) => (None, false),
    }
}

fn apply_detail_reminder(
    existing: &mut TaskRecord,
    draft: &DetailDraft,
    new_due_ms: Option<i64>,
    has_time: bool,
) {
    let Some(offset) = draft.reminder_preset.offset_minutes() else {
        existing.reminders = None;
        return;
    };
    let base_due =
        new_due_ms.unwrap_or_else(|| naive_date_to_local_midnight_ms(Local::now().date_naive()));
    let rem_time = compute_reminder_timestamp(base_due, offset, has_time);
    existing.reminders = Some(vec![ReminderRecord {
        id: uuid::Uuid::new_v4().to_string(),
        r#type: if draft.repeat_unit.is_some() {
            "recurring".to_string()
        } else {
            "once".to_string()
        },
        time: rem_time,
        reminder_mode: Some(ReminderMode::Relative),
        offset_minutes: Some(offset),
        constant: Some(false),
        is_alarm: Some(false),
        snooze_minutes: None,
        snoozed_until: None,
        ringtone_path: None,
        status: None,
        extra: BTreeMap::new(),
    }]);
}

fn apply_detail_repeat(existing: &mut TaskRecord, draft: &DetailDraft, new_due_ms: Option<i64>) {
    let Some(unit) = draft.repeat_unit else {
        existing.repeat_config = None;
        return;
    };
    let start_anchor =
        new_due_ms.unwrap_or_else(|| naive_date_to_local_midnight_ms(Local::now().date_naive()));
    let mut next_cfg = existing
        .repeat_config
        .clone()
        .unwrap_or_else(|| RepeatConfig {
            repeat_unit: unit,
            repeat_interval: draft.repeat_interval.max(1),
            start_date: Some(start_anchor),
            selected_week_days: None,
            selected_month_days: None,
            skip_weekends: None,
            calendar_type: Some("solar".to_string()),
            end_mode: Some("never".to_string()),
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
        });
    next_cfg.repeat_unit = unit;
    next_cfg.repeat_interval = draft.repeat_interval.max(1);
    next_cfg.calendar_type = Some(if draft.is_lunar {
        "lunar".to_string()
    } else {
        "solar".to_string()
    });
    if next_cfg.start_date.is_none() {
        next_cfg.start_date = Some(start_anchor);
    }
    existing.repeat_config = Some(next_cfg);
}
