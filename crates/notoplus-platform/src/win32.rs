use crate::error::{PlatformError, PlatformResult};
use crate::{SingleInstanceState, WIDGET_WINDOW_TITLE, WindowBounds};
use parking_lot::Mutex;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, OnceLock};
use windows::Win32::Foundation::{
    ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DWM_WINDOW_CORNER_PREFERENCE, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_ROUND, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_DWORD, REG_SZ, RegCloseKey, RegCreateKeyW,
    RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, EnumWindows, FindWindowW, GW_OWNER, GWL_EXSTYLE, GWLP_WNDPROC, GetWindow,
    GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId, HWND_BOTTOM, HWND_NOTOPMOST,
    HWND_TOPMOST, IsWindowVisible, PostMessageW, SC_MINIMIZE, SW_HIDE, SW_RESTORE, SW_SHOW,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetForegroundWindow,
    SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow, WINDOWPOS, WM_SYSCOMMAND, WM_USER,
    WM_WINDOWPOSCHANGING, WNDPROC, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, PCWSTR};

const SINGLE_INSTANCE_MUTEX_NAME: &str = "Local\\NotoPlusWidgetSingleInstanceMutex";
const STARTUP_RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const STARTUP_VALUE_NAME: &str = "NotoPlusWidget";
const PERSONALIZE_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";
const WM_NOTO_WAKE: u32 = WM_USER + 42;

struct SendHandle(
    #[expect(
        dead_code,
        reason = "Keeps OS named single-instance mutex handle alive until exit"
    )]
    isize,
);

type WakeCallback = Arc<dyn Fn(bool) + Send + Sync>;

static MUTEX_GUARD: OnceLock<SendHandle> = OnceLock::new();
static ALWAYS_ON_TOP: AtomicBool = AtomicBool::new(true);
static PREV_WNDPROC: AtomicIsize = AtomicIsize::new(0);
static WAKE_CALLBACK: OnceLock<Mutex<Option<WakeCallback>>> = OnceLock::new();

pub(crate) fn wide(value: &str) -> Vec<u16> {
    std::ffi::OsStr::new(value)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn wide_le_bytes(value: &str) -> Vec<u8> {
    let units = wide(value);
    let mut bytes = Vec::with_capacity(units.len() * 2);
    for u in units {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    bytes
}

const fn hwnd_from_raw(raw: isize) -> HWND {
    HWND(raw as *mut core::ffi::c_void)
}

unsafe extern "system" fn widget_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_NOTO_WAKE {
        let is_quick_add = wparam.0 != 0;
        if let Some(lock) = WAKE_CALLBACK.get()
            && let Some(cb) = lock.lock().clone()
        {
            cb(is_quick_add);
        }
        return LRESULT(0);
    }

    if msg == WM_SYSCOMMAND && (wparam.0 & 0xFFF0) == (SC_MINIMIZE as usize) {
        return LRESULT(0);
    }

    if msg == WM_WINDOWPOSCHANGING && !ALWAYS_ON_TOP.load(Ordering::Relaxed) && lparam.0 != 0 {
        let pos_ptr = lparam.0 as *mut WINDOWPOS;
        // SAFETY: `lparam` points to a valid mutable `WINDOWPOS` struct during `WM_WINDOWPOSCHANGING`.
        let flags = unsafe { (*pos_ptr).flags };
        if (flags & SWP_NOZORDER)
            == windows::Win32::UI::WindowsAndMessaging::SET_WINDOW_POS_FLAGS(0)
        {
            // SAFETY: `pos_ptr` points to valid `WINDOWPOS` within `WM_WINDOWPOSCHANGING`.
            unsafe {
                (*pos_ptr).hwndInsertAfter = HWND_BOTTOM;
            }
        }
    }

    let prev_raw = PREV_WNDPROC.load(Ordering::Relaxed);
    let prev_fn: WNDPROC = if prev_raw != 0 {
        // SAFETY: `prev_raw` was returned verbatim by `SetWindowLongPtrW(GWLP_WNDPROC)` on this HWND.
        unsafe { std::mem::transmute::<isize, WNDPROC>(prev_raw) }
    } else {
        None
    };

    // SAFETY: Calling original subclassed window procedure with original Win32 arguments.
    unsafe { CallWindowProcW(prev_fn, hwnd, msg, wparam, lparam) }
}

pub(crate) fn acquire_single_instance(quick_add: bool) -> SingleInstanceState {
    let mutex_name = wide(SINGLE_INSTANCE_MUTEX_NAME);
    // SAFETY: `mutex_name` is a valid NUL-terminated UTF-16 string.
    let handle_res = unsafe { CreateMutexW(None, false, PCWSTR(mutex_name.as_ptr())) };
    // SAFETY: `GetLastError` reads thread-local Win32 error state right after `CreateMutexW`.
    let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;

    if let Ok(handle) = handle_res {
        if already_exists {
            let title_w = wide(WIDGET_WINDOW_TITLE);
            // SAFETY: `title_w` is a valid NUL-terminated UTF-16 string.
            if let Ok(existing_hwnd) = unsafe { FindWindowW(None, PCWSTR(title_w.as_ptr())) }
                && !existing_hwnd.is_invalid()
            {
                let wp = WPARAM(usize::from(quick_add));
                // SAFETY: `existing_hwnd` is a top-level window returned by `FindWindowW`.
                let _ = unsafe { PostMessageW(Some(existing_hwnd), WM_NOTO_WAKE, wp, LPARAM(0)) };
            }
            return SingleInstanceState::ExistingActivated;
        }
        let _ = MUTEX_GUARD.set(SendHandle(handle.0 as isize));
    }

    SingleInstanceState::Primary
}

unsafe extern "system" fn enum_own_visible_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let mut pid = 0_u32;
    // SAFETY: `hwnd` is supplied by `EnumWindows` and `pid` is stack-allocated.
    let _ = unsafe { GetWindowThreadProcessId(hwnd, Some(&raw mut pid)) };
    if pid != std::process::id() {
        return BOOL(1);
    }
    // SAFETY: Checking visibility of our own process window.
    let visible = unsafe { IsWindowVisible(hwnd) }.as_bool();
    if !visible {
        return BOOL(1);
    }
    // SAFETY: Checking whether this window has an owner (skip auxiliary/tooltip windows).
    let owner = unsafe { GetWindow(hwnd, GW_OWNER) };
    if owner.is_ok_and(|o| !o.is_invalid()) {
        return BOOL(1);
    }
    let mut rect = RECT::default();
    // SAFETY: `rect` is stack-allocated for `GetWindowRect`.
    if unsafe { GetWindowRect(hwnd, &raw mut rect) }.is_err() {
        return BOOL(1);
    }
    if (rect.right - rect.left) < 200 || (rect.bottom - rect.top) < 200 {
        return BOOL(1);
    }
    let out_ptr = lparam.0 as *mut isize;
    if !out_ptr.is_null() {
        // SAFETY: `lparam` points to stack-allocated `found_hwnd` in `find_own_window_by_title`.
        unsafe {
            *out_ptr = hwnd.0 as isize;
        }
        return BOOL(0);
    }
    BOOL(1)
}

pub(crate) fn find_own_window_by_title(title: &str) -> Option<isize> {
    let title_w = wide(title);
    // SAFETY: `title_w` is NUL-terminated UTF-16.
    if let Ok(existing) = unsafe { FindWindowW(None, PCWSTR(title_w.as_ptr())) }
        && !existing.is_invalid()
    {
        let mut pid = 0_u32;
        // SAFETY: `existing` is valid and `pid` is stack-allocated.
        let _ = unsafe { GetWindowThreadProcessId(existing, Some(&raw mut pid)) };
        if pid == std::process::id() {
            return Some(existing.0 as isize);
        }
    }

    let mut found_raw: isize = 0;
    let out_param = LPARAM((&raw mut found_raw) as isize);
    // SAFETY: `enum_own_visible_window` writes into stack-allocated `found_raw` during synchronous `EnumWindows`.
    let _ = unsafe { EnumWindows(Some(enum_own_visible_window), out_param) };
    if found_raw != 0 {
        let hwnd = hwnd_from_raw(found_raw);
        // SAFETY: Setting title on our own frameless window so single-instance and tray `FindWindowW` locate it reliably.
        let _ = unsafe { SetWindowTextW(hwnd, PCWSTR(title_w.as_ptr())) };
        return Some(found_raw);
    }
    None
}

pub(crate) fn configure_widget_window(
    hwnd_raw: isize,
    always_on_top: bool,
    is_dark: bool,
    on_wake: Box<dyn Fn(bool) + Send + Sync>,
) {
    let wake_lock = WAKE_CALLBACK.get_or_init(|| Mutex::new(None));
    *wake_lock.lock() = Some(Arc::from(on_wake));
    ALWAYS_ON_TOP.store(always_on_top, Ordering::Relaxed);

    let hwnd = hwnd_from_raw(hwnd_raw);
    let corner_pref: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND;
    let pref_ptr: *const DWM_WINDOW_CORNER_PREFERENCE = &raw const corner_pref;
    // SAFETY: `hwnd` is our widget window and `corner_pref` lives for the call duration.
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            pref_ptr.cast(),
            u32::try_from(std::mem::size_of::<DWM_WINDOW_CORNER_PREFERENCE>()).unwrap_or(4),
        )
    };

    // SAFETY: `hwnd` is valid; reading current extended window styles.
    let ex_style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    let next_ex = (ex_style | isize::try_from(WS_EX_TOOLWINDOW.0).unwrap_or(0x80))
        & !isize::try_from(WS_EX_APPWINDOW.0).unwrap_or(0x4_0000);
    // SAFETY: Updating extended style bits on our own HWND.
    let _ = unsafe { SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next_ex) };

    if PREV_WNDPROC.load(Ordering::Relaxed) == 0 {
        let new_proc = widget_wnd_proc as *const () as isize;
        // SAFETY: Installing subclass procedure `widget_wnd_proc` on our own UI-thread HWND.
        let prev = unsafe { SetWindowLongPtrW(hwnd, GWLP_WNDPROC, new_proc) };
        if prev != 0 {
            PREV_WNDPROC.store(prev, Ordering::Relaxed);
        }
    }

    apply_dwm_appearance(hwnd_raw, is_dark);
    apply_pin_mode(hwnd_raw, always_on_top);
}

pub(crate) fn apply_dwm_appearance(hwnd_raw: isize, is_dark: bool) {
    let hwnd = hwnd_from_raw(hwnd_raw);
    let dark_flag: i32 = i32::from(is_dark);
    let dark_ptr: *const i32 = &raw const dark_flag;
    // SAFETY: `dark_flag` is stack-allocated for the duration of `DwmSetWindowAttribute`.
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            dark_ptr.cast(),
            u32::try_from(std::mem::size_of::<i32>()).unwrap_or(4),
        )
    };
}

pub(crate) fn apply_pin_mode(hwnd_raw: isize, always_on_top: bool) {
    ALWAYS_ON_TOP.store(always_on_top, Ordering::Relaxed);
    let hwnd = hwnd_from_raw(hwnd_raw);
    if always_on_top {
        // SAFETY: Setting topmost Z-order on our widget HWND without moving/resizing.
        let _ = unsafe {
            SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            )
        };
    } else {
        // SAFETY: Clearing topmost flag before placing on bottom desktop layer.
        let _ = unsafe {
            SetWindowPos(
                hwnd,
                Some(HWND_NOTOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            )
        };
        // SAFETY: Placing window on HWND_BOTTOM so transparent pixels stay visible cleanly.
        let _ = unsafe {
            SetWindowPos(
                hwnd,
                Some(HWND_BOTTOM),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            )
        };
    }
}

pub(crate) fn query_window_bounds(hwnd_raw: isize) -> Option<WindowBounds> {
    let hwnd = hwnd_from_raw(hwnd_raw);
    let mut rect = RECT::default();
    // SAFETY: `rect` is stack-allocated for `GetWindowRect`.
    let ok = unsafe { GetWindowRect(hwnd, &raw mut rect) }.is_ok();
    if !ok {
        return None;
    }
    Some(WindowBounds {
        x: rect.left,
        y: rect.top,
        width: (rect.right - rect.left).max(280),
        height: (rect.bottom - rect.top).max(380),
    })
}

pub(crate) fn clamp_bounds_to_monitor(bounds: WindowBounds) -> WindowBounds {
    let pt = POINT {
        x: bounds.x + bounds.width / 2,
        y: bounds.y + bounds.height / 2,
    };
    // SAFETY: `MonitorFromPoint` takes a value `POINT` and fallback flag.
    let monitor = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: u32::try_from(std::mem::size_of::<MONITORINFO>()).unwrap_or(40),
        ..Default::default()
    };
    // SAFETY: `monitor` came from `MonitorFromPoint` and `info.cbSize` is initialized.
    let ok = unsafe { GetMonitorInfoW(monitor, &raw mut info) }.as_bool();
    if !ok {
        return bounds;
    }

    let work = info.rcWork;
    let max_w = (work.right - work.left).max(320);
    let max_h = (work.bottom - work.top).max(400);
    let width = bounds.width.clamp(300, max_w);
    let height = bounds.height.clamp(420, max_h);
    let x = bounds
        .x
        .clamp(work.left, (work.right - width).max(work.left));
    let y = bounds
        .y
        .clamp(work.top, (work.bottom - height).max(work.top));
    WindowBounds {
        x,
        y,
        width,
        height,
    }
}

pub(crate) fn show_and_focus(hwnd_raw: isize) {
    let hwnd = hwnd_from_raw(hwnd_raw);
    // SAFETY: Restoring/showing our widget HWND.
    let _ = unsafe { ShowWindow(hwnd, SW_RESTORE) };
    // SAFETY: Ensuring window visibility flag is set.
    let _ = unsafe { ShowWindow(hwnd, SW_SHOW) };
    // SAFETY: Bringing our widget window to keyboard focus upon explicit user wake.
    let _ = unsafe { SetForegroundWindow(hwnd) };
}

pub(crate) fn hide(hwnd_raw: isize) {
    let hwnd = hwnd_from_raw(hwnd_raw);
    // SAFETY: Hiding our widget window cleanly when toggled via Tray.
    let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
}

pub(crate) fn is_visible(hwnd_raw: isize) -> bool {
    let hwnd = hwnd_from_raw(hwnd_raw);
    // SAFETY: Querying visibility state of our widget HWND.
    unsafe { IsWindowVisible(hwnd) }.as_bool()
}

pub(crate) fn query_system_dark_mode() -> bool {
    let subkey = wide(PERSONALIZE_KEY);
    let value_name = wide("AppsUseLightTheme");
    let mut hkey = HKEY::default();
    // SAFETY: Reading read-only Windows personalization registry key.
    let open_res = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            Some(0),
            KEY_READ,
            &raw mut hkey,
        )
    };
    if open_res.is_err() {
        return true;
    }

    let mut data: u32 = 0;
    let mut data_size = u32::try_from(std::mem::size_of::<u32>()).unwrap_or(4);
    let mut reg_type = REG_DWORD;
    let data_ptr: *mut u8 = (&raw mut data).cast();
    // SAFETY: `hkey` was opened above and `data` buffer is valid for `data_size` bytes.
    let query_res = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(value_name.as_ptr()),
            None,
            Some(&raw mut reg_type),
            Some(data_ptr),
            Some(&raw mut data_size),
        )
    };
    // SAFETY: Closing registry key opened by `RegOpenKeyExW`.
    let _ = unsafe { RegCloseKey(hkey) };
    if query_res.is_err() {
        return true;
    }
    data == 0
}

pub(crate) fn query_startup_enabled() -> bool {
    let subkey = wide(STARTUP_RUN_KEY);
    let value_name = wide(STARTUP_VALUE_NAME);
    let mut hkey = HKEY::default();
    // SAFETY: Reading HKCU Run startup registry key.
    let open_res = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            Some(0),
            KEY_READ,
            &raw mut hkey,
        )
    };
    if open_res.is_err() {
        return false;
    }
    let mut size: u32 = 0;
    // SAFETY: Querying existence and length of `NotoPlusWidget` startup entry.
    let exists = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(value_name.as_ptr()),
            None,
            None,
            None,
            Some(&raw mut size),
        )
    }
    .is_ok();
    // SAFETY: Closing `hkey` opened by `RegOpenKeyExW`.
    let _ = unsafe { RegCloseKey(hkey) };
    exists && size > 2
}

pub(crate) fn write_startup_enabled(enabled: bool) -> PlatformResult<()> {
    let subkey = wide(STARTUP_RUN_KEY);
    let value_name = wide(STARTUP_VALUE_NAME);
    let mut hkey = HKEY::default();

    if enabled {
        let exe_path = std::env::current_exe().map_err(|source| PlatformError::Io {
            path: "current_exe".to_string(),
            source,
        })?;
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
        // SAFETY: Opening HKCU Run registry key with write permission to remove startup value.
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
        // SAFETY: Removing `NotoPlusWidget` value from HKCU Run key.
        let _ = unsafe { RegDeleteValueW(hkey, PCWSTR(value_name.as_ptr())) };
        // SAFETY: Closing `hkey` opened by `RegOpenKeyExW`.
        let _ = unsafe { RegCloseKey(hkey) };
    }
    Ok(())
}

pub(crate) fn launch_main_app(workspace_hint: Option<&Path>) -> PlatformResult<()> {
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("NotoPlus.exe"));
        candidates.push(dir.join("notoplus-desktop.exe"));
        candidates.push(dir.join("tauri-app.exe"));
        if let Some(parent) = dir.parent() {
            candidates.push(parent.join("NotoPlus.exe"));
            candidates.push(parent.join("notoplus-desktop.exe"));
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let base = std::path::PathBuf::from(local);
        candidates.push(base.join("Programs").join("NotoPlus").join("NotoPlus.exe"));
        candidates.push(base.join("NotoPlus").join("NotoPlus.exe"));
    }
    if let Some(hint) = workspace_hint {
        candidates.push(hint.join("NotoPlus.exe"));
        candidates.push(hint.join("notoplus-desktop.exe"));
    }
    spawn_first_existing(&candidates, "launch_main_app", "NotoPlus.exe")
}

pub(crate) fn launch_widget_exe() -> PlatformResult<()> {
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("notoplus-widget.exe"));
        candidates.push(dir.join("notoplus-widget-x86_64-pc-windows-msvc.exe"));
    }
    spawn_first_existing(&candidates, "launch_widget_exe", "notoplus-widget.exe")
}

fn spawn_first_existing(
    candidates: &[std::path::PathBuf],
    operation: &'static str,
    missing_label: &str,
) -> PlatformResult<()> {
    for candidate in candidates {
        if candidate.is_file() {
            std::process::Command::new(candidate)
                .spawn()
                .map_err(|source| PlatformError::Io {
                    path: candidate.display().to_string(),
                    source,
                })?;
            return Ok(());
        }
    }

    Err(PlatformError::Operation {
        operation,
        detail: format!("{missing_label} executable not found"),
    })
}
