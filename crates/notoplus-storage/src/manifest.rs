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

/// Parameters for writing `active_workspace.json` so standalone widgets follow the active vault.
#[derive(Debug, Clone, Copy)]
pub struct WorkspaceManifestInput<'a> {
    pub widget_root: Option<&'a Path>,
    pub account_id: &'a str,
    pub account_name: &'a str,
    pub vault_dir: &'a Path,
    pub theme: ThemeMode,
    pub locale: LocaleMode,
    pub now_ms: i64,
}

/// Atomically writes `active_workspace.json` for widget and companion app coordination.
///
/// When `input.widget_root` is `None`, resolves `default_local_data_root()` and returns `Ok(())`
/// silently if no local app-data environment variable is defined.
///
/// # Errors
/// Returns `StorageError::Json` or `StorageError::Io` if serialization or atomic persistence fails.
pub fn write_active_workspace_manifest(input: &WorkspaceManifestInput<'_>) -> StorageResult<()> {
    let root_buf = match input.widget_root {
        Some(dir) => dir.to_path_buf(),
        None => match default_local_data_root() {
            Ok(dir) => dir,
            Err(_) => return Ok(()),
        },
    };
    let resolved = resolve_workspace_from_root(&root_buf);
    let tasks_path = input.vault_dir.join("task").join("tasks.json");
    let manifest = ActiveWorkspaceManifest {
        account_id: input.account_id.to_string(),
        account_name: input.account_name.to_string(),
        workspace_dir: input.vault_dir.to_string_lossy().to_string(),
        tasks_path: tasks_path.to_string_lossy().to_string(),
        theme: input.theme.as_str().to_string(),
        locale: input.locale.as_str().to_string(),
        updated_at: u64::try_from(input.now_ms.max(0)).unwrap_or(0),
        extra: std::collections::BTreeMap::new(),
    };
    let json = serde_json::to_string_pretty(&manifest).map_err(|source| StorageError::Json {
        context: "active_workspace.json",
        source,
    })?;
    crate::persistence::atomic_write_bytes(&resolved.manifest_path, json.as_bytes())
}

/// Falls back to `default_nototasks_tasks` if the resolved manifest points to a non-existent
/// file whose parent directory also does not exist (e.g., stale/deleted path), while `default_nototasks_tasks` exists
/// and does not belong to an already-claimed legacy single-vault folder.
#[must_use]
pub fn recover_stale_workspace_tasks_path(
    mut resolved: ResolvedWorkspace,
    default_nototasks_tasks: &Path,
) -> ResolvedWorkspace {
    let tasks_missing = !resolved.tasks_path.exists();
    let parent_missing = resolved.tasks_path.parent().is_none_or(|p| !p.exists());
    let claimed_legacy = default_nototasks_tasks
        .parent()
        .and_then(Path::parent)
        .is_some_and(crate::vault_isolation::is_legacy_vault_claimed);
    if tasks_missing && parent_missing && default_nototasks_tasks.is_file() && !claimed_legacy {
        resolved.tasks_path = default_nototasks_tasks.to_path_buf();
    }
    resolved
}

/// Resolves the active workspace using `default_local_data_root()`.
///
/// # Errors
/// Returns `StorageError::MissingLocalDataDir` when the local app data root cannot be resolved.
pub fn resolve_default_workspace() -> StorageResult<ResolvedWorkspace> {
    let root = default_local_data_root()?;
    let resolved = resolve_workspace_from_root(&root);
    let fallback_tasks = root.parent().map(|base| {
        crate::vault_isolation::resolve_nototasks_fallback_vault_dir(&base.join("NotoTasks"))
            .join("task")
            .join("tasks.json")
    });
    Ok(match fallback_tasks {
        Some(path) => recover_stale_workspace_tasks_path(resolved, &path),
        None => resolved,
    })
}
