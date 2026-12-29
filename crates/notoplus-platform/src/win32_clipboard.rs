//! Win32 clipboard image (`PNG` / `CF_DIB` from `Win+Shift+S` & `PrintScreen`) and copied file
//! (`CF_HDROP` from File Explorer) readers, strictly isolated inside `notoplus-platform`.

use crate::ClipboardImagePng;
use crate::win32::wide;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{HANDLE, HGLOBAL};
use windows::Win32::Graphics::Gdi::{BI_BITFIELDS, BI_RGB, BITMAPINFOHEADER};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_ContainerFormatPng, GUID_WICPixelFormat32bppBGRA,
    IWICBitmapEncoder, IWICBitmapFrameEncode, IWICImagingFactory, WICBitmapEncoderNoCache,
};
use windows::Win32::System::Com::StructuredStorage::{CreateStreamOnHGlobal, GetHGlobalFromStream};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    RegisterClipboardFormatW,
};
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
use windows::core::PCWSTR;

const CF_DIB: u32 = 8;
const CF_HDROP: u32 = 15;
const MAX_CLIPBOARD_IMAGE_BYTES: usize = 25 * 1024 * 1024;
const MAX_IMAGE_DIM: u32 = 8192;
const MAX_CLIPBOARD_FILES: u32 = 8;
const PNG_MAGIC: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

struct ClipboardGuard;

impl ClipboardGuard {
    fn open() -> Option<Self> {
        // SAFETY: Opening process clipboard with no owner HWND; closed in `Drop`.
        unsafe { OpenClipboard(None) }.ok().map(|()| Self)
    }
}

impl Drop for ClipboardGuard {
    fn drop(&mut self) {
        // SAFETY: Matches successful `OpenClipboard` on this thread.
        let _ = unsafe { CloseClipboard() };
    }
}

struct ComGuard(bool);

impl ComGuard {
    fn enter() -> Self {
        // SAFETY: Initializing apartment COM for WIC PNG encoding; `RPC_E_CHANGED_MODE` is benign.
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Self(hr.is_ok())
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: Matches successful `CoInitializeEx` on this thread.
            unsafe {
                CoUninitialize();
            }
        }
    }
}

fn clipboard_timestamp_name() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    format!("clipboard_{secs}.png")
}

fn copy_hglobal_bytes(handle: HANDLE, max_len: usize) -> Option<Vec<u8>> {
    let hglobal = HGLOBAL(handle.0);
    // SAFETY: Querying size of global memory block owned by the open clipboard.
    let size = unsafe { GlobalSize(hglobal) };
    if size == 0 || size > max_len {
        return None;
    }
    // SAFETY: Locking clipboard global memory handle for read-only byte copy.
    let ptr = unsafe { GlobalLock(hglobal) };
    if ptr.is_null() {
        return None;
    }
    // SAFETY: `ptr` is valid for `size` bytes while locked.
    let bytes = unsafe { std::slice::from_raw_parts(ptr.cast::<u8>(), size) }.to_vec();
    // SAFETY: Unlocking clipboard global memory handle locked immediately above.
    let _ = unsafe { GlobalUnlock(hglobal) };
    Some(bytes)
}

fn try_read_native_png_format() -> Option<Vec<u8>> {
    let name_w = wide("PNG");
    // SAFETY: Registering standard `"PNG"` clipboard format name.
    let fmt = unsafe { RegisterClipboardFormatW(PCWSTR(name_w.as_ptr())) };
    if fmt == 0 {
        return None;
    }
    // SAFETY: Querying format availability while clipboard is open.
    if unsafe { IsClipboardFormatAvailable(fmt) }.is_err() {
        return None;
    }
    // SAFETY: Reading clipboard global handle for registered PNG format.
    let handle = unsafe { GetClipboardData(fmt) }.ok()?;
    let bytes = copy_hglobal_bytes(handle, MAX_CLIPBOARD_IMAGE_BYTES)?;
    bytes.starts_with(&PNG_MAGIC).then_some(bytes)
}

fn copy_dib_row_to_bgra(src_row: &[u8], dst_row: &mut [u8], width: usize, bpp: u16) -> bool {
    if bpp == 32 {
        let mut has_alpha = false;
        for x in 0..width {
            let s = x * 4;
            let a = src_row[s + 3];
            has_alpha |= a != 0;
            dst_row[s..s + 4].copy_from_slice(&src_row[s..s + 4]);
        }
        return has_alpha;
    }
    for x in 0..width {
        let s = x * 3;
        let d = x * 4;
        dst_row[d] = src_row[s];
        dst_row[d + 1] = src_row[s + 1];
        dst_row[d + 2] = src_row[s + 2];
        dst_row[d + 3] = 255;
    }
    true
}

/// Converts raw `CF_DIB` bytes (24bpp or 32bpp `BI_RGB` / `BI_BITFIELDS`) into top-down 32bpp BGRA.
pub(crate) fn decode_dib_to_top_down_bgra(dib: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let min_hdr = std::mem::size_of::<BITMAPINFOHEADER>();
    if dib.len() < min_hdr {
        return None;
    }
    // SAFETY: `dib.len() >= size_of::<BITMAPINFOHEADER>()` and `read_unaligned` has no alignment req.
    let hdr: BITMAPINFOHEADER = unsafe { std::ptr::read_unaligned(dib.as_ptr().cast()) };
    let hdr_size = usize::try_from(hdr.biSize).ok()?;
    let width = u32::try_from(hdr.biWidth).ok()?;
    let height = hdr.biHeight.unsigned_abs();
    let bpp = hdr.biBitCount;
    let comp = hdr.biCompression;
    let valid_dims = width > 0 && height > 0 && width <= MAX_IMAGE_DIM && height <= MAX_IMAGE_DIM;
    let valid_fmt = (bpp == 24 || bpp == 32) && (comp == BI_RGB.0 || comp == BI_BITFIELDS.0);
    if hdr_size < min_hdr || hdr_size > dib.len() || !valid_dims || !valid_fmt {
        return None;
    }
    let extra_masks = if hdr_size == min_hdr && comp == BI_BITFIELDS.0 {
        12_usize
    } else {
        0_usize
    };
    let palette_bytes = usize::try_from(hdr.biClrUsed).ok()?.checked_mul(4)?;
    let pixel_offset = hdr_size
        .checked_add(extra_masks)?
        .checked_add(palette_bytes)?;

    let w_usize = usize::try_from(width).ok()?;
    let h_usize = usize::try_from(height).ok()?;
    let src_stride = w_usize.checked_mul(usize::from(bpp))?.checked_add(31)? / 32 * 4;
    let needed = pixel_offset.checked_add(src_stride.checked_mul(h_usize)?)?;
    let pixels = dib.get(pixel_offset..needed)?;

    let mut out = vec![0_u8; w_usize.checked_mul(h_usize)?.checked_mul(4)?];
    let top_down = hdr.biHeight < 0;
    let mut any_nonzero_alpha = false;
    for y in 0..h_usize {
        let src_y = if top_down { y } else { h_usize - 1 - y };
        let src_row = &pixels[src_y * src_stride..(src_y + 1) * src_stride];
        let dst_row = &mut out[y * w_usize * 4..(y + 1) * w_usize * 4];
        any_nonzero_alpha |= copy_dib_row_to_bgra(src_row, dst_row, w_usize, bpp);
    }
    if bpp == 32 && !any_nonzero_alpha {
        for px in out.as_chunks_mut::<4>().0 {
            px[3] = 255;
        }
    }
    Some((width, height, out))
}

fn encode_bgra_to_png_wic(width: u32, height: u32, bgra: &[u8]) -> Option<Vec<u8>> {
    let _com = ComGuard::enter();
    // SAFETY: Creating standard in-process WIC imaging factory.
    let factory: IWICImagingFactory =
        unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }.ok()?;
    // SAFETY: Creating growable memory COM `IStream` owned by COM (`fDeleteOnRelease = true`).
    let stream = unsafe { CreateStreamOnHGlobal(HGLOBAL::default(), true) }.ok()?;
    // SAFETY: Creating WIC PNG encoder.
    let encoder: IWICBitmapEncoder =
        unsafe { factory.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null()) }.ok()?;
    // SAFETY: Binding encoder to in-memory `IStream`.
    unsafe { encoder.Initialize(&stream, WICBitmapEncoderNoCache) }.ok()?;

    let mut frame: Option<IWICBitmapFrameEncode> = None;
    // SAFETY: Creating single PNG frame on encoder.
    unsafe { encoder.CreateNewFrame(&raw mut frame, std::ptr::null_mut()) }.ok()?;
    let frame = frame?;
    // SAFETY: Initializing PNG frame with default encoder options.
    unsafe { frame.Initialize(None) }.ok()?;
    // SAFETY: Setting output image dimensions.
    unsafe { frame.SetSize(width, height) }.ok()?;
    let mut fmt = GUID_WICPixelFormat32bppBGRA;
    // SAFETY: Requesting 32bpp BGRA pixel format on PNG frame.
    unsafe { frame.SetPixelFormat(&raw mut fmt) }.ok()?;
    let stride = width.checked_mul(4)?;
    // SAFETY: Writing exact `stride * height` BGRA bytes into WIC PNG frame.
    unsafe { frame.WritePixels(height, stride, bgra) }.ok()?;
    // SAFETY: Committing encoded frame.
    unsafe { frame.Commit() }.ok()?;
    // SAFETY: Committing PNG container to backing `IStream`.
    unsafe { encoder.Commit() }.ok()?;

    // SAFETY: Extracting backing `HGLOBAL` from the in-memory `IStream`.
    let hglobal = unsafe { GetHGlobalFromStream(&stream) }.ok()?;
    copy_hglobal_bytes(HANDLE(hglobal.0), MAX_CLIPBOARD_IMAGE_BYTES)
}

pub(crate) fn read_clipboard_image_png() -> Option<ClipboardImagePng> {
    let guard = ClipboardGuard::open()?;
    if let Some(png_bytes) = try_read_native_png_format() {
        return Some(ClipboardImagePng {
            file_name: clipboard_timestamp_name(),
            png_bytes,
        });
    }
    // SAFETY: Checking `CF_DIB` availability while clipboard is open.
    if unsafe { IsClipboardFormatAvailable(CF_DIB) }.is_err() {
        return None;
    }
    // SAFETY: Reading `CF_DIB` handle from open clipboard.
    let handle = unsafe { GetClipboardData(CF_DIB) }.ok()?;
    let dib_bytes = copy_hglobal_bytes(handle, MAX_CLIPBOARD_IMAGE_BYTES)?;
    drop(guard);

    let (w, h, bgra) = decode_dib_to_top_down_bgra(&dib_bytes)?;
    let png_bytes = encode_bgra_to_png_wic(w, h, &bgra)?;
    Some(ClipboardImagePng {
        file_name: clipboard_timestamp_name(),
        png_bytes,
    })
}

pub(crate) fn read_clipboard_file_paths() -> Vec<PathBuf> {
    let Some(_guard) = ClipboardGuard::open() else {
        return Vec::new();
    };
    // SAFETY: Checking `CF_HDROP` availability while clipboard is open.
    if unsafe { IsClipboardFormatAvailable(CF_HDROP) }.is_err() {
        return Vec::new();
    }
    // SAFETY: Reading `CF_HDROP` handle from open clipboard.
    let Ok(handle) = (unsafe { GetClipboardData(CF_HDROP) }) else {
        return Vec::new();
    };
    let hdrop = HDROP(handle.0);
    // SAFETY: Querying number of dropped files in `HDROP`.
    let count = unsafe { DragQueryFileW(hdrop, 0xFFFF_FFFF, None) }.min(MAX_CLIPBOARD_FILES);
    let mut out = Vec::with_capacity(usize::try_from(count).unwrap_or(0));
    for idx in 0..count {
        // SAFETY: Querying required UTF-16 length for path at `idx`.
        let chars = unsafe { DragQueryFileW(hdrop, idx, None) };
        if chars == 0 {
            continue;
        }
        let mut buf = vec![0_u16; usize::try_from(chars).unwrap_or(0) + 1];
        // SAFETY: Writing UTF-16 file path into appropriately sized buffer.
        let written = unsafe { DragQueryFileW(hdrop, idx, Some(&mut buf)) };
        let len = usize::try_from(written).unwrap_or(0).min(buf.len());
        let path = PathBuf::from(String::from_utf16_lossy(&buf[..len]));
        if path.is_file() {
            out.push(path);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_dib_handles_bottom_up_32bpp_with_zero_alpha_fixup() {
        let hdr = BITMAPINFOHEADER {
            biSize: u32::try_from(std::mem::size_of::<BITMAPINFOHEADER>()).unwrap_or(40),
            biWidth: 2,
            biHeight: 2, // bottom-up
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            biSizeImage: 16,
            ..BITMAPINFOHEADER::default()
        };
        let mut buf = vec![0_u8; 40 + 16];
        // SAFETY: Writing `BITMAPINFOHEADER` bytes into local buffer of size 56.
        unsafe {
            std::ptr::write_unaligned(buf.as_mut_ptr().cast::<BITMAPINFOHEADER>(), hdr);
        }
        // Bottom row (row 1 in output): Blue pixel (B=255, G=0, R=0, A=0)
        buf[40..44].copy_from_slice(&[255, 0, 0, 0]);
        // Top row (row 0 in output): Red pixel (B=0, G=0, R=255, A=0)
        buf[48..52].copy_from_slice(&[0, 0, 255, 0]);

        let decoded = decode_dib_to_top_down_bgra(&buf);
        assert!(decoded.is_some());
        if let Some((w, h, bgra)) = decoded {
            assert_eq!((w, h), (2, 2));
            // Top-left pixel should be Red with alpha fixed up to 255
            assert_eq!(&bgra[0..4], &[0, 0, 255, 255]);
            // Bottom-left pixel should be Blue with alpha fixed up to 255
            assert_eq!(&bgra[8..12], &[255, 0, 0, 255]);
        }
    }
}
