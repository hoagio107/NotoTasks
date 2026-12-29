//! Rich modal, picker, editor, and cascading submenu state structs mirroring GPUI `apps/tasks-desktop`.

use chrono::{Datelike, Local, NaiveDate};
use notoplus_d2d::geom::Point;
use notoplus_d2d::text_edit::TextBuffer;
use notoplus_domain::models::{
    CloudSyncProvider, HabitFrequency, HabitGoalType, HabitRecord, HabitTimeOfDay, ProjectRecord,
    ReminderRecord, RepeatPositionRow, RepeatUnit, RepeatYearEachRow,
};
use notoplus_storage::VaultProfileKey;
use std::path::PathBuf;

/// Shown when signing into a brand-new Cloud account on a PC that already has offline Local data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CloudOnboardingPrompt {
    pub account_label: String,
    pub provider: CloudSyncProvider,
    pub target_key: VaultProfileKey,
    pub target_vault_dir: PathBuf,
    pub local_vault_dir: PathBuf,
    pub local_tasks: usize,
    pub local_projects: usize,
    pub local_habits: usize,
    pub local_focus: usize,
}

/// 40-color canonical Tauri/GPUI swatch catalog (10×4 grid) for Projects & Tags.
pub(crate) const PALETTE_40: [&str; 40] = [
    "#EF4444", "#F97316", "#F59E0B", "#EAB308", "#84CC16", "#22C55E", "#10B981", "#14B8A6",
    "#06B6D4", "#0EA5E9", "#3B82F6", "#4772FA", "#6366F1", "#8B5CF6", "#A855F7", "#D946EF",
    "#EC4899", "#F43F5E", "#64748B", "#78716C", "#DC2626", "#EA580C", "#D97706", "#CA8A04",
    "#65A30D", "#16A34A", "#059669", "#0D9488", "#0891B2", "#0284C7", "#2563EB", "#4F46E5",
    "#7C3AED", "#9333EA", "#C026D3", "#DB2777", "#E11D48", "#475569", "#57534E", "#1E293B",
];

/// 16-icon GPUI project catalog.
pub(crate) const PROJECT_ICONS_16: [&str; 16] = [
    "folder",
    "briefcase",
    "code",
    "book",
    "rocket",
    "star",
    "heart",
    "home",
    "globe",
    "music",
    "shopping",
    "coffee",
    "graduation",
    "target",
    "flame",
    "layers",
];

/// 10-color GPUI habit palette.
pub(crate) const HABIT_COLORS_10: [&str; 10] = [
    "#4772FA", "#10B981", "#F59E0B", "#EF4444", "#8B5CF6", "#EC4899", "#06B6D4", "#F97316",
    "#14B8A6", "#6366F1",
];

/// 10-icon GPUI habit catalog.
pub(crate) const HABIT_ICONS_10: [&str; 10] = [
    "flame", "heart", "book", "sun", "moon", "target", "rocket", "star", "zap", "bulb",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum PickerOwner {
    QuickAdd,
    Detail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum GanttScale {
    #[default]
    Day,
    Week,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum StatsChartMode {
    #[default]
    Bar,
    Line,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum FocusSidePanel {
    #[default]
    None,
    Tasks,
    Stats,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum FocusPresetTab {
    #[default]
    Active,
    Archived,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum SettingsSyncSubTab {
    #[default]
    CloudAndGTasks,
    LocalFolder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum DurationUnit {
    #[default]
    Minutes,
    Hours,
    Days,
    Weeks,
}

impl DurationUnit {
    #[must_use]
    pub(crate) const fn to_minutes_multiplier(self) -> u32 {
        match self {
            Self::Minutes => 1,
            Self::Hours => 60,
            Self::Days => 1_440,
            Self::Weeks => 10_080,
        }
    }

    #[must_use]
    pub(crate) const fn short_label(self) -> &'static str {
        match self {
            Self::Minutes => "M",
            Self::Hours => "H",
            Self::Days => "D",
            Self::Weeks => "W",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToolbarLevel2 {
    ViewOptions,
    SortBy,
    FilterBy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToolbarFilterLevel3 {
    Priority,
    Tags,
    Project,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContextSubmenuKind {
    MoveTo,
    Tags,
}

#[derive(Debug, Clone)]
pub(crate) struct ContextSubmenuState {
    pub kind: ContextSubmenuKind,
    pub search_buf: TextBuffer,
    pub draft_tags: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct QuickAddSubtaskDraft {
    pub title: String,
    pub completed: bool,
    pub children: Vec<(String, bool)>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CalendarHoverState {
    pub task_id: String,
    pub anchor: Point,
    pub is_virtual: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct ProjectEditorState {
    pub editing_id: Option<String>,
    pub name_buf: TextBuffer,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    /// `Some(true)` picking start date, `Some(false)` picking end date.
    pub picking_date: Option<bool>,
    pub cal_month: NaiveDate,
    pub show_color_picker: bool,
    pub show_icon_picker: bool,
}

impl ProjectEditorState {
    #[must_use]
    pub(crate) fn new_create() -> Self {
        let today = Local::now().date_naive();
        let cal_month = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
        Self {
            editing_id: None,
            name_buf: TextBuffer::new(false),
            color: Some("#4772FA".to_string()),
            icon: Some("folder".to_string()),
            start_date: None,
            end_date: None,
            picking_date: None,
            cal_month,
            show_color_picker: false,
            show_icon_picker: false,
        }
    }

    #[must_use]
    pub(crate) fn from_project(pr: &ProjectRecord) -> Self {
        let today = Local::now().date_naive();
        let start = pr.start_date.and_then(|ms| {
            chrono::DateTime::from_timestamp_millis(ms)
                .map(|dt| dt.with_timezone(&Local).date_naive())
        });
        let end = pr.end_date.and_then(|ms| {
            chrono::DateTime::from_timestamp_millis(ms)
                .map(|dt| dt.with_timezone(&Local).date_naive())
        });
        let anchor = start.unwrap_or(today);
        let cal_month = NaiveDate::from_ymd_opt(anchor.year(), anchor.month(), 1).unwrap_or(anchor);
        Self {
            editing_id: Some(pr.id.clone()),
            name_buf: TextBuffer::from_text(pr.name.clone(), false),
            color: pr.color.clone(),
            icon: pr.icon.clone(),
            start_date: start,
            end_date: end,
            picking_date: None,
            cal_month,
            show_color_picker: false,
            show_icon_picker: false,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct HabitEditorState {
    pub editing_id: Option<String>,
    pub name_buf: TextBuffer,
    pub desc_buf: TextBuffer,
    pub color: String,
    pub icon: String,
    pub goal_type: HabitGoalType,
    pub target_buf: TextBuffer,
    pub unit_buf: TextBuffer,
    pub frequency: HabitFrequency,
    pub weekdays: Vec<u8>,
    pub times_per_week: u32,
    pub time_of_day: HabitTimeOfDay,
    pub reminder_enabled: bool,
    pub reminder_time_buf: TextBuffer,
    pub reminder_is_alarm: bool,
}

impl HabitEditorState {
    #[must_use]
    pub(crate) fn new_create() -> Self {
        Self {
            editing_id: None,
            name_buf: TextBuffer::new(false),
            desc_buf: TextBuffer::new(true),
            color: "#4772FA".to_string(),
            icon: "flame".to_string(),
            goal_type: HabitGoalType::Check,
            target_buf: TextBuffer::from_text("8", false),
            unit_buf: TextBuffer::new(false),
            frequency: HabitFrequency::Daily,
            weekdays: vec![1, 2, 3, 4, 5],
            times_per_week: 3,
            time_of_day: HabitTimeOfDay::Anytime,
            reminder_enabled: false,
            reminder_time_buf: TextBuffer::from_text("08:00", false),
            reminder_is_alarm: false,
        }
    }

    #[must_use]
    pub(crate) fn from_habit(h: &HabitRecord) -> Self {
        let (rem_on, rem_time, rem_alarm) = h.reminder.as_ref().map_or_else(
            || (false, "08:00".to_string(), false),
            |r| (r.enabled, r.time_hhmm.clone(), r.is_alarm),
        );
        let (weekdays, times_per_week) = match &h.frequency {
            HabitFrequency::SpecificDays { days } if !days.is_empty() => (days.clone(), 3),
            HabitFrequency::TimesPerWeek { target_per_week } => {
                (vec![1, 2, 3, 4, 5], u32::from(*target_per_week).clamp(1, 7))
            }
            _ => (vec![1, 2, 3, 4, 5], 3),
        };
        Self {
            editing_id: Some(h.id.clone()),
            name_buf: TextBuffer::from_text(h.name.clone(), false),
            desc_buf: TextBuffer::from_text(h.description.clone().unwrap_or_default(), true),
            color: h.color.clone(),
            icon: h.icon.clone(),
            goal_type: h.goal_type,
            target_buf: TextBuffer::from_text(h.target_value.max(1).to_string(), false),
            unit_buf: TextBuffer::from_text(h.unit.clone(), false),
            frequency: h.frequency.clone(),
            weekdays,
            times_per_week,
            time_of_day: h.time_of_day,
            reminder_enabled: rem_on,
            reminder_time_buf: TextBuffer::from_text(rem_time, false),
            reminder_is_alarm: rem_alarm,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct TagEditorState {
    pub original_name: Option<String>,
    pub name_buf: TextBuffer,
    pub color: Option<String>,
    pub show_color_picker: bool,
}

#[derive(Debug, Clone)]
pub(crate) enum ConfirmModalState {
    DeleteProject { project_id: String, name: String },
    DeleteTag { tag_name: String },
    BulkDeleteTasks { count: usize },
    DeleteHabit { habit_id: String, name: String },
}

#[derive(Debug, Clone)]
pub(crate) struct RepeatCustomDraft {
    pub open: bool,
    pub unit: RepeatUnit,
    pub interval_buf: TextBuffer,
    pub start_date_buf: TextBuffer,
    /// `"never" | "after" | "on_date"`
    pub end_mode: String,
    pub end_occurrences_buf: TextBuffer,
    pub end_date_buf: TextBuffer,
    pub skip_weekends: bool,
    /// `"solar" | "lunar"`
    pub calendar_type: String,
    pub week_days: Vec<i32>,
    /// `"each" | "on_the"`
    pub month_mode: String,
    pub month_days: Vec<i32>,
    pub month_on_the: Vec<RepeatPositionRow>,
    /// `"each" | "on_the"`
    pub year_mode: String,
    pub year_each: Vec<RepeatYearEachRow>,
    pub year_on_the: Vec<RepeatPositionRow>,
    /// `"skip" | "notify" | "both"`
    pub missing_strategy: String,
}

impl Default for RepeatCustomDraft {
    fn default() -> Self {
        let today = Local::now().date_naive();
        Self {
            open: false,
            unit: RepeatUnit::Week,
            interval_buf: TextBuffer::from_text("1", false),
            start_date_buf: TextBuffer::from_text(today.format("%Y-%m-%d").to_string(), false),
            end_mode: "never".to_string(),
            end_occurrences_buf: TextBuffer::from_text("10", false),
            end_date_buf: TextBuffer::from_text(
                (today + chrono::Days::new(30))
                    .format("%Y-%m-%d")
                    .to_string(),
                false,
            ),
            skip_weekends: false,
            calendar_type: "solar".to_string(),
            week_days: vec![i32::try_from(today.weekday().num_days_from_sunday()).unwrap_or(1)],
            month_mode: "each".to_string(),
            month_days: vec![i32::try_from(today.day()).unwrap_or(1)],
            month_on_the: vec![RepeatPositionRow {
                id: "m-1".to_string(),
                month: None,
                position: 1,
                day: 1,
                extra: std::collections::BTreeMap::new(),
            }],
            year_mode: "each".to_string(),
            year_each: vec![RepeatYearEachRow {
                id: "y-1".to_string(),
                month: i32::try_from(today.month()).unwrap_or(1),
                days: vec![i32::try_from(today.day()).unwrap_or(1)],
                extra: std::collections::BTreeMap::new(),
            }],
            year_on_the: vec![RepeatPositionRow {
                id: "yo-1".to_string(),
                month: Some(i32::try_from(today.month()).unwrap_or(1)),
                position: 1,
                day: 1,
                extra: std::collections::BTreeMap::new(),
            }],
            missing_strategy: "skip".to_string(),
        }
    }
}

/// Interactive draft state for rich Detail Panel popovers (Date/Time/Range, Duration,
/// Multi-Reminder + Custom, Repeat Custom Builder, Searchable Tags/Projects + Inline Create).
#[expect(
    clippy::struct_excessive_bools,
    reason = "DetailPickerState holds independent calendar/time/reminder/inline-create UI flags"
)]
#[derive(Debug, Clone)]
pub(crate) struct DetailPickerState {
    // Date/Time picker
    pub cal_month: NaiveDate,
    pub cal_sub_view: crate::state::SidebarCalSubView,
    pub multi_day: bool,
    pub draft_start: Option<NaiveDate>,
    pub draft_end: Option<NaiveDate>,
    pub draft_time_hm: Option<(u32, u32)>,
    pub time_picking_minutes: bool,
    pub time_keyboard_mode: bool,
    pub time_hh_buf: TextBuffer,
    pub time_mm_buf: TextBuffer,
    // Duration picker
    pub dur_custom_buf: TextBuffer,
    pub dur_unit: DurationUnit,
    // Reminder picker
    pub draft_reminders: Vec<ReminderRecord>,
    pub reminder_is_alarm: bool,
    pub reminder_constant: bool,
    pub reminder_custom_open: bool,
    pub reminder_custom_val: TextBuffer,
    pub reminder_custom_unit: DurationUnit,
    pub reminder_custom_time: TextBuffer,
    // Repeat custom builder
    pub repeat_custom: RepeatCustomDraft,
    // Tags / Project searchable popovers + inline create
    pub search_buf: TextBuffer,
    pub draft_tags: Vec<String>,
    pub inline_create_open: bool,
    pub inline_create_color: Option<String>,
    pub inline_create_icon: Option<String>,
}

impl Default for DetailPickerState {
    fn default() -> Self {
        let today = Local::now().date_naive();
        let cal_month = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
        Self {
            cal_month,
            cal_sub_view: crate::state::SidebarCalSubView::Date,
            multi_day: false,
            draft_start: None,
            draft_end: None,
            draft_time_hm: None,
            time_picking_minutes: false,
            time_keyboard_mode: false,
            time_hh_buf: TextBuffer::from_text("09", false),
            time_mm_buf: TextBuffer::from_text("00", false),
            dur_custom_buf: TextBuffer::new(false),
            dur_unit: DurationUnit::Minutes,
            draft_reminders: Vec::new(),
            reminder_is_alarm: false,
            reminder_constant: false,
            reminder_custom_open: false,
            reminder_custom_val: TextBuffer::from_text("15", false),
            reminder_custom_unit: DurationUnit::Minutes,
            reminder_custom_time: TextBuffer::from_text("09:00", false),
            repeat_custom: RepeatCustomDraft::default(),
            search_buf: TextBuffer::new(false),
            draft_tags: Vec::new(),
            inline_create_open: false,
            inline_create_color: Some("#4772FA".to_string()),
            inline_create_icon: Some("folder".to_string()),
        }
    }
}
