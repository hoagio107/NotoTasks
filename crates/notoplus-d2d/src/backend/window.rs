//! Borderless Windows 11 HWND message loop with native Aero Snap, DPI, IMM32 Vietnamese IME,
//! clipboard helpers, and zero-idle-CPU event-driven Direct2D rendering.

use crate::backend::backdrop::apply_window_backdrop_ex;
use crate::backend::device::GpuSurface;
use crate::color::{Color, GlassPalette};
use crate::draw::TextMeasurer;
use crate::error::{D2dError, D2dResult};
use crate::geom::{Point, Rect};
use crate::ui::{CursorKind, Event, Key, Modifiers, MouseButton};
use notoplus_domain::models::{GlassMode, PersistedWindowBounds};
use notoplus_platform::to_wide_null;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::Instant;
use windows::Win32::Foundation::{
    ERROR_CLASS_ALREADY_EXISTS, GetLastError, HANDLE, HGLOBAL, HINSTANCE, HWND, LPARAM, LRESULT,
    POINT, RECT, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, InvalidateRect, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect,
    MonitorFromWindow, ScreenToClient,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::Ime::{
    CANDIDATEFORM, CFS_CANDIDATEPOS, CFS_POINT, COMPOSITIONFORM, GCS_COMPSTR, GCS_CURSORPOS,
    GCS_RESULTSTR, ImmGetCompositionStringW, ImmGetContext, ImmReleaseContext,
    ImmSetCandidateWindow, ImmSetCompositionWindow,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT,
    TrackMouseEvent, VK_ADD, VK_BACK, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME,
    VK_LEFT, VK_MENU, VK_OEM_COMMA, VK_OEM_MINUS, VK_OEM_PLUS, VK_RETURN, VK_RIGHT, VK_SHIFT,
    VK_SPACE, VK_SUBTRACT, VK_TAB, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CS_DBLCLKS, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW,
    DestroyWindow, DispatchMessageW, GWLP_USERDATA, GetClientRect, GetMessageW, GetWindowLongPtrW,
    GetWindowPlacement, GetWindowRect, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION, HTCLIENT,
    HTLEFT, HTMAXBUTTON, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, IDC_ARROW, IDC_HAND, IDC_IBEAM,
    IDC_SIZENESW, IDC_SIZENS, IDC_SIZENWSE, IDC_SIZEWE, IsIconic, IsWindowVisible, IsZoomed,
    KillTimer, LoadCursorW, LoadIconW, MSG, PostMessageW, PostQuitMessage, RegisterClassExW,
    SW_HIDE, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, SW_SHOW, SWP_FRAMECHANGED, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetCursor, SetForegroundWindow, SetTimer,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, TranslateMessage, UnregisterClassW, WHEEL_DELTA,
    WINDOWPLACEMENT, WM_ACTIVATE, WM_APP, WM_CAPTURECHANGED, WM_CHAR, WM_CLOSE, WM_DESTROY,
    WM_DPICHANGED, WM_ERASEBKGND, WM_EXITSIZEMOVE, WM_GETMINMAXINFO, WM_IME_COMPOSITION,
    WM_IME_ENDCOMPOSITION, WM_IME_STARTCOMPOSITION, WM_KEYDOWN, WM_KILLFOCUS, WM_LBUTTONDBLCLK,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_MOVE, WM_NCCALCSIZE, WM_NCHITTEST, WM_NCLBUTTONDOWN, WM_NCLBUTTONUP, WM_NCMOUSEMOVE,
    WM_PAINT, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SETCURSOR, WM_SETTINGCHANGE, WM_SIZE, WM_TIMER,
    WM_UNICHAR, WNDCLASSEXW, WS_EX_APPWINDOW, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW,
    WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU, WS_THICKFRAME,
};
use windows_core::PCWSTR;

const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_NCMOUSELEAVE: u32 = 0x02A2;
const UNICODE_NOCHAR_VAL: usize = 0xFFFF;
const WM_APP_WAKE: u32 = WM_APP + 10;
const ANIM_TIMER_ID: usize = 1;
const SECOND_TIMER_ID: usize = 2;
const CARET_TIMER_ID: usize = 3;
const CARET_BLINK_MS: u32 = 530;
const SIZE_MINIMIZED_VAL: usize = 1;
const CF_UNICODETEXT_FMT: u32 = 13;
const RESIZE_BORDER_PX: i32 = 6;
const MIN_WIN_W: i32 = 760;
const MIN_WIN_H: i32 = 520;

#[derive(Debug, Clone)]
pub struct WindowConfig {
    pub title: String,
    pub class_name: String,
    pub width: i32,
    pub height: i32,
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub maximized: bool,
    pub start_minimized: bool,
    pub min_width: Option<i32>,
    pub min_height: Option<i32>,
    pub tool_window: bool,
}

impl WindowConfig {
    fn resolved_min_w(&self) -> i32 {
        self.min_width.unwrap_or(MIN_WIN_W).max(200)
    }

    fn resolved_min_h(&self) -> i32 {
        self.min_height.unwrap_or(MIN_WIN_H).max(200)
    }
}

/// Thread-safe handle allowing background workers & UI buttons to wake or control the window.
#[derive(Debug, Clone)]
pub struct WindowHandle {
    raw_hwnd: std::sync::Arc<AtomicIsize>,
}

impl WindowHandle {
    fn new(hwnd: HWND) -> Self {
        Self {
            raw_hwnd: std::sync::Arc::new(AtomicIsize::new(hwnd.0 as isize)),
        }
    }

    /// Creates a detached no-op window handle (all OS calls safely no-op) for headless testing.
    #[must_use]
    pub fn detached() -> Self {
        Self {
            raw_hwnd: std::sync::Arc::new(AtomicIsize::new(0)),
        }
    }

    fn hwnd(&self) -> Option<HWND> {
        let raw = self.raw_hwnd.load(Ordering::SeqCst);
        (raw != 0).then_some(HWND(raw as *mut core::ffi::c_void))
    }

    /// Returns the raw Win32 `HWND` handle (if mounted), e.g. for desktop-layer widget attachment.
    #[must_use]
    pub fn raw_hwnd(&self) -> Option<isize> {
        let raw = self.raw_hwnd.load(Ordering::SeqCst);
        (raw != 0).then_some(raw)
    }

    pub fn wake(&self) {
        if let Some(hwnd) = self.hwnd() {
            // SAFETY: `PostMessageW` is thread-safe and delivers `WM_APP_WAKE` to our HWND loop.
            let _ = unsafe { PostMessageW(Some(hwnd), WM_APP_WAKE, WPARAM(0), LPARAM(0)) };
        }
    }

    pub fn minimize(&self) {
        if let Some(hwnd) = self.hwnd() {
            // SAFETY: Minimizing live application window.
            let _ = unsafe { ShowWindow(hwnd, SW_MINIMIZE) };
        }
    }

    pub fn toggle_maximize(&self) {
        if let Some(hwnd) = self.hwnd() {
            // SAFETY: Checking current maximized state.
            let zoomed = unsafe { IsZoomed(hwnd) }.as_bool();
            let cmd = if zoomed { SW_RESTORE } else { SW_MAXIMIZE };
            // SAFETY: Restoring or maximizing live application window.
            let _ = unsafe { ShowWindow(hwnd, cmd) };
        }
    }

    pub fn show_and_focus(&self) {
        if let Some(hwnd) = self.hwnd() {
            // SAFETY: Checking minimized state before restoring so maximized windows stay maximized.
            let iconic = unsafe { IsIconic(hwnd) }.as_bool();
            // SAFETY: Checking maximized state on live HWND.
            let zoomed = unsafe { IsZoomed(hwnd) }.as_bool();
            let cmd = if iconic {
                SW_RESTORE
            } else if zoomed {
                SW_MAXIMIZE
            } else {
                SW_SHOW
            };
            // SAFETY: Showing or restoring live application window.
            let _ = unsafe { ShowWindow(hwnd, cmd) };
            // SAFETY: Bringing window to foreground.
            let _ = unsafe { SetForegroundWindow(hwnd) };
        }
    }

    #[must_use]
    pub fn is_visible(&self) -> bool {
        self.hwnd().is_some_and(|hwnd| {
            // SAFETY: Querying visibility flag on live HWND.
            unsafe { IsWindowVisible(hwnd) }.as_bool() && !unsafe { IsIconic(hwnd) }.as_bool()
        })
    }

    /// Returns `true` when the window is actively visible on screen (or when running headless/detached in tests).
    #[must_use]
    pub fn is_visible_or_detached(&self) -> bool {
        self.hwnd().is_none_or(|hwnd| {
            // SAFETY: Querying visibility & iconic state on live HWND.
            unsafe { IsWindowVisible(hwnd) }.as_bool() && !unsafe { IsIconic(hwnd) }.as_bool()
        })
    }

    pub fn hide(&self) {
        if let Some(hwnd) = self.hwnd() {
            // SAFETY: Hiding live application window to tray.
            let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
            notoplus_platform::trim_process_working_set();
        }
    }

    pub fn request_close(&self) {
        if let Some(hwnd) = self.hwnd() {
            // SAFETY: Posting standard `WM_CLOSE` to live application window.
            let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }
    }

    pub fn force_destroy(&self) {
        if let Some(hwnd) = self.hwnd() {
            // SAFETY: Destroying application window during explicit quit.
            let _ = unsafe { DestroyWindow(hwnd) };
        }
    }

    #[must_use]
    pub fn is_maximized(&self) -> bool {
        self.hwnd().is_some_and(|hwnd| {
            // SAFETY: Reading maximized flag on live HWND.
            unsafe { IsZoomed(hwnd) }.as_bool()
        })
    }

    #[must_use]
    pub fn current_bounds(&self) -> Option<PersistedWindowBounds> {
        let hwnd = self.hwnd()?;
        let mut wp = WINDOWPLACEMENT {
            length: u32::try_from(std::mem::size_of::<WINDOWPLACEMENT>()).unwrap_or(44),
            ..Default::default()
        };
        // SAFETY: Reading normal (un-minimized, un-maximized) bounds via `GetWindowPlacement`.
        let rect = if unsafe { GetWindowPlacement(hwnd, &raw mut wp) }.is_ok() {
            wp.rcNormalPosition
        } else {
            let mut r = RECT::default();
            // SAFETY: Fallback querying window screen rect into stack `RECT`.
            unsafe { GetWindowRect(hwnd, &raw mut r) }.ok()?;
            r
        };
        let is_maximized = self.is_maximized();
        #[expect(
            clippy::cast_precision_loss,
            reason = "Screen coordinates in pixels fit well within f32 precision"
        )]
        Some(PersistedWindowBounds {
            x: rect.left as f32,
            y: rect.top as f32,
            width: (rect.right - rect.left).max(200) as f32,
            height: (rect.bottom - rect.top).max(200) as f32,
            is_maximized,
        })
    }
}

/// Clamps restored `(x, y, w, h)` bounds onto the nearest live monitor's work area using custom minimum bounds.
#[must_use]
pub fn clamp_window_rect_to_monitors_with_min(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    min_w: i32,
    min_h: i32,
) -> (i32, i32, i32, i32) {
    let min_w = min_w.max(200);
    let min_h = min_h.max(200);
    let req_w = w.max(min_w);
    let req_h = h.max(min_h);
    let probe = RECT {
        left: x,
        top: y,
        right: x.saturating_add(req_w),
        bottom: y.saturating_add(req_h),
    };
    // SAFETY: Finding nearest monitor handle for the persisted rect.
    let mon = unsafe { MonitorFromRect(&raw const probe, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: u32::try_from(std::mem::size_of::<MONITORINFO>()).unwrap_or(40),
        ..Default::default()
    };
    // SAFETY: Reading monitor work area into stack `MONITORINFO`.
    if !unsafe { GetMonitorInfoW(mon, &raw mut info) }.as_bool() {
        return (x, y, req_w, req_h);
    }
    let work = info.rcWork;
    let work_w = (work.right - work.left).max(min_w);
    let work_h = (work.bottom - work.top).max(min_h);
    let clamped_w = req_w.min(work_w);
    let clamped_h = req_h.min(work_h);
    let max_x = (work.right - clamped_w).max(work.left);
    let max_y = (work.bottom - clamped_h).max(work.top);
    (
        x.clamp(work.left, max_x),
        y.clamp(work.top, max_y),
        clamped_w,
        clamped_h,
    )
}

/// Clamps restored `(x, y, w, h)` bounds onto the nearest live monitor's work area so disconnecting
/// an external display or migrating oversized legacy frame bounds never clips the window off-screen.
#[must_use]
pub fn clamp_window_rect_to_monitors(x: i32, y: i32, w: i32, h: i32) -> (i32, i32, i32, i32) {
    clamp_window_rect_to_monitors_with_min(x, y, w, h, MIN_WIN_W, MIN_WIN_H)
}

/// Clamps restored `(x, y)` coordinates onto the nearest live monitor's work area so disconnecting
/// an external display never spawns the window off-screen.
#[must_use]
pub fn clamp_window_bounds_to_monitors(x: i32, y: i32, w: i32, h: i32) -> (i32, i32) {
    let (cx, cy, _, _) = clamp_window_rect_to_monitors(x, y, w, h);
    (cx, cy)
}

/// Application delegate driving the Direct2D window lifecycle, layout, and rendering.
pub trait AppDelegate {
    fn on_init(&mut self, handle: WindowHandle);
    fn on_event(&mut self, event: Event, handle: &WindowHandle) -> bool;
    fn on_wake(&mut self, handle: &WindowHandle) -> bool;
    fn on_tick(&mut self, dt_secs: f32, handle: &WindowHandle) -> bool;
    /// Low-frequency 530ms caret blink hook; only armed when a text box is focused in an active visible window.
    fn on_caret_tick(&mut self, _handle: &WindowHandle) -> bool {
        false
    }
    fn on_second_tick(&mut self, handle: &WindowHandle) -> bool;
    fn on_system_setting_changed(&mut self, handle: &WindowHandle);
    /// Return `true` to allow window destruction, `false` to hide to tray instead.
    fn on_close_requested(&mut self, handle: &WindowHandle) -> bool;
    fn backdrop_config(&self) -> (bool, GlassMode, f32);
    fn ui_zoom(&self) -> f32;
    fn render(
        &mut self,
        viewport: Rect,
        measurer: &dyn TextMeasurer,
    ) -> (crate::draw::DrawList, GlassPalette, Option<Rect>, bool);
    fn is_caption(&self, pos: Point) -> bool;
    fn is_maximize_button(&self, _pos: Point) -> bool {
        false
    }
    fn allows_resize(&self) -> bool {
        true
    }
    fn on_bounds_changed(&mut self, _bounds: PersistedWindowBounds) {}
    fn prefers_wallpaper_backdrop(&self) -> bool {
        self.backdrop_config().1 == GlassMode::Wallpaper
    }
    fn cursor_at(&self, pos: Point) -> CursorKind;
}

/// Reads plain UTF-8 text from the Windows clipboard (`CF_UNICODETEXT`).
#[must_use]
pub fn read_clipboard_text() -> Option<String> {
    // SAFETY: Opening process clipboard with no owner HWND.
    if unsafe { OpenClipboard(None) }.is_err() {
        return None;
    }
    let result = (|| {
        // SAFETY: Requesting `CF_UNICODETEXT` handle while clipboard is open.
        let handle = unsafe { GetClipboardData(CF_UNICODETEXT_FMT) }.ok()?;
        let hglobal = HGLOBAL(handle.0);
        // SAFETY: Locking clipboard global memory block.
        let ptr = unsafe { GlobalLock(hglobal) }.cast::<u16>();
        if ptr.is_null() {
            return None;
        }
        let mut len = 0_usize;
        while len < 1_048_576 {
            // SAFETY: Advancing pointer within NUL-terminated clipboard UTF-16 buffer.
            let cell = unsafe { ptr.add(len) };
            // SAFETY: Reading single UTF-16 code unit from locked clipboard memory.
            let unit = unsafe { *cell };
            if unit == 0 {
                break;
            }
            len += 1;
        }
        // SAFETY: Reading `len` initialized UTF-16 units before unlocking.
        let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
        let text = String::from_utf16_lossy(slice);
        // SAFETY: Unlocking global memory handle locked above.
        let _ = unsafe { GlobalUnlock(hglobal) };
        Some(text)
    })();
    // SAFETY: Closing clipboard opened above.
    let _ = unsafe { CloseClipboard() };
    result
}

/// Writes plain UTF-8 text to the Windows clipboard (`CF_UNICODETEXT`).
pub fn write_clipboard_text(text: &str) {
    // SAFETY: Opening process clipboard for write.
    if unsafe { OpenClipboard(None) }.is_err() {
        return;
    }
    // SAFETY: Clearing prior clipboard data while clipboard is open.
    let _ = unsafe { EmptyClipboard() };
    let wide = to_wide_null(text);
    let byte_len = wide.len() * std::mem::size_of::<u16>();
    // SAFETY: Allocating movable global memory for clipboard UTF-16 text.
    if let Ok(hglobal) = unsafe { GlobalAlloc(GMEM_MOVEABLE, byte_len) } {
        // SAFETY: Locking newly allocated global memory.
        let ptr = unsafe { GlobalLock(hglobal) }.cast::<u16>();
        if !ptr.is_null() {
            // SAFETY: Copying `wide.len()` u16 units into allocated buffer of exact byte length.
            unsafe { std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len()) };
            // SAFETY: Unlocking global memory before handing ownership to Windows clipboard.
            let _ = unsafe { GlobalUnlock(hglobal) };
            // SAFETY: Transferring global memory ownership to clipboard as `CF_UNICODETEXT`.
            let _ = unsafe { SetClipboardData(CF_UNICODETEXT_FMT, Some(HANDLE(hglobal.0))) };
        }
    }
    // SAFETY: Closing clipboard opened above.
    let _ = unsafe { CloseClipboard() };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MouseTracking {
    None,
    Client,
    NonClient,
}

#[derive(Debug, Clone, Copy, Default)]
struct TimerFlags {
    anim: bool,
    caret: bool,
}

#[derive(Debug, Clone, Copy)]
struct ToolResizeDrag {
    hit: u32,
    start_cursor: POINT,
    start_rect: RECT,
}

struct WindowHost<D: AppDelegate> {
    hwnd: HWND,
    handle: WindowHandle,
    delegate: D,
    gpu: GpuSurface,
    dpi_scale: f32,
    last_backdrop: (bool, GlassMode),
    last_caret: Option<Rect>,
    timers: TimerFlags,
    window_active: bool,
    last_tick: Instant,
    mouse_tracking: MouseTracking,
    high_surrogate: Option<u16>,
    dirty: bool,
    min_w: i32,
    min_h: i32,
    tool_window: bool,
    resize_drag: Option<ToolResizeDrag>,
}

impl<D: AppDelegate> WindowHost<D> {
    fn total_scale(&self) -> f32 {
        (self.dpi_scale * self.delegate.ui_zoom()).clamp(0.5, 4.0)
    }

    fn client_size_px(&self) -> (u32, u32) {
        let mut r = RECT::default();
        // SAFETY: Querying client rect of live HWND.
        let _ = unsafe { GetClientRect(self.hwnd, &raw mut r) };
        let w = u32::try_from((r.right - r.left).max(1)).unwrap_or(1);
        let h = u32::try_from((r.bottom - r.top).max(1)).unwrap_or(1);
        (w, h)
    }

    fn logical_viewport(&self) -> Rect {
        let (pw, ph) = self.client_size_px();
        let sc = self.total_scale();
        #[expect(
            clippy::cast_precision_loss,
            reason = "Client pixel dimensions fit cleanly in f32"
        )]
        Rect::new(0.0, 0.0, (pw as f32) / sc, (ph as f32) / sc)
    }

    fn to_logical(&self, x_px: i32, y_px: i32) -> Point {
        let sc = self.total_scale();
        #[expect(
            clippy::cast_precision_loss,
            reason = "Pointer pixel coordinates fit cleanly in f32"
        )]
        Point::new((x_px as f32) / sc, (y_px as f32) / sc)
    }

    fn sync_backdrop(&mut self) {
        let (is_dark, glass_mode, _) = self.delegate.backdrop_config();
        let key = (is_dark, glass_mode);
        if key != self.last_backdrop {
            self.last_backdrop = key;
            apply_window_backdrop_ex(
                self.hwnd,
                is_dark,
                glass_mode,
                notoplus_platform::system_transparency_enabled(),
                self.tool_window,
            );
        }
    }

    fn set_anim_timer(&mut self, active: bool) {
        if active == self.timers.anim {
            return;
        }
        self.timers.anim = active;
        if active {
            self.last_tick = Instant::now();
            // SAFETY: Starting 60Hz animation timer on live HWND only while motion is active.
            let _ = unsafe { SetTimer(Some(self.hwnd), ANIM_TIMER_ID, 16, None) };
        } else {
            // SAFETY: Stopping animation timer so idle CPU remains 0%.
            let _ = unsafe { KillTimer(Some(self.hwnd), ANIM_TIMER_ID) };
        }
    }

    fn set_caret_timer(&mut self, active: bool) {
        if active == self.timers.caret {
            return;
        }
        self.timers.caret = active;
        if active {
            // SAFETY: Starting 530ms caret blink timer (1.88Hz vs 60Hz) only when input is focused.
            let _ = unsafe { SetTimer(Some(self.hwnd), CARET_TIMER_ID, CARET_BLINK_MS, None) };
        } else {
            // SAFETY: Stopping caret blink timer when unfocused, minimized, or hidden.
            let _ = unsafe { KillTimer(Some(self.hwnd), CARET_TIMER_ID) };
        }
    }

    fn is_window_visible_on_screen(&self) -> bool {
        // SAFETY: Querying live window visibility and iconic (minimized) state.
        unsafe { IsWindowVisible(self.hwnd) }.as_bool() && !unsafe { IsIconic(self.hwnd) }.as_bool()
    }

    fn request_paint(&mut self) {
        if !self.dirty {
            self.dirty = true;
            // SAFETY: Coalescing high-frequency pointer repaints through standard `WM_PAINT`.
            let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
        }
    }

    fn wallpaper_screen_region(&self) -> Option<(Rect, Rect)> {
        if !self.delegate.prefers_wallpaper_backdrop() {
            return None;
        }
        let mut wr = RECT::default();
        // SAFETY: Reading live window screen bounds into stack `RECT`.
        unsafe { GetWindowRect(self.hwnd, &raw mut wr) }.ok()?;
        // SAFETY: Resolving monitor containing live HWND.
        let mon = unsafe { MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST) };
        let mut info = MONITORINFO {
            cbSize: u32::try_from(std::mem::size_of::<MONITORINFO>()).unwrap_or(40),
            ..Default::default()
        };
        // SAFETY: Reading monitor full screen bounds into stack `MONITORINFO`.
        if !unsafe { GetMonitorInfoW(mon, &raw mut info) }.as_bool() {
            return None;
        }
        let mr = info.rcMonitor;
        #[expect(
            clippy::cast_precision_loss,
            reason = "Screen coordinates in pixels fit cleanly in f32"
        )]
        Some((
            Rect::new(
                mr.left as f32,
                mr.top as f32,
                (mr.right - mr.left).max(1) as f32,
                (mr.bottom - mr.top).max(1) as f32,
            ),
            Rect::new(
                wr.left as f32,
                wr.top as f32,
                (wr.right - wr.left).max(1) as f32,
                (wr.bottom - wr.top).max(1) as f32,
            ),
        ))
    }

    fn paint_if_visible(&mut self) {
        if !self.is_window_visible_on_screen() {
            self.dirty = true;
            self.set_anim_timer(false);
            self.set_caret_timer(false);
            return;
        }
        self.paint_now();
    }

    fn paint_now(&mut self) {
        self.dirty = false;
        // SAFETY: Skipping 0x0 iconic (minimized) frames while still allowing explicit `WM_PAINT`
        // (including hidden test HWNDs driven directly via `SendMessageW(WM_PAINT)`).
        if unsafe { IsIconic(self.hwnd) }.as_bool() {
            self.set_anim_timer(false);
            self.set_caret_timer(false);
            return;
        }
        self.sync_backdrop();
        let (pw, ph) = self.client_size_px();
        let sc = self.total_scale();
        if self.gpu.resize(pw, ph, sc).is_err()
            && let Ok(rebuilt) = GpuSurface::create(self.hwnd, pw, ph, sc)
        {
            self.gpu = rebuilt;
        }
        let vp = self.logical_viewport();
        let (draw_list, _palette, caret, keep_anim) =
            self.delegate.render(vp, &self.gpu.dwrite_cache);
        self.last_caret = caret;
        let visible_on_screen = self.is_window_visible_on_screen();
        self.set_anim_timer(keep_anim && visible_on_screen);
        self.set_caret_timer(caret.is_some() && self.window_active && visible_on_screen);
        let clear = Color::TRANSPARENT;
        let wp_region = self.wallpaper_screen_region();
        match self.gpu.render_frame(&draw_list, clear, wp_region) {
            Ok(true) => {
                if let Ok(rebuilt) = GpuSurface::create(self.hwnd, pw, ph, sc) {
                    self.gpu = rebuilt;
                    let _ = self.gpu.render_frame(&draw_list, clear, wp_region);
                }
            }
            Ok(false) => {}
            Err(err) => log::warn!("Direct2D render_frame error: {err}"),
        }
    }

    fn position_ime_candidate(&self) {
        let Some(caret) = self.last_caret else {
            return;
        };
        // SAFETY: Acquiring IMM32 context for live HWND.
        let himc = unsafe { ImmGetContext(self.hwnd) };
        if himc.is_invalid() {
            return;
        }
        let sc = self.total_scale();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "Window client coordinates fit cleanly in i32"
        )]
        let pt = POINT {
            x: (caret.x * sc).round() as i32,
            y: ((caret.bottom() + 2.0) * sc).round() as i32,
        };
        let form = COMPOSITIONFORM {
            dwStyle: CFS_POINT,
            ptCurrentPos: pt,
            rcArea: RECT::default(),
        };
        // SAFETY: Positioning IME composition window near active text caret.
        let _ = unsafe { ImmSetCompositionWindow(himc, &raw const form) };
        let cand = CANDIDATEFORM {
            dwIndex: 0,
            dwStyle: CFS_CANDIDATEPOS,
            ptCurrentPos: pt,
            rcArea: RECT::default(),
        };
        // SAFETY: Positioning IME candidate list popup near active text caret.
        let _ = unsafe { ImmSetCandidateWindow(himc, &raw const cand) };
        // SAFETY: Releasing IMM32 context acquired above.
        let _ = unsafe { ImmReleaseContext(self.hwnd, himc) };
    }
}

fn read_modifiers() -> Modifiers {
    let down = |vk: u16| {
        // SAFETY: Querying thread keyboard modifier state via `GetKeyState`.
        (unsafe { GetKeyState(i32::from(vk)) } & (1_i16 << 15)) != 0
    };
    Modifiers {
        ctrl: down(VK_CONTROL.0),
        shift: down(VK_SHIFT.0),
        alt: down(VK_MENU.0),
        meta: false,
    }
}

pub(crate) fn map_virtual_key(vk: u16) -> Option<Key> {
    if vk == VK_RETURN.0 {
        return Some(Key::Enter);
    }
    if vk == VK_ESCAPE.0 {
        return Some(Key::Escape);
    }
    if vk == VK_TAB.0 {
        return Some(Key::Tab);
    }
    if vk == VK_BACK.0 {
        return Some(Key::Backspace);
    }
    if vk == VK_DELETE.0 {
        return Some(Key::Delete);
    }
    if vk == VK_LEFT.0 {
        return Some(Key::Left);
    }
    if vk == VK_RIGHT.0 {
        return Some(Key::Right);
    }
    if vk == VK_UP.0 {
        return Some(Key::Up);
    }
    if vk == VK_DOWN.0 {
        return Some(Key::Down);
    }
    if vk == VK_HOME.0 {
        return Some(Key::Home);
    }
    if vk == VK_END.0 {
        return Some(Key::End);
    }
    if vk == VK_SPACE.0 {
        return Some(Key::Space);
    }
    if vk == VK_OEM_COMMA.0 {
        return Some(Key::Char(','));
    }
    if vk == VK_OEM_PLUS.0 {
        return Some(Key::Char('='));
    }
    if vk == VK_ADD.0 {
        return Some(Key::Char('+'));
    }
    if vk == VK_OEM_MINUS.0 || vk == VK_SUBTRACT.0 {
        return Some(Key::Char('-'));
    }
    if (0x41..=0x5A).contains(&vk) || (0x30..=0x39).contains(&vk) {
        return char::from_u32(u32::from(vk)).map(|c| Key::Char(c.to_ascii_lowercase()));
    }
    None
}

fn read_ime_string(
    hwnd: HWND,
    flag: windows::Win32::UI::Input::Ime::IME_COMPOSITION_STRING,
) -> Option<String> {
    // SAFETY: Acquiring IMM32 context for live HWND.
    let himc = unsafe { ImmGetContext(hwnd) };
    if himc.is_invalid() {
        return None;
    }
    // SAFETY: Querying required byte length for IME composition string.
    let bytes = unsafe { ImmGetCompositionStringW(himc, flag, None, 0) };
    let out = if bytes > 0 {
        let len_u16 = usize::try_from(bytes).unwrap_or(0) / 2;
        let mut buf = vec![0_u16; len_u16];
        let buf_bytes = u32::try_from(buf.len() * 2).unwrap_or(0);
        // SAFETY: Reading UTF-16 composition string into correctly sized local buffer.
        let read = unsafe {
            ImmGetCompositionStringW(himc, flag, Some(buf.as_mut_ptr().cast()), buf_bytes)
        };
        if read > 0 {
            let got = usize::try_from(read).unwrap_or(0) / 2;
            Some(String::from_utf16_lossy(&buf[..got.min(buf.len())]))
        } else {
            None
        }
    } else {
        None
    };
    // SAFETY: Releasing IMM32 context acquired above.
    let _ = unsafe { ImmReleaseContext(hwnd, himc) };
    out
}

fn read_ime_cursor_utf16(hwnd: HWND) -> usize {
    // SAFETY: Acquiring IMM32 context for live HWND.
    let himc = unsafe { ImmGetContext(hwnd) };
    if himc.is_invalid() {
        return 0;
    }
    // SAFETY: Querying IME cursor offset in UTF-16 code units.
    let pos = unsafe { ImmGetCompositionStringW(himc, GCS_CURSORPOS, None, 0) };
    // SAFETY: Releasing IMM32 context acquired above.
    let _ = unsafe { ImmReleaseContext(hwnd, himc) };
    usize::try_from(pos.max(0)).unwrap_or(0)
}

pub(crate) fn utf16_offset_to_utf8_byte(text: &str, utf16_units: usize) -> usize {
    let mut seen = 0_usize;
    for (byte_idx, ch) in text.char_indices() {
        if seen >= utf16_units {
            return byte_idx;
        }
        seen += ch.len_utf16();
    }
    text.len()
}

fn loword_i16(lp: LPARAM) -> i32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Win32 LPARAM packs signed 16-bit X coordinate in low word"
    )]
    {
        i32::from((lp.0 & 0xFFFF) as i16)
    }
}

fn hiword_i16(lp: LPARAM) -> i32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Win32 LPARAM packs signed 16-bit Y coordinate in high word"
    )]
    {
        i32::from(((lp.0 >> 16) & 0xFFFF) as i16)
    }
}

fn hiword_wparam_i16(wp: WPARAM) -> i32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "Win32 WPARAM packs signed wheel delta in high 16-bit word"
    )]
    {
        i32::from(((wp.0 >> 16) & 0xFFFF) as i16)
    }
}

fn ht_lresult(code: u32) -> LRESULT {
    LRESULT(isize::try_from(code).unwrap_or(0))
}

fn hit_test_borderless<D: AppDelegate>(host: &WindowHost<D>, lp: LPARAM) -> LRESULT {
    let mut pt = POINT {
        x: loword_i16(lp),
        y: hiword_i16(lp),
    };
    let mut win = RECT::default();
    // SAFETY: Reading window screen rect into stack `RECT`.
    let _ = unsafe { GetWindowRect(host.hwnd, &raw mut win) };
    // SAFETY: Reading maximized flag on live HWND.
    let zoomed = unsafe { IsZoomed(host.hwnd) }.as_bool();
    let resizable = host.delegate.allows_resize();
    if !zoomed && resizable {
        let left = pt.x < win.left + RESIZE_BORDER_PX;
        let right = pt.x >= win.right - RESIZE_BORDER_PX;
        let top = pt.y < win.top + RESIZE_BORDER_PX;
        let bottom = pt.y >= win.bottom - RESIZE_BORDER_PX;
        let edge = match (left, right, top, bottom) {
            (true, _, true, _) => Some(HTTOPLEFT),
            (_, true, true, _) => Some(HTTOPRIGHT),
            (true, _, _, true) => Some(HTBOTTOMLEFT),
            (_, true, _, true) => Some(HTBOTTOMRIGHT),
            (true, _, _, _) => Some(HTLEFT),
            (_, true, _, _) => Some(HTRIGHT),
            (_, _, true, _) => Some(HTTOP),
            (_, _, _, true) => Some(HTBOTTOM),
            _ => None,
        };
        if let Some(code) = edge {
            return ht_lresult(code);
        }
    }
    // SAFETY: Converting screen pointer coordinates to client coordinates.
    let _ = unsafe { ScreenToClient(host.hwnd, &raw mut pt) };
    let logical = host.to_logical(pt.x, pt.y);
    if host.delegate.is_maximize_button(logical) {
        ht_lresult(HTMAXBUTTON)
    } else if resizable && host.delegate.is_caption(logical) {
        ht_lresult(HTCAPTION)
    } else {
        ht_lresult(HTCLIENT)
    }
}

fn screen_lparam_to_logical<D: AppDelegate>(host: &WindowHost<D>, lp: LPARAM) -> Point {
    let mut pt = POINT {
        x: loword_i16(lp),
        y: hiword_i16(lp),
    };
    // SAFETY: Converting screen pointer coordinates to client coordinates.
    let _ = unsafe { ScreenToClient(host.hwnd, &raw mut pt) };
    host.to_logical(pt.x, pt.y)
}

/// Bridges non-client `HTMAXBUTTON` pointer messages into regular client `Event`s so Windows 11
/// Snap Layouts appear natively on hover while our custom glowing lamp handles visuals and clicks
/// without letting `DefWindowProcW` paint legacy 3D caption chrome.
fn handle_nc_max_button_msg<D: AppDelegate>(
    host: &mut WindowHost<D>,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> bool {
    let ht_max = usize::try_from(HTMAXBUTTON).unwrap_or(9);
    match msg {
        WM_NCMOUSEMOVE if wp.0 == ht_max => {
            if host.mouse_tracking != MouseTracking::NonClient {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: u32::try_from(std::mem::size_of::<TRACKMOUSEEVENT>()).unwrap_or(24),
                    dwFlags: TME_LEAVE | TME_NONCLIENT,
                    hwndTrack: host.hwnd,
                    dwHoverTime: 0,
                };
                // SAFETY: Registering `WM_NCMOUSELEAVE` tracking for live HWND.
                let _ = unsafe { TrackMouseEvent(&raw mut tme) };
                host.mouse_tracking = MouseTracking::NonClient;
            }
            let pos = screen_lparam_to_logical(host, lp);
            let handle = host.handle.clone();
            if host.delegate.on_event(Event::PointerMove(pos), &handle) {
                host.request_paint();
            }
            true
        }
        WM_NCMOUSEMOVE => {
            if host.mouse_tracking == MouseTracking::NonClient {
                host.mouse_tracking = MouseTracking::None;
                let handle = host.handle.clone();
                if host.delegate.on_event(Event::PointerLeave, &handle) {
                    host.paint_now();
                }
            }
            false
        }
        WM_NCMOUSELEAVE => {
            if host.mouse_tracking == MouseTracking::NonClient {
                host.mouse_tracking = MouseTracking::None;
                let handle = host.handle.clone();
                if host.delegate.on_event(Event::PointerLeave, &handle) {
                    host.paint_now();
                }
            }
            true
        }
        WM_NCLBUTTONDOWN if wp.0 == ht_max => {
            // SAFETY: Capturing pointer so click release stays paired without DWM painting legacy chrome.
            let _ = unsafe { SetCapture(host.hwnd) };
            let pos = screen_lparam_to_logical(host, lp);
            let ev = Event::PointerDown {
                pos,
                button: MouseButton::Left,
                modifiers: read_modifiers(),
            };
            let handle = host.handle.clone();
            if host.delegate.on_event(ev, &handle) {
                host.paint_now();
            }
            true
        }
        WM_NCLBUTTONUP if wp.0 == ht_max => {
            // SAFETY: Releasing pointer capture acquired on `WM_NCLBUTTONDOWN`.
            let _ = unsafe { ReleaseCapture() };
            let pos = screen_lparam_to_logical(host, lp);
            let ev = Event::PointerUp {
                pos,
                button: MouseButton::Left,
                modifiers: read_modifiers(),
            };
            let handle = host.handle.clone();
            if host.delegate.on_event(ev, &handle) {
                host.paint_now();
            }
            true
        }
        _ => false,
    }
}

fn apply_cursor(cursor: CursorKind) {
    let id = match cursor {
        CursorKind::Arrow => IDC_ARROW,
        CursorKind::Hand => IDC_HAND,
        CursorKind::IBeam => IDC_IBEAM,
        CursorKind::ResizeEw => IDC_SIZEWE,
        CursorKind::ResizeNs => IDC_SIZENS,
    };
    // SAFETY: Loading standard system cursor resource.
    if let Ok(hcur) = unsafe { LoadCursorW(None, id) } {
        // SAFETY: Applying system cursor on `WM_SETCURSOR`.
        let _ = unsafe { SetCursor(Some(hcur)) };
    }
}

fn handle_pointer_msg<D: AppDelegate>(
    host: &mut WindowHost<D>,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> bool {
    match msg {
        WM_MOUSEMOVE => {
            if host.mouse_tracking != MouseTracking::Client {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: u32::try_from(std::mem::size_of::<TRACKMOUSEEVENT>()).unwrap_or(24),
                    dwFlags: TME_LEAVE,
                    hwndTrack: host.hwnd,
                    dwHoverTime: 0,
                };
                // SAFETY: Registering `WM_MOUSELEAVE` tracking for live HWND.
                let _ = unsafe { TrackMouseEvent(&raw mut tme) };
                host.mouse_tracking = MouseTracking::Client;
            }
            let pos = host.to_logical(loword_i16(lp), hiword_i16(lp));
            let handle = host.handle.clone();
            if host.delegate.on_event(Event::PointerMove(pos), &handle) {
                host.request_paint();
            }
            true
        }
        WM_LBUTTONDBLCLK => {
            let pos = host.to_logical(loword_i16(lp), hiword_i16(lp));
            let ev = Event::DoubleClick {
                pos,
                button: MouseButton::Left,
                modifiers: read_modifiers(),
            };
            let handle = host.handle.clone();
            if host.delegate.on_event(ev, &handle) {
                host.paint_now();
            }
            true
        }
        WM_MOUSELEAVE => {
            if host.mouse_tracking == MouseTracking::Client {
                host.mouse_tracking = MouseTracking::None;
                let handle = host.handle.clone();
                if host.delegate.on_event(Event::PointerLeave, &handle) {
                    host.paint_now();
                }
            }
            true
        }
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN => {
            let button = match msg {
                WM_RBUTTONDOWN => MouseButton::Right,
                WM_MBUTTONDOWN => MouseButton::Middle,
                _ => MouseButton::Left,
            };
            // SAFETY: Capturing mouse on button press so drag/release stays paired.
            let _ = unsafe { SetCapture(host.hwnd) };
            let pos = host.to_logical(loword_i16(lp), hiword_i16(lp));
            let ev = Event::PointerDown {
                pos,
                button,
                modifiers: read_modifiers(),
            };
            let handle = host.handle.clone();
            if host.delegate.on_event(ev, &handle) {
                host.paint_now();
            }
            true
        }
        WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP => {
            let button = match msg {
                WM_RBUTTONUP => MouseButton::Right,
                WM_MBUTTONUP => MouseButton::Middle,
                _ => MouseButton::Left,
            };
            // SAFETY: Releasing mouse capture on button release.
            let _ = unsafe { ReleaseCapture() };
            let pos = host.to_logical(loword_i16(lp), hiword_i16(lp));
            let ev = Event::PointerUp {
                pos,
                button,
                modifiers: read_modifiers(),
            };
            let handle = host.handle.clone();
            if host.delegate.on_event(ev, &handle) {
                host.paint_now();
            }
            true
        }
        WM_MOUSEWHEEL => {
            let mut pt = POINT {
                x: loword_i16(lp),
                y: hiword_i16(lp),
            };
            // SAFETY: Converting wheel screen point into client coordinates.
            let _ = unsafe { ScreenToClient(host.hwnd, &raw mut pt) };
            let pos = host.to_logical(pt.x, pt.y);
            #[expect(
                clippy::cast_precision_loss,
                reason = "Signed wheel delta fits cleanly in f32"
            )]
            let delta = (hiword_wparam_i16(wp) as f32) / (WHEEL_DELTA as f32);
            let ev = Event::Wheel {
                pos,
                delta_y: delta,
                modifiers: read_modifiers(),
            };
            let handle = host.handle.clone();
            if host.delegate.on_event(ev, &handle) {
                host.paint_now();
            }
            true
        }
        _ => false,
    }
}

fn handle_text_and_ime_msg<D: AppDelegate>(
    host: &mut WindowHost<D>,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> Option<LRESULT> {
    let handle = host.handle.clone();
    match msg {
        WM_KEYDOWN => {
            let vk = u16::try_from(wp.0 & 0xFFFF).unwrap_or(0);
            if let Some(key) = map_virtual_key(vk) {
                let ev = Event::KeyDown {
                    key,
                    modifiers: read_modifiers(),
                };
                if host.delegate.on_event(ev, &handle) {
                    // Coalesce burst keystrokes (e.g., Unikey VK_BACK + WM_CHAR sequences) via WM_PAINT.
                    host.request_paint();
                }
            }
            Some(LRESULT(0))
        }
        WM_CHAR => {
            let unit = u16::try_from(wp.0 & 0xFFFF).unwrap_or(0);
            if (0xD800..=0xDBFF).contains(&unit) {
                host.high_surrogate = Some(unit);
                return Some(LRESULT(0));
            }
            let text = if (0xDC00..=0xDFFF).contains(&unit) {
                host.high_surrogate
                    .take()
                    .and_then(|hi| String::from_utf16(&[hi, unit]).ok())
            } else {
                host.high_surrogate = None;
                if unit < 0x20 || unit == 0x7F {
                    None
                } else {
                    char::from_u32(u32::from(unit)).map(|c| c.to_string())
                }
            };
            if let Some(s) = text
                && host.delegate.on_event(Event::CharInput(s), &handle)
            {
                host.request_paint();
            }
            Some(LRESULT(0))
        }
        WM_UNICHAR => {
            if wp.0 == UNICODE_NOCHAR_VAL {
                // Report full UTF-32 Unicode support to Unikey / EVKey / third-party IMEs.
                return Some(LRESULT(1));
            }
            host.high_surrogate = None;
            let code = u32::try_from(wp.0).unwrap_or(0);
            if code >= 0x20
                && code != 0x7F
                && let Some(ch) = char::from_u32(code)
                && host
                    .delegate
                    .on_event(Event::CharInput(ch.to_string()), &handle)
            {
                host.request_paint();
            }
            Some(LRESULT(0))
        }
        WM_IME_STARTCOMPOSITION => {
            host.position_ime_candidate();
            let _ = host.delegate.on_event(Event::ImeStart, &handle);
            None
        }
        WM_IME_COMPOSITION => {
            host.position_ime_candidate();
            let flags = u32::try_from(lp.0).unwrap_or(0);
            let mut repaint = false;
            if flags == 0 {
                // Windows Telex/VNI IME cancels active preedit via WM_IME_COMPOSITION(lParam == 0).
                repaint |= host.delegate.on_event(Event::ImeEnd, &handle);
            } else {
                if (flags & GCS_RESULTSTR.0) != 0
                    && let Some(committed) = read_ime_string(host.hwnd, GCS_RESULTSTR)
                {
                    repaint |= host.delegate.on_event(Event::ImeCommit(committed), &handle);
                }
                if (flags & GCS_COMPSTR.0) != 0 {
                    let text = read_ime_string(host.hwnd, GCS_COMPSTR).unwrap_or_default();
                    let u16_cur = read_ime_cursor_utf16(host.hwnd);
                    let cursor_byte = utf16_offset_to_utf8_byte(&text, u16_cur);
                    repaint |= host
                        .delegate
                        .on_event(Event::ImeComposition { text, cursor_byte }, &handle);
                }
            }
            if repaint {
                host.request_paint();
            }
            Some(LRESULT(0))
        }
        WM_IME_ENDCOMPOSITION => {
            if host.delegate.on_event(Event::ImeEnd, &handle) {
                host.request_paint();
            }
            None
        }
        _ => None,
    }
}

fn handle_nccalcsize<D: AppDelegate>(host: &WindowHost<D>, lp: LPARAM) -> LRESULT {
    // SAFETY: Checking maximized flag on live HWND.
    if unsafe { IsZoomed(host.hwnd) }.as_bool() {
        // SAFETY: Obtaining nearest monitor handle for live HWND.
        let mon = unsafe { MonitorFromWindow(host.hwnd, MONITOR_DEFAULTTONEAREST) };
        let mut info = MONITORINFO {
            cbSize: u32::try_from(std::mem::size_of::<MONITORINFO>()).unwrap_or(40),
            ..Default::default()
        };
        // SAFETY: Reading monitor work area into stack `MONITORINFO`.
        if unsafe { GetMonitorInfoW(mon, &raw mut info) }.as_bool() {
            let rect_ptr = lp.0 as *mut RECT;
            if !rect_ptr.is_null() {
                // SAFETY: Win32 `NCCALCSIZE_PARAMS` begins with `rgrc[0]: RECT`.
                unsafe {
                    *rect_ptr = info.rcWork;
                }
            }
        }
    }
    LRESULT(0)
}

fn handle_dpi_changed<D: AppDelegate>(host: &mut WindowHost<D>, wp: WPARAM, lp: LPARAM) {
    let new_dpi = f32::from(u16::try_from(wp.0 & 0xFFFF).unwrap_or(96));
    host.dpi_scale = (new_dpi / 96.0).clamp(0.5, 4.0);
    let rect_ptr = lp.0 as *const RECT;
    if !rect_ptr.is_null() {
        // SAFETY: Reading Win32 suggested `RECT` for the new DPI monitor.
        let r = unsafe { *rect_ptr };
        // SAFETY: Repositioning window to suggested DPI rect cleanly.
        let _ = unsafe {
            SetWindowPos(
                host.hwnd,
                None,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )
        };
    }
    let handle = host.handle.clone();
    let _ = host
        .delegate
        .on_event(Event::DpiChanged(host.dpi_scale), &handle);
    host.paint_now();
}

fn handle_get_minmax_info<D: AppDelegate>(host: &WindowHost<D>, lp: LPARAM) -> LRESULT {
    let ptr = lp.0 as *mut windows::Win32::UI::WindowsAndMessaging::MINMAXINFO;
    if !ptr.is_null() {
        let sc = host.dpi_scale;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_precision_loss,
            reason = "Minimum window size in pixels fits cleanly in i32"
        )]
        let min_pt = POINT {
            x: (host.min_w as f32 * sc).round() as i32,
            y: (host.min_h as f32 * sc).round() as i32,
        };
        // SAFETY: Writing `ptMinTrackSize` into valid `MINMAXINFO` supplied by Windows.
        unsafe {
            (*ptr).ptMinTrackSize = min_pt;
        }
        // SAFETY: Querying nearest monitor so maximizing a `WS_POPUP` frame respects work area (`rcWork`).
        let mon = unsafe { MonitorFromWindow(host.hwnd, MONITOR_DEFAULTTONEAREST) };
        let mut info = MONITORINFO {
            cbSize: u32::try_from(std::mem::size_of::<MONITORINFO>()).unwrap_or(40),
            ..Default::default()
        };
        // SAFETY: Reading monitor work & full bounds into stack `MONITORINFO`.
        if unsafe { GetMonitorInfoW(mon, &raw mut info) }.as_bool() {
            let work = info.rcWork;
            let mon_r = info.rcMonitor;
            // SAFETY: Valid `MINMAXINFO` pointer supplied by Windows during `WM_GETMINMAXINFO`.
            let mmi = unsafe { &mut *ptr };
            mmi.ptMaxPosition = POINT {
                x: work.left - mon_r.left,
                y: work.top - mon_r.top,
            };
            mmi.ptMaxSize = POINT {
                x: work.right - work.left,
                y: work.bottom - work.top,
            };
        }
    }
    LRESULT(0)
}

fn handle_timer_msg<D: AppDelegate>(host: &mut WindowHost<D>, wp: WPARAM, handle: &WindowHandle) {
    if wp.0 == ANIM_TIMER_ID {
        let now = Instant::now();
        let dt = now.duration_since(host.last_tick).as_secs_f32().min(0.05);
        host.last_tick = now;
        let keep = host.delegate.on_tick(dt, handle);
        host.paint_if_visible();
        if !keep {
            host.set_anim_timer(false);
        }
    } else if wp.0 == CARET_TIMER_ID {
        if !host.window_active || !host.is_window_visible_on_screen() {
            host.set_caret_timer(false);
        } else if host.delegate.on_caret_tick(handle) {
            host.paint_if_visible();
        } else {
            host.set_caret_timer(false);
        }
    } else if wp.0 == SECOND_TIMER_ID && host.delegate.on_second_tick(handle) {
        host.paint_if_visible();
    }
}

fn is_resize_hit(hit: u32) -> bool {
    matches!(
        hit,
        HTLEFT | HTRIGHT | HTTOP | HTBOTTOM | HTTOPLEFT | HTTOPRIGHT | HTBOTTOMLEFT | HTBOTTOMRIGHT
    )
}

fn apply_resize_hit_cursor(hit: u32) -> bool {
    let id = match hit {
        HTLEFT | HTRIGHT => IDC_SIZEWE,
        HTTOP | HTBOTTOM => IDC_SIZENS,
        HTTOPLEFT | HTBOTTOMRIGHT => IDC_SIZENWSE,
        HTTOPRIGHT | HTBOTTOMLEFT => IDC_SIZENESW,
        _ => return false,
    };
    // SAFETY: Loading standard system resize cursor resource.
    if let Ok(hcur) = unsafe { LoadCursorW(None, id) } {
        // SAFETY: Applying resize cursor on border hover for frameless tool windows.
        let _ = unsafe { SetCursor(Some(hcur)) };
    }
    true
}

fn compute_drag_resized_rect(
    drag: ToolResizeDrag,
    cursor: POINT,
    min_w: i32,
    min_h: i32,
) -> (i32, i32, i32, i32) {
    let dx = cursor.x - drag.start_cursor.x;
    let dy = cursor.y - drag.start_cursor.y;
    let mut left = drag.start_rect.left;
    let mut top = drag.start_rect.top;
    let mut right = drag.start_rect.right;
    let mut bottom = drag.start_rect.bottom;

    if matches!(drag.hit, HTLEFT | HTTOPLEFT | HTBOTTOMLEFT) {
        left = (left + dx).min(right - min_w);
    }
    if matches!(drag.hit, HTRIGHT | HTTOPRIGHT | HTBOTTOMRIGHT) {
        right = (right + dx).max(left + min_w);
    }
    if matches!(drag.hit, HTTOP | HTTOPLEFT | HTTOPRIGHT) {
        top = (top + dy).min(bottom - min_h);
    }
    if matches!(drag.hit, HTBOTTOM | HTBOTTOMLEFT | HTBOTTOMRIGHT) {
        bottom = (bottom + dy).max(top + min_h);
    }
    (
        left,
        top,
        (right - left).max(min_w),
        (bottom - top).max(min_h),
    )
}

fn handle_tool_resize_msg<D: AppDelegate>(host: &mut WindowHost<D>, msg: u32, wp: WPARAM) -> bool {
    if !host.tool_window {
        return false;
    }
    match msg {
        WM_NCLBUTTONDOWN => {
            let hit = u32::try_from(wp.0).unwrap_or(0);
            if !is_resize_hit(hit) || !host.delegate.allows_resize() {
                return false;
            }
            let mut cur = POINT::default();
            let mut rect = RECT::default();
            // SAFETY: Reading cursor and window screen rect for frameless tool resize.
            let _ = unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&raw mut cur) };
            // SAFETY: Reading live HWND screen bounds into stack `RECT`.
            let _ = unsafe { GetWindowRect(host.hwnd, &raw mut rect) };
            // SAFETY: Capturing pointer for smooth frameless edge resize.
            let _ = unsafe { SetCapture(host.hwnd) };
            host.resize_drag = Some(ToolResizeDrag {
                hit,
                start_cursor: cur,
                start_rect: rect,
            });
            true
        }
        WM_MOUSEMOVE if host.resize_drag.is_some() => {
            if let Some(drag) = host.resize_drag {
                let mut cur = POINT::default();
                // SAFETY: Reading live cursor screen position during frameless resize drag.
                let _ =
                    unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&raw mut cur) };
                let (x, y, w, h) = compute_drag_resized_rect(drag, cur, host.min_w, host.min_h);
                // SAFETY: Resizing frameless tool window without activating or altering Z-order.
                let _ = unsafe {
                    SetWindowPos(host.hwnd, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE)
                };
            }
            true
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED if host.resize_drag.is_some() => {
            host.resize_drag = None;
            if msg == WM_LBUTTONUP {
                // SAFETY: Releasing mouse capture acquired on `WM_NCLBUTTONDOWN`.
                let _ = unsafe { ReleaseCapture() };
            }
            if let Some(bounds) = host.handle.current_bounds() {
                host.delegate.on_bounds_changed(bounds);
            }
            true
        }
        _ => false,
    }
}

fn handle_setcursor_msg<D: AppDelegate>(host: &WindowHost<D>, lp: LPARAM) -> Option<LRESULT> {
    let ht_client = isize::try_from(HTCLIENT).unwrap_or(1);
    let ht_max = isize::try_from(HTMAXBUTTON).unwrap_or(9);
    let low = lp.0 & 0xFFFF;
    if low == ht_client || low == ht_max {
        let mut pt = POINT::default();
        // SAFETY: Querying cursor screen position into stack `POINT`.
        let _ = unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&raw mut pt) };
        // SAFETY: Converting screen cursor position to client coordinates.
        let _ = unsafe { ScreenToClient(host.hwnd, &raw mut pt) };
        apply_cursor(host.delegate.cursor_at(host.to_logical(pt.x, pt.y)));
        return Some(LRESULT(1));
    }
    if host.tool_window {
        let hit = u32::try_from(low).unwrap_or(0);
        if apply_resize_hit_cursor(hit) {
            return Some(LRESULT(1));
        }
    }
    None
}

fn dispatch_host_msg<D: AppDelegate>(
    host: &mut WindowHost<D>,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> Option<LRESULT> {
    if handle_tool_resize_msg(host, msg, wp)
        || handle_nc_max_button_msg(host, msg, wp, lp)
        || handle_pointer_msg(host, msg, wp, lp)
    {
        return Some(LRESULT(0));
    }
    if let Some(res) = handle_text_and_ime_msg(host, msg, wp, lp) {
        return Some(res);
    }
    let handle = host.handle.clone();
    match msg {
        WM_ERASEBKGND => Some(LRESULT(1)),
        WM_NCCALCSIZE if wp.0 != 0 => Some(handle_nccalcsize(host, lp)),
        WM_NCHITTEST => Some(hit_test_borderless(host, lp)),
        WM_GETMINMAXINFO => Some(handle_get_minmax_info(host, lp)),
        WM_SETCURSOR => handle_setcursor_msg(host, lp),
        WM_MOVE => {
            if host.delegate.prefers_wallpaper_backdrop() {
                host.request_paint();
            }
            Some(LRESULT(0))
        }
        WM_EXITSIZEMOVE => {
            if let Some(bounds) = host.handle.current_bounds() {
                host.delegate.on_bounds_changed(bounds);
            }
            Some(LRESULT(0))
        }
        WM_SIZE => {
            if wp.0 == SIZE_MINIMIZED_VAL {
                host.set_anim_timer(false);
                host.set_caret_timer(false);
                host.gpu.trim();
                notoplus_platform::trim_process_working_set();
                return Some(LRESULT(0));
            }
            let vp = host.logical_viewport();
            let _ = host.delegate.on_event(
                Event::Resize {
                    width: vp.w,
                    height: vp.h,
                },
                &handle,
            );
            host.paint_now();
            Some(LRESULT(0))
        }
        WM_DPICHANGED => {
            handle_dpi_changed(host, wp, lp);
            Some(LRESULT(0))
        }
        WM_PAINT => {
            host.paint_now();
            // SAFETY: Validating client rect after DirectComposition presentation.
            let _ = unsafe { windows::Win32::Graphics::Gdi::ValidateRect(Some(host.hwnd), None) };
            Some(LRESULT(0))
        }
        WM_TIMER => {
            handle_timer_msg(host, wp, &handle);
            Some(LRESULT(0))
        }
        WM_APP_WAKE => {
            if host.delegate.on_wake(&handle) {
                host.paint_if_visible();
            }
            Some(LRESULT(0))
        }
        WM_SETTINGCHANGE => {
            host.delegate.on_system_setting_changed(&handle);
            host.gpu.invalidate_wallpaper();
            host.last_backdrop = (!host.last_backdrop.0, host.last_backdrop.1);
            host.paint_if_visible();
            Some(LRESULT(0))
        }
        WM_ACTIVATE => {
            let active = (wp.0 & 0xFFFF) != 0;
            host.window_active = active;
            if !active {
                host.set_caret_timer(false);
            }
            if host
                .delegate
                .on_event(Event::WindowActivated(active), &handle)
            {
                host.paint_if_visible();
            }
            Some(LRESULT(0))
        }
        WM_KILLFOCUS => {
            host.set_caret_timer(false);
            if host.delegate.on_event(Event::FocusLost, &handle) {
                host.paint_if_visible();
            }
            Some(LRESULT(0))
        }
        WM_CLOSE => {
            if host.delegate.on_close_requested(&handle) {
                // SAFETY: Destroying live HWND upon confirmed close.
                let _ = unsafe { DestroyWindow(host.hwnd) };
            } else {
                host.set_anim_timer(false);
                host.set_caret_timer(false);
                host.gpu.trim();
                handle.hide();
            }
            Some(LRESULT(0))
        }
        WM_DESTROY => {
            host.set_anim_timer(false);
            host.set_caret_timer(false);
            // SAFETY: Killing 1-second housekeeping timer on destroy.
            let _ = unsafe { KillTimer(Some(host.hwnd), SECOND_TIMER_ID) };
            // SAFETY: Signaling Win32 message loop termination.
            unsafe { PostQuitMessage(0) };
            Some(LRESULT(0))
        }
        _ => None,
    }
}

unsafe extern "system" fn wnd_proc<D: AppDelegate>(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> LRESULT {
    // SAFETY: Reading `GWLP_USERDATA` pointer installed after `CreateWindowExW`.
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut WindowHost<D>;
    if !ptr.is_null() {
        // SAFETY: `WindowHost<D>` is pinned in a Box owned by `run_window` for the entire lifetime of `hwnd`.
        let host = unsafe { &mut *ptr };
        if let Some(res) = dispatch_host_msg(host, msg, wp, lp) {
            return res;
        }
    }
    // SAFETY: Forwarding unhandled messages to default Win32 window procedure.
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

fn register_and_create_hwnd<D: AppDelegate + 'static>(cfg: &WindowConfig) -> D2dResult<HWND> {
    // SAFETY: Retrieving executable `HMODULE` handle.
    let hmod = unsafe { GetModuleHandleW(None) }.map_err(|e| D2dError::Window {
        context: "GetModuleHandleW",
        detail: e.to_string(),
    })?;
    let hinst = HINSTANCE(hmod.0);
    let class_w = to_wide_null(&cfg.class_name);
    let title_w = to_wide_null(&cfg.title);

    // SAFETY: Loading embedded app icon resource ID 1 (if linked via `build.rs`).
    let app_icon =
        unsafe { LoadIconW(Some(hinst), PCWSTR(core::ptr::without_provenance::<u16>(1))) }
            .unwrap_or_default();
    // SAFETY: Loading standard arrow cursor for window class.
    let cursor = unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or_default();
    let wc = WNDCLASSEXW {
        cbSize: u32::try_from(std::mem::size_of::<WNDCLASSEXW>()).unwrap_or(80),
        style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
        lpfnWndProc: Some(wnd_proc::<D>),
        hInstance: hinst,
        hIcon: app_icon,
        hIconSm: app_icon,
        hCursor: cursor,
        lpszClassName: PCWSTR(class_w.as_ptr()),
        ..Default::default()
    };
    // SAFETY: Registering Win32 window class with static `wnd_proc::<D>`.
    if unsafe { RegisterClassExW(&raw const wc) } == 0 {
        // SAFETY: Querying thread-local Win32 error immediately after `RegisterClassExW`.
        let err = unsafe { GetLastError() };
        if err != ERROR_CLASS_ALREADY_EXISTS {
            return Err(D2dError::Window {
                context: "RegisterClassExW",
                detail: format!("win32 error {}", err.0),
            });
        }
    }

    // Use pure `WS_POPUP` (without `WS_THICKFRAME`) for floating desktop widgets (`tool_window: true`)
    // so Windows 11 never injects `WS_EX_WINDOWEDGE` or paints a thick non-client DWM frame border
    // around the widget; edge resizing is handled smoothly via `handle_tool_resize_msg`.
    // Normal app windows keep `WS_POPUP | WS_THICKFRAME | ...` for native Aero Snap & Snap Layouts.
    let style = if cfg.tool_window {
        WS_POPUP
    } else {
        WS_POPUP | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU
    };
    let ex_style = if cfg.tool_window {
        WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP
    } else {
        WS_EX_APPWINDOW | WS_EX_NOREDIRECTIONBITMAP
    };
    let min_w = cfg.resolved_min_w();
    let min_h = cfg.resolved_min_h();
    let (x, y, init_win_w, init_win_h) = match (cfg.x, cfg.y) {
        (Some(px), Some(py)) => {
            clamp_window_rect_to_monitors_with_min(px, py, cfg.width, cfg.height, min_w, min_h)
        }
        _ => (
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            cfg.width.max(min_w),
            cfg.height.max(min_h),
        ),
    };
    // SAFETY: Creating borderless top-level window with `WS_EX_NOREDIRECTIONBITMAP` for DirectComposition alpha.
    unsafe {
        CreateWindowExW(
            ex_style,
            PCWSTR(class_w.as_ptr()),
            PCWSTR(title_w.as_ptr()),
            style,
            x,
            y,
            init_win_w,
            init_win_h,
            None,
            None,
            Some(hinst),
            None,
        )
    }
    .map_err(|e| D2dError::Window {
        context: "CreateWindowExW",
        detail: e.to_string(),
    })
}

/// Creates the borderless frosted-glass Direct2D window and runs the Win32 message loop until exit.
///
/// # Errors
/// Returns `D2dError` if window registration, creation, or Direct3D/Direct2D setup fails.
pub fn run_window<D: AppDelegate + 'static>(cfg: &WindowConfig, mut delegate: D) -> D2dResult<()> {
    // SAFETY: Enabling Per-Monitor DPI Awareness V2 before creating any windows.
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let hwnd = register_and_create_hwnd::<D>(cfg)?;

    // SAFETY: Querying monitor DPI for newly created HWND.
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let dpi_u16 = u16::try_from(dpi).unwrap_or(96);
    let dpi_scale = if dpi_u16 == 0 {
        1.0
    } else {
        (f32::from(dpi_u16) / 96.0).clamp(0.5, 4.0)
    };
    let handle = WindowHandle::new(hwnd);
    delegate.on_init(handle.clone());

    let (is_dark, glass_mode, _) = delegate.backdrop_config();
    apply_window_backdrop_ex(
        hwnd,
        is_dark,
        glass_mode,
        notoplus_platform::system_transparency_enabled(),
        cfg.tool_window,
    );

    let mut rect = RECT::default();
    // SAFETY: Querying initial client area size.
    let _ = unsafe { GetClientRect(hwnd, &raw mut rect) };
    let init_w = u32::try_from((rect.right - rect.left).max(1)).unwrap_or(1);
    let init_h = u32::try_from((rect.bottom - rect.top).max(1)).unwrap_or(1);
    let scale = (dpi_scale * delegate.ui_zoom()).clamp(0.5, 4.0);
    let gpu = GpuSurface::create(hwnd, init_w, init_h, scale)?;

    let mut host = Box::new(WindowHost {
        hwnd,
        handle,
        delegate,
        gpu,
        dpi_scale,
        last_backdrop: (is_dark, glass_mode),
        last_caret: None,
        timers: TimerFlags::default(),
        window_active: true,
        last_tick: Instant::now(),
        mouse_tracking: MouseTracking::None,
        high_surrogate: None,
        dirty: true,
        min_w: cfg.resolved_min_w(),
        min_h: cfg.resolved_min_h(),
        tool_window: cfg.tool_window,
        resize_drag: None,
    });
    let host_ptr: *mut WindowHost<D> = &raw mut *host;
    // SAFETY: Installing pointer to heap-allocated `WindowHost` valid until message loop ends.
    let _ = unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, host_ptr as isize) };

    // SAFETY: Triggering initial `WM_NCCALCSIZE` frame recalc for clean borderless geometry.
    let _ = unsafe {
        SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    };
    // SAFETY: Starting 1-second timer for Pomodoro/reminder ticks (negligible wakeups).
    let _ = unsafe { SetTimer(Some(hwnd), SECOND_TIMER_ID, 1_000, None) };
    let show_cmd = if cfg.start_minimized {
        SW_HIDE
    } else if cfg.maximized {
        SW_MAXIMIZE
    } else {
        SW_SHOW
    };
    // SAFETY: Showing main window (or keeping hidden in system tray when started minimized).
    let _ = unsafe { ShowWindow(hwnd, show_cmd) };
    if !cfg.start_minimized {
        host.paint_now();
    }

    let mut msg = MSG::default();
    loop {
        // SAFETY: Blocking Win32 message wait (0.0% idle CPU when no events/animations).
        let got = unsafe { GetMessageW(&raw mut msg, None, 0, 0) };
        if !got.as_bool() || got.0 == -1 {
            break;
        }
        // SAFETY: Translating virtual key messages to `WM_CHAR` / IME messages.
        let _ = unsafe { TranslateMessage(&raw const msg) };
        // SAFETY: Dispatching message to `wnd_proc::<D>`.
        let _ = unsafe { DispatchMessageW(&raw const msg) };
    }

    // SAFETY: Clearing `GWLP_USERDATA` before dropping `host`.
    let _ = unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) };
    drop(host);
    // SAFETY: Querying process HMODULE to unregister window class cleanly.
    if let Ok(hmod) = unsafe { GetModuleHandleW(None) } {
        let class_w = to_wide_null(&cfg.class_name);
        // SAFETY: Unregistering class name registered by this process after window destruction.
        let _ = unsafe { UnregisterClassW(PCWSTR(class_w.as_ptr()), Some(HINSTANCE(hmod.0))) };
    }
    Ok(())
}

/// Test-only helper that mounts a real hidden Win32 HWND + `GpuSurface` + `wnd_proc` and passes
/// the live `HWND` to `driver` so integration tests can pump real `SendMessageW` / Unikey / IME / Paint traffic.
#[cfg(test)]
pub(crate) fn run_hidden_win32_window_for_test<D: AppDelegate + 'static>(
    cfg: &WindowConfig,
    mut delegate: D,
    driver: impl FnOnce(HWND, &WindowHandle),
) -> D2dResult<D> {
    let hwnd = register_and_create_hwnd::<D>(cfg)?;
    let handle = WindowHandle::new(hwnd);
    delegate.on_init(handle.clone());
    let mut rect = RECT::default();
    // SAFETY: Querying client rect of hidden test HWND.
    let _ = unsafe { GetClientRect(hwnd, &raw mut rect) };
    let init_w = u32::try_from((rect.right - rect.left).max(1)).unwrap_or(1);
    let init_h = u32::try_from((rect.bottom - rect.top).max(1)).unwrap_or(1);
    let gpu = GpuSurface::create(hwnd, init_w, init_h, 1.0)?;
    let mut host = Box::new(WindowHost {
        hwnd,
        handle: handle.clone(),
        delegate,
        gpu,
        dpi_scale: 1.0,
        last_backdrop: (true, GlassMode::default()),
        last_caret: None,
        timers: TimerFlags::default(),
        window_active: true,
        last_tick: Instant::now(),
        mouse_tracking: MouseTracking::None,
        high_surrogate: None,
        dirty: true,
        min_w: cfg.resolved_min_w(),
        min_h: cfg.resolved_min_h(),
        tool_window: cfg.tool_window,
        resize_drag: None,
    });
    let host_ptr: *mut WindowHost<D> = &raw mut *host;
    // SAFETY: Installing `WindowHost` pointer for the duration of the hidden test window.
    let _ = unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, host_ptr as isize) };

    driver(hwnd, &handle);

    // SAFETY: Clearing `GWLP_USERDATA` before destroying test HWND.
    let _ = unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) };
    // SAFETY: Destroying hidden test HWND owned by this function.
    let _ = unsafe { DestroyWindow(hwnd) };
    // Drain any posted `WM_QUIT` from `WM_DESTROY` so subsequent tests on this thread stay clean.
    let mut msg = MSG::default();
    // SAFETY: Peeking & discarding queued test quit messages on current thread.
    while unsafe {
        windows::Win32::UI::WindowsAndMessaging::PeekMessageW(
            &raw mut msg,
            None,
            0,
            0,
            windows::Win32::UI::WindowsAndMessaging::PM_REMOVE,
        )
    }
    .as_bool()
    {}
    // SAFETY: Querying process HMODULE to unregister unique test window class.
    if let Ok(hmod) = unsafe { GetModuleHandleW(None) } {
        let class_w = to_wide_null(&cfg.class_name);
        // SAFETY: Unregistering unique test window class.
        let _ = unsafe { UnregisterClassW(PCWSTR(class_w.as_ptr()), Some(HINSTANCE(hmod.0))) };
    }
    Ok(host.delegate)
}
