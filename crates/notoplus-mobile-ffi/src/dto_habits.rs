use notoplus_domain::models::{HabitFrequency, HabitGoalType, HabitTimeOfDay};

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum MobileHabitGoalType {
    Check,
    Count,
}

impl From<HabitGoalType> for MobileHabitGoalType {
    fn from(value: HabitGoalType) -> Self {
        match value {
            HabitGoalType::Check => Self::Check,
            HabitGoalType::Count => Self::Count,
        }
    }
}

impl From<MobileHabitGoalType> for HabitGoalType {
    fn from(value: MobileHabitGoalType) -> Self {
        match value {
            MobileHabitGoalType::Check => Self::Check,
            MobileHabitGoalType::Count => Self::Count,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum MobileHabitFrequencyKind {
    Daily,
    SpecificDays,
    TimesPerWeek,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum MobileHabitTimeOfDay {
    Anytime,
    Morning,
    Afternoon,
    Evening,
}

impl From<HabitTimeOfDay> for MobileHabitTimeOfDay {
    fn from(value: HabitTimeOfDay) -> Self {
        match value {
            HabitTimeOfDay::Anytime => Self::Anytime,
            HabitTimeOfDay::Morning => Self::Morning,
            HabitTimeOfDay::Afternoon => Self::Afternoon,
            HabitTimeOfDay::Evening => Self::Evening,
        }
    }
}

impl From<MobileHabitTimeOfDay> for HabitTimeOfDay {
    fn from(value: MobileHabitTimeOfDay) -> Self {
        match value {
            MobileHabitTimeOfDay::Anytime => Self::Anytime,
            MobileHabitTimeOfDay::Morning => Self::Morning,
            MobileHabitTimeOfDay::Afternoon => Self::Afternoon,
            MobileHabitTimeOfDay::Evening => Self::Evening,
        }
    }
}

#[must_use]
pub(crate) fn decompose_frequency(
    freq: &HabitFrequency,
) -> (MobileHabitFrequencyKind, Vec<i32>, i32) {
    match freq {
        HabitFrequency::Daily => (MobileHabitFrequencyKind::Daily, vec![1, 2, 3, 4, 5], 3),
        HabitFrequency::SpecificDays { days } => (
            MobileHabitFrequencyKind::SpecificDays,
            days.iter().map(|&d| i32::from(d)).collect(),
            i32::try_from(days.len().clamp(1, 7)).unwrap_or(3),
        ),
        HabitFrequency::TimesPerWeek { target_per_week } => (
            MobileHabitFrequencyKind::TimesPerWeek,
            vec![1, 2, 3, 4, 5],
            i32::from(*target_per_week),
        ),
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct HabitUpsertInputDto {
    pub name: String,
    pub description: Option<String>,
    pub icon: String,
    pub color: String,
    pub goal_type: MobileHabitGoalType,
    pub target_value: i32,
    pub step_value: i32,
    pub unit: String,
    pub frequency_kind: MobileHabitFrequencyKind,
    pub specific_days: Vec<i32>,
    pub weekly_target: i32,
    pub time_of_day: MobileHabitTimeOfDay,
    pub reminder_enabled: bool,
    pub reminder_hhmm: String,
    pub reminder_is_alarm: bool,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Flat UniFFI DTO carries orthogonal reminder, archive, completion, skip, schedule, and streak flags"
)]
#[derive(Debug, Clone, uniffi::Record)]
pub struct HabitRowDto {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub icon: String,
    pub color: String,
    pub goal_type: MobileHabitGoalType,
    pub target_value: i32,
    pub step_value: i32,
    pub unit: String,
    pub frequency_kind: MobileHabitFrequencyKind,
    pub specific_days: Vec<i32>,
    pub weekly_target: i32,
    pub time_of_day: MobileHabitTimeOfDay,
    pub reminder_enabled: bool,
    pub reminder_hhmm: String,
    pub reminder_is_alarm: bool,
    pub archived: bool,
    pub date_ymd: String,
    pub value: i32,
    pub target: i32,
    pub is_done: bool,
    pub is_skipped: bool,
    pub scheduled_today: bool,
    pub note: Option<String>,
    pub current_streak: i32,
    pub best_streak: i32,
    pub is_weekly_streak: bool,
    pub total_completions: i32,
    pub completion_rate_30d: i32,
    pub this_week_count: i32,
    pub this_week_target: i32,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct HabitHeatmapCellDto {
    pub date_ymd: String,
    pub value: i32,
    pub target: i32,
    pub is_done: bool,
    pub is_skipped: bool,
    pub level: i32,
    pub scheduled: bool,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct HabitDetailDto {
    pub row: HabitRowDto,
    pub heatmap: Vec<HabitHeatmapCellDto>,
    pub completed_dates_ymd: Vec<String>,
    pub skipped_dates_ymd: Vec<String>,
}
