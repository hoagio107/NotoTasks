use crate::error::{StorageError, StorageResult};
use notoplus_domain::models::{ActiveWorkspaceManifest, LocaleMode, ThemeMode};
use std::path::{Path, PathBuf};

const APP_IDENTIFIER: &str = "com.localnote.app";

#[derive(Debug, Clone)]
pub struct ResolvedWorkspace {
    pub base_local_data_dir: PathBuf,
    pub manifest_path: PathBuf,
    pub tasks_path: PathBuf,
    pub config_path: PathBuf,
    pub manifest_theme: Option<ThemeMode>,
    pub manifest_locale: Option<LocaleMode>,
}

/// Resolves the local application data root for workspace manifests and default vaults.
///
/// # Errors
/// Returns `StorageError::MissingLocalDataDir` when neither `LOCALAPPDATA`, `XDG_DATA_HOME`, nor
/// `HOME` is defined in the environment.
pub fn default_local_data_root() -> StorageResult<PathBuf> {
    if let Some(dir) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(dir).join(APP_IDENTIFIER));
    }
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(dir).join(APP_IDENTIFIER));
    }
    if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(home)
            .join(".local/share")
            .join(APP_IDENTIFIER));
    }
    Err(StorageError::MissingLocalDataDir)
}

#[must_use]
pub fn resolve_workspace_from_root(root_dir: &Path) -> ResolvedWorkspace {
    let manifest_path = root_dir.join("active_workspace.json");
    let config_path = root_dir.join("rust_widgets.json");
    let fallback_tasks = root_dir.join("MyNotes").join("task").join("tasks.json");

    if let Ok(raw) = std::fs::read_to_string(&manifest_path)
        && let Ok(manifest) = serde_json::from_str::<ActiveWorkspaceManifest>(&raw)
    {
        let trimmed_tasks = manifest.tasks_path.trim();
        let resolved_tasks = if trimmed_tasks.is_empty() {
            fallback_tasks
        } else {
            PathBuf::from(trimmed_tasks)
        };
        let manifest_theme =
            (!manifest.theme.trim().is_empty()).then(|| ThemeMode::from_str_lossy(&manifest.theme));
        let manifest_locale = (!manifest.locale.trim().is_empty())
            .then(|| LocaleMode::from_str_lossy(&manifest.locale));
        return ResolvedWorkspace {
            base_local_data_dir: root_dir.to_path_buf(),
            manifest_path,
            tasks_path: resolved_tasks,
            config_path,
            manifest_theme,
            manifest_locale,
        };
    }

    ResolvedWorkspace {
        base_local_data_dir: root_dir.to_path_buf(),
        manifest_path,
        tasks_path: fallback_tasks,
        config_path,
        manifest_theme: None,
        manifest_locale: None,
    }
}

/// Resolves the active workspace using `default_local_data_root()`.
///
/// # Errors
/// Returns `StorageError::MissingLocalDataDir` when the local app data root cannot be resolved.
pub fn resolve_default_workspace() -> StorageResult<ResolvedWorkspace> {
    let root = default_local_data_root()?;
    Ok(resolve_workspace_from_root(&root))
}
