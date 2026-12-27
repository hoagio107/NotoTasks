use serde::{Deserialize, Serialize};
use std::path::Path;

pub const DEFAULT_WORKSPACE_COLORS: [&str; 6] = [
    "#F97316", "#6366F1", "#10B981", "#EC4899", "#0EA5E9", "#8B5CF6",
];

pub const DEFAULT_WORKSPACE_ICONS: [&str; 7] =
    ["book", "code", "zap", "star", "folder", "calendar", "inbox"];

/// Resolves a persisted workspace icon key to its bundled desktop SVG asset path.
#[must_use]
pub fn workspace_icon_asset_path(icon_name: Option<&str>) -> Option<&'static str> {
    match icon_name.map(str::trim) {
        Some("book") => Some("icons/book.svg"),
        Some("code") => Some("icons/code.svg"),
        Some("zap") => Some("icons/zap.svg"),
        Some("star") => Some("icons/star.svg"),
        Some("folder") => Some("icons/folder.svg"),
        Some("calendar") => Some("icons/calendar.svg"),
        Some("inbox") => Some("icons/inbox.svg"),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserWorkspace {
    pub id: String,
    pub owner_sub: String,
    pub name: String,
    #[serde(default = "default_workspace_color")]
    pub color_hex: String,
    #[serde(default)]
    pub icon_name: Option<String>,
    pub vault_dir: String,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub updated_at: i64,
}

impl UserWorkspace {
    /// Returns the single uppercase avatar letter displayed inside the workspace badge.
    #[must_use]
    pub fn badge_initial(&self) -> String {
        self.name
            .trim()
            .chars()
            .next()
            .map_or_else(|| "W".to_string(), |ch| ch.to_uppercase().to_string())
    }

    /// Returns the bundled SVG path if this workspace uses a custom icon instead of monogram text.
    #[must_use]
    pub fn icon_asset_path(&self) -> Option<&'static str> {
        workspace_icon_asset_path(self.icon_name.as_deref())
    }

    /// Returns a 1-2 character uppercase monogram from the workspace words for circular badges.
    #[must_use]
    pub fn badge_monogram(&self) -> String {
        let mut letters: String = self
            .name
            .split_whitespace()
            .filter_map(|word| word.chars().next())
            .take(2)
            .flat_map(char::to_uppercase)
            .collect();
        if letters.chars().count() < 2 {
            letters = self
                .name
                .trim()
                .chars()
                .filter(|c| !c.is_whitespace())
                .take(2)
                .flat_map(char::to_uppercase)
                .collect();
        }
        if letters.is_empty() {
            "WS".to_string()
        } else {
            letters
        }
    }
}

fn default_workspace_color() -> String {
    DEFAULT_WORKSPACE_COLORS[0].to_string()
}

/// Converts a display name into a safe directory slug for local workspace folders.
#[must_use]
pub fn sanitize_workspace_slug(name: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in name.trim().chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            slug.push(lower);
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    let trimmed = slug.trim_matches('-');
    if trimmed.is_empty() {
        "workspace".to_string()
    } else {
        trimmed.chars().take(36).collect()
    }
}

/// Checks whether a vault directory already holds saved `NotoPlus` tasks or markdown notes.
#[must_use]
pub fn vault_has_existing_data(vault_dir: &Path) -> bool {
    if vault_dir.join("task").join("tasks.json").is_file() {
        return true;
    }
    let notes_dir = vault_dir.join("Workspace");
    if let Ok(mut entries) = std::fs::read_dir(notes_dir) {
        return entries.next().is_some();
    }
    false
}

/// Compares two paths by normalized string representation for workspace deduplication.
#[must_use]
pub fn same_vault_path(left: &Path, right: &Path) -> bool {
    let lhs = std::fs::canonicalize(left).unwrap_or_else(|_| left.to_path_buf());
    let rhs = std::fs::canonicalize(right).unwrap_or_else(|_| right.to_path_buf());
    lhs.to_string_lossy()
        .eq_ignore_ascii_case(&rhs.to_string_lossy())
}
