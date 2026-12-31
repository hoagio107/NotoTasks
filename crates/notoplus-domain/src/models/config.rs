use crate::models::Priority;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CloudSyncProvider {
    #[default]
    PCloud,
    GoogleDrive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum TaskSortOption {
    #[default]
    Default,
    TimeAsc,
    TimeDesc,
    NameAsc,
    NameDesc,
    PriorityDesc,
    PriorityAsc,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Matches persisted TaskToolbar boolean view toggles in DesktopPrefs"
)]
pub struct TaskViewPrefs {
    #[serde(default)]
    pub show_completed: bool,
    #[serde(default = "default_true")]
    pub show_subtasks: bool,
    #[serde(default = "default_true")]
    pub show_tags: bool,
    #[serde(default = "default_true")]
    pub show_descriptions: bool,
    #[serde(default = "default_true")]
    pub show_projects: bool,
    #[serde(default = "default_true")]
    pub show_lunar_calendar: bool,
    #[serde(default = "default_true")]
    pub group_by_time_block: bool,
    #[serde(default = "default_true")]
    pub kanban_view: bool,
    #[serde(default)]
    pub tasks_sidebar_collapsed: bool,
    #[serde(default)]
    pub sort_by: TaskSortOption,
    #[serde(default)]
    pub filter_priorities: Vec<Priority>,
    #[serde(default)]
    pub filter_project_ids: Vec<String>,
    #[serde(default)]
    pub filter_tags: Vec<String>,
    #[serde(default)]
    pub filter_overdue: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl Default for TaskViewPrefs {
    fn default() -> Self {
        Self {
            show_completed: false,
            show_subtasks: true,
            show_tags: true,
            show_descriptions: true,
            show_projects: true,
            show_lunar_calendar: true,
            group_by_time_block: true,
            kanban_view: true,
            tasks_sidebar_collapsed: false,
            sort_by: TaskSortOption::Default,
            filter_priorities: Vec::new(),
            filter_project_ids: Vec::new(),
            filter_tags: Vec::new(),
            filter_overdue: false,
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ThemePreset {
    LightDefault,
    LightSky,
    LightTurquoise,
    LightTeal,
    LightMatcha,
    LightSunshine,
    LightPeach,
    LightLilac,
    LightEbony,
    LightNavy,
    LightGrey,
    #[default]
    DarkClassic,
    DarkBlue,
    DarkJade,
    DarkAmber,
    DarkRose,
    DarkPurple,
}

impl ThemePreset {
    pub const LIGHT: [Self; 11] = [
        Self::LightDefault,
        Self::LightSky,
        Self::LightTurquoise,
        Self::LightTeal,
        Self::LightMatcha,
        Self::LightSunshine,
        Self::LightPeach,
        Self::LightLilac,
        Self::LightEbony,
        Self::LightNavy,
        Self::LightGrey,
    ];

    pub const DARK: [Self; 6] = [
        Self::DarkClassic,
        Self::DarkBlue,
        Self::DarkJade,
        Self::DarkAmber,
        Self::DarkRose,
        Self::DarkPurple,
    ];

    pub const ALL: [Self; 17] = [
        Self::LightDefault,
        Self::LightSky,
        Self::LightTurquoise,
        Self::LightTeal,
        Self::LightMatcha,
        Self::LightSunshine,
        Self::LightPeach,
        Self::LightLilac,
        Self::LightEbony,
        Self::LightNavy,
        Self::LightGrey,
        Self::DarkClassic,
        Self::DarkBlue,
        Self::DarkJade,
        Self::DarkAmber,
        Self::DarkRose,
        Self::DarkPurple,
    ];

    #[must_use]
    pub const fn is_dark(self) -> bool {
        matches!(
            self,
            Self::DarkClassic
                | Self::DarkBlue
                | Self::DarkJade
                | Self::DarkAmber
                | Self::DarkRose
                | Self::DarkPurple
        )
    }

    #[must_use]
    pub const fn paired_dark(self) -> Self {
        match self {
            Self::LightSky | Self::LightNavy => Self::DarkBlue,
            Self::LightTurquoise | Self::LightTeal | Self::LightMatcha => Self::DarkJade,
            Self::LightSunshine | Self::LightEbony => Self::DarkAmber,
            Self::LightPeach => Self::DarkRose,
            Self::LightLilac => Self::DarkPurple,
            Self::LightDefault | Self::LightGrey => Self::DarkClassic,
            dark => dark,
        }
    }

    #[must_use]
    pub const fn paired_light(self) -> Self {
        match self {
            Self::DarkBlue => Self::LightSky,
            Self::DarkJade => Self::LightTeal,
            Self::DarkAmber => Self::LightSunshine,
            Self::DarkRose => Self::LightPeach,
            Self::DarkPurple => Self::LightLilac,
            Self::DarkClassic => Self::LightDefault,
            light => light,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FocusPresetRecord {
    pub id: String,
    pub name: String,
    pub duration_minutes: u32,
    pub color_hex: String,
    #[serde(default)]
    pub archived: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FocusSessionRecord {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    pub label: String,
    pub started_at_ms: i64,
    pub ended_at_ms: i64,
    pub duration_minutes: u32,
    #[serde(default)]
    pub is_stopwatch: bool,
}

pub const UI_ZOOM_MIN: f32 = 0.5;
pub const UI_ZOOM_MAX: f32 = 2.0;
pub const UI_ZOOM_DEFAULT: f32 = 1.0;
pub const AUTO_SYNC_INTERVAL_DEFAULT_MINUTES: u32 = 5;

const fn default_ui_zoom() -> f32 {
    UI_ZOOM_DEFAULT
}

const fn default_auto_sync_interval_minutes() -> u32 {
    AUTO_SYNC_INTERVAL_DEFAULT_MINUTES
}

fn default_lists_panel_width() -> f32 {
    212.0
}

const fn default_focus_daily_goal() -> u32 {
    120
}

#[must_use]
pub fn default_focus_presets() -> Vec<FocusPresetRecord> {
    vec![
        FocusPresetRecord {
            id: "preset-deep-work".to_string(),
            name: "Deep Work".to_string(),
            duration_minutes: 25,
            color_hex: "#4C7DF0".to_string(),
            archived: false,
        },
        FocusPresetRecord {
            id: "preset-writing".to_string(),
            name: "Writing Sprint".to_string(),
            duration_minutes: 25,
            color_hex: "#D946EF".to_string(),
            archived: false,
        },
        FocusPresetRecord {
            id: "preset-review".to_string(),
            name: "Code Review".to_string(),
            duration_minutes: 30,
            color_hex: "#10B981".to_string(),
            archived: false,
        },
        FocusPresetRecord {
            id: "preset-reading".to_string(),
            name: "Reading".to_string(),
            duration_minutes: 20,
            color_hex: "#F59E0B".to_string(),
            archived: false,
        },
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AccentPreset {
    #[default]
    Blue,
    Orange,
    Indigo,
    Purple,
    Pink,
    Red,
    Amber,
    Green,
    Teal,
    Graphite,
}

impl AccentPreset {
    pub const ALL: [Self; 10] = [
        Self::Blue,
        Self::Orange,
        Self::Indigo,
        Self::Purple,
        Self::Pink,
        Self::Red,
        Self::Amber,
        Self::Green,
        Self::Teal,
        Self::Graphite,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum WindowMaterial {
    #[default]
    Mica,
    Solid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum GlassMode {
    #[default]
    Live,
    Wallpaper,
    Solid,
}

impl GlassMode {
    #[must_use]
    pub const fn uses_wallpaper_backdrop(self, window_active: bool) -> bool {
        match self {
            Self::Wallpaper => true,
            Self::Live => !window_active,
            Self::Solid => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum MotionMode {
    #[default]
    Springy,
    Calm,
    Reduced,
}

pub const GLASS_TINT_MIN: f32 = 0.35;
pub const GLASS_TINT_MAX: f32 = 0.95;
pub const GLASS_TINT_DEFAULT: f32 = 0.68;

const fn default_glass_tint() -> f32 {
    GLASS_TINT_DEFAULT
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DarkShade {
    #[default]
    Dark,
    Gray,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

impl ThemeMode {
    #[must_use]
    pub const fn from_index(index: i32) -> Self {
        match index {
            1 => Self::Light,
            2 => Self::System,
            _ => Self::Dark,
        }
    }

    #[must_use]
    pub const fn to_index(self) -> i32 {
        match self {
            Self::Dark => 0,
            Self::Light => 1,
            Self::System => 2,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::System => "system",
        }
    }

    #[must_use]
    pub fn from_str_lossy(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "light" => Self::Light,
            "system" => Self::System,
            _ => Self::Dark,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LocaleMode {
    #[default]
    Vi,
    En,
}

impl LocaleMode {
    #[must_use]
    pub const fn from_index(index: i32) -> Self {
        match index {
            1 => Self::En,
            _ => Self::Vi,
        }
    }

    #[must_use]
    pub const fn to_index(self) -> i32 {
        match self {
            Self::Vi => 0,
            Self::En => 1,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Vi => "vi",
            Self::En => "en",
        }
    }

    #[must_use]
    pub fn from_str_lossy(value: &str) -> Self {
        if value.trim().eq_ignore_ascii_case("en") {
            Self::En
        } else {
            Self::Vi
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum WidgetViewMode {
    #[default]
    Timeline,
    Inbox,
    Overdue,
    Project,
    Habits,
}

/// Visual layout mode for both Desktop (`apps/widget-rust`) and Mobile (`feature-widget`) widgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WidgetLayoutStyle {
    #[default]
    WeekAgenda,
    Compact,
    TodaySchedule,
    NextTask,
    StandardList,
    MonthSplit,
    MonthGrid,
    CompletedChart,
}

impl WidgetLayoutStyle {
    pub const ALL: [Self; 8] = [
        Self::Compact,
        Self::TodaySchedule,
        Self::NextTask,
        Self::StandardList,
        Self::WeekAgenda,
        Self::MonthSplit,
        Self::MonthGrid,
        Self::CompletedChart,
    ];

    #[must_use]
    pub const fn as_wire(self) -> &'static str {
        match self {
            Self::WeekAgenda => "week_agenda",
            Self::Compact => "compact",
            Self::TodaySchedule => "today_schedule",
            Self::NextTask => "next_task",
            Self::StandardList => "standard_list",
            Self::MonthSplit => "month_split",
            Self::MonthGrid => "month_grid",
            Self::CompletedChart => "completed_chart",
        }
    }

    #[must_use]
    pub fn from_wire(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "compact" => Self::Compact,
            "today_schedule" => Self::TodaySchedule,
            "next_task" => Self::NextTask,
            "standard_list" => Self::StandardList,
            "month_split" => Self::MonthSplit,
            "month_grid" => Self::MonthGrid,
            "completed_chart" => Self::CompletedChart,
            _ => Self::WeekAgenda,
        }
    }

    #[must_use]
    pub const fn label(self, locale: LocaleMode) -> &'static str {
        match (self, locale) {
            (Self::Compact, LocaleMode::Vi) => "Gọn",
            (Self::Compact, LocaleMode::En) => "Compact",
            (Self::TodaySchedule, LocaleMode::Vi) => "Lịch trình hôm nay",
            (Self::TodaySchedule, LocaleMode::En) => "Today Schedule",
            (Self::NextTask, LocaleMode::Vi) => "Việc tiếp theo",
            (Self::NextTask, LocaleMode::En) => "Next Task",
            (Self::StandardList, LocaleMode::Vi) => "Danh sách",
            (Self::StandardList, LocaleMode::En) => "Standard List",
            (Self::WeekAgenda, LocaleMode::Vi) => "Tuần",
            (Self::WeekAgenda, LocaleMode::En) => "Week",
            (Self::MonthSplit, LocaleMode::Vi) => "Lịch tháng + Việc",
            (Self::MonthSplit, LocaleMode::En) => "Month + Tasks",
            (Self::MonthGrid, LocaleMode::Vi) => "Tổng quan tháng",
            (Self::MonthGrid, LocaleMode::En) => "Month Grid",
            (Self::CompletedChart, LocaleMode::Vi) => "Tiến độ 7 ngày",
            (Self::CompletedChart, LocaleMode::En) => "Completed Chart",
        }
    }
}

/// Surface / row decoration theme for widgets (shared between Desktop and Mobile).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WidgetCardStyle {
    #[default]
    Default,
    Ruled,
    PaperGrid,
    ColorBands,
}

impl WidgetCardStyle {
    pub const ALL: [Self; 4] = [
        Self::Default,
        Self::Ruled,
        Self::PaperGrid,
        Self::ColorBands,
    ];

    #[must_use]
    pub const fn as_wire(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Ruled => "ruled",
            Self::PaperGrid => "paper_grid",
            Self::ColorBands => "color_bands",
        }
    }

    #[must_use]
    pub fn from_wire(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "ruled" => Self::Ruled,
            "paper_grid" => Self::PaperGrid,
            "color_bands" => Self::ColorBands,
            _ => Self::Default,
        }
    }

    #[must_use]
    pub const fn label(self, locale: LocaleMode) -> &'static str {
        match (self, locale) {
            (Self::Default, LocaleMode::Vi) => "Mặc định",
            (Self::Default, LocaleMode::En) => "Default",
            (Self::Ruled, LocaleMode::Vi) => "Kẻ dòng",
            (Self::Ruled, LocaleMode::En) => "Ruled",
            (Self::PaperGrid, LocaleMode::Vi) => "Ô lưới",
            (Self::PaperGrid, LocaleMode::En) => "Grid",
            (Self::ColorBands, LocaleMode::Vi) => "Dải màu",
            (Self::ColorBands, LocaleMode::En) => "Color Bands",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "WidgetConfig persists independent behavior and appearance flags in widget_config.json"
)]
pub struct WidgetConfig {
    #[serde(default = "default_theme")]
    pub theme: ThemeMode,
    #[serde(default)]
    pub dark_shade: DarkShade,
    #[serde(default = "default_widget_glass_mode")]
    pub glass_mode: GlassMode,
    #[serde(default = "default_glass_tint")]
    pub glass_tint: f32,
    #[serde(default = "default_true")]
    pub accent_from_wallpaper: bool,
    #[serde(default)]
    pub accent_color: AccentPreset,
    #[serde(default)]
    pub motion_mode: MotionMode,
    #[serde(default = "default_ui_zoom")]
    pub ui_zoom: f32,
    #[serde(default = "default_opacity")]
    pub opacity: u8,
    #[serde(default = "default_true")]
    pub always_on_top: bool,
    #[serde(default)]
    pub hide_completed: bool,
    #[serde(default)]
    pub view_mode: WidgetViewMode,
    #[serde(default)]
    pub layout_style: WidgetLayoutStyle,
    #[serde(default)]
    pub card_style: WidgetCardStyle,
    #[serde(default = "default_true")]
    pub show_lunar: bool,
    #[serde(default)]
    pub selected_project_id: Option<String>,
    #[serde(default)]
    pub locale: LocaleMode,
    #[serde(default)]
    pub run_on_startup: bool,
    #[serde(default = "default_width")]
    pub window_width: i32,
    #[serde(default = "default_height")]
    pub window_height: i32,
    #[serde(default)]
    pub window_x: Option<i32>,
    #[serde(default)]
    pub window_y: Option<i32>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

const fn default_theme() -> ThemeMode {
    ThemeMode::Light
}

const fn default_widget_glass_mode() -> GlassMode {
    GlassMode::Wallpaper
}

const fn default_opacity() -> u8 {
    92
}

const fn default_true() -> bool {
    true
}

const fn default_width() -> i32 {
    396
}

const fn default_height() -> i32 {
    620
}

impl WidgetConfig {
    /// Returns `glass_tint` clamped safely to `[0.35, 0.95]`, defaulting to `0.68` for non-finite inputs.
    #[must_use]
    pub fn normalized_glass_tint(&self) -> f32 {
        if self.glass_tint.is_finite() {
            self.glass_tint.clamp(GLASS_TINT_MIN, GLASS_TINT_MAX)
        } else {
            GLASS_TINT_DEFAULT
        }
    }

    /// Returns `ui_zoom` clamped safely to `[0.5, 2.0]`, defaulting to `1.0` for non-finite inputs.
    #[must_use]
    pub fn normalized_ui_zoom(&self) -> f32 {
        if self.ui_zoom.is_finite() {
            self.ui_zoom.clamp(UI_ZOOM_MIN, UI_ZOOM_MAX)
        } else {
            UI_ZOOM_DEFAULT
        }
    }
}

impl Default for WidgetConfig {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            dark_shade: DarkShade::Dark,
            glass_mode: default_widget_glass_mode(),
            glass_tint: GLASS_TINT_DEFAULT,
            accent_from_wallpaper: true,
            accent_color: AccentPreset::Blue,
            motion_mode: MotionMode::Springy,
            ui_zoom: UI_ZOOM_DEFAULT,
            opacity: default_opacity(),
            always_on_top: true,
            hide_completed: false,
            view_mode: WidgetViewMode::Timeline,
            layout_style: WidgetLayoutStyle::WeekAgenda,
            card_style: WidgetCardStyle::Default,
            show_lunar: true,
            selected_project_id: None,
            locale: LocaleMode::Vi,
            run_on_startup: false,
            window_width: default_width(),
            window_height: default_height(),
            window_x: None,
            window_y: None,
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DateFormatMode {
    #[default]
    Dmy,
    Mdy,
}

impl DateFormatMode {
    #[must_use]
    pub fn format_naive_date(self, date: chrono::NaiveDate) -> String {
        match self {
            Self::Dmy => date.format("%d/%m/%Y").to_string(),
            Self::Mdy => date.format("%m/%d/%Y").to_string(),
        }
    }

    #[must_use]
    pub fn format_short_day_month(self, date: chrono::NaiveDate) -> String {
        match self {
            Self::Dmy => date.format("%d/%m").to_string(),
            Self::Mdy => date.format("%m/%d").to_string(),
        }
    }

    #[must_use]
    pub const fn pattern_label(self) -> &'static str {
        match self {
            Self::Dmy => "DD/MM/YYYY",
            Self::Mdy => "MM/DD/YYYY",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum NotificationSoundKind {
    #[default]
    Chime,
    Pop,
    Subtle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum NotificationKind {
    #[default]
    TaskReminder,
    TaskDue,
    DailyDigest,
    SyncAlert,
    System,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredNotification {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    pub title: String,
    pub detail: String,
    pub created_at_ms: i64,
    #[serde(default = "default_true")]
    pub unread: bool,
    #[serde(default)]
    pub kind: NotificationKind,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Notification preferences serialize orthogonal boolean toggles matching legacy JSON"
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationSettings {
    #[serde(default = "default_true")]
    pub desktop_push: bool,
    #[serde(default = "default_true")]
    pub in_app_badges: bool,
    #[serde(default = "default_true")]
    pub sound_enabled: bool,
    #[serde(default)]
    pub sound_kind: NotificationSoundKind,
    #[serde(default = "default_true")]
    pub task_reminders: bool,
    #[serde(default = "default_true")]
    pub daily_digest: bool,
    #[serde(default = "default_true")]
    pub sync_alerts: bool,
    #[serde(default = "default_true")]
    pub background_daemon_enabled: bool,
    #[serde(default)]
    pub dnd_enabled: bool,
    #[serde(default = "default_dnd_start")]
    pub dnd_start: String,
    #[serde(default = "default_dnd_end")]
    pub dnd_end: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

fn default_dnd_start() -> String {
    "22:00".to_string()
}

fn default_dnd_end() -> String {
    "07:00".to_string()
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            desktop_push: true,
            in_app_badges: true,
            sound_enabled: true,
            sound_kind: NotificationSoundKind::Chime,
            task_reminders: true,
            daily_digest: true,
            sync_alerts: true,
            background_daemon_enabled: true,
            dnd_enabled: false,
            dnd_start: default_dnd_start(),
            dnd_end: default_dnd_end(),
            extra: BTreeMap::new(),
        }
    }
}

fn parse_hhmm_minutes(hhmm: &str) -> Option<u16> {
    let (h_str, m_str) = hhmm.trim().split_once(':')?;
    let h: u16 = h_str.parse().ok()?;
    let m: u16 = m_str.parse().ok()?;
    if h < 24 && m < 60 {
        Some(h * 60 + m)
    } else {
        None
    }
}

impl NotificationSettings {
    /// Returns `true` if `now_minutes` (0..1440) falls inside the configured Do-Not-Disturb window.
    #[must_use]
    pub fn is_within_dnd(&self, now_minutes: u16) -> bool {
        if !self.dnd_enabled {
            return false;
        }
        let (Some(start), Some(end)) = (
            parse_hhmm_minutes(&self.dnd_start),
            parse_hhmm_minutes(&self.dnd_end),
        ) else {
            return false;
        };
        if start == end {
            return false;
        }
        if start < end {
            now_minutes >= start && now_minutes < end
        } else {
            now_minutes >= start || now_minutes < end
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum PersistedTabKind {
    Section { section: String },
    Note { rel_path: String, title: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedTabItem {
    pub id: String,
    pub kind: PersistedTabKind,
    #[serde(default)]
    pub is_pinned: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_at_ms: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedTabGroup {
    pub id: String,
    pub name: String,
    pub color_hex: String,
    #[serde(default)]
    pub is_collapsed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedSavedTabGroup {
    pub id: String,
    pub name: String,
    pub color_hex: String,
    #[serde(default)]
    pub tabs: Vec<PersistedTabItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedWorkspaceTabs {
    #[serde(default)]
    pub tabs: Vec<PersistedTabItem>,
    #[serde(default)]
    pub active_tab_id: String,
    #[serde(default)]
    pub groups: Vec<PersistedTabGroup>,
    #[serde(default)]
    pub saved_groups: Vec<PersistedSavedTabGroup>,
    #[serde(default)]
    pub recently_closed: Vec<PersistedTabItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedWindowBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    pub is_maximized: bool,
}

/// Kulkarni-style Hybrid Logical Clock timestamp `(wall_ms, logical, node_id)` providing
/// monotonic causality across devices even under wall-clock skew, with deterministic total
/// ordering via `node_id`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HlcStamp {
    pub wall_ms: i64,
    pub logical: u32,
    pub node_id: String,
}

impl HlcStamp {
    /// Creates a new HLC stamp strictly greater than `observed_max` (even when `physical_ms`
    /// lags behind a remote device's ahead-skewed clock).
    #[must_use]
    pub fn tick_local(observed_max: Option<&Self>, physical_ms: i64, node_id: &str) -> Self {
        match observed_max {
            Some(prev) if physical_ms <= prev.wall_ms => Self {
                wall_ms: prev.wall_ms,
                logical: prev.logical.saturating_add(1),
                node_id: node_id.to_string(),
            },
            _ => Self {
                wall_ms: physical_ms,
                logical: 0,
                node_id: node_id.to_string(),
            },
        }
    }

    /// Zero-value fallback stamp used for legacy untimestamped fields.
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            wall_ms: 0,
            logical: 0,
            node_id: String::new(),
        }
    }
}

impl<'de> Deserialize<'de> for HlcStamp {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Wire {
            LegacyMs(i64),
            #[serde(rename_all = "camelCase")]
            Structured {
                #[serde(rename = "wallMs")]
                wall_ms: i64,
                #[serde(default)]
                logical: u32,
                #[serde(default, rename = "nodeId")]
                node_id: String,
            },
        }
        match Wire::deserialize(deserializer)? {
            Wire::LegacyMs(wall_ms) => Ok(Self {
                wall_ms,
                logical: 0,
                node_id: String::new(),
            }),
            Wire::Structured {
                wall_ms,
                logical,
                node_id,
            } => Ok(Self {
                wall_ms,
                logical,
                node_id,
            }),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "DesktopPrefs persists independent user toggles in desktop_prefs.json"
)]
pub struct DesktopPrefs {
    #[serde(default = "default_system_theme")]
    pub theme_mode: ThemeMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme_preset: Option<ThemePreset>,
    #[serde(default)]
    pub follow_system_theme: bool,
    #[serde(default = "default_lists_panel_width")]
    pub lists_panel_width: f32,
    #[serde(default)]
    pub accent_color: AccentPreset,
    #[serde(default)]
    pub window_material: WindowMaterial,
    #[serde(default)]
    pub glass_mode: GlassMode,
    #[serde(default = "default_glass_tint")]
    pub glass_tint: f32,
    #[serde(default = "default_true")]
    pub accent_from_wallpaper: bool,
    #[serde(default)]
    pub motion_mode: MotionMode,
    #[serde(default)]
    pub dark_shade: DarkShade,
    #[serde(default = "default_ui_zoom")]
    pub ui_zoom: f32,
    #[serde(default)]
    pub locale: LocaleMode,
    #[serde(default)]
    pub date_format: DateFormatMode,
    #[serde(default)]
    pub sidebar_collapsed: bool,
    #[serde(default = "default_true")]
    pub auto_sync_enabled: bool,
    /// Periodic background sync check interval in minutes (`0` = edits, focus, startup & manual only).
    #[serde(default = "default_auto_sync_interval_minutes")]
    pub auto_sync_interval_minutes: u32,
    #[serde(default)]
    pub close_to_tray: bool,
    #[serde(default = "default_true")]
    pub nlp_quick_add_enabled: bool,
    #[serde(default)]
    pub recent_note_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_bounds: Option<PersistedWindowBounds>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2d_window_bounds: Option<PersistedWindowBounds>,
    #[serde(default)]
    pub notifications: NotificationSettings,
    #[serde(default)]
    pub notification_history: Vec<StoredNotification>,
    #[serde(default)]
    pub workspace_tabs: BTreeMap<String, PersistedWorkspaceTabs>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_daily_digest_date: Option<String>,
    #[serde(default)]
    pub task_view_prefs: TaskViewPrefs,
    #[serde(default)]
    pub cloud_sync_provider: CloudSyncProvider,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub fired_due_keys: HashMap<String, i64>,
    #[serde(default = "default_focus_presets")]
    pub focus_presets: Vec<FocusPresetRecord>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub focus_sessions: Vec<FocusSessionRecord>,
    #[serde(default = "default_focus_daily_goal")]
    pub focus_daily_goal_minutes: u32,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default = "default_update_repo")]
    pub update_repo: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_update_check_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub field_updated_at: BTreeMap<String, HlcStamp>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl DesktopPrefs {
    /// Resolves the active 17-preset theme taking `follow_system_theme` and legacy `theme_mode` into account.
    #[must_use]
    pub fn resolved_theme_preset(&self, system_dark: bool) -> ThemePreset {
        let base = self.theme_preset.unwrap_or(match self.theme_mode {
            ThemeMode::Light => ThemePreset::LightDefault,
            ThemeMode::Dark => ThemePreset::DarkClassic,
            ThemeMode::System => {
                if system_dark {
                    ThemePreset::DarkClassic
                } else {
                    ThemePreset::LightDefault
                }
            }
        });
        if self.follow_system_theme {
            if system_dark {
                base.paired_dark()
            } else {
                base.paired_light()
            }
        } else {
            base
        }
    }

    /// Returns `ui_zoom` clamped safely to `[0.5, 2.0]`, defaulting to `1.0` for non-finite inputs.
    #[must_use]
    pub fn normalized_ui_zoom(&self) -> f32 {
        if self.ui_zoom.is_finite() {
            self.ui_zoom.clamp(UI_ZOOM_MIN, UI_ZOOM_MAX)
        } else {
            UI_ZOOM_DEFAULT
        }
    }

    /// Returns `glass_tint` clamped safely to `[0.35, 0.95]`, defaulting to `0.68` for non-finite inputs.
    #[must_use]
    pub fn normalized_glass_tint(&self) -> f32 {
        if self.glass_tint.is_finite() {
            self.glass_tint.clamp(GLASS_TINT_MIN, GLASS_TINT_MAX)
        } else {
            GLASS_TINT_DEFAULT
        }
    }

    /// Returns periodic background poll interval in milliseconds, or `None` when set to `0` (edits-only).
    #[must_use]
    pub const fn normalized_auto_sync_interval_ms(&self) -> Option<i64> {
        if self.auto_sync_interval_minutes == 0 {
            None
        } else {
            let mins = if self.auto_sync_interval_minutes > 1440 {
                1440
            } else {
                self.auto_sync_interval_minutes
            };
            Some((mins as i64) * 60_000)
        }
    }

    /// Removes durable `fired_due_keys` older than 7 days to keep `desktop_prefs.json` bounded.
    pub fn prune_fired_due_keys(&mut self, now_ms: i64) {
        const RETENTION_MS: i64 = 7 * 86_400_000;
        let cutoff = now_ms.saturating_sub(RETENTION_MS);
        self.fired_due_keys.retain(|_, ts| *ts >= cutoff);
    }

    /// Returns the highest Hybrid Logical Clock stamp observed across all tracked fields.
    #[must_use]
    pub fn max_hlc(&self) -> Option<&HlcStamp> {
        self.field_updated_at.values().max()
    }
}

const fn default_system_theme() -> ThemeMode {
    ThemeMode::System
}

fn default_update_repo() -> String {
    "hoagio107/NotoTasks".to_string()
}

impl Default for DesktopPrefs {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::System,
            theme_preset: None,
            follow_system_theme: false,
            lists_panel_width: default_lists_panel_width(),
            accent_color: AccentPreset::Blue,
            window_material: WindowMaterial::Mica,
            glass_mode: GlassMode::Live,
            glass_tint: GLASS_TINT_DEFAULT,
            accent_from_wallpaper: true,
            motion_mode: MotionMode::Springy,
            dark_shade: DarkShade::Dark,
            ui_zoom: UI_ZOOM_DEFAULT,
            locale: LocaleMode::Vi,
            date_format: DateFormatMode::Dmy,
            sidebar_collapsed: false,
            auto_sync_enabled: true,
            auto_sync_interval_minutes: AUTO_SYNC_INTERVAL_DEFAULT_MINUTES,
            close_to_tray: false,
            nlp_quick_add_enabled: true,
            recent_note_ids: Vec::new(),
            window_bounds: None,
            d2d_window_bounds: None,
            notifications: NotificationSettings::default(),
            notification_history: Vec::new(),
            workspace_tabs: BTreeMap::new(),
            last_daily_digest_date: None,
            task_view_prefs: TaskViewPrefs::default(),
            cloud_sync_provider: CloudSyncProvider::PCloud,
            fired_due_keys: HashMap::new(),
            focus_presets: default_focus_presets(),
            focus_sessions: Vec::new(),
            focus_daily_goal_minutes: default_focus_daily_goal(),
            auto_check_updates: true,
            update_repo: default_update_repo(),
            last_update_check_ms: None,
            field_updated_at: BTreeMap::new(),
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ActiveWorkspaceManifest {
    #[serde(default)]
    pub account_id: String,
    #[serde(default)]
    pub account_name: String,
    #[serde(default)]
    pub workspace_dir: String,
    #[serde(default)]
    pub tasks_path: String,
    #[serde(default)]
    pub theme: String,
    #[serde(default)]
    pub locale: String,
    #[serde(default)]
    pub updated_at: u64,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_prefs_appearance_defaults_and_roundtrip() {
        let legacy: DesktopPrefs =
            serde_json::from_str(r#"{"themeMode":"dark","locale":"en"}"#).unwrap_or_default();
        assert_eq!(legacy.theme_mode, ThemeMode::Dark);
        assert_eq!(legacy.accent_color, AccentPreset::Blue);
        assert_eq!(legacy.window_material, WindowMaterial::Mica);
        assert_eq!(legacy.dark_shade, DarkShade::Dark);
        assert!((legacy.normalized_ui_zoom() - 1.0).abs() < f32::EPSILON);

        let custom = DesktopPrefs {
            accent_color: AccentPreset::Orange,
            window_material: WindowMaterial::Solid,
            dark_shade: DarkShade::Gray,
            ui_zoom: 1.35,
            ..DesktopPrefs::default()
        };
        let encoded = serde_json::to_string(&custom).unwrap_or_default();
        let decoded: DesktopPrefs = serde_json::from_str(&encoded).unwrap_or_default();
        assert_eq!(decoded.accent_color, AccentPreset::Orange);
        assert_eq!(decoded.window_material, WindowMaterial::Solid);
        assert_eq!(decoded.dark_shade, DarkShade::Gray);
        assert!((decoded.normalized_ui_zoom() - 1.35).abs() < 0.001);
        assert_eq!(AccentPreset::ALL.len(), 10);

        let clamped_low = DesktopPrefs {
            ui_zoom: 0.1,
            ..DesktopPrefs::default()
        };
        let clamped_high = DesktopPrefs {
            ui_zoom: 4.0,
            ..DesktopPrefs::default()
        };
        let nan_zoom = DesktopPrefs {
            ui_zoom: f32::NAN,
            ..DesktopPrefs::default()
        };
        assert!((clamped_low.normalized_ui_zoom() - UI_ZOOM_MIN).abs() < f32::EPSILON);
        assert!((clamped_high.normalized_ui_zoom() - UI_ZOOM_MAX).abs() < f32::EPSILON);
        assert!((nan_zoom.normalized_ui_zoom() - UI_ZOOM_DEFAULT).abs() < f32::EPSILON);
    }

    #[test]
    fn desktop_prefs_glass_and_motion_defaults_roundtrip_and_clamp() {
        let legacy: DesktopPrefs =
            serde_json::from_str(r#"{"themeMode":"dark","locale":"en"}"#).unwrap_or_default();
        assert_eq!(legacy.glass_mode, GlassMode::Live);
        assert!(legacy.accent_from_wallpaper);
        assert_eq!(legacy.motion_mode, MotionMode::Springy);
        assert!((legacy.normalized_glass_tint() - GLASS_TINT_DEFAULT).abs() < f32::EPSILON);

        let d2d_custom = DesktopPrefs {
            glass_mode: GlassMode::Wallpaper,
            glass_tint: 0.82,
            accent_from_wallpaper: false,
            motion_mode: MotionMode::Reduced,
            ..DesktopPrefs::default()
        };
        let d2d_json = serde_json::to_string(&d2d_custom).unwrap_or_default();
        let d2d_back: DesktopPrefs = serde_json::from_str(&d2d_json).unwrap_or_default();
        assert_eq!(d2d_back.glass_mode, GlassMode::Wallpaper);
        assert!((d2d_back.normalized_glass_tint() - 0.82).abs() < 0.001);
        assert!(!d2d_back.accent_from_wallpaper);
        assert_eq!(d2d_back.motion_mode, MotionMode::Reduced);

        let nan_tint = DesktopPrefs {
            glass_tint: f32::NAN,
            ..DesktopPrefs::default()
        };
        let low_tint = DesktopPrefs {
            glass_tint: 0.0,
            ..DesktopPrefs::default()
        };
        let high_tint = DesktopPrefs {
            glass_tint: 5.0,
            ..DesktopPrefs::default()
        };
        assert!((nan_tint.normalized_glass_tint() - GLASS_TINT_DEFAULT).abs() < f32::EPSILON);
        assert!((low_tint.normalized_glass_tint() - GLASS_TINT_MIN).abs() < f32::EPSILON);
        assert!((high_tint.normalized_glass_tint() - GLASS_TINT_MAX).abs() < f32::EPSILON);

        let default_prefs = DesktopPrefs::default();
        assert_eq!(default_prefs.auto_sync_interval_minutes, 5);
        assert_eq!(
            default_prefs.normalized_auto_sync_interval_ms(),
            Some(300_000)
        );
        let edits_only = DesktopPrefs {
            auto_sync_interval_minutes: 0,
            ..DesktopPrefs::default()
        };
        assert_eq!(edits_only.normalized_auto_sync_interval_ms(), None);
        let huge = DesktopPrefs {
            auto_sync_interval_minutes: 99_999,
            ..DesktopPrefs::default()
        };
        assert_eq!(huge.normalized_auto_sync_interval_ms(), Some(86_400_000));
    }
}
