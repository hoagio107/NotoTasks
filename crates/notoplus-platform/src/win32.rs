use crate::error::{PlatformError, PlatformResult};
use crate::{
    SingleInstanceState, TASKS_STARTUP_VALUE_NAME, TASKS_WINDOW_TITLE, WIDGET_STARTUP_VALUE_NAME,
    WIDGET_WINDOW_TITLE, WindowBounds, format_startup_command,
};
use parking_lot::Mutex;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, OnceLock};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DWM_WINDOW_CORNER_PREFERENCE, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_ROUND, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::System::Memory::{
    SETPROCESSWORKINGSETSIZEEX_FLAGS, SetProcessWorkingSetSizeEx,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_DWORD, REG_SZ, RegCloseKey, RegCreateKeyW,
    RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
use windows::Win32::System::Threading::{CreateMutexW, GetCurrentProcess};
use windows::Win32::UI::Accessibility::SetWinEventHook;
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_SYSTEM_FOREGROUND, EnumWindows, FindWindowExW, FindWindowW, GW_HWNDPREV, GW_OWNER,
    GWL_EXSTYLE, GWLP_HWNDPARENT, GetClassNameW, GetWindow, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, HWND_BOTTOM, HWND_NOTOPMOST, HWND_TOP, IsIconic, IsWindow,
    IsWindowVisible, IsZoomed, PostMessageW, SC_MINIMIZE, SW_HIDE, SW_MAXIMIZE, SW_NORMAL,
    SW_RESTORE, SW_SHOW, SW_SHOWNOACTIVATE, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, SetWindowTextW,
    ShowWindow, ShowWindowAsync, WINDOWPOS, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
    WM_DISPLAYCHANGE, WM_SETTINGCHANGE, WM_SYSCOMMAND, WM_USER, WM_WINDOWPOSCHANGING,
    WS_EX_APPWINDOW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
};
use windows::core::{BOOL, PCWSTR};

const SINGLE_INSTANCE_MUTEX_NAME: &str = "Local\\NotoPlusWidgetSingleInstanceMutex";
pub(crate) const TASKS_D2D_SINGLE_INSTANCE_MUTEX_NAME: &str =
    "Local\\NotoTasksDesktopD2D_SingleInstance";
pub(crate) const STARTUP_RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const PERSONALIZE_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";
const WM_NOTO_WAKE: u32 = WM_USER + 42;
const WIDGET_SUBCLASS_ID: usize = 0x4E4F_544F;

struct SendHandle(
    #[expect(
        dead_code,
        reason = "Keeps OS named single-instance mutex handle alive until exit"
    )]
    isize,
);

type WakeCallback = Arc<dyn Fn(bool) + Send + Sync>;

static MUTEX_GUARD: OnceLock<SendHandle> = OnceLock::new();
static TASKS_D2D_MUTEX_GUARD: OnceLock<SendHandle> = OnceLock::new();
static WIDGET_HWND: AtomicIsize = AtomicIsize::new(0);
static USER_HIDDEN: AtomicBool = AtomicBool::new(false);
static ALLOW_RAISE_ONCE: AtomicBool = AtomicBool::new(false);
static FOREGROUND_HOOK: AtomicIsize = AtomicIsize::new(0);
static WAKE_CALLBACK: OnceLock<Mutex<Option<WakeCallback>>> = OnceLock::new();

pub(crate) fn trim_process_working_set() {
    // SAFETY: `GetCurrentProcess` returns a pseudo-handle for the calling process.
    let proc_handle = unsafe { GetCurrentProcess() };
    // SAFETY: Passing `usize::MAX` for both min and max asks Windows to empty unused pages from
    // the current process's working set without imposing a hard limit.
    let _ = unsafe {
        SetProcessWorkingSetSizeEx(
            proc_handle,
            usize::MAX,
            usize::MAX,
            SETPROCESSWORKINGSETSIZEEX_FLAGS(0),
        )
    };
}

pub(crate) fn wide(value: &str) -> Vec<u16> {
    std::ffi::OsStr::new(value)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

pub(crate) fn wide_le_bytes(value: &str) -> Vec<u8> {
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

unsafe extern "system" fn enum_find_defview_parent(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let def_view_cls = wide("SHELLDLL_DefView");
    // SAFETY: `hwnd` comes from `EnumWindows` and `def_view_cls` is NUL-terminated UTF-16.
    let child = unsafe { FindWindowExW(Some(hwnd), None, PCWSTR(def_view_cls.as_ptr()), None) };
    if let Ok(def_hwnd) = child
        && !def_hwnd.is_invalid()
    {
        let out_ptr = lparam.0 as *mut isize;
        if !out_ptr.is_null() {
            // SAFETY: `lparam` points to stack-allocated `found_raw` in `find_desktop_shell_owner`.
            unsafe {
                *out_ptr = hwnd.0 as isize;
            }
            return BOOL(0);
        }
    }
    BOOL(1)
}

fn find_desktop_shell_owner() -> Option<HWND> {
    let progman_cls = wide("Progman");
    let def_view_cls = wide("SHELLDLL_DefView");
    // SAFETY: `progman_cls` is NUL-terminated UTF-16.
    let progman = unsafe { FindWindowW(PCWSTR(progman_cls.as_ptr()), None) }
        .ok()
        .filter(|h| !h.is_invalid());
    if let Some(pm) = progman {
        // SAFETY: `pm` is a valid top-level `Progman` HWND and `def_view_cls` is UTF-16.
        let child = unsafe { FindWindowExW(Some(pm), None, PCWSTR(def_view_cls.as_ptr()), None) };
        if child.is_ok_and(|c| !c.is_invalid()) {
            return Some(pm);
        }
    }

    let mut found_raw: isize = 0;
    let out_param = LPARAM((&raw mut found_raw) as isize);
    // SAFETY: `enum_find_defview_parent` writes into stack-allocated `found_raw` synchronously.
    let _ = unsafe { EnumWindows(Some(enum_find_defview_parent), out_param) };
    if found_raw != 0 {
        return Some(hwnd_from_raw(found_raw));
    }
    progman
}

fn is_desktop_shell_window(hwnd: HWND) -> bool {
    if hwnd.is_invalid() {
        return false;
    }
    let mut buf = [0_u16; 64];
    // SAFETY: `buf` is a valid writable UTF-16 buffer for `GetClassNameW`.
    let len = usize::try_from(unsafe { GetClassNameW(hwnd, &mut buf) }.max(0)).unwrap_or(0);
    let cls = String::from_utf16_lossy(&buf[..len]);
    if cls == "Progman" || cls == "SHELLDLL_DefView" {
        return true;
    }
    if cls == "WorkerW" {
        let def_view_cls = wide("SHELLDLL_DefView");
        // SAFETY: `hwnd` is the foreground `WorkerW` and `def_view_cls` is NUL-terminated UTF-16.
        let has_def =
            unsafe { FindWindowExW(Some(hwnd), None, PCWSTR(def_view_cls.as_ptr()), None) }
                .is_ok_and(|h| !h.is_invalid());
        if has_def {
            return true;
        }
        // SAFETY: Querying visibility of foreground `WorkerW` (Win+D raises visible desktop WorkerW).
        return unsafe { IsWindowVisible(hwnd) }.as_bool();
    }
    false
}

fn attach_desktop_owner(widget_hwnd: HWND) -> Option<HWND> {
    let desktop_owner = find_desktop_shell_owner()?;
    // SAFETY: Querying current owner of our widget HWND.
    let current_owner = unsafe { GetWindow(widget_hwnd, GW_OWNER) }
        .ok()
        .map_or(0, |h| h.0 as isize);
    let desired = desktop_owner.0 as isize;
    if current_owner != desired {
        // SAFETY: Setting `GWLP_HWNDPARENT` on a top-level window sets its owner (not child parent)
        // so Win32 keeps the widget above the Desktop shell during Win+D without breaking DWM/input.
        let _ = unsafe { SetWindowLongPtrW(widget_hwnd, GWLP_HWNDPARENT, desired) };
    }
    Some(desktop_owner)
}

/// Computes the exact `hwndInsertAfter` placing `widget_hwnd` immediately above `desktop_owner`
/// (`Progman`/`WorkerW`) and strictly below all normal application windows (never `HWND_TOPMOST`).
/// Returns `None` if `widget_hwnd` is already directly above `desktop_owner`.
fn compute_above_desktop_insert_after(widget_hwnd: HWND, desktop_owner: HWND) -> Option<HWND> {
    // SAFETY: Querying the immediate Z-order predecessor above `desktop_owner`.
    let Ok(prev) = (unsafe { GetWindow(desktop_owner, GW_HWNDPREV) }) else {
        return Some(HWND_TOP);
    };
    if prev.is_invalid() {
        return Some(HWND_TOP);
    }
    if prev == widget_hwnd {
        return None;
    }
    // SAFETY: Reading extended style flags of `prev` to detect the topmost/normal Z-order boundary.
    let prev_ex = unsafe { GetWindowLongPtrW(prev, GWL_EXSTYLE) };
    let topmost_bit = isize::try_from(WS_EX_TOPMOST.0).unwrap_or(0x8);
    if (prev_ex & topmost_bit) != 0 {
        // `desktop_owner` is currently at the very top of the normal Z-order band (e.g. Win+D).
        Some(HWND_TOP)
    } else {
        // Place widget directly below `prev` (a normal app) and directly above `desktop_owner`.
        Some(prev)
    }
}

fn place_on_desktop_layer(widget_hwnd: HWND, restore_if_hidden_by_shell: bool) {
    let desktop_owner = attach_desktop_owner(widget_hwnd);
    if restore_if_hidden_by_shell && USER_HIDDEN.load(Ordering::Relaxed) {
        return;
    }
    ALLOW_RAISE_ONCE.store(true, Ordering::SeqCst);
    if restore_if_hidden_by_shell {
        // SAFETY: Querying whether Windows minimized our widget during Show Desktop.
        let is_iconic = unsafe { IsIconic(widget_hwnd) }.as_bool();
        // SAFETY: Querying current visibility of our widget HWND.
        let is_vis = unsafe { IsWindowVisible(widget_hwnd) }.as_bool();
        if is_iconic || !is_vis {
            // SAFETY: Restoring widget visibility on the desktop without stealing keyboard focus.
            let _ = unsafe { ShowWindow(widget_hwnd, SW_SHOWNOACTIVATE) };
        }
    }
    // SAFETY: Always clear any topmost bit so the widget never floats over other apps.
    let _ = unsafe {
        SetWindowPos(
            widget_hwnd,
            Some(HWND_NOTOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    };
    let insert_after = desktop_owner.map_or(Some(HWND_BOTTOM), |owner| {
        compute_above_desktop_insert_after(widget_hwnd, owner)
    });
    if let Some(target_after) = insert_after {
        // SAFETY: Placing widget immediately above desktop owner and strictly below normal apps.
        let _ = unsafe {
            SetWindowPos(
                widget_hwnd,
                Some(target_after),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            )
        };
    }
    ALLOW_RAISE_ONCE.store(false, Ordering::SeqCst);
}

unsafe extern "system" fn foreground_event_proc(
    _hook: windows::Win32::UI::Accessibility::HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _event_thread: u32,
    _event_time: u32,
) {
    let widget_raw = WIDGET_HWND.load(Ordering::Relaxed);
    if widget_raw == 0 || USER_HIDDEN.load(Ordering::Relaxed) {
        return;
    }
    let widget_hwnd = hwnd_from_raw(widget_raw);
    if hwnd == widget_hwnd {
        return;
    }
    if is_desktop_shell_window(hwnd) {
        place_on_desktop_layer(widget_hwnd, true);
    } else {
        place_on_desktop_layer(widget_hwnd, false);
    }
}

unsafe extern "system" fn widget_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _uid_subclass: usize,
    _dw_ref_data: usize,
) -> LRESULT {
    if msg == WM_NOTO_WAKE {
        let is_quick_add = wparam.0 != 0;
        // Release the mutex guard BEFORE invoking the callback so synchronous re-entry never deadlocks.
        let cb = WAKE_CALLBACK.get().and_then(|lock| lock.lock().clone());
        if let Some(cb) = cb {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cb(is_quick_add)));
        }
        return LRESULT(0);
    }

    if msg == WM_SYSCOMMAND && (wparam.0 & 0xFFF0) == (SC_MINIMIZE as usize) {
        return LRESULT(0);
    }

    if msg == WM_DISPLAYCHANGE || msg == WM_SETTINGCHANGE {
        let _ = attach_desktop_owner(hwnd);
    }

    if msg == WM_WINDOWPOSCHANGING && lparam.0 != 0 {
        let pos_ptr = lparam.0 as *mut WINDOWPOS;
        // SAFETY: `lparam` points to a valid mutable `WINDOWPOS` struct during `WM_WINDOWPOSCHANGING`.
        let pos = unsafe { *pos_ptr };
        let mut next_flags = pos.flags;
        if pos.x <= -30_000 && pos.y <= -30_000 {
            next_flags |= SWP_NOMOVE | SWP_NOSIZE;
        }
        if !ALLOW_RAISE_ONCE.load(Ordering::SeqCst)
            && (pos.flags & SWP_NOZORDER)
                == windows::Win32::UI::WindowsAndMessaging::SET_WINDOW_POS_FLAGS(0)
        {
            let target = find_desktop_shell_owner()
                .and_then(|owner| compute_above_desktop_insert_after(hwnd, owner));
            if let Some(insert_after) = target {
                // SAFETY: Keep widget right above its desktop owner and strictly below normal apps.
                unsafe {
                    (*pos_ptr).hwndInsertAfter = insert_after;
                }
            } else {
                next_flags |= SWP_NOZORDER;
            }
        }
        if next_flags != pos.flags {
            // SAFETY: Updating `WINDOWPOS.flags` within `WM_WINDOWPOSCHANGING`.
            unsafe {
                (*pos_ptr).flags = next_flags;
            }
        }
    }

    // SAFETY: Forwarding unhandled messages to the next subclass handler in the ComCtl32 chain.
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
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
            // SAFETY: Secondary instance closes its duplicate mutex handle before exiting.
            let _ = unsafe { CloseHandle(handle) };
            return SingleInstanceState::ExistingActivated;
        }
        let _ = MUTEX_GUARD.set(SendHandle(handle.0 as isize));
    }

    SingleInstanceState::Primary
}

const TASKS_D2D_WINDOW_CLASS: &str = "NotoTasksDirect2DWindowClass";

pub(crate) fn acquire_tasks_d2d_single_instance() -> SingleInstanceState {
    acquire_named_window_single_instance(
        TASKS_D2D_SINGLE_INSTANCE_MUTEX_NAME,
        Some(TASKS_D2D_WINDOW_CLASS),
        TASKS_WINDOW_TITLE,
        &TASKS_D2D_MUTEX_GUARD,
    )
}

fn acquire_named_window_single_instance(
    mutex_str: &str,
    window_class: Option<&str>,
    window_title: &str,
    guard_slot: &OnceLock<SendHandle>,
) -> SingleInstanceState {
    let mutex_name = wide(mutex_str);
    // SAFETY: `mutex_name` is a valid NUL-terminated UTF-16 string.
    let handle_res = unsafe { CreateMutexW(None, false, PCWSTR(mutex_name.as_ptr())) };
    // SAFETY: `GetLastError` reads thread-local Win32 error state right after `CreateMutexW`.
    let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;

    if let Ok(handle) = handle_res {
        if already_exists {
            let class_w = window_class.map(wide);
            let title_w = wide(window_title);
            let class_ptr = class_w
                .as_ref()
                .map_or(PCWSTR::null(), |buf| PCWSTR(buf.as_ptr()));
            // SAFETY: `class_ptr` and `title_w` are valid NUL-terminated UTF-16 strings (or NULL).
            if let Ok(existing_hwnd) = unsafe { FindWindowW(class_ptr, PCWSTR(title_w.as_ptr())) }
                && !existing_hwnd.is_invalid()
            {
                show_and_focus(existing_hwnd.0 as isize);
            }
            // SAFETY: Secondary instance closes its duplicate mutex handle before exiting.
            let _ = unsafe { CloseHandle(handle) };
            return SingleInstanceState::ExistingActivated;
        }
        let _ = guard_slot.set(SendHandle(handle.0 as isize));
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
    if title == WIDGET_WINDOW_TITLE {
        let cached = WIDGET_HWND.load(Ordering::Relaxed);
        if cached != 0 {
            let cached_hwnd = hwnd_from_raw(cached);
            // SAFETY: Verifying cached widget HWND is still alive.
            if unsafe { IsWindow(Some(cached_hwnd)) }.as_bool() {
                return Some(cached);
            }
        }
    }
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
    pinned_to_desktop: bool,
    is_dark: bool,
    on_wake: Box<dyn Fn(bool) + Send + Sync>,
) {
    let wake_lock = WAKE_CALLBACK.get_or_init(|| Mutex::new(None));
    *wake_lock.lock() = Some(Arc::from(on_wake));
    WIDGET_HWND.store(hwnd_raw, Ordering::Relaxed);
    USER_HIDDEN.store(false, Ordering::Relaxed);
    let _ = pinned_to_desktop;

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

    // SAFETY: `SetWindowSubclass` safely installs/updates per-HWND subclassing without `GWLP_WNDPROC` races.
    let _ = unsafe { SetWindowSubclass(hwnd, Some(widget_subclass_proc), WIDGET_SUBCLASS_ID, 0) };

    if FOREGROUND_HOOK.load(Ordering::Relaxed) == 0 {
        // SAFETY: Registers an out-of-context WinEvent hook on the UI thread to keep the widget
        // immune to Win+D while staying behind normal application windows.
        let hook = unsafe {
            SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                None,
                Some(foreground_event_proc),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            )
        };
        if !hook.is_invalid() {
            FOREGROUND_HOOK.store(hook.0 as isize, Ordering::Relaxed);
        }
    }

    apply_dwm_appearance(hwnd_raw, is_dark);
    apply_pin_mode(hwnd_raw, pinned_to_desktop);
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

pub(crate) fn apply_pin_mode(hwnd_raw: isize, pinned_to_desktop: bool) {
    let _ = pinned_to_desktop;
    let hwnd = hwnd_from_raw(hwnd_raw);
    // Both pinned (position-locked) and unlocked states remain cleanly anchored on the Desktop
    // layer behind normal apps and immune to Win+D — never floating over other apps with HWND_TOPMOST.
    place_on_desktop_layer(hwnd, false);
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
    let is_widget = hwnd_raw != 0 && hwnd_raw == WIDGET_HWND.load(Ordering::Relaxed);
    let hwnd = hwnd_from_raw(hwnd_raw);
    if is_widget {
        USER_HIDDEN.store(false, Ordering::Relaxed);
        ALLOW_RAISE_ONCE.store(true, Ordering::SeqCst);
    }
    // SAFETY: Restoring/showing our window HWND.
    let _ = unsafe { ShowWindow(hwnd, SW_RESTORE) };
    // SAFETY: Ensuring window visibility flag is set.
    let _ = unsafe { ShowWindow(hwnd, SW_SHOW) };
    // SAFETY: Bringing our window to keyboard focus upon explicit user wake.
    let _ = unsafe { SetForegroundWindow(hwnd) };
    if is_widget {
        ALLOW_RAISE_ONCE.store(false, Ordering::SeqCst);
    }
}

pub(crate) fn hide(hwnd_raw: isize) {
    if hwnd_raw != 0 && hwnd_raw == WIDGET_HWND.load(Ordering::Relaxed) {
        USER_HIDDEN.store(true, Ordering::Relaxed);
    }
    let hwnd = hwnd_from_raw(hwnd_raw);
    // SAFETY: Hiding our widget window cleanly when toggled via Tray or Close.
    let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
}

pub(crate) fn toggle_maximize(hwnd_raw: isize) {
    let hwnd = hwnd_from_raw(hwnd_raw);
    // SAFETY: Querying maximized state of our own window HWND.
    let is_zoomed = unsafe { IsZoomed(hwnd) }.as_bool();
    let cmd = if is_zoomed { SW_NORMAL } else { SW_MAXIMIZE };
    // SAFETY: Toggling maximize/restore state of our own window HWND asynchronously.
    let _ = unsafe { ShowWindowAsync(hwnd, cmd) };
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

pub(crate) fn query_app_startup_command(value_name_str: &str) -> Option<String> {
    let subkey = wide(STARTUP_RUN_KEY);
    let value_name = wide(value_name_str);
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
        return None;
    }
    let mut size: u32 = 0;
    // SAFETY: Querying byte length of the named HKCU Run startup entry.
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
    if !exists || size <= 2 {
        // SAFETY: Closing `hkey` opened by `RegOpenKeyExW`.
        let _ = unsafe { RegCloseKey(hkey) };
        return None;
    }
    let mut buf = vec![0_u8; size as usize];
    let mut read_size = size;
    // SAFETY: Reading UTF-16LE REG_SZ value into `buf` of length `read_size`.
    let read_ok = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(value_name.as_ptr()),
            None,
            None,
            Some(buf.as_mut_ptr()),
            Some(&raw mut read_size),
        )
    }
    .is_ok();
    // SAFETY: Closing `hkey` opened by `RegOpenKeyExW`.
    let _ = unsafe { RegCloseKey(hkey) };
    if !read_ok || read_size <= 2 {
        return None;
    }
    let used = (read_size as usize).min(buf.len());
    let mut units: Vec<u16> = buf[..used]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|chunk| u16::from_le_bytes(*chunk))
        .collect();
    while units.last() == Some(&0) {
        units.pop();
    }
    let text = String::from_utf16_lossy(&units).trim().to_string();
    (!text.is_empty()).then_some(text)
}

pub(crate) fn query_app_startup_enabled(value_name_str: &str) -> bool {
    query_app_startup_command(value_name_str).is_some()
}

pub(crate) fn write_startup_command_enabled(
    value_name_str: &str,
    command: Option<&str>,
    enabled: bool,
) -> PlatformResult<()> {
    let subkey = wide(STARTUP_RUN_KEY);
    let value_name = wide(value_name_str);
    let mut hkey = HKEY::default();

    if enabled {
        let Some(cmd) = command.filter(|c| !c.trim().is_empty()) else {
            return Err(PlatformError::Operation {
                operation: "write_startup_command_enabled",
                detail: format!("missing executable command for {value_name_str}"),
            });
        };
        let bytes = wide_le_bytes(cmd);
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
        // SAFETY: Removing named startup value from HKCU Run key.
        let _ = unsafe { RegDeleteValueW(hkey, PCWSTR(value_name.as_ptr())) };
        // SAFETY: Closing `hkey` opened by `RegOpenKeyExW`.
        let _ = unsafe { RegCloseKey(hkey) };
    }
    Ok(())
}

pub(crate) fn write_app_startup_enabled(value_name_str: &str, enabled: bool) -> PlatformResult<()> {
    if !enabled {
        return write_startup_command_enabled(value_name_str, None, false);
    }
    let exe_path = std::env::current_exe().map_err(|source| PlatformError::Io {
        path: "current_exe".to_string(),
        source,
    })?;
    let command = format_startup_command(&exe_path, &[]);
    write_startup_command_enabled(value_name_str, Some(&command), true)
}

fn resolve_tasks_exe(workspace_hint: Option<&Path>) -> Option<std::path::PathBuf> {
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        let is_tasks_bin = exe.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
            n.eq_ignore_ascii_case("nototasks-d2d.exe") || n.eq_ignore_ascii_case("NotoTasks.exe")
        });
        if is_tasks_bin {
            candidates.push(exe.clone());
        }
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("nototasks-d2d.exe"));
            candidates.push(dir.join("NotoTasks.exe"));
            if let Some(parent) = dir.parent() {
                candidates.push(parent.join("nototasks-d2d.exe"));
                candidates.push(parent.join("NotoTasks.exe"));
            }
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let base = std::path::PathBuf::from(local);
        candidates.push(
            base.join("Programs")
                .join("NotoTasks")
                .join("nototasks-d2d.exe"),
        );
        candidates.push(base.join("NotoTasks").join("nototasks-d2d.exe"));
    }
    if let Some(hint) = workspace_hint {
        candidates.push(hint.join("nototasks-d2d.exe"));
    }
    candidates.into_iter().find(|p| p.is_file())
}

fn resolve_widget_exe() -> Option<std::path::PathBuf> {
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        let is_widget_bin = exe
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.to_ascii_lowercase().starts_with("notoplus-widget"));
        if is_widget_bin {
            candidates.push(exe.clone());
        }
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("notoplus-widget.exe"));
            candidates.push(dir.join("notoplus-widget-x86_64-pc-windows-msvc.exe"));
            if let Some(parent) = dir.parent() {
                candidates.push(parent.join("notoplus-widget.exe"));
            }
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let base = std::path::PathBuf::from(local);
        candidates.push(
            base.join("Programs")
                .join("NotoTasks")
                .join("notoplus-widget.exe"),
        );
        candidates.push(base.join("NotoTasks").join("notoplus-widget.exe"));
    }
    candidates.into_iter().find(|p| p.is_file())
}

pub(crate) fn write_tasks_startup_enabled(enabled: bool, args: &[&str]) -> PlatformResult<()> {
    if !enabled {
        return write_startup_command_enabled(TASKS_STARTUP_VALUE_NAME, None, false);
    }
    let exe_path = resolve_tasks_exe(None).ok_or_else(|| PlatformError::Operation {
        operation: "write_tasks_startup_enabled",
        detail: "nototasks-d2d.exe executable not found".to_string(),
    })?;
    let command = format_startup_command(&exe_path, args);
    write_startup_command_enabled(TASKS_STARTUP_VALUE_NAME, Some(&command), true)
}

pub(crate) fn write_widget_startup_enabled(enabled: bool) -> PlatformResult<()> {
    if !enabled {
        return write_startup_command_enabled(WIDGET_STARTUP_VALUE_NAME, None, false);
    }
    let exe_path = resolve_widget_exe().ok_or_else(|| PlatformError::Operation {
        operation: "write_widget_startup_enabled",
        detail: "notoplus-widget.exe executable not found".to_string(),
    })?;
    let command = format_startup_command(&exe_path, &[]);
    write_startup_command_enabled(WIDGET_STARTUP_VALUE_NAME, Some(&command), true)
}

pub(crate) fn launch_tasks_exe(workspace_hint: Option<&Path>) -> PlatformResult<()> {
    let Some(exe) = resolve_tasks_exe(workspace_hint) else {
        return Err(PlatformError::Operation {
            operation: "launch_tasks_exe",
            detail: "nototasks-d2d.exe executable not found".to_string(),
        });
    };
    spawn_first_existing(&[exe], "launch_tasks_exe", "nototasks-d2d.exe")
}

pub(crate) fn launch_widget_exe(quick_add: bool) -> PlatformResult<()> {
    let Some(exe) = resolve_widget_exe() else {
        return Err(PlatformError::Operation {
            operation: "launch_widget_exe",
            detail: "notoplus-widget.exe executable not found".to_string(),
        });
    };
    let args: &[&str] = if quick_add { &["--quick-add"] } else { &[] };
    spawn_first_existing_with_args(&[exe], args, "launch_widget_exe", "notoplus-widget.exe")
}

fn spawn_first_existing(
    candidates: &[std::path::PathBuf],
    operation: &'static str,
    missing_label: &str,
) -> PlatformResult<()> {
    spawn_first_existing_with_args(candidates, &[], operation, missing_label)
}

fn spawn_first_existing_with_args(
    candidates: &[std::path::PathBuf],
    args: &[&str],
    operation: &'static str,
    missing_label: &str,
) -> PlatformResult<()> {
    for candidate in candidates {
        if candidate.is_file() {
            std::process::Command::new(candidate)
                .args(args)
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
