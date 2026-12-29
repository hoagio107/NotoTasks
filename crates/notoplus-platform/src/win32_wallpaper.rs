use crate::WallpaperSample;
use crate::win32::wide;
use std::path::Path;
use windows::Win32::Foundation::{GENERIC_READ, MAX_PATH};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppRGBA, IWICBitmapDecoder, IWICBitmapScaler,
    IWICFormatConverter, IWICImagingFactory, WICBitmapDitherTypeNone,
    WICBitmapInterpolationModeFant, WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance,
    CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, REG_DWORD, RegCloseKey, RegOpenKeyExW, RegQueryValueExW,
};
use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SPI_GETDESKWALLPAPER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    SystemParametersInfoW,
};
use windows::core::{BOOL, PCWSTR};

const PERSONALIZE_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";

struct ComGuard(bool);

impl ComGuard {
    fn enter() -> Self {
        // SAFETY: Initializing COM on the calling thread for WIC decoding; RPC_E_CHANGED_MODE is benign.
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Self(hr.is_ok())
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: Matches the successful `CoInitializeEx` on the same thread.
            unsafe {
                CoUninitialize();
            }
        }
    }
}

fn per_monitor_wallpaper_path(mon_rect: (i32, i32, i32, i32)) -> Option<String> {
    let _com = ComGuard::enter();
    // SAFETY: Creating standard Windows shell `DesktopWallpaper` out-of-process COM object.
    let desktop: IDesktopWallpaper =
        unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_LOCAL_SERVER) }.ok()?;
    // SAFETY: Querying number of monitor device paths from live `IDesktopWallpaper`.
    let count = unsafe { desktop.GetMonitorDevicePathCount() }.ok()?;
    for idx in 0..count {
        // SAFETY: Querying monitor device path string allocated with `CoTaskMemAlloc`.
        let Ok(id_pwstr) = (unsafe { desktop.GetMonitorDevicePathAt(idx) }) else {
            continue;
        };
        // SAFETY: Querying monitor screen rect for `id_pwstr` from live `IDesktopWallpaper`.
        let rect_res = unsafe { desktop.GetMonitorRECT(PCWSTR(id_pwstr.0)) };
        let matched = rect_res.is_ok_and(|mr| (mr.left, mr.top, mr.right, mr.bottom) == mon_rect);
        let found_path = if matched {
            // SAFETY: Querying active wallpaper path string for matched monitor `id_pwstr`.
            unsafe { desktop.GetWallpaper(PCWSTR(id_pwstr.0)) }
                .ok()
                .and_then(|wp_pwstr| {
                    // SAFETY: Reading NUL-terminated UTF-16 COM string before freeing it.
                    let s = unsafe { wp_pwstr.to_string() }.ok();
                    // SAFETY: Freeing COM-allocated wallpaper path string.
                    unsafe { CoTaskMemFree(Some(wp_pwstr.0.cast())) };
                    s
                })
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty() && Path::new(s).is_file())
        } else {
            None
        };
        // SAFETY: Freeing COM-allocated monitor device path string.
        unsafe { CoTaskMemFree(Some(id_pwstr.0.cast())) };
        if found_path.is_some() {
            return found_path;
        }
    }
    None
}

fn active_wallpaper_path_for_monitor(monitor_rect: Option<(i32, i32, i32, i32)>) -> Option<String> {
    if let Some(mon_rect) = monitor_rect
        && let Some(path) = per_monitor_wallpaper_path(mon_rect)
    {
        return Some(path);
    }
    active_wallpaper_path()
}

fn active_wallpaper_path() -> Option<String> {
    let mut buf = [0_u16; MAX_PATH as usize];
    let len_u32 = u32::try_from(buf.len()).unwrap_or(260);
    // SAFETY: `buf` is a valid writable UTF-16 buffer of length `len_u32`.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            len_u32,
            Some(buf.as_mut_ptr().cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    if ok.is_err() {
        return None;
    }
    let nul = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let path = String::from_utf16_lossy(&buf[..nul]);
    let trimmed = path.trim();
    if !trimmed.is_empty() && Path::new(trimmed).is_file() {
        return Some(trimmed.to_string());
    }
    // Fallback to Windows TranscodedWallpaper (covers Spotlight / slideshow wallpapers).
    let appdata = std::env::var_os("APPDATA")?;
    let transcoded = std::path::PathBuf::from(appdata)
        .join("Microsoft")
        .join("Windows")
        .join("Themes")
        .join("TranscodedWallpaper");
    transcoded
        .is_file()
        .then(|| transcoded.to_string_lossy().to_string())
}

fn scaled_dimensions(src_w: u32, src_h: u32, max_dim: u32) -> (u32, u32) {
    let bound = max_dim.max(8);
    if src_w <= bound && src_h <= bound {
        return (src_w.max(1), src_h.max(1));
    }
    let scale = f64::from(bound) / f64::from(src_w.max(src_h).max(1));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Scaled positive dimension is bounded by `max_dim` and >= 1"
    )]
    let dst_w = ((f64::from(src_w) * scale).round() as u32).max(1);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Scaled positive dimension is bounded by `max_dim` and >= 1"
    )]
    let dst_h = ((f64::from(src_h) * scale).round() as u32).max(1);
    (dst_w, dst_h)
}

fn decode_image_rgba(path_str: &str, max_dim: u32) -> Option<WallpaperSample> {
    let _com = ComGuard::enter();
    // SAFETY: Creating standard in-process WIC imaging factory.
    let factory: IWICImagingFactory =
        unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }.ok()?;
    let path_w = wide(path_str);
    // SAFETY: `path_w` is NUL-terminated UTF-16 pointing to an existing image file.
    let decoder: IWICBitmapDecoder = unsafe {
        factory.CreateDecoderFromFilename(
            PCWSTR(path_w.as_ptr()),
            None,
            GENERIC_READ,
            WICDecodeMetadataCacheOnDemand,
        )
    }
    .ok()?;
    // SAFETY: Frame 0 exists for valid raster wallpaper images.
    let frame = unsafe { decoder.GetFrame(0) }.ok()?;
    let mut src_w = 0_u32;
    let mut src_h = 0_u32;
    // SAFETY: Writing dimensions into local stack variables.
    unsafe { frame.GetSize(&raw mut src_w, &raw mut src_h) }.ok()?;
    if src_w == 0 || src_h == 0 {
        return None;
    }
    let (dst_w, dst_h) = scaled_dimensions(src_w, src_h, max_dim);

    // SAFETY: Creating WIC bitmap scaler from live factory.
    let scaler: IWICBitmapScaler = unsafe { factory.CreateBitmapScaler() }.ok()?;
    // SAFETY: Initializing scaler from frame 0 to bounded dimensions.
    unsafe { scaler.Initialize(&frame, dst_w, dst_h, WICBitmapInterpolationModeFant) }.ok()?;

    // SAFETY: Creating WIC format converter to 32bpp RGBA.
    let converter: IWICFormatConverter = unsafe { factory.CreateFormatConverter() }.ok()?;
    // SAFETY: Converting scaled image into packed 32bpp RGBA.
    unsafe {
        converter.Initialize(
            &scaler,
            &GUID_WICPixelFormat32bppRGBA,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeCustom,
        )
    }
    .ok()?;

    let stride = dst_w.checked_mul(4)?;
    let byte_len = usize::try_from(stride.checked_mul(dst_h)?).ok()?;
    let mut rgba = vec![0_u8; byte_len];
    // SAFETY: `rgba` has exact capacity `stride * dst_h` bytes for 32bpp RGBA copy.
    unsafe { converter.CopyPixels(std::ptr::null(), stride, &mut rgba) }.ok()?;

    Some(WallpaperSample {
        width: dst_w,
        height: dst_h,
        rgba,
    })
}

pub(crate) fn read_wallpaper_sample_for_monitor(
    max_dim: u32,
    monitor_rect: Option<(i32, i32, i32, i32)>,
) -> Option<WallpaperSample> {
    let path = active_wallpaper_path_for_monitor(monitor_rect)?;
    decode_image_rgba(&path, max_dim)
}

pub(crate) fn decode_image_file_rgba(path: &Path, max_dim: u32) -> Option<WallpaperSample> {
    if !path.is_file() {
        return None;
    }
    decode_image_rgba(&path.to_string_lossy(), max_dim)
}

pub(crate) fn system_transparency_enabled() -> bool {
    let key_w = wide(PERSONALIZE_KEY);
    let val_w = wide("EnableTransparency");
    let mut hkey = HKEY::default();
    // SAFETY: Opening HKCU Personalize key read-only with NUL-terminated UTF-16 path.
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(key_w.as_ptr()),
            Some(0),
            KEY_READ,
            &raw mut hkey,
        )
    };
    if opened.is_err() {
        return true;
    }
    let mut reg_type = REG_DWORD;
    let mut data = 1_u32;
    let mut size = u32::try_from(std::mem::size_of::<u32>()).unwrap_or(4);
    // SAFETY: Querying DWORD value into stack `data` buffer of size 4.
    let queried = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(val_w.as_ptr()),
            None,
            Some(&raw mut reg_type),
            Some((&raw mut data).cast()),
            Some(&raw mut size),
        )
    };
    // SAFETY: Closing registry key handle opened above.
    let _ = unsafe { RegCloseKey(hkey) };
    if queried.is_err() { true } else { data != 0 }
}

pub(crate) fn system_animations_enabled() -> bool {
    let mut enabled = BOOL(1);
    // SAFETY: Querying `SPI_GETCLIENTAREAANIMATION` into a stack `BOOL`.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut enabled).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    if ok.is_err() { true } else { enabled.as_bool() }
}
