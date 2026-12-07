pub mod credentials;
pub mod dialogs;
pub mod error;
pub mod notifications;

#[cfg(test)]
mod unit_tests;
#[cfg(target_os = "windows")]
mod win32;
#[cfg(target_os = "windows")]
mod win32_creds;

pub use credentials::{CredentialStore, OsCredentialStore};
pub use dialogs::{pick_attachment_file, pick_export_save_file, pick_vault_folder};
pub use error::{PlatformError, PlatformResult};
pub use notifications::{
    TaskToastPayload, build_toast_xml, escape_xml_text, send_local_task_toast,
};
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SingleInstanceState {
    Primary,
    ExistingActivated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowBounds {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

pub const WIDGET_WINDOW_TITLE: &str = "NotoPlus Widget";

/// Spawns a named background thread so OS diagnostics and crash dumps identify worker roles.
///
/// # Errors
/// Returns an `std::io::Error` if the operating system fails to create the thread.
pub fn spawn_thread<F>(name: &str, f: F) -> std::io::Result<std::thread::JoinHandle<()>>
where
    F: FnOnce() + Send + 'static,
{
    std::thread::Builder::new().name(name.to_string()).spawn(f)
}

#[must_use]
pub fn acquire_single_instance(quick_add: bool) -> SingleInstanceState {
    #[cfg(target_os = "windows")]
    {
        win32::acquire_single_instance(quick_add)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = quick_add;
        SingleInstanceState::Primary
    }
}

#[must_use]
pub fn find_widget_window_handle() -> Option<isize> {
    #[cfg(target_os = "windows")]
    {
        win32::find_own_window_by_title(WIDGET_WINDOW_TITLE)
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

pub fn configure_widget_window(
    hwnd: isize,
    always_on_top: bool,
    is_dark: bool,
    on_wake: impl Fn(bool) + Send + Sync + 'static,
) {
    #[cfg(target_os = "windows")]
    {
        win32::configure_widget_window(hwnd, always_on_top, is_dark, Box::new(on_wake));
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (hwnd, always_on_top, is_dark, on_wake);
    }
}

pub fn set_window_theme(hwnd: isize, is_dark: bool) {
    #[cfg(target_os = "windows")]
    {
        win32::apply_dwm_appearance(hwnd, is_dark);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (hwnd, is_dark);
    }
}

pub fn set_window_pin(hwnd: isize, always_on_top: bool) {
    #[cfg(target_os = "windows")]
    {
        win32::apply_pin_mode(hwnd, always_on_top);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (hwnd, always_on_top);
    }
}

#[must_use]
pub fn get_window_bounds(hwnd: isize) -> Option<WindowBounds> {
    #[cfg(target_os = "windows")]
    {
        win32::query_window_bounds(hwnd)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = hwnd;
        None
    }
}

#[must_use]
pub fn clamp_bounds_to_work_area(bounds: WindowBounds) -> WindowBounds {
    #[cfg(target_os = "windows")]
    {
        win32::clamp_bounds_to_monitor(bounds)
    }
    #[cfg(not(target_os = "windows"))]
    {
        bounds
    }
}

pub fn show_and_focus_window(hwnd: isize) {
    #[cfg(target_os = "windows")]
    {
        win32::show_and_focus(hwnd);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = hwnd;
    }
}

pub fn hide_window(hwnd: isize) {
    #[cfg(target_os = "windows")]
    {
        win32::hide(hwnd);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = hwnd;
    }
}

#[must_use]
pub fn is_window_visible(hwnd: isize) -> bool {
    #[cfg(target_os = "windows")]
    {
        win32::is_visible(hwnd)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = hwnd;
        true
    }
}

#[must_use]
pub fn system_prefers_dark() -> bool {
    #[cfg(target_os = "windows")]
    {
        win32::query_system_dark_mode()
    }
    #[cfg(not(target_os = "windows"))]
    {
        true
    }
}

#[must_use]
pub fn is_startup_enabled() -> bool {
    #[cfg(target_os = "windows")]
    {
        win32::query_startup_enabled()
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// Enables or disables launch-on-startup in the current OS user session.
///
/// # Errors
/// Returns `PlatformError` if reading the executable path or updating the registry key fails.
pub fn set_startup_enabled(enabled: bool) -> PlatformResult<()> {
    #[cfg(target_os = "windows")]
    {
        win32::write_startup_enabled(enabled)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = enabled;
        Ok(())
    }
}

/// Launches or brings to foreground the main `NotoPlus` desktop binary.
///
/// # Errors
/// Returns `PlatformError` if no sibling desktop executable can be located or spawned.
pub fn launch_desktop_app(workspace_hint: Option<&Path>) -> PlatformResult<()> {
    #[cfg(target_os = "windows")]
    {
        win32::launch_main_app(workspace_hint)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = workspace_hint;
        Ok(())
    }
}

/// Launches the sibling `NotoPlus` desktop widget executable.
///
/// # Errors
/// Returns `PlatformError` if no sibling widget executable can be located or spawned.
pub fn launch_widget_app() -> PlatformResult<()> {
    #[cfg(target_os = "windows")]
    {
        win32::launch_widget_exe()
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok(())
    }
}

const BLOCKED_ATTACHMENT_EXTENSIONS: &[&str] = &[
    "exe", "msi", "bat", "cmd", "ps1", "vbs", "vbe", "js", "jse", "wsf", "wsh", "scr", "com",
    "pif", "lnk", "hta", "cpl",
];

/// Validates and canonicalizes a relative vault attachment path inside `<vault_dir>/attachments/`.
///
/// Rejects path traversal, paths outside `attachments/`, escaped symlinks, directories, and executable scripts.
///
/// # Errors
/// Returns `PlatformError::Operation` or `PlatformError::Io` if validation or canonicalization fails.
pub fn resolve_safe_vault_attachment(vault_dir: &Path, rel_path: &str) -> PlatformResult<PathBuf> {
    let normalized = rel_path.trim().replace('\\', "/");
    let stripped = normalized
        .strip_prefix("./")
        .unwrap_or(&normalized)
        .trim_start_matches('/');
    if stripped.is_empty() {
        return Err(PlatformError::Operation {
            operation: "resolve_safe_vault_attachment",
            detail: "Attachment path is empty".to_string(),
        });
    }
    let mut clean_rel = PathBuf::new();
    for comp in Path::new(stripped).components() {
        match comp {
            Component::Normal(seg) => clean_rel.push(seg),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(PlatformError::Operation {
                    operation: "resolve_safe_vault_attachment",
                    detail: format!("Path traversal rejected: {rel_path}"),
                });
            }
        }
    }
    if !stripped.starts_with("attachments/") {
        return Err(PlatformError::Operation {
            operation: "resolve_safe_vault_attachment",
            detail: format!("Attachment must reside under attachments/: {rel_path}"),
        });
    }
    if let Some(ext) = clean_rel.extension().and_then(|e| e.to_str())
        && BLOCKED_ATTACHMENT_EXTENSIONS
            .iter()
            .any(|blocked| ext.eq_ignore_ascii_case(blocked))
    {
        return Err(PlatformError::Operation {
            operation: "resolve_safe_vault_attachment",
            detail: format!("Executable attachment extension blocked: .{ext}"),
        });
    }

    let attachments_root = vault_dir.join("attachments");
    let root_canon = attachments_root
        .canonicalize()
        .map_err(|source| PlatformError::Io {
            path: attachments_root.display().to_string(),
            source,
        })?;
    let target = vault_dir.join(&clean_rel);
    let target_canon = target.canonicalize().map_err(|source| PlatformError::Io {
        path: target.display().to_string(),
        source,
    })?;
    if !target_canon.starts_with(&root_canon) {
        return Err(PlatformError::Operation {
            operation: "resolve_safe_vault_attachment",
            detail: format!("Canonical attachment path escaped attachments/: {rel_path}"),
        });
    }
    if !target_canon.is_file() {
        return Err(PlatformError::Operation {
            operation: "resolve_safe_vault_attachment",
            detail: format!("Attachment is not a regular file: {rel_path}"),
        });
    }
    Ok(target_canon)
}

/// Safely validates and opens a vault attachment inside `<vault_dir>/attachments/`.
///
/// # Errors
/// Returns `PlatformError` if path validation fails or launching the OS file handler fails.
pub fn open_vault_attachment(vault_dir: &Path, rel_path: &str) -> PlatformResult<()> {
    let safe_path = resolve_safe_vault_attachment(vault_dir, rel_path)?;
    #[cfg(target_os = "windows")]
    {
        win32_creds::shell_open_path(&safe_path)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = safe_path;
        Err(PlatformError::Operation {
            operation: "open_vault_attachment",
            detail: "Opening vault attachments is only implemented on Windows".to_string(),
        })
    }
}

/// Validates and opens an HTTP/HTTPS URL in the user's default web browser.
///
/// # Errors
/// Returns `PlatformError::Operation` if the URL scheme is not `http://` or `https://` or if the OS shell rejects it.
pub fn open_external_url(url: &str) -> PlatformResult<()> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") && !trimmed.starts_with("http://") {
        return Err(PlatformError::Operation {
            operation: "open_external_url",
            detail: "Only http:// or https:// URLs may be opened externally".to_string(),
        });
    }
    #[cfg(target_os = "windows")]
    {
        win32_creds::shell_open_url(trimmed)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = trimmed;
        Err(PlatformError::Operation {
            operation: "open_external_url",
            detail: "External URL launch only implemented on Windows".to_string(),
        })
    }
}

/// Resolves `%LOCALAPPDATA%\NotoPlus` (or XDG/HOME fallback) for `NotoPlus` Desktop metadata such as `accounts.json`.
///
/// # Errors
/// Returns `PlatformError::Operation` when no local application data directory variable is available.
pub fn resolve_desktop_app_data_root() -> PlatformResult<PathBuf> {
    if let Some(dir) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(dir).join("NotoPlus"));
    }
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(dir).join("NotoPlus"));
    }
    if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(home).join(".local/share/NotoPlus"));
    }
    Err(PlatformError::Operation {
        operation: "resolve_desktop_app_data_root",
        detail: "LOCALAPPDATA/XDG_DATA_HOME/HOME environment variables are all unset".to_string(),
    })
}
