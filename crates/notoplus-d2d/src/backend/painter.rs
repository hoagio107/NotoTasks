//! Direct2D + DirectWrite command list executor with format caching and OpenType `tnum`.

use crate::color::Color;
use crate::draw::{DrawCmd, DrawList, FontWeight, TextAlign, TextMeasurer, TextStyle};
use crate::error::{D2dError, D2dResult};
use crate::geom::{Point, Rect};
use notoplus_platform::to_wide_null;
use parking_lot::Mutex;
use std::collections::HashMap;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_F, D2D_SIZE_U, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F,
    D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN, D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_LARGE, D2D1_ARC_SIZE_SMALL,
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BITMAP_PROPERTIES, D2D1_CAP_STYLE_ROUND,
    D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP, D2D1_GAMMA_2_2, D2D1_LAYER_OPTIONS_NONE,
    D2D1_LAYER_PARAMETERS, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_ROUNDED_RECT,
    D2D1_STROKE_STYLE_PROPERTIES, D2D1_SWEEP_DIRECTION_CLOCKWISE, ID2D1Bitmap, ID2D1Factory,
    ID2D1Factory1, ID2D1RenderTarget, ID2D1SolidColorBrush, ID2D1StrokeStyle,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_FEATURE, DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
    DWRITE_TEXT_RANGE, DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP, DWriteCreateFactory, IDWriteFactory,
    IDWriteTextFormat, IDWriteTextLayout, IDWriteTypography,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows_core::Interface;
use windows_core::{BOOL, PCWSTR};
use windows_numerics::Vector2;

const UI_FONT_FAMILY: &str = "Segoe UI Variable Text";
const UI_FONT_FALLBACK: &str = "Segoe UI";
const ICON_FONT_WIN11: &str = "Segoe Fluent Icons";
const ICON_FONT_WIN10: &str = "Segoe MDL2 Assets";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct FormatKey {
    is_icon: bool,
    weight: FontWeight,
    size_tenths: u32,
    align: TextAlign,
    wrap: bool,
}

fn d2d_color(c: Color) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: c.r,
        g: c.g,
        b: c.b,
        a: c.a,
    }
}

fn d2d_rect(r: Rect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r.x,
        top: r.y,
        right: r.right(),
        bottom: r.bottom(),
    }
}

fn d2d_point(p: Point) -> Vector2 {
    Vector2 { X: p.x, Y: p.y }
}

fn font_exists(dwrite: &IDWriteFactory, family: &str) -> bool {
    let mut collection = None;
    // SAFETY: Queries system font collection into local `Option`.
    if unsafe { dwrite.GetSystemFontCollection(&raw mut collection, false) }.is_err() {
        return false;
    }
    let Some(coll) = collection else {
        return false;
    };
    let name_w = to_wide_null(family);
    let mut index = 0_u32;
    let mut exists = BOOL(0);
    // SAFETY: `name_w` is NUL-terminated UTF-16 and output pointers are local stack variables.
    let ok =
        unsafe { coll.FindFamilyName(PCWSTR(name_w.as_ptr()), &raw mut index, &raw mut exists) };
    ok.is_ok() && exists.as_bool()
}

const MAX_CACHED_THUMB_BITMAPS: usize = 64;

type CachedThumbEntry = Option<(ID2D1Bitmap, f32, f32)>;

pub struct DWriteCache {
    dwrite: IDWriteFactory,
    ui_font: &'static str,
    icon_font: &'static str,
    formats: Mutex<HashMap<FormatKey, IDWriteTextFormat>>,
    tnum_typography: Option<IDWriteTypography>,
    thumb_bitmaps: Mutex<HashMap<(usize, String), CachedThumbEntry>>,
}

impl DWriteCache {
    /// Creates a standalone DirectWrite text measurer for accurate caret/selection hit-testing.
    ///
    /// # Errors
    /// Returns `D2dError::Graphics` if DirectWrite factory creation fails.
    pub fn create_standalone() -> D2dResult<Self> {
        // SAFETY: Creating shared DirectWrite factory for text measurement.
        let dwrite: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }
            .map_err(|e| D2dError::Graphics {
                context: "DWriteCreateFactory",
                detail: e.to_string(),
            })?;
        Ok(Self::new(dwrite))
    }

    #[must_use]
    pub fn new(dwrite: IDWriteFactory) -> Self {
        let ui_font = if font_exists(&dwrite, UI_FONT_FAMILY) {
            UI_FONT_FAMILY
        } else {
            UI_FONT_FALLBACK
        };
        let icon_font = if font_exists(&dwrite, ICON_FONT_WIN11) {
            ICON_FONT_WIN11
        } else {
            ICON_FONT_WIN10
        };
        // SAFETY: Creating DirectWrite typography object for OpenType tabular figures.
        let tnum = unsafe { dwrite.CreateTypography() }.ok().inspect(|t| {
            let feat = DWRITE_FONT_FEATURE {
                nameTag: DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES,
                parameter: 1,
            };
            // SAFETY: Adding single valid `tnum` OpenType feature to newly created typography.
            let _ = unsafe { t.AddFontFeature(feat) };
        });
        Self {
            dwrite,
            ui_font,
            icon_font,
            formats: Mutex::new(HashMap::new()),
            tnum_typography: tnum,
            thumb_bitmaps: Mutex::new(HashMap::new()),
        }
    }

    fn thumb_bitmap_for(
        &self,
        rt: &ID2D1RenderTarget,
        path: &str,
    ) -> Option<(ID2D1Bitmap, f32, f32)> {
        let rt_key = rt.as_raw() as usize;
        let cache_key = (rt_key, path.to_string());
        if let Some(existing) = self.thumb_bitmaps.lock().get(&cache_key) {
            return existing.clone();
        }
        let decoded = notoplus_platform::read_image_thumbnail_rgba(std::path::Path::new(path), 96)
            .and_then(|sample| {
                let mut pbgra = vec![0_u8; sample.rgba.len()];
                for (src, dst) in sample
                    .rgba
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(pbgra.as_chunks_mut::<4>().0.iter_mut())
                {
                    let a = u16::from(src[3]);
                    dst[0] = u8::try_from((u16::from(src[2]) * a + 127) / 255).unwrap_or(src[2]);
                    dst[1] = u8::try_from((u16::from(src[1]) * a + 127) / 255).unwrap_or(src[1]);
                    dst[2] = u8::try_from((u16::from(src[0]) * a + 127) / 255).unwrap_or(src[0]);
                    dst[3] = src[3];
                }
                let props = D2D1_BITMAP_PROPERTIES {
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
                let pitch = sample.width.saturating_mul(4);
                // SAFETY: `pbgra` has exact size `pitch * height` premultiplied BGRA pixels for `rt`.
                let bmp = unsafe {
                    rt.CreateBitmap(size, Some(pbgra.as_ptr().cast()), pitch, &raw const props)
                }
                .ok()?;
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "Thumbnail dimensions are <= 96px"
                )]
                Some((bmp, sample.width as f32, sample.height as f32))
            });
        let mut guard = self.thumb_bitmaps.lock();
        if guard.len() >= MAX_CACHED_THUMB_BITMAPS {
            guard.clear();
        }
        guard.insert(cache_key, decoded.clone());
        decoded
    }

    fn format_for(&self, key: FormatKey) -> Option<IDWriteTextFormat> {
        let cached = self.formats.lock().get(&key).cloned();
        if let Some(existing) = cached {
            return Some(existing);
        }
        let fam = if key.is_icon {
            self.icon_font
        } else {
            self.ui_font
        };
        let fam_w = to_wide_null(fam);
        let locale_w = to_wide_null("");
        #[expect(
            clippy::cast_precision_loss,
            reason = "Font size tenths are always small (< 2000)"
        )]
        let size = (key.size_tenths as f32) / 10.0;
        let weight = DWRITE_FONT_WEIGHT(i32::try_from(key.weight.to_dwrite_u32()).unwrap_or(400));
        // SAFETY: Creating DirectWrite text format with valid NUL-terminated UTF-16 family/locale.
        let fmt = unsafe {
            self.dwrite.CreateTextFormat(
                PCWSTR(fam_w.as_ptr()),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size.max(6.0),
                PCWSTR(locale_w.as_ptr()),
            )
        }
        .ok()?;

        let text_align = match key.align {
            TextAlign::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
            TextAlign::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
            TextAlign::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
        };
        // SAFETY: Configuring alignment on freshly created `IDWriteTextFormat`.
        let _ = unsafe { fmt.SetTextAlignment(text_align) };
        let para_align = if key.wrap {
            DWRITE_PARAGRAPH_ALIGNMENT_NEAR
        } else {
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER
        };
        // SAFETY: Configuring paragraph alignment on freshly created `IDWriteTextFormat`.
        let _ = unsafe { fmt.SetParagraphAlignment(para_align) };
        let wrap = if key.wrap {
            DWRITE_WORD_WRAPPING_WRAP
        } else {
            DWRITE_WORD_WRAPPING_NO_WRAP
        };
        // SAFETY: Configuring word wrapping mode on freshly created `IDWriteTextFormat`.
        let _ = unsafe { fmt.SetWordWrapping(wrap) };
        if !key.wrap && !key.is_icon {
            // SAFETY: Creating standard ellipsis trimming sign for single-line truncation.
            if let Ok(sign) = unsafe { self.dwrite.CreateEllipsisTrimmingSign(&fmt) } {
                let trim = DWRITE_TRIMMING {
                    granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                    delimiter: 0,
                    delimiterCount: 0,
                };
                // SAFETY: Applying ellipsis trimming to single-line text format.
                let _ = unsafe { fmt.SetTrimming(&raw const trim, &sign) };
            }
        }
        self.formats.lock().insert(key, fmt.clone());
        Some(fmt)
    }

    fn create_layout(
        &self,
        text: &str,
        fmt: &IDWriteTextFormat,
        max_w: f32,
        max_h: f32,
        tabular: bool,
        strikethrough: bool,
    ) -> Option<IDWriteTextLayout> {
        let utf16: Vec<u16> = text.encode_utf16().collect();
        // SAFETY: `utf16` slice is valid UTF-16 and `fmt` is a live `IDWriteTextFormat`.
        let layout = unsafe {
            self.dwrite
                .CreateTextLayout(&utf16, fmt, max_w.max(1.0), max_h.max(1.0))
        }
        .ok()?;
        let len = u32::try_from(utf16.len()).unwrap_or(u32::MAX);
        let range = DWRITE_TEXT_RANGE {
            startPosition: 0,
            length: len,
        };
        if tabular && let Some(typo) = &self.tnum_typography {
            // SAFETY: Applying OpenType `tnum` typography over valid UTF-16 length.
            let _ = unsafe { layout.SetTypography(typo, range) };
        }
        if strikethrough {
            // SAFETY: Applying strikethrough over valid UTF-16 range.
            let _ = unsafe { layout.SetStrikethrough(true, range) };
        }
        Some(layout)
    }
}

fn size_to_tenths(size: f32) -> u32 {
    let clamped = if size.is_finite() {
        size.clamp(6.0, 200.0)
    } else {
        13.0
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Clamped font size * 10 fits safely in 60..=2000"
    )]
    {
        (clamped * 10.0).round() as u32
    }
}

impl TextMeasurer for DWriteCache {
    fn measure_width(&self, text: &str, size: f32, weight: FontWeight, tabular: bool) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let key = FormatKey {
            is_icon: false,
            weight,
            size_tenths: size_to_tenths(size),
            align: TextAlign::Left,
            wrap: false,
        };
        let Some(fmt) = self.format_for(key) else {
            return 0.0;
        };
        let Some(layout) = self.create_layout(text, &fmt, 10_000.0, 200.0, tabular, false) else {
            return 0.0;
        };
        let mut metrics = windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_METRICS::default();
        // SAFETY: Writing DirectWrite metrics into local stack struct.
        if unsafe { layout.GetMetrics(&raw mut metrics) }.is_err() {
            return 0.0;
        }
        metrics.widthIncludingTrailingWhitespace
    }
}

fn set_brush(brush: &ID2D1SolidColorBrush, color: Color) {
    let col = d2d_color(color);
    // SAFETY: Updating color on a reusable Direct2D solid color brush.
    unsafe { brush.SetColor(&raw const col) };
}

fn solid_brush(rt: &ID2D1RenderTarget, color: Color) -> Option<ID2D1SolidColorBrush> {
    let col = d2d_color(color);
    // SAFETY: Creating Direct2D solid color brush on live render target.
    unsafe { rt.CreateSolidColorBrush(&raw const col, None) }.ok()
}

fn round_stroke_style(factory: &ID2D1Factory1) -> Option<ID2D1StrokeStyle> {
    let props = D2D1_STROKE_STYLE_PROPERTIES {
        startCap: D2D1_CAP_STYLE_ROUND,
        endCap: D2D1_CAP_STYLE_ROUND,
        ..Default::default()
    };
    // SAFETY: Creating stroke style with rounded caps on base `ID2D1Factory`.
    unsafe { ID2D1Factory::CreateStrokeStyle(factory, &raw const props, None) }.ok()
}

#[expect(
    clippy::too_many_arguments,
    reason = "Direct2D arc helper requires center, radius, stroke, angles, and brush"
)]
fn draw_arc_segment(
    factory: &ID2D1Factory1,
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    center: Point,
    radius: f32,
    stroke: f32,
    start_deg: f32,
    sweep_deg: f32,
    color: Color,
    style: Option<&ID2D1StrokeStyle>,
) {
    let sweep = sweep_deg.clamp(0.0, 359.5);
    if sweep <= 0.1 {
        return;
    }
    set_brush(brush, color);
    // SAFETY: Creating path geometry on live Direct2D factory.
    let Ok(geo) = (unsafe { factory.CreatePathGeometry() }) else {
        return;
    };
    // SAFETY: Opening geometry sink to record single circular arc segment.
    let Ok(sink) = (unsafe { geo.Open() }) else {
        return;
    };
    let s_rad = start_deg.to_radians();
    let e_rad = (start_deg + sweep).to_radians();
    let start_pt = Vector2 {
        X: center.x + radius * s_rad.cos(),
        Y: center.y + radius * s_rad.sin(),
    };
    let end_pt = Vector2 {
        X: center.x + radius * e_rad.cos(),
        Y: center.y + radius * e_rad.sin(),
    };
    let arc = D2D1_ARC_SEGMENT {
        point: end_pt,
        size: D2D_SIZE_F {
            width: radius,
            height: radius,
        },
        rotationAngle: 0.0,
        sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
        arcSize: if sweep > 180.0 {
            D2D1_ARC_SIZE_LARGE
        } else {
            D2D1_ARC_SIZE_SMALL
        },
    };
    // SAFETY: Recording hollow figure start on open geometry sink.
    unsafe { sink.BeginFigure(start_pt, D2D1_FIGURE_BEGIN_HOLLOW) };
    // SAFETY: Recording arc segment on open geometry sink.
    unsafe { sink.AddArc(&raw const arc) };
    // SAFETY: Ending open figure on geometry sink.
    unsafe { sink.EndFigure(D2D1_FIGURE_END_OPEN) };
    // SAFETY: Closing geometry sink before drawing.
    if unsafe { sink.Close() }.is_ok() {
        // SAFETY: Drawing closed path geometry onto live render target.
        unsafe { rt.DrawGeometry(&geo, brush, stroke, style) };
    }
}

fn vertical_gradient_brush(
    rt: &ID2D1RenderTarget,
    rect: Rect,
    top: Color,
    bottom: Color,
) -> Option<windows::Win32::Graphics::Direct2D::ID2D1LinearGradientBrush> {
    let stops = [
        D2D1_GRADIENT_STOP {
            position: 0.0,
            color: d2d_color(top),
        },
        D2D1_GRADIENT_STOP {
            position: 1.0,
            color: d2d_color(bottom),
        },
    ];
    // SAFETY: Creating gradient stop collection from local 2-stop array.
    let collection =
        unsafe { rt.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) }
            .ok()?;
    let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
        startPoint: Vector2 {
            X: rect.x,
            Y: rect.y,
        },
        endPoint: Vector2 {
            X: rect.x,
            Y: rect.bottom(),
        },
    };
    // SAFETY: Creating vertical linear gradient brush from valid stop collection.
    unsafe { rt.CreateLinearGradientBrush(&raw const props, None, &collection) }.ok()
}

fn draw_gradient_rect(rt: &ID2D1RenderTarget, rect: Rect, radius: f32, top: Color, bottom: Color) {
    let Some(brush) = vertical_gradient_brush(rt, rect, top, bottom) else {
        return;
    };
    let rr = D2D1_ROUNDED_RECT {
        rect: d2d_rect(rect),
        radiusX: radius,
        radiusY: radius,
    };
    // SAFETY: Filling rounded rectangle with live gradient brush.
    unsafe { rt.FillRoundedRectangle(&raw const rr, &brush) };
}

fn draw_gradient_stroke_rect(
    rt: &ID2D1RenderTarget,
    rect: Rect,
    radius: f32,
    width: f32,
    top: Color,
    bottom: Color,
) {
    let Some(brush) = vertical_gradient_brush(rt, rect, top, bottom) else {
        return;
    };
    let inset = width * 0.5;
    let rr = D2D1_ROUNDED_RECT {
        rect: d2d_rect(rect.inset(inset, inset)),
        radiusX: (radius - inset).max(0.0),
        radiusY: (radius - inset).max(0.0),
    };
    // SAFETY: Stroking rounded rectangle with live vertical gradient brush (single 0.5px inset).
    unsafe { rt.DrawRoundedRectangle(&raw const rr, &brush, width, None) };
}

fn draw_text_cmd(
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    cache: &DWriteCache,
    rect: Rect,
    text: &str,
    style: TextStyle,
) {
    let key = FormatKey {
        is_icon: false,
        weight: style.weight,
        size_tenths: size_to_tenths(style.size),
        align: style.align,
        wrap: style.wrap,
    };
    let Some(fmt) = cache.format_for(key) else {
        return;
    };
    let Some(layout) = cache.create_layout(
        text,
        &fmt,
        rect.w,
        rect.h,
        style.tabular,
        style.strikethrough,
    ) else {
        return;
    };
    set_brush(brush, style.color);
    let origin = Vector2 {
        X: rect.x,
        Y: rect.y,
    };
    // SAFETY: Drawing DirectWrite text layout onto live Direct2D render target.
    unsafe {
        rt.DrawTextLayout(
            origin,
            &layout,
            brush,
            windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_CLIP,
        );
    };
}

fn draw_icon_cmd(
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    cache: &DWriteCache,
    rect: Rect,
    glyph: &str,
    size: f32,
    color: Color,
) {
    let key = FormatKey {
        is_icon: true,
        weight: FontWeight::Regular,
        size_tenths: size_to_tenths(size),
        align: TextAlign::Center,
        wrap: false,
    };
    let Some(fmt) = cache.format_for(key) else {
        return;
    };
    let Some(layout) = cache.create_layout(glyph, &fmt, rect.w, rect.h, false, false) else {
        return;
    };
    set_brush(brush, color);
    let origin = Vector2 {
        X: rect.x,
        Y: rect.y,
    };
    // SAFETY: Drawing icon glyph layout onto live Direct2D render target.
    unsafe {
        rt.DrawTextLayout(
            origin,
            &layout,
            brush,
            windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_NONE,
        );
    };
}

fn draw_shadow_layers(
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    rect: Rect,
    radius: f32,
    spread: f32,
    offset_y: f32,
    color: Color,
) {
    for step in 1..=3_u8 {
        let f = f32::from(step) / 3.0;
        let pad = spread * f;
        let layer_r = Rect::new(
            rect.x - pad * 0.5,
            rect.y + offset_y * f - pad * 0.25,
            rect.w + pad,
            rect.h + pad,
        );
        let alpha = color.a * (0.45 * (1.0 - f * 0.65));
        set_brush(brush, color.alpha(alpha));
        let rr = D2D1_ROUNDED_RECT {
            rect: d2d_rect(layer_r),
            radiusX: radius + pad * 0.4,
            radiusY: radius + pad * 0.4,
        };
        // SAFETY: Drawing soft stacked rounded shadow layer on live render target.
        unsafe { rt.FillRoundedRectangle(&raw const rr, brush) };
    }
}

/// Cached GPU-blurred desktop wallpaper context used to paint frosted popover backdrops aligned
/// with the main window's wallpaper coordinates (preventing text bleed-through from lower layers).
#[derive(Clone, Copy)]
pub struct WallpaperDrawCtx<'a> {
    pub bitmap: &'a ID2D1Bitmap,
    pub crop: Rect,
    pub viewport_w: f32,
    pub viewport_h: f32,
}

fn draw_rotated_ellipse(
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    center: Point,
    rx: f32,
    ry: f32,
    angle_deg: f32,
    fill: Color,
) {
    let mut prev = windows_numerics::Matrix3x2::identity();
    // SAFETY: Reading current render-target transform into local `Matrix3x2`.
    unsafe { rt.GetTransform(&raw mut prev) };
    let rad = angle_deg.to_radians();
    let (s, c) = rad.sin_cos();
    let rot = windows_numerics::Matrix3x2 {
        M11: c,
        M12: s,
        M21: -s,
        M22: c,
        M31: center.x - center.x * c + center.y * s,
        M32: center.y - center.x * s - center.y * c,
    };
    // SAFETY: Applying rotation transform around `center` for vector ellipse draw.
    unsafe { rt.SetTransform(&raw const rot) };
    set_brush(brush, fill);
    let ellipse = D2D1_ELLIPSE {
        point: d2d_point(center),
        radiusX: rx,
        radiusY: ry,
    };
    // SAFETY: Filling rotated ellipse on live Direct2D render target.
    unsafe { rt.FillEllipse(&raw const ellipse, brush) };
    // SAFETY: Restoring previous render-target transform.
    unsafe { rt.SetTransform(&raw const prev) };
}

fn draw_wallpaper_backdrop_cmd(
    factory: &ID2D1Factory1,
    rt: &ID2D1RenderTarget,
    wp: WallpaperDrawCtx<'_>,
    rect: Rect,
    radius: f32,
) {
    let vw = wp.viewport_w.max(1.0);
    let vh = wp.viewport_h.max(1.0);
    let u0 = (rect.x / vw).clamp(0.0, 1.0);
    let v0 = (rect.y / vh).clamp(0.0, 1.0);
    let u1 = (rect.right() / vw).clamp(0.0, 1.0);
    let v1 = (rect.bottom() / vh).clamp(0.0, 1.0);
    let src = D2D_RECT_F {
        left: wp.crop.x + wp.crop.w * u0,
        top: wp.crop.y + wp.crop.h * v0,
        right: wp.crop.x + wp.crop.w * u1,
        bottom: wp.crop.y + wp.crop.h * v1,
    };
    let dst = d2d_rect(rect);
    let mut local_clips = Vec::with_capacity(1);
    push_clip_cmd(factory, rt, rect, radius, &mut local_clips);
    // SAFETY: Drawing screen-aligned blurred desktop wallpaper slice clipped inside popover rect.
    unsafe {
        rt.DrawBitmap(
            wp.bitmap,
            Some(&raw const dst),
            1.0,
            D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
            Some(&raw const src),
        );
    }
    if let Some(is_layer) = local_clips.pop() {
        if is_layer {
            // SAFETY: Popping rounded clip layer pushed immediately above.
            unsafe { rt.PopLayer() };
        } else {
            // SAFETY: Popping axis-aligned clip pushed immediately above.
            unsafe { rt.PopAxisAlignedClip() };
        }
    }
}

/// Executes all primitives in `draw_list` onto an active `ID2D1RenderTarget` between `BeginDraw`/`EndDraw`.
pub fn execute_draw_list(
    factory: &ID2D1Factory1,
    rt: &ID2D1RenderTarget,
    cache: &DWriteCache,
    draw_list: &DrawList,
    wp_ctx: Option<WallpaperDrawCtx<'_>>,
) {
    let Some(brush) = solid_brush(rt, Color::WHITE) else {
        return;
    };
    let round_cap = round_stroke_style(factory);
    let mut clip_is_layer: Vec<bool> = Vec::new();
    for cmd in draw_list.commands() {
        execute_single_cmd(
            factory,
            rt,
            &brush,
            cache,
            round_cap.as_ref(),
            wp_ctx,
            &mut clip_is_layer,
            cmd,
        );
    }
    while let Some(is_layer) = clip_is_layer.pop() {
        if is_layer {
            // SAFETY: Unwinding any unclosed rounded layer clip before EndDraw.
            unsafe { rt.PopLayer() };
        } else {
            // SAFETY: Unwinding any unclosed axis-aligned clip before EndDraw.
            unsafe { rt.PopAxisAlignedClip() };
        }
    }
}

fn draw_circle_cmd(
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    center: Point,
    radius: f32,
    fill: Option<Color>,
    stroke: Option<(f32, Color)>,
) {
    let ellipse = D2D1_ELLIPSE {
        point: d2d_point(center),
        radiusX: radius,
        radiusY: radius,
    };
    if let Some(col) = fill {
        set_brush(brush, col);
        // SAFETY: Filling ellipse on live render target.
        unsafe { rt.FillEllipse(&raw const ellipse, brush) };
    }
    if let Some((w, col)) = stroke {
        set_brush(brush, col);
        // SAFETY: Stroking ellipse on live render target.
        unsafe { rt.DrawEllipse(&raw const ellipse, brush, w, None) };
    }
}

fn execute_single_cmd(
    factory: &ID2D1Factory1,
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    cache: &DWriteCache,
    round_cap: Option<&ID2D1StrokeStyle>,
    wp_ctx: Option<WallpaperDrawCtx<'_>>,
    clip_is_layer: &mut Vec<bool>,
    cmd: &DrawCmd,
) {
    match cmd {
        DrawCmd::FillRect {
            rect,
            radius,
            color,
        } => {
            set_brush(brush, *color);
            let rr = D2D1_ROUNDED_RECT {
                rect: d2d_rect(*rect),
                radiusX: *radius,
                radiusY: *radius,
            };
            // SAFETY: Filling rounded rectangle on live render target.
            unsafe { rt.FillRoundedRectangle(&raw const rr, brush) };
        }
        DrawCmd::StrokeRect {
            rect,
            radius,
            width,
            color,
        } => {
            set_brush(brush, *color);
            let inset = *width * 0.5;
            let rr = D2D1_ROUNDED_RECT {
                rect: d2d_rect(rect.inset(inset, inset)),
                radiusX: (*radius - inset).max(0.0),
                radiusY: (*radius - inset).max(0.0),
            };
            // SAFETY: Stroking rounded rectangle on live render target.
            unsafe { rt.DrawRoundedRectangle(&raw const rr, brush, *width, None) };
        }
        DrawCmd::FillLinearGradient {
            rect,
            radius,
            top,
            bottom,
        } => draw_gradient_rect(rt, *rect, *radius, *top, *bottom),
        DrawCmd::StrokeLinearGradient {
            rect,
            radius,
            width,
            top,
            bottom,
        } => draw_gradient_stroke_rect(rt, *rect, *radius, *width, *top, *bottom),
        DrawCmd::Shadow {
            rect,
            radius,
            spread,
            offset_y,
            color,
        } => draw_shadow_layers(rt, brush, *rect, *radius, *spread, *offset_y, *color),
        DrawCmd::Line { a, b, width, color } => {
            set_brush(brush, *color);
            // SAFETY: Drawing line segment on live render target.
            unsafe { rt.DrawLine(d2d_point(*a), d2d_point(*b), brush, *width, None) };
        }
        DrawCmd::Circle {
            center,
            radius,
            fill,
            stroke,
        } => draw_circle_cmd(rt, brush, *center, *radius, *fill, *stroke),
        DrawCmd::Ellipse {
            center,
            rx,
            ry,
            angle_deg,
            fill,
        } => draw_rotated_ellipse(rt, brush, *center, *rx, *ry, *angle_deg, *fill),
        DrawCmd::WallpaperBackdrop { rect, radius } => {
            if let Some(wp) = wp_ctx {
                draw_wallpaper_backdrop_cmd(factory, rt, wp, *rect, *radius);
            }
        }
        DrawCmd::RingArc {
            center,
            radius,
            stroke,
            start_deg,
            sweep_deg,
            color,
            track,
            track_sweep_deg,
        } => {
            if let Some(track_col) = track {
                let ts = (*track_sweep_deg).max(*sweep_deg);
                draw_arc_segment(
                    factory, rt, brush, *center, *radius, *stroke, *start_deg, ts, *track_col,
                    round_cap,
                );
            }
            draw_arc_segment(
                factory, rt, brush, *center, *radius, *stroke, *start_deg, *sweep_deg, *color,
                round_cap,
            );
        }
        DrawCmd::Text { rect, text, style } => {
            draw_text_cmd(rt, brush, cache, *rect, text, *style);
        }
        DrawCmd::Icon {
            rect,
            glyph,
            size,
            color,
        } => draw_icon_cmd(rt, brush, cache, *rect, glyph, *size, *color),
        DrawCmd::ImageFile { rect, radius, path } => {
            draw_image_file_cmd(factory, rt, cache, *rect, *radius, path);
        }
        DrawCmd::PushClip { rect, radius } => {
            push_clip_cmd(factory, rt, *rect, *radius, clip_is_layer);
        }
        DrawCmd::PopClip => {
            if let Some(is_layer) = clip_is_layer.pop() {
                if is_layer {
                    // SAFETY: Popping rounded clip layer pushed earlier in this frame.
                    unsafe { rt.PopLayer() };
                } else {
                    // SAFETY: Popping axis-aligned clip pushed earlier in this frame.
                    unsafe { rt.PopAxisAlignedClip() };
                }
            }
        }
    }
}

fn draw_image_file_cmd(
    factory: &ID2D1Factory1,
    rt: &ID2D1RenderTarget,
    cache: &DWriteCache,
    rect: Rect,
    radius: f32,
    path: &str,
) {
    let Some((bmp, src_w, src_h)) = cache.thumb_bitmap_for(rt, path) else {
        return;
    };
    let dst_aspect = (rect.w / rect.h.max(1.0)).max(0.01);
    let src_aspect = (src_w / src_h.max(1.0)).max(0.01);
    let src = if src_aspect > dst_aspect {
        let crop_w = src_h * dst_aspect;
        let x0 = (src_w - crop_w) * 0.5;
        D2D_RECT_F {
            left: x0,
            top: 0.0,
            right: x0 + crop_w,
            bottom: src_h,
        }
    } else {
        let crop_h = src_w / dst_aspect;
        let y0 = (src_h - crop_h) * 0.5;
        D2D_RECT_F {
            left: 0.0,
            top: y0,
            right: src_w,
            bottom: y0 + crop_h,
        }
    };
    let dst = d2d_rect(rect);
    let mut local_clips = Vec::with_capacity(1);
    push_clip_cmd(factory, rt, rect, radius, &mut local_clips);
    // SAFETY: Drawing cached center-cropped thumbnail bitmap onto live Direct2D render target.
    unsafe {
        rt.DrawBitmap(
            &bmp,
            Some(&raw const dst),
            1.0,
            D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
            Some(&raw const src),
        );
    }
    if let Some(is_layer) = local_clips.pop() {
        if is_layer {
            // SAFETY: Popping rounded clip layer pushed immediately above.
            unsafe { rt.PopLayer() };
        } else {
            // SAFETY: Popping axis-aligned clip pushed immediately above.
            unsafe { rt.PopAxisAlignedClip() };
        }
    }
}

fn push_clip_cmd(
    factory: &ID2D1Factory1,
    rt: &ID2D1RenderTarget,
    rect: Rect,
    radius: f32,
    clip_is_layer: &mut Vec<bool>,
) {
    let r = d2d_rect(rect);
    if radius > 0.5 {
        let rr = D2D1_ROUNDED_RECT {
            rect: r,
            radiusX: radius,
            radiusY: radius,
        };
        // SAFETY: Creating rounded rectangle geometry on live D2D factory for layer clip.
        if let Ok(geo) = unsafe { factory.CreateRoundedRectangleGeometry(&raw const rr) } {
            let mut params = D2D1_LAYER_PARAMETERS {
                contentBounds: r,
                geometricMask: core::mem::ManuallyDrop::new(Some(geo.into())),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: windows_numerics::Matrix3x2::identity(),
                opacity: 1.0,
                opacityBrush: core::mem::ManuallyDrop::new(None),
                layerOptions: D2D1_LAYER_OPTIONS_NONE,
            };
            // SAFETY: Pushing rounded geometric mask layer (paired with PopLayer).
            unsafe { rt.PushLayer(&raw const params, None) };
            // SAFETY: Dropping temporary `geometricMask` COM reference inside `ManuallyDrop`.
            unsafe { core::mem::ManuallyDrop::drop(&mut params.geometricMask) };
            // SAFETY: Dropping temporary `opacityBrush` slot inside `ManuallyDrop`.
            unsafe { core::mem::ManuallyDrop::drop(&mut params.opacityBrush) };
            clip_is_layer.push(true);
            return;
        }
    }
    // SAFETY: Pushing axis-aligned clip onto live render target (paired with PopClip).
    unsafe { rt.PushAxisAlignedClip(&raw const r, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE) };
    clip_is_layer.push(false);
}
