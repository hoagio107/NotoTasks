use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WidgetConfig {
    #[serde(default = "default_theme")]
    pub theme: ThemeMode,
    #[serde(default = "default_opacity")]
    pub opacity: u8,
    #[serde(default = "default_true")]
    pub always_on_top: bool,
    #[serde(default)]
    pub hide_completed: bool,
    #[serde(default)]
    pub view_mode: WidgetViewMode,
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
    ThemeMode::Dark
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

impl Default for WidgetConfig {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            opacity: default_opacity(),
            always_on_top: true,
            hide_completed: false,
            view_mode: WidgetViewMode::Timeline,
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
