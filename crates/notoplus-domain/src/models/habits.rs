use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;

fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + Deserialize<'de>,
    D: Deserializer<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

const fn default_one() -> u32 {
    1
}

fn default_habit_color() -> String {
    "#4772FA".to_string()
}

fn default_habit_icon() -> String {
    "flame".to_string()
}

fn default_reminder_time() -> String {
    "09:00".to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum HabitGoalType {
    #[default]
    Check,
    Count,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum HabitFrequency {
    #[default]
    Daily,
    SpecificDays {
        /// 0 = Sunday .. 6 = Saturday.
        #[serde(default)]
        days: Vec<u8>,
    },
    TimesPerWeek {
        #[serde(default = "default_times_per_week")]
        target_per_week: u8,
    },
}

const fn default_times_per_week() -> u8 {
    3
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum HabitTimeOfDay {
    #[default]
    Anytime,
    Morning,
    Afternoon,
    Evening,
}

impl HabitTimeOfDay {
    pub const ORDER: [Self; 4] = [Self::Morning, Self::Afternoon, Self::Evening, Self::Anytime];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HabitReminderConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_reminder_time")]
    pub time_hhmm: String,
    #[serde(default)]
    pub is_alarm: bool,
}

impl Default for HabitReminderConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            time_hhmm: default_reminder_time(),
            is_alarm: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HabitRecord {
    pub id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default = "default_habit_icon")]
    pub icon: String,
    #[serde(default = "default_habit_color")]
    pub color: String,
    #[serde(default)]
    pub goal_type: HabitGoalType,
    #[serde(default = "default_one")]
    pub target_value: u32,
    #[serde(default = "default_one")]
    pub step_value: u32,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub unit: String,
    #[serde(default)]
    pub frequency: HabitFrequency,
    #[serde(default)]
    pub time_of_day: HabitTimeOfDay,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminder: Option<HabitReminderConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date_ymd: Option<String>,
    #[serde(default)]
    pub archived: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub created_at: i64,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub updated_at: i64,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl Default for HabitRecord {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            description: None,
            icon: default_habit_icon(),
            color: default_habit_color(),
            goal_type: HabitGoalType::Check,
            target_value: 1,
            step_value: 1,
            unit: String::new(),
            frequency: HabitFrequency::Daily,
            time_of_day: HabitTimeOfDay::Anytime,
            reminder: None,
            start_date_ymd: None,
            archived: false,
            order: None,
            created_at: 0,
            updated_at: 0,
            extra: BTreeMap::new(),
        }
    }
}

impl HabitRecord {
    #[must_use]
    pub fn effective_target(&self) -> u32 {
        match self.goal_type {
            HabitGoalType::Check => 1,
            HabitGoalType::Count => self.target_value.max(1),
        }
    }

    #[must_use]
    pub fn effective_step(&self) -> u32 {
        self.step_value.max(1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum HabitLogStatus {
    #[default]
    Done,
    Skipped,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HabitLogRecord {
    pub id: String,
    pub habit_id: String,
    pub date_ymd: String,
    #[serde(default)]
    pub value: u32,
    #[serde(default)]
    pub status: HabitLogStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub created_at: i64,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub updated_at: i64,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Deterministic check-in log ID (`hablog:<habitId>:<YYYY-MM-DD>`) preventing offline duplicates.
#[must_use]
pub fn habit_log_id(habit_id: &str, date_ymd: &str) -> String {
    format!("hablog:{habit_id}:{date_ymd}")
}

#[must_use]
pub fn format_date_ymd(date: chrono::NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

#[must_use]
pub fn parse_date_ymd(raw: &str) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d").ok()
}

#[must_use]
pub fn parse_habit_hhmm(raw: &str) -> Option<(u32, u32)> {
    let (h_s, m_s) = raw.trim().split_once(':')?;
    let h: u32 = h_s.parse().ok()?;
    let m: u32 = m_s.parse().ok()?;
    (h < 24 && m < 60).then_some((h, m))
}
