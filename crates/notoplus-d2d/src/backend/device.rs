//! `Direct3D11` + Direct2D 1.1 + `DirectComposition` GPU device & WIC offscreen PNG renderer.

use crate::backend::painter::{DWriteCache, WallpaperDrawCtx, execute_draw_list};
use crate::backend::wallpaper_blur::{blur_rgba_to_pbgra, compute_cover_crop};
use crate::color::{Color, GlassPalette};
use crate::draw::DrawList;
use crate::error::{D2dError, D2dResult};
use crate::geom::Rect;
use notoplus_platform::{read_wallpaper_sample, read_wallpaper_sample_for_monitor, to_wide_null};
use std::path::Path;
use windows::Win32::Foundation::{GENERIC_WRITE, HWND};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
    D2D1_BITMAP_OPTIONS_NONE, D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1,
    D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE, D2D1CreateFactory, ID2D1Bitmap1, ID2D1Device,
    ID2D1DeviceContext, ID2D1Factory1, ID2D1RenderTarget,
};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION, D3D11CreateDevice, ID3D11Device,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWriteCreateFactory, IDWriteFactory,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    DXGI_ERROR_DEVICE_REMOVED, DXGI_ERROR_DEVICE_RESET, DXGI_SCALING_STRETCH,
    DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG, DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
    DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIDevice, IDXGIDevice3, IDXGIFactory2, IDXGISurface,
    IDXGISwapChain1,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_ContainerFormatPng, GUID_WICPixelFormat32bppPBGRA,
    IWICImagingFactory, WICBitmapCacheOnLoad, WICBitmapEncoderNoCache,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize,
};
use windows_core::{Interface, PCWSTR};

fn gfx_err(context: &'static str, err: impl std::fmt::Display) -> D2dError {
    D2dError::Graphics {
        context,
        detail: err.to_string(),
    }
}

fn create_d3d_device() -> D2dResult<ID3D11Device> {
    let mut device: Option<ID3D11Device> = None;
    // SAFETY: Creating hardware D3D11 BGRA-capable device into local `Option`.
    let hw = unsafe {
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            windows::Win32::Foundation::HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&raw mut device),
            None,
            None,
        )
    };
    if hw.is_ok()
        && let Some(dev) = device
    {
        return Ok(dev);
    }
    let mut warp_dev: Option<ID3D11Device> = None;
    // SAFETY: Fallback to WARP software D3D11 BGRA device if hardware adapter is unavailable.
    unsafe {
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_WARP,
            windows::Win32::Foundation::HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&raw mut warp_dev),
            None,
            None,
        )
    }
    .map_err(|e| gfx_err("D3D11CreateDevice(WARP)", e))?;
    warp_dev.ok_or_else(|| gfx_err("D3D11CreateDevice", "null device returned"))
}

fn create_d2d_and_dwrite() -> D2dResult<(ID2D1Factory1, IDWriteFactory)> {
    // SAFETY: Creating single-threaded Direct2D 1.1 factory.
    let d2d: ID2D1Factory1 = unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None) }
        .map_err(|e| gfx_err("D2D1CreateFactory", e))?;
    // SAFETY: Creating shared DirectWrite factory.
    let dwrite: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }
        .map_err(|e| gfx_err("DWriteCreateFactory", e))?;
    Ok((d2d, dwrite))
}

pub struct GpuSurface {
    pub d2d_factory: ID2D1Factory1,
    pub dwrite_cache: DWriteCache,
    d3d: ID3D11Device,
    _d2d_device: ID2D1Device,
    d2d_ctx: ID2D1DeviceContext,
    swap_chain: IDXGISwapChain1,
    _dcomp_device: IDCompositionDevice,
    _dcomp_target: IDCompositionTarget,
    _dcomp_visual: IDCompositionVisual,
    target_bitmap: Option<ID2D1Bitmap1>,
    wallpaper_bitmap: Option<(ID2D1Bitmap1, f32, f32)>,
    wallpaper_loaded: bool,
    wallpaper_monitor_key: Option<(i32, i32, i32, i32)>,
    width_px: u32,
    height_px: u32,
    scale: f32,
}

impl GpuSurface {
    /// Creates a `Direct3D11` + Direct2D + `DirectComposition` premultiplied-alpha rendering surface for `hwnd`.
    ///
    /// # Errors
    /// Returns `D2dError::Graphics` if creating GPU/DXGI/DirectComposition interfaces fails.
    pub fn create(hwnd: HWND, width_px: u32, height_px: u32, scale: f32) -> D2dResult<Self> {
        let width_px = width_px.max(1);
        let height_px = height_px.max(1);
        let d3d = create_d3d_device()?;
        let dxgi_dev: IDXGIDevice = d3d.cast().map_err(|e| gfx_err("cast IDXGIDevice", e))?;
        // SAFETY: Querying DXGI adapter from live `IDXGIDevice`.
        let adapter = unsafe { dxgi_dev.GetAdapter() }.map_err(|e| gfx_err("GetAdapter", e))?;
        // SAFETY: Querying parent `IDXGIFactory2` from live `IDXGIAdapter`.
        let dxgi_factory: IDXGIFactory2 =
            unsafe { adapter.GetParent() }.map_err(|e| gfx_err("GetParent(IDXGIFactory2)", e))?;

        let (d2d_factory, dwrite_factory) = create_d2d_and_dwrite()?;
        // SAFETY: Creating Direct2D device bound to `dxgi_dev`.
        let d2d_device = unsafe { d2d_factory.CreateDevice(&dxgi_dev) }
            .map_err(|e| gfx_err("CreateDevice", e))?;
        // SAFETY: Creating Direct2D device context.
        let d2d_ctx = unsafe { d2d_device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE) }
            .map_err(|e| gfx_err("CreateDeviceContext", e))?;

        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: width_px,
            Height: height_px,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            Stereo: false.into(),
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            Flags: 0,
        };
        // SAFETY: Creating premultiplied-alpha DXGI composition swap chain.
        let swap_chain =
            unsafe { dxgi_factory.CreateSwapChainForComposition(&dxgi_dev, &raw const desc, None) }
                .map_err(|e| gfx_err("CreateSwapChainForComposition", e))?;

        // SAFETY: Creating DirectComposition device linked to `dxgi_dev`.
        let dcomp_device: IDCompositionDevice = unsafe { DCompositionCreateDevice(&dxgi_dev) }
            .map_err(|e| gfx_err("DCompositionCreateDevice", e))?;
        // SAFETY: Binding DirectComposition target to valid live HWND.
        let dcomp_target = unsafe { dcomp_device.CreateTargetForHwnd(hwnd, true) }
            .map_err(|e| gfx_err("CreateTargetForHwnd", e))?;
        // SAFETY: Creating DirectComposition visual.
        let dcomp_visual =
            unsafe { dcomp_device.CreateVisual() }.map_err(|e| gfx_err("CreateVisual", e))?;
        // SAFETY: Assigning swap chain as visual content.
        unsafe { dcomp_visual.SetContent(&swap_chain) }.map_err(|e| gfx_err("SetContent", e))?;
        // SAFETY: Assigning root visual to DirectComposition target.
        unsafe { dcomp_target.SetRoot(&dcomp_visual) }.map_err(|e| gfx_err("SetRoot", e))?;
        // SAFETY: Committing DirectComposition visual tree.
        unsafe { dcomp_device.Commit() }.map_err(|e| gfx_err("Commit", e))?;

        let mut surface = Self {
            d2d_factory,
            dwrite_cache: DWriteCache::new(dwrite_factory),
            d3d,
            _d2d_device: d2d_device,
            d2d_ctx,
            swap_chain,
            _dcomp_device: dcomp_device,
            _dcomp_target: dcomp_target,
            _dcomp_visual: dcomp_visual,
            target_bitmap: None,
            wallpaper_bitmap: None,
            wallpaper_loaded: false,
            wallpaper_monitor_key: None,
            width_px,
            height_px,
            scale: scale.clamp(0.5, 4.0),
        };
        surface.bind_backbuffer()?;
        Ok(surface)
    }

    fn bind_backbuffer(&mut self) -> D2dResult<()> {
        // SAFETY: Acquiring swap chain buffer 0 as `IDXGISurface`.
        let dxgi_surface: IDXGISurface =
            unsafe { self.swap_chain.GetBuffer(0) }.map_err(|e| gfx_err("GetBuffer(0)", e))?;
        let dpi = 96.0 * self.scale;
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: dpi,
            dpiY: dpi,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            ..Default::default()
        };
        // SAFETY: Creating D2D target bitmap backed by swap chain surface.
        let bmp = unsafe {
            self.d2d_ctx
                .CreateBitmapFromDxgiSurface(&dxgi_surface, Some(&raw const props))
        }
        .map_err(|e| gfx_err("CreateBitmapFromDxgiSurface", e))?;
        // SAFETY: Setting backbuffer bitmap as active Direct2D target.
        unsafe { self.d2d_ctx.SetTarget(&bmp) };
        // SAFETY: Setting Direct2D DPI scale matching monitor DPI * UI zoom.
        unsafe { self.d2d_ctx.SetDpi(dpi, dpi) };
        // SAFETY: Enabling grayscale AA to prevent ClearType color fringing on frosted glass.
        unsafe {
            self.d2d_ctx
                .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        };
        self.target_bitmap = Some(bmp);
        Ok(())
    }

    /// Resizes the DXGI swap chain and updates Direct2D DPI scaling cleanly.
    ///
    /// # Errors
    /// Returns `D2dError::Graphics` if resizing or rebinding the backbuffer fails.
    pub fn resize(&mut self, width_px: u32, height_px: u32, scale: f32) -> D2dResult<()> {
        let w = width_px.max(1);
        let h = height_px.max(1);
        let clamped_scale = scale.clamp(0.5, 4.0);
        if w == self.width_px && h == self.height_px && (clamped_scale - self.scale).abs() < 1e-4 {
            return Ok(());
        }
        self.scale = clamped_scale;
        // SAFETY: Releasing current target before resizing swap chain buffers.
        unsafe { self.d2d_ctx.SetTarget(None) };
        self.target_bitmap = None;
        // SAFETY: Resizing swap chain buffers after dropping all references to backbuffer 0.
        unsafe {
            self.swap_chain.ResizeBuffers(
                2,
                w,
                h,
                DXGI_FORMAT_B8G8R8A8_UNORM,
                DXGI_SWAP_CHAIN_FLAG(0),
            )
        }
        .map_err(|e| gfx_err("ResizeBuffers", e))?;
        self.width_px = w;
        self.height_px = h;
        self.bind_backbuffer()
    }

    /// Invalidates the cached GPU-blurred desktop wallpaper so the next frame reloads it.
    pub fn invalidate_wallpaper(&mut self) {
        self.wallpaper_bitmap = None;
        self.wallpaper_loaded = false;
        self.wallpaper_monitor_key = None;
    }

    /// Releases transient DXGI/D3D11 staging buffers when the window is hidden or minimized.
    pub fn trim(&self) {
        if let Ok(dxgi3) = self.d3d.cast::<IDXGIDevice3>() {
            // SAFETY: Hinting DXGI to trim unused graphics memory while window is hidden/minimized.
            unsafe { dxgi3.Trim() };
        }
    }

    fn ensure_wallpaper_loaded(&mut self, monitor_key: Option<(i32, i32, i32, i32)>) {
        if self.wallpaper_loaded && self.wallpaper_monitor_key == monitor_key {
            return;
        }
        self.wallpaper_bitmap = None;
        self.wallpaper_loaded = true;
        self.wallpaper_monitor_key = monitor_key;
        let Some(sample) = read_wallpaper_sample_for_monitor(384, monitor_key) else {
            return;
        };
        let bgra = blur_rgba_to_pbgra(&sample.rgba, sample.width, sample.height, 14);
        if bgra.is_empty() {
            return;
        }
        let pitch = sample.width.saturating_mul(4);
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
            ..Default::default()
        };
        let size = D2D_SIZE_U {
            width: sample.width,
            height: sample.height,
        };
        // SAFETY: `bgra` has exact byte length `pitch * sample.height` matching `size` & 32bpp PBGRA.
        if let Ok(bmp) = unsafe {
            self.d2d_ctx
                .CreateBitmap(size, Some(bgra.as_ptr().cast()), pitch, &raw const props)
        } {
            #[expect(
                clippy::cast_precision_loss,
                reason = "Downsampled wallpaper dimensions <= 384 fit losslessly in f32"
            )]
            {
                self.wallpaper_bitmap = Some((bmp, sample.width as f32, sample.height as f32));
            }
        }
    }

    /// Presents one Direct2D frame. When `wallpaper_region` is `Some((mon_rect, win_rect))`,
    /// draws the screen-aligned GPU-blurred desktop wallpaper behind translucent UI glass.
    /// Returns `Ok(true)` if device-lost requires surface recreation.
    ///
    /// # Errors
    /// Returns `D2dError::Graphics` on non-recoverable present failures.
    pub fn render_frame(
        &mut self,
        draw_list: &DrawList,
        clear: Color,
        wallpaper_region: Option<(Rect, Rect)>,
    ) -> D2dResult<bool> {
        if let Some((mon_rect, _)) = wallpaper_region {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "Monitor pixel coordinates fit cleanly in i32"
            )]
            let mon_key = (
                mon_rect.x.round() as i32,
                mon_rect.y.round() as i32,
                mon_rect.right().round() as i32,
                mon_rect.bottom().round() as i32,
            );
            self.ensure_wallpaper_loaded(Some(mon_key));
        }
        let rt: ID2D1RenderTarget = self
            .d2d_ctx
            .cast()
            .map_err(|e| gfx_err("cast ID2D1RenderTarget", e))?;
        // SAFETY: Beginning Direct2D draw pass on bound swap chain backbuffer.
        unsafe { self.d2d_ctx.BeginDraw() };
        let clear_col = D2D1_COLOR_F {
            r: clear.r,
            g: clear.g,
            b: clear.b,
            a: clear.a,
        };
        // SAFETY: Clearing backbuffer before executing draw commands.
        unsafe { self.d2d_ctx.Clear(Some(&raw const clear_col)) };
        let mut wp_ctx: Option<WallpaperDrawCtx<'_>> = None;
        let wp_base_bmp: Option<windows::Win32::Graphics::Direct2D::ID2D1Bitmap> = self
            .wallpaper_bitmap
            .as_ref()
            .and_then(|(bmp, _, _)| bmp.cast().ok());
        if let (Some((mon_rect, win_rect)), Some((bmp, img_w, img_h))) =
            (wallpaper_region, &self.wallpaper_bitmap)
        {
            #[expect(
                clippy::cast_precision_loss,
                reason = "Client pixel dimensions fit cleanly in f32"
            )]
            let logical_w = (self.width_px as f32) / self.scale;
            #[expect(
                clippy::cast_precision_loss,
                reason = "Client pixel dimensions fit cleanly in f32"
            )]
            let logical_h = (self.height_px as f32) / self.scale;
            let dst = D2D_RECT_F {
                left: 0.0,
                top: 0.0,
                right: logical_w,
                bottom: logical_h,
            };
            let crop = compute_cover_crop(*img_w, *img_h, mon_rect, win_rect);
            let src = D2D_RECT_F {
                left: crop.x,
                top: crop.y,
                right: crop.right(),
                bottom: crop.bottom(),
            };
            // SAFETY: Drawing cached GPU-blurred desktop wallpaper bitmap inside BeginDraw/EndDraw.
            unsafe {
                rt.DrawBitmap(
                    bmp,
                    Some(&raw const dst),
                    1.0,
                    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    Some(&raw const src),
                );
            }
            if let Some(base_bmp) = wp_base_bmp.as_ref() {
                wp_ctx = Some(WallpaperDrawCtx {
                    bitmap: base_bmp,
                    crop,
                    viewport_w: logical_w,
                    viewport_h: logical_h,
                });
            }
        }
        execute_draw_list(
            &self.d2d_factory,
            &rt,
            &self.dwrite_cache,
            draw_list,
            wp_ctx,
        );
        // SAFETY: Ending Direct2D draw pass.
        let end_res = unsafe { self.d2d_ctx.EndDraw(None, None) };
        if let Err(err) = end_res {
            let code = err.code();
            if code == DXGI_ERROR_DEVICE_REMOVED || code == DXGI_ERROR_DEVICE_RESET {
                return Ok(true);
            }
            return Err(gfx_err("EndDraw", err));
        }
        // SAFETY: Presenting swap chain with vsync interval 1.
        let present = unsafe {
            self.swap_chain
                .Present(1, windows::Win32::Graphics::Dxgi::DXGI_PRESENT(0))
        };
        if present.is_err() {
            if present == DXGI_ERROR_DEVICE_REMOVED || present == DXGI_ERROR_DEVICE_RESET {
                return Ok(true);
            }
            return Err(gfx_err("Present", present));
        }
        Ok(false)
    }
}

struct ComScope(bool);

impl ComScope {
    fn enter() -> Self {
        // SAFETY: Initializing COM for WIC offscreen PNG rendering.
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Self(hr.is_ok())
    }
}

impl Drop for ComScope {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: Matches successful `CoInitializeEx` on this thread.
            unsafe {
                CoUninitialize();
            }
        }
    }
}

/// Renders a `DrawList` directly through Direct2D + DirectWrite into an offscreen WIC PNG file.
/// Used by `--render-smoke` visual verification at arbitrary viewport sizes and DPI scales.
///
/// # Errors
/// Returns `D2dError` if creating the Direct2D/WIC target or writing the PNG file fails.
pub fn render_draw_list_to_png(
    draw_list: &DrawList,
    palette: GlassPalette,
    logical_width: f32,
    logical_height: f32,
    dpi_scale: f32,
    out_path: &Path,
) -> D2dResult<()> {
    render_with_dwrite_to_png(
        palette,
        logical_width,
        logical_height,
        dpi_scale,
        out_path,
        |_| draw_list.clone(),
    )
}

fn load_offscreen_wallpaper_bitmap(
    rt: &ID2D1RenderTarget,
) -> Option<(windows::Win32::Graphics::Direct2D::ID2D1Bitmap, f32, f32)> {
    let sample = read_wallpaper_sample(384)?;
    let bgra = blur_rgba_to_pbgra(&sample.rgba, sample.width, sample.height, 14);
    if bgra.is_empty() {
        return None;
    }
    let pitch = sample.width.saturating_mul(4);
    let props = windows::Win32::Graphics::Direct2D::D2D1_BITMAP_PROPERTIES {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
    };
    let size = D2D_SIZE_U {
        width: sample.width,
        height: sample.height,
    };
    // SAFETY: `bgra` has exact byte length `pitch * sample.height` matching `size`.
    let bmp = unsafe { rt.CreateBitmap(size, Some(bgra.as_ptr().cast()), pitch, &raw const props) }
        .ok()?;
    #[expect(
        clippy::cast_precision_loss,
        reason = "Downsampled wallpaper dimensions <= 384 fit losslessly in f32"
    )]
    Some((bmp, sample.width as f32, sample.height as f32))
}

/// Builds a `DrawList` using real DirectWrite font measurement and renders it directly into an
/// offscreen WIC PNG file (pixel-identical text measurement to the live Direct2D window).
///
/// # Errors
/// Returns `D2dError` if creating the Direct2D/WIC target or writing the PNG file fails.
pub fn render_with_dwrite_to_png<F>(
    palette: GlassPalette,
    logical_width: f32,
    logical_height: f32,
    dpi_scale: f32,
    out_path: &Path,
    build_draw_list: F,
) -> D2dResult<()>
where
    F: FnOnce(&dyn crate::draw::TextMeasurer) -> DrawList,
{
    let _com = ComScope::enter();
    let scale = dpi_scale.clamp(0.5, 3.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Positive bounded pixel dimensions fit cleanly in u32"
    )]
    let px_w = ((logical_width.max(64.0) * scale).round() as u32).max(64);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Positive bounded pixel dimensions fit cleanly in u32"
    )]
    let px_h = ((logical_height.max(64.0) * scale).round() as u32).max(64);

    let (d2d_factory, dwrite_factory) = create_d2d_and_dwrite()?;
    let cache = DWriteCache::new(dwrite_factory);
    let draw_list = build_draw_list(&cache);

    // SAFETY: Creating standard WIC imaging factory.
    let wic: IWICImagingFactory =
        unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
            .map_err(|e| gfx_err("CoCreateInstance(WIC)", e))?;
    // SAFETY: Creating offscreen 32bpp PBGRA WIC bitmap.
    let wic_bmp = unsafe {
        wic.CreateBitmap(
            px_w,
            px_h,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapCacheOnLoad,
        )
    }
    .map_err(|e| gfx_err("WIC CreateBitmap", e))?;

    let dpi = 96.0 * scale;
    let rt_props = D2D1_RENDER_TARGET_PROPERTIES {
        r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: dpi,
        dpiY: dpi,
        ..Default::default()
    };
    // SAFETY: Creating Direct2D WIC bitmap render target.
    let rt: ID2D1RenderTarget =
        unsafe { d2d_factory.CreateWicBitmapRenderTarget(&wic_bmp, &raw const rt_props) }
            .map_err(|e| gfx_err("CreateWicBitmapRenderTarget", e))?;
    // SAFETY: Setting grayscale AA matching live glass window rendering.
    unsafe { rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE) };

    // Paint actual blurred desktop wallpaper (or rich fallback gradient) behind translucent glass.
    let mut bg = DrawList::new();
    let vp = Rect::new(0.0, 0.0, logical_width, logical_height);
    let (wp_top, wp_bot) = if palette.is_dark {
        (Color::rgb_u8(28, 38, 66), Color::rgb_u8(54, 34, 62))
    } else {
        (Color::rgb_u8(198, 214, 240), Color::rgb_u8(228, 206, 224))
    };
    bg.fill_gradient(vp, 0.0, wp_top, wp_bot);
    let wp_bmp = load_offscreen_wallpaper_bitmap(&rt);

    // SAFETY: Beginning Direct2D draw pass on offscreen WIC target.
    unsafe { rt.BeginDraw() };
    let offscreen_wp_ctx = if let Some((bmp, img_w, img_h)) = &wp_bmp {
        let dst = D2D_RECT_F {
            left: 0.0,
            top: 0.0,
            right: logical_width,
            bottom: logical_height,
        };
        let crop = compute_cover_crop(*img_w, *img_h, vp, vp);
        let src = D2D_RECT_F {
            left: crop.x,
            top: crop.y,
            right: crop.right(),
            bottom: crop.bottom(),
        };
        // SAFETY: Drawing real blurred desktop wallpaper onto offscreen WIC target.
        unsafe {
            rt.DrawBitmap(
                bmp,
                Some(&raw const dst),
                1.0,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                Some(&raw const src),
            );
        }
        Some(WallpaperDrawCtx {
            bitmap: bmp,
            crop,
            viewport_w: logical_width,
            viewport_h: logical_height,
        })
    } else {
        execute_draw_list(&d2d_factory, &rt, &cache, &bg, None);
        None
    };
    execute_draw_list(&d2d_factory, &rt, &cache, &draw_list, offscreen_wp_ctx);
    // SAFETY: Ending Direct2D draw pass on offscreen WIC target.
    unsafe { rt.EndDraw(None, None) }.map_err(|e| gfx_err("WIC EndDraw", e))?;

    if let Some(parent) = out_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let out_w = to_wide_null(&out_path.to_string_lossy());
    // SAFETY: Creating WIC output file stream.
    let stream = unsafe { wic.CreateStream() }.map_err(|e| D2dError::ImageExport(e.to_string()))?;
    // SAFETY: Opening output file stream for PNG write.
    unsafe { stream.InitializeFromFilename(PCWSTR(out_w.as_ptr()), GENERIC_WRITE.0) }
        .map_err(|e| D2dError::ImageExport(e.to_string()))?;
    // SAFETY: Creating PNG bitmap encoder.
    let encoder = unsafe { wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null()) }
        .map_err(|e| D2dError::ImageExport(e.to_string()))?;
    // SAFETY: Binding PNG encoder to output file stream.
    unsafe { encoder.Initialize(&stream, WICBitmapEncoderNoCache) }
        .map_err(|e| D2dError::ImageExport(e.to_string()))?;

    let mut frame = None;
    // SAFETY: Creating new PNG frame.
    unsafe { encoder.CreateNewFrame(&raw mut frame, std::ptr::null_mut()) }
        .map_err(|e| D2dError::ImageExport(e.to_string()))?;
    let frame = frame.ok_or_else(|| D2dError::ImageExport("null PNG frame".to_string()))?;
    // SAFETY: Initializing PNG frame encoder.
    unsafe { frame.Initialize(None) }.map_err(|e| D2dError::ImageExport(e.to_string()))?;
    // SAFETY: Configuring PNG output pixel dimensions.
    unsafe { frame.SetSize(px_w, px_h) }.map_err(|e| D2dError::ImageExport(e.to_string()))?;
    // SAFETY: Copying WIC bitmap pixels into PNG frame.
    unsafe { frame.WriteSource(&wic_bmp, std::ptr::null()) }
        .map_err(|e| D2dError::ImageExport(e.to_string()))?;
    // SAFETY: Committing PNG frame.
    unsafe { frame.Commit() }.map_err(|e| D2dError::ImageExport(e.to_string()))?;
    // SAFETY: Finalizing PNG stream.
    unsafe { encoder.Commit() }.map_err(|e| D2dError::ImageExport(e.to_string()))?;
    Ok(())
}
