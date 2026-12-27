use crate::app_state::AppState;
use chrono::{Datelike, Days, Local, NaiveDate, NaiveTime, TimeZone, Weekday};
use notoplus_domain::filters::{active_projects, find_tag_color_hex};
use notoplus_domain::i18n::{desktop_strings_for, strings_for};
use notoplus_domain::models::{
    LocaleMode, Priority, ProjectRecord, ReminderMode, ReminderRecord, RepeatConfig, RepeatUnit,
    TasksFileSnapshot, WidgetViewMode,
};
use notoplus_domain::nlp_parser::{KnownProjectRef, ParsedNaturalTask, parse_natural_task_command};
use notoplus_domain::recurrence::{
    compute_reminder_timestamp, local_hh_mm, local_ms_to_naive_date,
    naive_date_to_local_midnight_ms, to_local_date_key,
};
use notoplus_domain::tasks_analytics::build_month_grid;
use notoplus_domain::tasks_ops::{
    NewTaskInput, add_subtask_in_snapshot, create_project_in_snapshot, create_tag_in_snapshot,
    create_task_in_snapshot,
};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum QaSubPopover {
    #[default]
    None = 0,
    Schedule = 1,
    Time = 2,
    Duration = 3,
    Priority = 4,
    Reminder = 5,
    Tags = 6,
    Repeat = 7,
    Project = 8,
}

impl QaSubPopover {
    pub(crate) const fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::Schedule,
            2 => Self::Time,
            3 => Self::Duration,
            4 => Self::Priority,
            5 => Self::Reminder,
            6 => Self::Tags,
            7 => Self::Repeat,
            8 => Self::Project,
            _ => Self::None,
        }
    }

    pub(crate) const fn to_index(self) -> i32 {
        self as i32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum QaDurationUnit {
    #[default]
    Min = 0,
    Hour = 1,
    Day = 2,
    Week = 3,
}

impl QaDurationUnit {
    pub(crate) const fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::Hour,
            2 => Self::Day,
            3 => Self::Week,
            _ => Self::Min,
        }
    }

    pub(crate) const fn to_index(self) -> i32 {
        self as i32
    }

    const fn multiplier_mins(self) -> i64 {
        match self {
            Self::Min => 1,
            Self::Hour => 60,
            Self::Day => 1_440,
            Self::Week => 10_080,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct QaSubtaskDraft {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) completed: bool,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Calendar cell visual highlight flags mirrored directly to Slint QuickAddCalCell"
)]
#[derive(Debug, Clone)]
pub(crate) struct QaCalendarCell {
    pub(crate) date_key: String,
    pub(crate) solar_day: i32,
    pub(crate) lunar_label: String,
    pub(crate) is_current_month: bool,
    pub(crate) is_today: bool,
    pub(crate) is_selected: bool,
    pub(crate) is_in_range: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct QaPreviewChip {
    pub(crate) label: String,
    pub(crate) tone: i32, // 0=info/accent, 1=warn, 2=danger, 3=muted
}

#[derive(Debug, Clone)]
pub(crate) struct QaReminderOption {
    pub(crate) label: String,
    pub(crate) offset_minutes: i64,
    pub(crate) selected: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct QaTagOption {
    pub(crate) name: String,
    pub(crate) color_hex: String,
    pub(crate) selected: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct QaTokenHint {
    pub(crate) kind: i32, // 0 = #tag, 1 = @project
    pub(crate) id: String,
    pub(crate) value: String,
    pub(crate) display: String,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Tracks orthogonal Quick Add popover toggles (modal, multi-day, lunar, time-min, constant reminder, subtasks, NLP)"
)]
#[derive(Debug, Clone)]
pub(crate) struct QuickAddDraft {
    pub(crate) modal_open: bool,
    pub(crate) active_sub: QaSubPopover,
    pub(crate) title: String,
    pub(crate) description: String,
    pub(crate) date_val: Option<NaiveDate>,
    pub(crate) due_date_val: Option<NaiveDate>,
    pub(crate) multi_day: bool,
    pub(crate) cal_anchor_month: NaiveDate,
    pub(crate) cal_sub_view: i32, // 0=Date, 1=MonthGrid, 2=YearGrid
    pub(crate) show_lunar: bool,
    pub(crate) time_hhmm: Option<(u32, u32)>,
    pub(crate) time_selecting_minutes: bool,
    pub(crate) duration_mins: Option<i64>,
    pub(crate) duration_unit: QaDurationUnit,
    pub(crate) duration_custom_input: String,
    pub(crate) priority: Priority,
    pub(crate) reminder_offsets: Vec<i64>,
    pub(crate) reminder_constant: bool,
    pub(crate) tags: Vec<String>,
    pub(crate) tag_search: String,
    pub(crate) repeat_unit: Option<RepeatUnit>,
    pub(crate) repeat_interval: u32,
    pub(crate) repeat_weekdays_only: bool,
    pub(crate) repeat_is_lunar: bool,
    pub(crate) project_id: Option<String>,
    pub(crate) project_search: String,
    pub(crate) new_project_color: String,
    pub(crate) show_subtasks_area: bool,
    pub(crate) subtasks: Vec<QaSubtaskDraft>,
    pub(crate) new_subtask_title: String,
    pub(crate) nlp_enabled: bool,
}

impl Default for QuickAddDraft {
    fn default() -> Self {
        let today = Local::now().date_naive();
        Self {
            modal_open: false,
            active_sub: QaSubPopover::None,
            title: String::new(),
            description: String::new(),
            date_val: None,
            due_date_val: None,
            multi_day: false,
            cal_anchor_month: today,
            cal_sub_view: 0,
            show_lunar: true,
            time_hhmm: None,
            time_selecting_minutes: false,
            duration_mins: None,
            duration_unit: QaDurationUnit::Min,
            duration_custom_input: String::new(),
            priority: Priority::None,
            reminder_offsets: Vec::new(),
            reminder_constant: false,
            tags: Vec::new(),
            tag_search: String::new(),
            repeat_unit: None,
            repeat_interval: 1,
            repeat_weekdays_only: false,
            repeat_is_lunar: false,
            project_id: None,
            project_search: String::new(),
            new_project_color: "#4772FA".to_string(),
            show_subtasks_area: false,
            subtasks: Vec::new(),
            new_subtask_title: String::new(),
            nlp_enabled: true,
        }
    }
}

pub(crate) fn shift_naive_month(date: NaiveDate, delta_months: i32) -> NaiveDate {
    let total = date.year() * 12 + (i32::try_from(date.month()).unwrap_or(1) - 1) + delta_months;
    let year = total.div_euclid(12);
    let month = u32::try_from(total.rem_euclid(12) + 1).unwrap_or(1);
    let next_first = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };
    let last_day = next_first
        .and_then(|d| d.pred_opt())
        .map_or(28, |d| d.day());
    NaiveDate::from_ymd_opt(year, month, date.day().min(last_day)).unwrap_or(date)
}

fn deterministic_tag_hex(name: &str) -> &'static str {
    const PALETTE: [&str; 8] = [
        "#4772FA", "#10B981", "#F59E0B", "#EC4899", "#8B5CF6", "#06B6D4", "#F97316", "#EF4444",
    ];
    let hash = name.bytes().fold(0_usize, |acc, b| {
        acc.wrapping_mul(31).wrapping_add(usize::from(b))
    });
    PALETTE[hash % PALETTE.len()]
}

impl QuickAddDraft {
    pub(crate) fn open_for_context(
        &mut self,
        view_mode: WidgetViewMode,
        selected_date: NaiveDate,
        selected_project_id: Option<&str>,
    ) {
        let today = Local::now().date_naive();
        self.modal_open = true;
        self.active_sub = QaSubPopover::None;
        if self.date_val.is_none() {
            self.date_val = match view_mode {
                WidgetViewMode::Timeline | WidgetViewMode::Habits => Some(selected_date),
                WidgetViewMode::Overdue => Some(today),
                WidgetViewMode::Inbox | WidgetViewMode::Project => None,
            };
        }
        self.cal_anchor_month = self.date_val.unwrap_or(selected_date);
        if self.project_id.is_none() && view_mode == WidgetViewMode::Project {
            self.project_id = selected_project_id.map(str::to_string);
        }
    }

    pub(crate) fn reset(&mut self, keep_open: bool) {
        let nlp = self.nlp_enabled;
        let lunar = self.show_lunar;
        *self = Self {
            modal_open: keep_open,
            nlp_enabled: nlp,
            show_lunar: lunar,
            ..Self::default()
        };
    }

    pub(crate) fn toggle_sub(&mut self, target: QaSubPopover) {
        if self.active_sub == target {
            self.active_sub = QaSubPopover::None;
        } else {
            if target == QaSubPopover::Schedule {
                self.cal_sub_view = 0;
                self.cal_anchor_month = self.date_val.unwrap_or_else(|| Local::now().date_naive());
            } else if target == QaSubPopover::Time {
                self.time_selecting_minutes = false;
            }
            self.active_sub = target;
        }
    }

    pub(crate) fn apply_date_shortcut(&mut self, kind: i32) {
        let today = Local::now().date_naive();
        let target = match kind {
            1 => today + Days::new(1),
            2 => today + Days::new(7),
            3 => {
                let next = shift_naive_month(today, 1);
                NaiveDate::from_ymd_opt(next.year(), next.month(), 1).unwrap_or(next)
            }
            _ => today,
        };
        self.date_val = Some(target);
        self.due_date_val = self.multi_day.then_some(target);
        self.cal_anchor_month = target;
        self.cal_sub_view = 0;
    }

    pub(crate) fn select_calendar_month(&mut self, month: u32) {
        let yr = self.cal_anchor_month.year();
        self.cal_anchor_month =
            NaiveDate::from_ymd_opt(yr, month.clamp(1, 12), 1).unwrap_or(self.cal_anchor_month);
        self.cal_sub_view = 0;
    }

    pub(crate) fn select_calendar_year(&mut self, year: i32) {
        let m = self.cal_anchor_month.month();
        self.cal_anchor_month =
            NaiveDate::from_ymd_opt(year, m, 1).unwrap_or(self.cal_anchor_month);
        self.cal_sub_view = 0;
    }

    pub(crate) fn shift_calendar_years(&mut self, delta_years: i32) {
        let yr = self.cal_anchor_month.year() + delta_years;
        let m = self.cal_anchor_month.month();
        self.cal_anchor_month = NaiveDate::from_ymd_opt(yr, m, 1).unwrap_or(self.cal_anchor_month);
    }

    pub(crate) fn year_grid_start(&self) -> i32 {
        (self.cal_anchor_month.year() / 12) * 12
    }

    pub(crate) fn select_calendar_day(&mut self, date: NaiveDate) {
        if self.multi_day {
            match (self.date_val, self.due_date_val) {
                (Some(s), Some(e)) if e > s => {
                    self.date_val = Some(date);
                    self.due_date_val = Some(date);
                }
                (Some(s), _) => {
                    if date >= s {
                        self.due_date_val = Some(date);
                    } else {
                        self.date_val = Some(date);
                        self.due_date_val = Some(s);
                    }
                }
                (None, _) => {
                    self.date_val = Some(date);
                    self.due_date_val = Some(date);
                }
            }
        } else {
            self.date_val = Some(date);
            self.due_date_val = None;
        }
    }

    pub(crate) fn clear_date(&mut self) {
        self.date_val = None;
        self.due_date_val = None;
        self.multi_day = false;
        self.time_hhmm = None;
    }

    pub(crate) fn toggle_multi_day(&mut self) {
        self.multi_day = !self.multi_day;
        if self.multi_day && self.due_date_val.is_none() {
            self.due_date_val = self.date_val;
        } else if !self.multi_day {
            self.due_date_val = None;
        }
    }

    pub(crate) fn set_time_am_pm(&mut self, want_pm: bool) {
        let (h24, m) = self.time_hhmm.unwrap_or((9, 0));
        let h12 = h24 % 12;
        let next_h = if want_pm { h12 + 12 } else { h12 };
        self.time_hhmm = Some((next_h, m));
    }

    pub(crate) fn pick_time_grid_value(&mut self, val: u32) {
        let (h24, m) = self.time_hhmm.unwrap_or((9, 0));
        if self.time_selecting_minutes {
            self.time_hhmm = Some((h24, val.min(59)));
            self.time_selecting_minutes = false;
        } else {
            let is_pm = h24 >= 12;
            let next_h = match (is_pm, val.clamp(1, 12)) {
                (false, 12) => 0,
                (true, 12) => 12,
                (true, x) => x + 12,
                (false, x) => x,
            };
            self.time_hhmm = Some((next_h, m));
            self.time_selecting_minutes = true;
        }
    }

    pub(crate) fn time_display_parts(&self) -> (String, String, bool) {
        let (h24, m) = self.time_hhmm.unwrap_or((9, 0));
        let is_pm = h24 >= 12;
        let h12 = match h24 % 12 {
            0 => 12,
            v => v,
        };
        (format!("{h12:02}"), format!("{m:02}"), is_pm)
    }

    pub(crate) fn apply_custom_duration(&mut self) {
        let parsed = self.duration_custom_input.trim().parse::<i64>().ok();
        if let Some(v) = parsed.filter(|&n| n > 0) {
            self.duration_mins = Some(v.saturating_mul(self.duration_unit.multiplier_mins()));
        }
        self.active_sub = QaSubPopover::None;
    }

    pub(crate) fn toggle_reminder_offset(&mut self, offset: i64) {
        if let Some(pos) = self.reminder_offsets.iter().position(|&v| v == offset) {
            self.reminder_offsets.remove(pos);
        } else {
            self.reminder_offsets.push(offset);
        }
    }

    pub(crate) fn toggle_tag(&mut self, name: &str) {
        let trimmed = name.trim().trim_start_matches('#');
        if trimmed.is_empty() {
            return;
        }
        if let Some(pos) = self
            .tags
            .iter()
            .position(|t| t.eq_ignore_ascii_case(trimmed))
        {
            self.tags.remove(pos);
        } else {
            self.tags.push(trimmed.to_string());
        }
    }

    pub(crate) fn create_tag_in_state(&mut self, state: &mut AppState, now_ms: i64) -> bool {
        let cleaned = self.tag_search.trim().trim_start_matches('#').to_string();
        if cleaned.is_empty() {
            return false;
        }
        let color = deterministic_tag_hex(&cleaned);
        let _ = create_tag_in_snapshot(&mut state.snapshot, &cleaned, color, now_ms);
        if !self.tags.iter().any(|t| t.eq_ignore_ascii_case(&cleaned)) {
            self.tags.push(cleaned);
        }
        self.tag_search.clear();
        true
    }

    pub(crate) fn can_create_tag_name(&self, snapshot: &TasksFileSnapshot) -> String {
        let cleaned = self.tag_search.trim().trim_start_matches('#');
        if cleaned.is_empty() {
            return String::new();
        }
        let exists = snapshot
            .tags
            .iter()
            .any(|t| t.name.eq_ignore_ascii_case(cleaned))
            || self.tags.iter().any(|t| t.eq_ignore_ascii_case(cleaned));
        if exists {
            String::new()
        } else {
            cleaned.to_string()
        }
    }

    pub(crate) fn filtered_projects(&self, snapshot: &TasksFileSnapshot) -> Vec<ProjectRecord> {
        let q = self.project_search.trim().to_lowercase();
        let mut projs = active_projects(snapshot);
        projs.sort_by_key(|pr| pr.name.to_lowercase());
        if q.is_empty() {
            projs
        } else {
            projs
                .into_iter()
                .filter(|pr| pr.name.to_lowercase().contains(&q))
                .collect()
        }
    }

    pub(crate) fn can_create_project_name(&self, snapshot: &TasksFileSnapshot) -> String {
        let cleaned = self.project_search.trim();
        if cleaned.is_empty() {
            return String::new();
        }
        let exists = active_projects(snapshot)
            .iter()
            .any(|pr| pr.name.eq_ignore_ascii_case(cleaned));
        if exists {
            String::new()
        } else {
            cleaned.to_string()
        }
    }

    pub(crate) fn create_project_in_state(&mut self, state: &mut AppState, now_ms: i64) -> bool {
        let cleaned = self.project_search.trim().to_string();
        if cleaned.is_empty() {
            return false;
        }
        let color = if self.new_project_color.trim().is_empty() {
            "#4772FA"
        } else {
            self.new_project_color.as_str()
        };
        let Ok(pid) = create_project_in_snapshot(&mut state.snapshot, &cleaned, color, now_ms)
        else {
            return false;
        };
        self.project_id = Some(pid);
        self.project_search.clear();
        self.active_sub = QaSubPopover::None;
        true
    }

    pub(crate) fn repeat_preset_labels(&self, locale: LocaleMode) -> [String; 6] {
        let anchor_d = self.date_val.unwrap_or_else(|| Local::now().date_naive());
        let wd = weekday_long_label(anchor_d.weekday(), locale);
        let day_num = anchor_d.day();
        let mo_lbl = month_short_label(anchor_d.month(), locale);
        if locale == LocaleMode::Vi {
            [
                "Không lặp".to_string(),
                "Hàng ngày".to_string(),
                "Ngày trong tuần (T2–T6)".to_string(),
                format!("Hàng tuần ({wd})"),
                format!("Hàng tháng (Ngày {day_num})"),
                format!("Hàng năm ({day_num} {mo_lbl})"),
            ]
        } else {
            [
                "No repeat".to_string(),
                "Daily".to_string(),
                "Every weekday (Mon–Fri)".to_string(),
                format!("Weekly ({wd})"),
                format!("Monthly (Day {day_num})"),
                format!("Yearly ({mo_lbl} {day_num})"),
            ]
        }
    }

    pub(crate) fn build_token_hints(&self, snapshot: &TasksFileSnapshot) -> Vec<QaTokenHint> {
        let last = self.title.split_whitespace().last().unwrap_or("");
        if let Some(th) = last.strip_prefix('#').map(str::to_lowercase) {
            return snapshot
                .tags
                .iter()
                .filter(|t| th.is_empty() || t.name.to_lowercase().contains(&th))
                .take(5)
                .map(|t| QaTokenHint {
                    kind: 0,
                    id: t.id.clone(),
                    value: t.name.clone(),
                    display: format!("#{}", t.name),
                })
                .collect();
        }
        if let Some(ph) = last.strip_prefix('@').map(str::to_lowercase) {
            return active_projects(snapshot)
                .into_iter()
                .filter(|pr| ph.is_empty() || pr.name.to_lowercase().contains(&ph))
                .take(5)
                .map(|pr| QaTokenHint {
                    kind: 1,
                    id: pr.id,
                    value: pr.name.clone(),
                    display: format!("@{}", pr.name),
                })
                .collect();
        }
        Vec::new()
    }

    pub(crate) fn apply_token_hint(&mut self, kind: i32, value: &str, id: &str) {
        if kind == 0 {
            let prefix = self.title.rsplit_once('#').map_or("", |(p, _)| p);
            self.title = format!("{prefix}#{value} ");
            if !self.tags.iter().any(|t| t.eq_ignore_ascii_case(value)) {
                self.tags.push(value.to_string());
            }
        } else {
            let prefix = self
                .title
                .rsplit_once('@')
                .map_or("", |(p, _)| p)
                .trim_end();
            self.title = prefix.to_string();
            if !id.is_empty() {
                self.project_id = Some(id.to_string());
            }
        }
    }

    pub(crate) fn apply_repeat_preset(&mut self, idx: i32) {
        self.repeat_weekdays_only = false;
        self.repeat_interval = 1;
        self.repeat_unit = match idx {
            1 => Some(RepeatUnit::Day),
            2 => {
                self.repeat_weekdays_only = true;
                Some(RepeatUnit::Day)
            }
            3 => Some(RepeatUnit::Week),
            4 => Some(RepeatUnit::Month),
            5 => Some(RepeatUnit::Year),
            _ => None,
        };
    }

    pub(crate) fn repeat_preset_idx(&self) -> i32 {
        match (self.repeat_unit, self.repeat_weekdays_only) {
            (None, _) => 0,
            (Some(RepeatUnit::Day), false) => 1,
            (Some(RepeatUnit::Day), true) => 2,
            (Some(RepeatUnit::Week), _) => 3,
            (Some(RepeatUnit::Month), _) => 4,
            (Some(RepeatUnit::Year), _) => 5,
        }
    }

    pub(crate) fn add_subtask_draft(&mut self) {
        let trimmed = self.new_subtask_title.trim();
        if trimmed.is_empty() {
            return;
        }
        self.subtasks.push(QaSubtaskDraft {
            id: uuid::Uuid::new_v4().to_string(),
            title: trimmed.to_string(),
            completed: false,
        });
        self.new_subtask_title.clear();
        self.show_subtasks_area = true;
    }

    pub(crate) fn toggle_subtask_draft(&mut self, id: &str) {
        if let Some(sub) = self.subtasks.iter_mut().find(|s| s.id == id) {
            sub.completed = !sub.completed;
        }
    }

    pub(crate) fn remove_subtask_draft(&mut self, id: &str) {
        self.subtasks.retain(|s| s.id != id);
    }

    pub(crate) fn format_date_label(&self, locale: LocaleMode) -> String {
        let Some(start) = self.date_val else {
            return String::new();
        };
        let strings = desktop_strings_for(locale);
        let today = Local::now().date_naive();
        let tomorrow = today + Days::new(1);
        let base = if start == today {
            strings.task_today_btn.to_string()
        } else if start == tomorrow {
            strings.task_tomorrow_btn.to_string()
        } else {
            format!("{:02}/{:02}", start.day(), start.month())
        };
        if self.multi_day
            && let Some(end) = self.due_date_val
            && end > start
        {
            return format!("{base} - {:02}/{:02}", end.day(), end.month());
        }
        base
    }

    pub(crate) fn format_time_label(&self) -> String {
        self.time_hhmm
            .map_or_default(|(h, m)| format!("{h:02}:{m:02}"))
    }

    pub(crate) fn format_duration_label(&self, locale: LocaleMode) -> String {
        let Some(mins) = self.duration_mins.filter(|&m| m > 0) else {
            return String::new();
        };
        let is_vi = locale == LocaleMode::Vi;
        if mins % 10_080 == 0 {
            let w = mins / 10_080;
            return if is_vi {
                format!("{w}t")
            } else {
                format!("{w}w")
            };
        }
        if mins % 1_440 == 0 {
            let d = mins / 1_440;
            return if is_vi {
                format!("{d}n")
            } else {
                format!("{d}d")
            };
        }
        if mins >= 60 {
            let h = mins / 60;
            let rem = mins % 60;
            if rem == 0 {
                return format!("{h}h");
            }
            return format!("{h}h{rem}m");
        }
        format!("{mins}m")
    }

    pub(crate) fn build_calendar_cells(
        &self,
        snapshot: &TasksFileSnapshot,
        locale: LocaleMode,
    ) -> Vec<QaCalendarCell> {
        let today = Local::now().date_naive();
        let wstrings = strings_for(locale);
        let selected_ref = self.date_val.unwrap_or(today);
        let grid = build_month_grid(
            snapshot,
            self.cal_anchor_month,
            selected_ref,
            today,
            wstrings,
        );
        let anchor_month = self.cal_anchor_month.month();
        grid.into_iter()
            .map(|cell| {
                let d = cell.date;
                let is_selected =
                    self.date_val == Some(d) || (self.multi_day && self.due_date_val == Some(d));
                let is_in_range = match (self.multi_day, self.date_val, self.due_date_val) {
                    (true, Some(s), Some(e)) if e > s => d > s && d < e,
                    _ => false,
                };
                QaCalendarCell {
                    date_key: to_local_date_key(d),
                    solar_day: i32::try_from(d.day()).unwrap_or(1),
                    lunar_label: if self.show_lunar {
                        cell.lunar_label
                    } else {
                        String::new()
                    },
                    is_current_month: d.month() == anchor_month,
                    is_today: d == today,
                    is_selected,
                    is_in_range,
                }
            })
            .collect()
    }

    pub(crate) fn build_nlp_chips(
        &self,
        snapshot: &TasksFileSnapshot,
        locale: LocaleMode,
    ) -> Vec<QaPreviewChip> {
        if !self.nlp_enabled || self.title.trim().is_empty() {
            return Vec::new();
        }
        let known = collect_known_projects(snapshot);
        let parsed =
            parse_natural_task_command(&self.title, Local::now().timestamp_millis(), &known);
        let strings = desktop_strings_for(locale);
        let wstrings = strings_for(locale);
        let mut chips = Vec::new();

        if let Some(ms) = parsed.scheduled_date {
            let d = local_ms_to_naive_date(ms);
            let label = if parsed.has_time {
                let (h, m) = local_hh_mm(ms);
                format!("{:02}/{:02} {h:02}:{m:02}", d.day(), d.month())
            } else {
                format!("{:02}/{:02}", d.day(), d.month())
            };
            chips.push(QaPreviewChip { label, tone: 0 });
        }
        if parsed.priority != Priority::None {
            let lbl = match parsed.priority {
                Priority::None => wstrings.priority_none,
                Priority::Low => wstrings.priority_low,
                Priority::Medium => wstrings.priority_medium,
                Priority::High => wstrings.priority_high,
                Priority::Urgent => wstrings.priority_urgent,
            };
            let tone = if matches!(parsed.priority, Priority::Urgent | Priority::High) {
                2
            } else {
                1
            };
            chips.push(QaPreviewChip {
                label: lbl.to_string(),
                tone,
            });
        }
        if let Some(ref pname) = parsed.project_name {
            let label = if parsed.is_new_project {
                format!("{} {pname}", strings.nlp_new_project_prefix)
            } else {
                format!("@{pname}")
            };
            chips.push(QaPreviewChip { label, tone: 0 });
        }
        if parsed.repeat_config.is_some() {
            chips.push(QaPreviewChip {
                label: wstrings.detail_repeat_label.to_string(),
                tone: 0,
            });
        }
        if !parsed.reminders.is_empty() {
            chips.push(QaPreviewChip {
                label: format!(
                    "{} ({})",
                    strings.detail_reminders_label,
                    parsed.reminders.len()
                ),
                tone: 1,
            });
        }
        for tag in &parsed.tags {
            chips.push(QaPreviewChip {
                label: format!("#{tag}"),
                tone: 3,
            });
        }
        chips
    }

    pub(crate) fn build_reminder_options(&self, locale: LocaleMode) -> Vec<QaReminderOption> {
        let is_vi = locale == LocaleMode::Vi;
        let has_time = self.time_hhmm.is_some();
        let presets: &[(&str, i64)] = if has_time {
            if is_vi {
                &[
                    ("Đúng giờ", 0),
                    ("Trước 5 phút", -5),
                    ("Trước 15 phút", -15),
                    ("Trước 30 phút", -30),
                    ("Trước 1 giờ", -60),
                    ("Trước 1 ngày", -1440),
                ]
            } else {
                &[
                    ("On time", 0),
                    ("5 minutes early", -5),
                    ("15 minutes early", -15),
                    ("30 minutes early", -30),
                    ("1 hour early", -60),
                    ("1 day early", -1440),
                ]
            }
        } else if is_vi {
            &[
                ("Trong ngày (09:00)", 540),
                ("Trước 1 ngày (09:00)", -900),
                ("Trước 2 ngày (09:00)", -2340),
                ("Trước 1 tuần (09:00)", -9540),
            ]
        } else {
            &[
                ("On the day (09:00)", 540),
                ("1 day early (09:00)", -900),
                ("2 days early (09:00)", -2340),
                ("1 week early (09:00)", -9540),
            ]
        };

        presets
            .iter()
            .map(|&(label, off)| QaReminderOption {
                label: label.to_string(),
                offset_minutes: off,
                selected: self.reminder_offsets.contains(&off),
            })
            .collect()
    }

    pub(crate) fn build_tag_options(&self, snapshot: &TasksFileSnapshot) -> Vec<QaTagOption> {
        let q = self
            .tag_search
            .trim()
            .trim_start_matches('#')
            .to_lowercase();
        let mut names: Vec<String> = snapshot.tags.iter().map(|t| t.name.clone()).collect();
        for t in &self.tags {
            if !names.iter().any(|x| x.eq_ignore_ascii_case(t)) {
                names.push(t.clone());
            }
        }
        names.sort_by_key(|n| n.to_lowercase());
        names
            .into_iter()
            .filter(|n| q.is_empty() || n.to_lowercase().contains(&q))
            .map(|name| {
                let color_hex = find_tag_color_hex(snapshot, &name)
                    .unwrap_or_else(|| deterministic_tag_hex(&name))
                    .to_string();
                let selected = self.tags.iter().any(|t| t.eq_ignore_ascii_case(&name));
                QaTagOption {
                    name,
                    color_hex,
                    selected,
                }
            })
            .collect()
    }

    pub(crate) fn submit_into_state(&mut self, state: &mut AppState, now_ms: i64) -> bool {
        let raw_title = self.title.trim().to_string();
        if raw_title.is_empty() {
            return false;
        }
        let parsed = self.nlp_enabled.then(|| {
            let known = collect_known_projects(&state.snapshot);
            parse_natural_task_command(&raw_title, now_ms, &known)
        });

        let final_title = parsed
            .as_ref()
            .map(|p| p.title.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or(&raw_title)
            .to_string();

        let (scheduled_ms, due_ms, has_time) = self.resolve_submission_schedule(parsed.as_ref());
        let priority = resolve_priority(self.priority, parsed.as_ref());
        let project_id =
            resolve_project_id(self.project_id.clone(), parsed.as_ref(), state, now_ms);
        let tags = merge_tags(&self.tags, parsed.as_ref(), state, now_ms);
        let repeat_config = self.build_repeat_config(scheduled_ms, parsed.as_ref());
        let reminders = self.build_reminders(
            scheduled_ms,
            has_time,
            repeat_config.is_some(),
            parsed.as_ref(),
        );
        let duration = self.duration_mins;
        let desc = self.description.trim();

        let input = NewTaskInput {
            title: final_title,
            description: (!desc.is_empty()).then(|| desc.to_string()),
            scheduled_date: scheduled_ms,
            due_date: due_ms,
            has_time,
            duration,
            priority,
            project_id,
            section_id: None,
            tags,
            repeat_config,
            reminders,
        };
        let Ok(task_id) = create_task_in_snapshot(&mut state.snapshot, input, now_ms) else {
            return false;
        };

        for sub in &self.subtasks {
            if let Ok(sub_id) =
                add_subtask_in_snapshot(&mut state.snapshot, &task_id, &sub.title, now_ms)
                && sub.completed
                && let Some(rec) = state.snapshot.tasks.iter_mut().find(|t| t.id == sub_id)
            {
                rec.completed = true;
                rec.completed_at = Some(now_ms);
            }
        }

        self.reset(false);
        true
    }

    fn resolve_submission_schedule(
        &self,
        parsed: Option<&ParsedNaturalTask>,
    ) -> (Option<i64>, Option<i64>, bool) {
        if let Some(start_date) = self.date_val {
            let (sched_ms, has_time) = match self.time_hhmm {
                Some((h, m)) => (local_date_time_ms(start_date, h, m), true),
                None => (naive_date_to_local_midnight_ms(start_date), false),
            };
            let due_ms = if self.multi_day
                && let Some(end_date) = self.due_date_val
                && end_date >= start_date
            {
                match self.time_hhmm {
                    Some((h, m)) => Some(local_date_time_ms(end_date, h, m)),
                    None => Some(naive_date_to_local_midnight_ms(end_date)),
                }
            } else {
                Some(sched_ms)
            };
            return (Some(sched_ms), due_ms, has_time);
        }
        if let Some(p) = parsed
            && let Some(ms) = p.scheduled_date
        {
            return (Some(ms), p.due_date.or(Some(ms)), p.has_time);
        }
        (None, None, false)
    }

    fn build_repeat_config(
        &self,
        scheduled_ms: Option<i64>,
        parsed: Option<&ParsedNaturalTask>,
    ) -> Option<RepeatConfig> {
        let Some(unit) = self.repeat_unit else {
            return parsed.and_then(|p| p.repeat_config.clone());
        };
        let anchor = scheduled_ms
            .unwrap_or_else(|| naive_date_to_local_midnight_ms(Local::now().date_naive()));
        let anchor_date = local_ms_to_naive_date(anchor);
        let cal_type = if self.repeat_is_lunar {
            "lunar"
        } else {
            "solar"
        };
        let selected_week_days = (unit == RepeatUnit::Week).then(|| {
            vec![i32::try_from(anchor_date.weekday().num_days_from_sunday()).unwrap_or(1)]
        });
        let selected_month_days = (unit == RepeatUnit::Month)
            .then(|| vec![i32::try_from(anchor_date.day()).unwrap_or(1)]);

        Some(RepeatConfig {
            repeat_unit: unit,
            repeat_interval: self.repeat_interval.max(1),
            start_date: Some(anchor),
            selected_week_days,
            selected_month_days,
            skip_weekends: self.repeat_weekdays_only.then_some(true),
            calendar_type: Some(cal_type.to_string()),
            end_mode: Some("never".to_string()),
            end_date: None,
            end_occurrences: None,
            month_repeat_mode: (unit == RepeatUnit::Month).then(|| "each".to_string()),
            month_on_the_rows: None,
            year_repeat_mode: None,
            year_each_rows: None,
            year_on_the_rows: None,
            missing_day_strategy: Some("clamp".to_string()),
            excluded_dates: None,
            extra: BTreeMap::new(),
        })
    }

    fn build_reminders(
        &self,
        scheduled_ms: Option<i64>,
        has_time: bool,
        is_recurring: bool,
        parsed: Option<&ParsedNaturalTask>,
    ) -> Option<Vec<ReminderRecord>> {
        if self.reminder_offsets.is_empty() {
            return parsed
                .filter(|p| !p.reminders.is_empty())
                .map(|p| p.reminders.clone());
        }
        let base_ms = scheduled_ms
            .unwrap_or_else(|| naive_date_to_local_midnight_ms(Local::now().date_naive()));
        let kind = if is_recurring { "recurring" } else { "once" };
        let items: Vec<ReminderRecord> = self
            .reminder_offsets
            .iter()
            .map(|&off| ReminderRecord {
                id: uuid::Uuid::new_v4().to_string(),
                r#type: kind.to_string(),
                time: compute_reminder_timestamp(base_ms, off, has_time),
                reminder_mode: Some(ReminderMode::Relative),
                offset_minutes: Some(off),
                constant: Some(self.reminder_constant),
                is_alarm: Some(false),
                snooze_minutes: self.reminder_constant.then_some(5),
                snoozed_until: None,
                ringtone_path: None,
                status: None,
                extra: BTreeMap::new(),
            })
            .collect();
        Some(items)
    }
}

fn local_date_time_ms(date: NaiveDate, hour: u32, min: u32) -> i64 {
    let Some(t) = NaiveTime::from_hms_opt(hour.min(23), min.min(59), 0) else {
        return naive_date_to_local_midnight_ms(date);
    };
    let dt = date.and_time(t);
    match Local.from_local_datetime(&dt) {
        chrono::LocalResult::Single(l) | chrono::LocalResult::Ambiguous(l, _) => {
            l.timestamp_millis()
        }
        chrono::LocalResult::None => dt.and_utc().timestamp_millis(),
    }
}

fn collect_known_projects(snapshot: &TasksFileSnapshot) -> Vec<KnownProjectRef> {
    snapshot
        .projects
        .iter()
        .filter(|pr| pr.status.as_deref() != Some("archived"))
        .map(|pr| KnownProjectRef {
            id: pr.id.clone(),
            name: pr.name.clone(),
        })
        .collect()
}

fn resolve_priority(explicit: Priority, parsed: Option<&ParsedNaturalTask>) -> Priority {
    if explicit == Priority::None {
        parsed.map_or(Priority::None, |p| p.priority)
    } else {
        explicit
    }
}

fn resolve_project_id(
    explicit: Option<String>,
    parsed: Option<&ParsedNaturalTask>,
    state: &mut AppState,
    now_ms: i64,
) -> Option<String> {
    if explicit.is_some() {
        return explicit;
    }
    let p = parsed?;
    if p.project_id.is_some() {
        return p.project_id.clone();
    }
    if p.is_new_project
        && let Some(ref name) = p.project_name
    {
        return create_project_in_snapshot(&mut state.snapshot, name, "#4772FA", now_ms).ok();
    }
    None
}

fn merge_tags(
    explicit: &[String],
    parsed: Option<&ParsedNaturalTask>,
    state: &mut AppState,
    now_ms: i64,
) -> Vec<String> {
    let mut merged: Vec<String> = explicit.to_vec();
    if let Some(p) = parsed {
        for tag in &p.tags {
            if !merged.iter().any(|t| t.eq_ignore_ascii_case(tag)) {
                merged.push(tag.clone());
            }
        }
    }
    for tag in &merged {
        let color = deterministic_tag_hex(tag);
        let _ = create_tag_in_snapshot(&mut state.snapshot, tag, color, now_ms);
    }
    merged
}

pub(crate) const fn month_short_label(month: u32, locale: LocaleMode) -> &'static str {
    if matches!(locale, LocaleMode::Vi) {
        match month {
            1 => "Thg 1",
            2 => "Thg 2",
            3 => "Thg 3",
            4 => "Thg 4",
            5 => "Thg 5",
            6 => "Thg 6",
            7 => "Thg 7",
            8 => "Thg 8",
            9 => "Thg 9",
            10 => "Thg 10",
            11 => "Thg 11",
            _ => "Thg 12",
        }
    } else {
        match month {
            1 => "Jan",
            2 => "Feb",
            3 => "Mar",
            4 => "Apr",
            5 => "May",
            6 => "Jun",
            7 => "Jul",
            8 => "Aug",
            9 => "Sep",
            10 => "Oct",
            11 => "Nov",
            _ => "Dec",
        }
    }
}

const fn weekday_long_label(wd: Weekday, locale: LocaleMode) -> &'static str {
    if matches!(locale, LocaleMode::Vi) {
        match wd {
            Weekday::Mon => "Thứ 2",
            Weekday::Tue => "Thứ 3",
            Weekday::Wed => "Thứ 4",
            Weekday::Thu => "Thứ 5",
            Weekday::Fri => "Thứ 6",
            Weekday::Sat => "Thứ 7",
            Weekday::Sun => "Chủ nhật",
        }
    } else {
        match wd {
            Weekday::Mon => "Monday",
            Weekday::Tue => "Tuesday",
            Weekday::Wed => "Wednesday",
            Weekday::Thu => "Thursday",
            Weekday::Fri => "Friday",
            Weekday::Sat => "Saturday",
            Weekday::Sun => "Sunday",
        }
    }
}
