//! Windows 11 DWM Acrylic frosted-glass backdrop & rounded corners with Windows 10 fallback.

use notoplus_domain::models::GlassMode;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{
    DWM_SYSTEMBACKDROP_TYPE, DWM_WINDOW_CORNER_PREFERENCE, DWMSBT_MAINWINDOW, DWMSBT_NONE,
    DWMSBT_TRANSIENTWINDOW, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
};
use windows::Win32::UI::Controls::MARGINS;
use windows_core::BOOL;

/// Configures rounded corners, dark/light DWM frame, and Windows 11 Acrylic backdrop on `hwnd`.
/// Gracefully degrades on Windows 10 where `DWMWA_SYSTEMBACKDROP_TYPE` is unsupported.
pub fn apply_window_backdrop(
    hwnd: HWND,
    is_dark: bool,
    glass_mode: GlassMode,
    transparency_enabled: bool,
) {
    apply_window_backdrop_ex(hwnd, is_dark, glass_mode, transparency_enabled, false);
}

/// Extended backdrop configurator that also strips the Windows 11 DWM outer frame/border
/// (`DWMWA_BORDER_COLOR = DWMWA_COLOR_NONE`, no Mica sheet on `Wallpaper`/`Solid`) for floating
/// borderless `WS_EX_TOOLWINDOW` desktop widgets.
pub fn apply_window_backdrop_ex(
    hwnd: HWND,
    is_dark: bool,
    glass_mode: GlassMode,
    transparency_enabled: bool,
    borderless_tool: bool,
) {
    let corners = DWM_WINDOW_CORNER_PREFERENCE(DWMWCP_ROUND.0);
    // SAFETY: `corners` is a valid stack `DWM_WINDOW_CORNER_PREFERENCE` of size 4 bytes.
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const corners).cast(),
            u32::try_from(std::mem::size_of::<DWM_WINDOW_CORNER_PREFERENCE>()).unwrap_or(4),
        )
    };

    if borderless_tool {
        let no_border: u32 = DWMWA_COLOR_NONE;
        // SAFETY: `no_border` is a valid stack `COLORREF` (`u32`) telling DWM to draw zero outer border.
        let _ = unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                (&raw const no_border).cast(),
                u32::try_from(std::mem::size_of::<u32>()).unwrap_or(4),
            )
        };
    }

    let dark = BOOL::from(is_dark);
    // SAFETY: `dark` is a valid stack `BOOL` of size 4 bytes.
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const dark).cast(),
            u32::try_from(std::mem::size_of::<BOOL>()).unwrap_or(4),
        )
    };

    let use_live_system_backdrop = transparency_enabled
        && (glass_mode == GlassMode::Live
            || (!borderless_tool && glass_mode == GlassMode::Wallpaper));
    let margins = if !borderless_tool || use_live_system_backdrop {
        MARGINS {
            cxLeftWidth: -1,
            cxRightWidth: -1,
            cyTopHeight: -1,
            cyBottomHeight: -1,
        }
    } else {
        MARGINS::default()
    };
    // SAFETY: `margins` configures DWM glass frame extension cleanly on `hwnd`.
    let _ = unsafe { DwmExtendFrameIntoClientArea(hwnd, &raw const margins) };

    let backdrop = if transparency_enabled {
        match glass_mode {
            GlassMode::Live => DWM_SYSTEMBACKDROP_TYPE(DWMSBT_TRANSIENTWINDOW.0),
            GlassMode::Wallpaper if !borderless_tool => {
                DWM_SYSTEMBACKDROP_TYPE(DWMSBT_MAINWINDOW.0)
            }
            GlassMode::Wallpaper | GlassMode::Solid => DWM_SYSTEMBACKDROP_TYPE(DWMSBT_NONE.0),
        }
    } else {
        DWM_SYSTEMBACKDROP_TYPE(DWMSBT_NONE.0)
    };
    // SAFETY: `backdrop` is a valid stack `DWM_SYSTEMBACKDROP_TYPE` of size 4 bytes.
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            (&raw const backdrop).cast(),
            u32::try_from(std::mem::size_of::<DWM_SYSTEMBACKDROP_TYPE>()).unwrap_or(4),
        )
    };
}
