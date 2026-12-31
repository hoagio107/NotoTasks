pub mod credentials;
pub mod dialogs;
pub mod error;
pub mod notifications;

#[cfg(test)]
mod unit_tests;
#[cfg(target_os = "windows")]
mod win32;
#[cfg(target_os = "windows")]
mod win32_audio;
#[cfg(target_os = "windows")]
mod win32_clipboard;
#[cfg(target_os = "windows")]
mod win32_creds;
#[cfg(target_os = "windows")]
mod win32_daemon;
#[cfg(target_os = "windows")]
mod win32_wallpaper;

pub use credentials::{CredentialStore, OsCredentialStore};
pub use dialogs::{
    pick_attachment_file, pick_attachment_files, pick_export_save_file, pick_vault_folder,
};
pub use error::{PlatformError, PlatformResult};
pub use notifications::{
    ALARM_TOAST_GROUP, AlarmToastActions, AlarmUriCommand, TaskToastPayload, ToastAudioMode,
    alarm_toast_tag, build_toast_xml, build_toast_xml_with_alarm,
    build_toast_xml_with_alarm_actions, build_toast_xml_with_audio, build_toast_xml_with_options,
    dismiss_local_task_alarm_toast, escape_xml_text, parse_nototasks_alarm_uri,
    register_nototasks_protocol_handler, send_local_task_toast, send_local_task_toast_with_alarm,
    send_local_task_toast_with_alarm_actions, send_local_task_toast_with_audio,
    send_local_task_toast_with_options,
};
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SingleInstanceState {
    Primary,
    ExistingActivated,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WallpaperSample {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipboardImagePng {
    pub file_name: String,
    pub png_bytes: Vec<u8>,
}

/// Reads an image currently on the OS clipboard (e.g. `Win+Shift+S`, `PrintScreen`, or browser Copy Image)
/// and returns PNG-encoded bytes ready to store as a task attachment.
#[must_use]
pub fn read_clipboard_image_png() -> Option<ClipboardImagePng> {
    #[cfg(target_os = "windows")]
    {
        win32_clipboard::read_clipboard_image_png()
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

/// Reads regular file paths copied onto the OS clipboard (`CF_HDROP`, e.g. `Ctrl+C` in File Explorer).
#[must_use]
pub fn read_clipboard_file_paths() -> Vec<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        win32_clipboard::read_clipboard_file_paths()
    }
    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

/// Encodes `value` as NUL-terminated UTF-16 using the workspace's single canonical helper.
#[must_use]
pub fn to_wide_null(value: &str) -> Vec<u16> {
    #[cfg(target_os = "windows")]
    {
        win32::wide(value)
    }
    #[cfg(not(target_os = "windows"))]
    {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }
}

/// Reads and downscales the active OS desktop wallpaper to `<= max_dim` pixels in RGBA format.
#[must_use]
pub fn read_wallpaper_sample(max_dim: u32) -> Option<WallpaperSample> {
    read_wallpaper_sample_for_monitor(max_dim, None)
}

/// Reads and downscales the active wallpaper for a specific monitor rectangle `(left, top, right, bottom)`
/// via `IDesktopWallpaper` COM on Windows, falling back to the primary desktop wallpaper.
#[must_use]
pub fn read_wallpaper_sample_for_monitor(
    max_dim: u32,
    monitor_rect: Option<(i32, i32, i32, i32)>,
) -> Option<WallpaperSample> {
    #[cfg(target_os = "windows")]
    {
        win32_wallpaper::read_wallpaper_sample_for_monitor(max_dim, monitor_rect)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (max_dim, monitor_rect);
        None
    }
}

/// Returns whether OS desktop translucency / glass effects are enabled in system settings.
#[must_use]
pub fn system_transparency_enabled() -> bool {
    #[cfg(target_os = "windows")]
    {
        win32_wallpaper::system_transparency_enabled()
    }
    #[cfg(not(target_os = "windows"))]
    {
        true
    }
}

/// Returns whether OS client-area UI animations are enabled in system settings.
#[must_use]
pub fn system_animations_enabled() -> bool {
    #[cfg(target_os = "windows")]
    {
        win32_wallpaper::system_animations_enabled()
    }
    #[cfg(not(target_os = "windows"))]
    {
        true
    }
}

/// Hints the OS to trim unused pages from this process's working set (useful when hiding to tray
/// or after large JSON sync bursts so background memory footprint stays minimal).
pub fn trim_process_working_set() {
    #[cfg(target_os = "windows")]
    {
        win32::trim_process_working_set();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowBounds {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

pub const WIDGET_WINDOW_TITLE: &str = "NotoPlus Widget";
pub const TASKS_WINDOW_TITLE: &str = "NotoTasks";
pub const WIDGET_STARTUP_VALUE_NAME: &str = "NotoPlusWidget";
pub const TASKS_STARTUP_VALUE_NAME: &str = "NotoTasksDesktop";
pub const REMINDER_DAEMON_STARTUP_VALUE_NAME: &str = "NotoTasksReminderDaemon";
pub const TASKS_START_MINIMIZED_FLAG: &str = "--minimized";

/// Formats a Windows `HKCU\...\Run` startup command with quoted executable path and optional flags.
#[must_use]
pub fn format_startup_command(exe_path: &Path, args: &[&str]) -> String {
    let mut cmd = format!("\"{}\"", exe_path.display());
    for arg in args {
        let trimmed = arg.trim();
        if !trimmed.is_empty() {
            cmd.push(' ');
            cmd.push_str(trimmed);
        }
    }
    cmd
}

/// Returns `true` when a persisted Windows startup command line contains an exact whitespace-delimited CLI flag.
#[must_use]
pub fn startup_command_has_flag(command: &str, flag: &str) -> bool {
    let trimmed_flag = flag.trim();
    if trimmed_flag.is_empty() {
        return false;
    }
    let after_exe = if let Some(rest) = command.trim_start().strip_prefix('"') {
        rest.split_once('"').map_or("", |(_, tail)| tail)
    } else {
        command
            .trim_start()
            .split_once(char::is_whitespace)
            .map_or("", |(_, tail)| tail)
    };
    after_exe
        .split_whitespace()
        .any(|token| token.eq_ignore_ascii_case(trimmed_flag))
}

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
pub fn acquire_tasks_d2d_single_instance() -> SingleInstanceState {
    #[cfg(target_os = "windows")]
    {
        win32::acquire_tasks_d2d_single_instance()
    }
    #[cfg(not(target_os = "windows"))]
    {
        SingleInstanceState::Primary
    }
}

#[must_use]
pub fn acquire_reminder_daemon_single_instance() -> SingleInstanceState {
    #[cfg(target_os = "windows")]
    {
        win32_daemon::acquire_reminder_daemon_single_instance()
    }
    #[cfg(not(target_os = "windows"))]
    {
        SingleInstanceState::Primary
    }
}

#[must_use]
pub fn is_tasks_app_running() -> bool {
    #[cfg(target_os = "windows")]
    {
        win32_daemon::is_tasks_app_running()
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

#[must_use]
pub fn is_reminder_daemon_running() -> bool {
    #[cfg(target_os = "windows")]
    {
        win32_daemon::is_reminder_daemon_running()
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

pub fn reset_reminder_daemon_stop_signal() {
    #[cfg(target_os = "windows")]
    {
        win32_daemon::reset_reminder_daemon_stop_signal();
    }
}

#[must_use]
pub fn wait_reminder_daemon_stop(timeout_ms: u32) -> bool {
    #[cfg(target_os = "windows")]
    {
        win32_daemon::wait_reminder_daemon_stop(timeout_ms)
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::thread::sleep(std::time::Duration::from_millis(u64::from(timeout_ms)));
        false
    }
}

pub fn signal_stop_reminder_daemon() {
    #[cfg(target_os = "windows")]
    {
        win32_daemon::signal_stop_reminder_daemon();
    }
}

/// Launches the headless `NotoTasks` background reminder & alarm daemon if not already running.
///
/// # Errors
/// Returns `PlatformError` if the sibling daemon binary cannot be found or spawned.
pub fn launch_reminder_daemon(workspace_hint: Option<&Path>) -> PlatformResult<()> {
    #[cfg(target_os = "windows")]
    {
        win32_daemon::launch_reminder_daemon(workspace_hint)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = workspace_hint;
        Ok(())
    }
}

#[must_use]
pub fn is_reminder_daemon_startup_enabled() -> bool {
    is_app_startup_enabled(REMINDER_DAEMON_STARTUP_VALUE_NAME)
}

/// Registers or removes the headless `NotoTasks` reminder daemon in OS startup entries.
///
/// # Errors
/// Returns `PlatformError` if the daemon binary cannot be located or updating startup registry fails.
pub fn set_reminder_daemon_startup_enabled(enabled: bool) -> PlatformResult<()> {
    #[cfg(target_os = "windows")]
    {
        win32_daemon::write_reminder_daemon_startup_enabled(enabled)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = enabled;
        Ok(())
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

pub fn toggle_maximize_window(hwnd: isize) {
    #[cfg(target_os = "windows")]
    {
        win32::toggle_maximize(hwnd);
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
    is_widget_startup_enabled()
}

#[must_use]
pub fn is_widget_startup_enabled() -> bool {
    is_app_startup_enabled(WIDGET_STARTUP_VALUE_NAME)
}

#[must_use]
pub fn is_app_startup_enabled(value_name: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        win32::query_app_startup_enabled(value_name)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = value_name;
        false
    }
}

#[must_use]
pub fn is_tasks_startup_enabled() -> bool {
    is_app_startup_enabled(TASKS_STARTUP_VALUE_NAME)
}

/// Returns `true` when the `NotoTasksDesktop` startup entry includes `--minimized`.
#[must_use]
pub fn is_tasks_startup_minimized() -> bool {
    #[cfg(target_os = "windows")]
    {
        win32::query_app_startup_command(TASKS_STARTUP_VALUE_NAME)
            .is_some_and(|cmd| startup_command_has_flag(&cmd, TASKS_START_MINIMIZED_FLAG))
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// Enables or disables launch-on-startup in the current OS user session for the widget app.
///
/// # Errors
/// Returns `PlatformError` if locating the widget executable or updating the registry key fails.
pub fn set_startup_enabled(enabled: bool) -> PlatformResult<()> {
    set_widget_startup_enabled(enabled)
}

/// Enables or disables launch-on-startup in the current OS user session for the `NotoPlus` widget executable.
///
/// # Errors
/// Returns `PlatformError` if locating `notoplus-widget.exe` or updating the registry key fails.
pub fn set_widget_startup_enabled(enabled: bool) -> PlatformResult<()> {
    #[cfg(target_os = "windows")]
    {
        win32::write_widget_startup_enabled(enabled)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = enabled;
        Ok(())
    }
}

/// Enables or disables launch-on-startup in the current OS user session for a named registry value.
///
/// # Errors
/// Returns `PlatformError` if reading the executable path or updating the registry key fails.
pub fn set_app_startup_enabled(value_name: &str, enabled: bool) -> PlatformResult<()> {
    #[cfg(target_os = "windows")]
    {
        win32::write_app_startup_enabled(value_name, enabled)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (value_name, enabled);
        Ok(())
    }
}

/// Enables or disables launch-on-startup in the current OS user session for the standalone `NotoTasks` desktop app.
///
/// # Errors
/// Returns `PlatformError` if reading the executable path or updating the registry key fails.
pub fn set_tasks_startup_enabled(enabled: bool) -> PlatformResult<()> {
    set_tasks_startup_options(enabled, false)
}

/// Enables or disables launch-on-startup for `NotoTasks` desktop, optionally passing `--minimized`.
///
/// # Errors
/// Returns `PlatformError` if reading the executable path or updating the registry key fails.
pub fn set_tasks_startup_options(enabled: bool, start_minimized: bool) -> PlatformResult<()> {
    #[cfg(target_os = "windows")]
    {
        let args: &[&str] = if start_minimized {
            &[TASKS_START_MINIMIZED_FLAG]
        } else {
            &[]
        };
        win32::write_tasks_startup_enabled(enabled, args)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (enabled, start_minimized);
        Ok(())
    }
}

/// Launches or brings to foreground the standalone `NotoTasks` desktop binary (`nototasks-d2d.exe`).
///
/// # Errors
/// Returns `PlatformError` if no sibling tasks executable can be located or spawned.
pub fn launch_tasks_app(workspace_hint: Option<&Path>) -> PlatformResult<()> {
    #[cfg(target_os = "windows")]
    {
        win32::launch_tasks_exe(workspace_hint)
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
    launch_widget_with_mode(false)
}

/// Launches the sibling `NotoPlus` desktop widget executable, optionally in `--quick-add` mode.
///
/// # Errors
/// Returns `PlatformError` if no sibling widget executable can be located or spawned.
pub fn launch_widget_with_mode(quick_add: bool) -> PlatformResult<()> {
    #[cfg(target_os = "windows")]
    {
        win32::launch_widget_exe(quick_add)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = quick_add;
        Ok(())
    }
}

/// Opens an existing local directory in the OS file explorer (Windows Explorer).
///
/// # Errors
/// Returns `PlatformError` if `dir` does not exist or launching Explorer fails.
pub fn open_folder_in_explorer(dir: &Path) -> PlatformResult<()> {
    if !dir.is_dir() {
        return Err(PlatformError::Operation {
            operation: "open_folder_in_explorer",
            detail: format!("Directory does not exist: {}", dir.display()),
        });
    }
    let canon = dir.canonicalize().map_err(|source| PlatformError::Io {
        path: dir.display().to_string(),
        source,
    })?;
    #[cfg(target_os = "windows")]
    {
        win32_creds::shell_open_path(&canon)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = canon;
        Err(PlatformError::Operation {
            operation: "open_folder_in_explorer",
            detail: "Opening folders in Explorer is only implemented on Windows".to_string(),
        })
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

/// Plays a gentle asynchronous task completion chime using an in-memory PCM waveform.
pub fn play_completion_chime(mode: ToastAudioMode) {
    #[cfg(target_os = "windows")]
    {
        win32_audio::play_completion_chime(mode);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = mode;
    }
}

/// Spawns a detached, hidden PowerShell script on Windows (used for self-update swap-and-relaunch).
///
/// # Errors
/// Returns `PlatformError::Io` if spawning `powershell.exe` fails or `PlatformError::Operation` on non-Windows.
pub fn spawn_hidden_powershell_script(script_path: &Path) -> PlatformResult<()> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-WindowStyle",
                "Hidden",
                "-File",
            ])
            .arg(script_path)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|source| PlatformError::Io {
                path: script_path.display().to_string(),
                source,
            })?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = script_path;
        Err(PlatformError::Operation {
            operation: "spawn_hidden_powershell_script",
            detail: "Hidden PowerShell launcher is only supported on Windows".to_string(),
        })
    }
}

/// Decodes and downscales a local raster image file to `<= max_dim` pixels in RGBA format.
#[must_use]
pub fn read_image_thumbnail_rgba(path: &Path, max_dim: u32) -> Option<WallpaperSample> {
    #[cfg(target_os = "windows")]
    {
        win32_wallpaper::decode_image_file_rgba(path, max_dim)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (path, max_dim);
        None
    }
}

/// Validates that `path` is an existing local file and opens it with the user's default OS handler.
///
/// # Errors
/// Returns `PlatformError::Operation` if the file does not exist or the OS shell rejects it.
pub fn open_local_file_in_os(path: &Path) -> PlatformResult<()> {
    if !path.is_file() {
        return Err(PlatformError::Operation {
            operation: "open_local_file_in_os",
            detail: format!("Local attachment file not found: {}", path.display()),
        });
    }
    #[cfg(target_os = "windows")]
    {
        win32_creds::shell_open_path(path)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = path;
        Err(PlatformError::Operation {
            operation: "open_local_file_in_os",
            detail: "Opening local files via OS shell is only implemented on Windows".to_string(),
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
    resolve_named_app_data_root("NotoPlus")
}

/// Resolves `%LOCALAPPDATA%\NotoTasks` (or XDG/HOME fallback) for standalone `NotoTasks` Desktop metadata.
///
/// # Errors
/// Returns `PlatformError::Operation` when no local application data directory variable is available.
pub fn resolve_tasks_app_data_root() -> PlatformResult<PathBuf> {
    resolve_named_app_data_root("NotoTasks")
}

fn resolve_named_app_data_root(app_folder: &str) -> PlatformResult<PathBuf> {
    if let Some(dir) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(dir).join(app_folder));
    }
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(dir).join(app_folder));
    }
    if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(home).join(".local/share").join(app_folder));
    }
    Err(PlatformError::Operation {
        operation: "resolve_named_app_data_root",
        detail: "LOCALAPPDATA/XDG_DATA_HOME/HOME environment variables are all unset".to_string(),
    })
}
