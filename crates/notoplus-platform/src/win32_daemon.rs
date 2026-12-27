use crate::error::{PlatformError, PlatformResult};
use crate::win32::{
    STARTUP_RUN_KEY, TASKS_D2D_SINGLE_INSTANCE_MUTEX_NAME, TASKS_SINGLE_INSTANCE_MUTEX_NAME, wide,
    wide_le_bytes,
};
use crate::{REMINDER_DAEMON_STARTUP_VALUE_NAME, SingleInstanceState};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_OBJECT_0,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_SZ, RegCloseKey, RegCreateKeyW, RegDeleteValueW,
    RegOpenKeyExW, RegSetValueExW,
};
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, EVENT_MODIFY_STATE, OpenEventW, OpenMutexW, ResetEvent,
    SYNCHRONIZATION_ACCESS_RIGHTS, SetEvent, WaitForSingleObject,
};
use windows::core::PCWSTR;

const REMINDER_DAEMON_MUTEX_NAME: &str = "Local\\NotoTasksReminderDaemonSingleInstanceMutex";
const REMINDER_DAEMON_STOP_EVENT_NAME: &str = "Local\\NotoTasksReminderDaemonStopEvent";
const SYNCHRONIZE_ACCESS: u32 = 0x0010_0000;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

struct SendHandle(isize);

static DAEMON_MUTEX_GUARD: OnceLock<SendHandle> = OnceLock::new();
static DAEMON_STOP_EVENT: OnceLock<SendHandle> = OnceLock::new();

const fn handle_from_raw(raw: isize) -> HANDLE {
    HANDLE(raw as *mut core::ffi::c_void)
}

fn is_named_mutex_held(name: &str) -> bool {
    let wide_name = wide(name);
    // SAFETY: `wide_name` is a valid NUL-terminated UTF-16 string.
    let res = unsafe {
        OpenMutexW(
            SYNCHRONIZATION_ACCESS_RIGHTS(SYNCHRONIZE_ACCESS),
            false,
            PCWSTR(wide_name.as_ptr()),
        )
    };
    if let Ok(handle) = res {
        // SAFETY: Closing valid kernel mutex handle returned by `OpenMutexW`.
        let _ = unsafe { CloseHandle(handle) };
        true
    } else {
        false
    }
}

pub(crate) fn is_gpui_tasks_app_running() -> bool {
    is_named_mutex_held(TASKS_SINGLE_INSTANCE_MUTEX_NAME)
}

pub(crate) fn is_tasks_app_running() -> bool {
    is_named_mutex_held(TASKS_SINGLE_INSTANCE_MUTEX_NAME)
        || is_named_mutex_held(TASKS_D2D_SINGLE_INSTANCE_MUTEX_NAME)
}

pub(crate) fn is_reminder_daemon_running() -> bool {
    is_named_mutex_held(REMINDER_DAEMON_MUTEX_NAME)
}

pub(crate) fn acquire_reminder_daemon_single_instance() -> SingleInstanceState {
    let mutex_name = wide(REMINDER_DAEMON_MUTEX_NAME);
    // SAFETY: `mutex_name` is a valid NUL-terminated UTF-16 string.
    let handle_res = unsafe { CreateMutexW(None, false, PCWSTR(mutex_name.as_ptr())) };
    // SAFETY: `GetLastError` reads thread-local Win32 error state right after `CreateMutexW`.
    let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;

    if let Ok(handle) = handle_res {
        if already_exists {
            // SAFETY: Closing duplicate handle before exiting secondary daemon instance.
            let _ = unsafe { CloseHandle(handle) };
            return SingleInstanceState::ExistingActivated;
        }
        let _ = DAEMON_MUTEX_GUARD.set(SendHandle(handle.0 as isize));
    }
    SingleInstanceState::Primary
}

fn ensure_stop_event_handle() -> Option<HANDLE> {
    if let Some(existing) = DAEMON_STOP_EVENT.get() {
        return Some(handle_from_raw(existing.0));
    }
    let event_name = wide(REMINDER_DAEMON_STOP_EVENT_NAME);
    // SAFETY: `event_name` is a valid NUL-terminated UTF-16 string.
    let created = unsafe { CreateEventW(None, true, false, PCWSTR(event_name.as_ptr())) }.ok()?;
    let raw = created.0 as isize;
    if DAEMON_STOP_EVENT.set(SendHandle(raw)).is_err() {
        // SAFETY: Another thread initialized `DAEMON_STOP_EVENT` first; closing duplicate handle.
        let _ = unsafe { CloseHandle(created) };
        return DAEMON_STOP_EVENT.get().map(|h| handle_from_raw(h.0));
    }
    Some(created)
}

pub(crate) fn reset_reminder_daemon_stop_signal() {
    if let Some(handle) = ensure_stop_event_handle() {
        // SAFETY: `handle` is a valid manual-reset Win32 event handle owned by this process.
        let _ = unsafe { ResetEvent(handle) };
    }
}

pub(crate) fn wait_reminder_daemon_stop(timeout_ms: u32) -> bool {
    let Some(handle) = ensure_stop_event_handle() else {
        std::thread::sleep(std::time::Duration::from_millis(u64::from(timeout_ms)));
        return false;
    };
    // SAFETY: `handle` is a valid Win32 event handle kept alive for the process lifetime.
    unsafe { WaitForSingleObject(handle, timeout_ms) == WAIT_OBJECT_0 }
}

pub(crate) fn signal_stop_reminder_daemon() {
    let event_name = wide(REMINDER_DAEMON_STOP_EVENT_NAME);
    // SAFETY: `event_name` is a valid NUL-terminated UTF-16 string.
    let opened = unsafe { OpenEventW(EVENT_MODIFY_STATE, false, PCWSTR(event_name.as_ptr())) };
    if let Ok(handle) = opened {
        // SAFETY: `handle` was opened with `EVENT_MODIFY_STATE` to signal graceful daemon shutdown.
        let _ = unsafe { SetEvent(handle) };
        // SAFETY: Closing event handle returned by `OpenEventW`.
        let _ = unsafe { CloseHandle(handle) };
    }
}

fn resolve_reminder_daemon_exe(workspace_hint: Option<&Path>) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("notoplus-reminder-daemon.exe"));
        if let Some(parent) = dir.parent() {
            candidates.push(parent.join("notoplus-reminder-daemon.exe"));
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let base = PathBuf::from(local);
        candidates.push(
            base.join("Programs")
                .join("NotoPlus")
                .join("notoplus-reminder-daemon.exe"),
        );
        candidates.push(base.join("NotoTasks").join("notoplus-reminder-daemon.exe"));
    }
    if let Some(hint) = workspace_hint {
        candidates.push(hint.join("notoplus-reminder-daemon.exe"));
    }
    candidates.into_iter().find(|p| p.is_file())
}

pub(crate) fn launch_reminder_daemon(workspace_hint: Option<&Path>) -> PlatformResult<()> {
    if is_reminder_daemon_running() {
        return Ok(());
    }
    let Some(exe) = resolve_reminder_daemon_exe(workspace_hint) else {
        return Err(PlatformError::Operation {
            operation: "launch_reminder_daemon",
            detail: "notoplus-reminder-daemon.exe executable not found".to_string(),
        });
    };
    std::process::Command::new(&exe)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|source| PlatformError::Io {
            path: exe.display().to_string(),
            source,
        })?;
    Ok(())
}

pub(crate) fn write_reminder_daemon_startup_enabled(enabled: bool) -> PlatformResult<()> {
    let subkey = wide(STARTUP_RUN_KEY);
    let value_name = wide(REMINDER_DAEMON_STARTUP_VALUE_NAME);
    let mut hkey = HKEY::default();

    if enabled {
        let Some(exe_path) = resolve_reminder_daemon_exe(None) else {
            return Err(PlatformError::Operation {
                operation: "write_reminder_daemon_startup_enabled",
                detail: "notoplus-reminder-daemon.exe executable not found".to_string(),
            });
        };
        let command = format!("\"{}\"", exe_path.display());
        let bytes = wide_le_bytes(&command);
        // SAFETY: Opening/creating HKCU Run registry key for current user startup registration.
        let create_res =
            unsafe { RegCreateKeyW(HKEY_CURRENT_USER, PCWSTR(subkey.as_ptr()), &raw mut hkey) };
        if create_res.is_err() {
            return Err(PlatformError::Operation {
                operation: "RegCreateKeyW(Run)",
                detail: format!("{create_res:?}"),
            });
        }
        // SAFETY: `hkey` is open and `bytes` is a valid UTF-16 NUL-terminated buffer.
        let set_res = unsafe {
            RegSetValueExW(
                hkey,
                PCWSTR(value_name.as_ptr()),
                Some(0),
                REG_SZ,
                Some(&bytes),
            )
        };
        // SAFETY: Closing `hkey` opened by `RegCreateKeyW`.
        let _ = unsafe { RegCloseKey(hkey) };
        if set_res.is_err() {
            return Err(PlatformError::Operation {
                operation: "RegSetValueExW(Run)",
                detail: format!("{set_res:?}"),
            });
        }
    } else {
        // SAFETY: Opening HKCU Run registry key with write permission to remove daemon startup value.
        let open_res = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(subkey.as_ptr()),
                Some(0),
                KEY_WRITE,
                &raw mut hkey,
            )
        };
        if open_res.is_err() {
            return Ok(());
        }
        // SAFETY: Removing daemon startup value from HKCU Run key.
        let _ = unsafe { RegDeleteValueW(hkey, PCWSTR(value_name.as_ptr())) };
        // SAFETY: Closing `hkey` opened by `RegOpenKeyExW`.
        let _ = unsafe { RegCloseKey(hkey) };
    }
    Ok(())
}
