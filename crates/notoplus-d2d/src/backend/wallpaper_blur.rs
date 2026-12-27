//! Clean-room MIT separable Gaussian-approximating wallpaper blur and screen-space cover-crop
//! math for Direct2D `GlassMode::Wallpaper` ("Mờ hình nền") frosted glass.

use crate::geom::Rect;

/// Applies a fast 3-pass separable box blur (approximating a smooth Gaussian blur with edge
/// clamping and zero dark border vignette), gently preserves vibrancy, and packs premultiplied
/// BGRA8 bytes (`DXGI_FORMAT_B8G8R8A8_UNORM` / `D2D1_ALPHA_MODE_PREMULTIPLIED`).
#[must_use]
pub fn blur_rgba_to_pbgra(rgba: &[u8], width: u32, height: u32, radius: u32) -> Vec<u8> {
    let w = usize::try_from(width).unwrap_or(0);
    let h = usize::try_from(height).unwrap_or(0);
    let expected = w.saturating_mul(h).saturating_mul(4);
    if w == 0 || h == 0 || rgba.len() < expected {
        return Vec::new();
    }

    let mut cur = vec![0.0_f32; w * h * 3];
    for i in 0..(w * h) {
        cur[i * 3] = f32::from(rgba[i * 4]);
        cur[i * 3 + 1] = f32::from(rgba[i * 4 + 1]);
        cur[i * 3 + 2] = f32::from(rgba[i * 4 + 2]);
    }

    let r = usize::try_from(radius).unwrap_or(0).min(w.max(h));
    if r > 0 {
        let mut tmp = vec![0.0_f32; w * h * 3];
        for _ in 0..3 {
            box_blur_h(&cur, &mut tmp, w, h, r);
            box_blur_v(&tmp, &mut cur, w, h, r);
        }
    }

    // Subtle vibrancy lift (1.12x chroma around luma) so blurred wallpaper retains rich glow under glass.
    let mut bgra = vec![0_u8; w * h * 4];
    for i in 0..(w * h) {
        let r_f = cur[i * 3];
        let g_f = cur[i * 3 + 1];
        let b_f = cur[i * 3 + 2];
        let luma = 0.299 * r_f + 0.587 * g_f + 0.114 * b_f;
        let boost = |ch: f32| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "Value is clamped to [0.0, 255.0] before casting to u8"
            )]
            {
                (luma + (ch - luma) * 1.12).clamp(0.0, 255.0).round() as u8
            }
        };
        bgra[i * 4] = boost(b_f);
        bgra[i * 4 + 1] = boost(g_f);
        bgra[i * 4 + 2] = boost(r_f);
        bgra[i * 4 + 3] = 255;
    }
    bgra
}

#[expect(
    clippy::cast_precision_loss,
    reason = "Blur kernel window size fits well within f32 precision"
)]
fn box_blur_h(src: &[f32], dst: &mut [f32], w: usize, h: usize, radius: usize) {
    let inv = 1.0 / ((radius * 2 + 1) as f32);
    for y in 0..h {
        let row = y * w;
        let first = row * 3;
        let last = (row + w - 1) * 3;
        let mut sr = src[first] * ((radius + 1) as f32);
        let mut sg = src[first + 1] * ((radius + 1) as f32);
        let mut sb = src[first + 2] * ((radius + 1) as f32);
        for k in 1..=radius {
            let idx = (row + k.min(w - 1)) * 3;
            sr += src[idx];
            sg += src[idx + 1];
            sb += src[idx + 2];
        }
        for x in 0..w {
            let out = (row + x) * 3;
            dst[out] = sr * inv;
            dst[out + 1] = sg * inv;
            dst[out + 2] = sb * inv;
            let add_idx = if x + radius + 1 < w {
                (row + x + radius + 1) * 3
            } else {
                last
            };
            let sub_idx = if x >= radius {
                (row + x - radius) * 3
            } else {
                first
            };
            sr += src[add_idx] - src[sub_idx];
            sg += src[add_idx + 1] - src[sub_idx + 1];
            sb += src[add_idx + 2] - src[sub_idx + 2];
        }
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "Blur kernel window size fits well within f32 precision"
)]
fn box_blur_v(src: &[f32], dst: &mut [f32], w: usize, h: usize, radius: usize) {
    let inv = 1.0 / ((radius * 2 + 1) as f32);
    for x in 0..w {
        let first = x * 3;
        let last = ((h - 1) * w + x) * 3;
        let mut sr = src[first] * ((radius + 1) as f32);
        let mut sg = src[first + 1] * ((radius + 1) as f32);
        let mut sb = src[first + 2] * ((radius + 1) as f32);
        for k in 1..=radius {
            let idx = (k.min(h - 1) * w + x) * 3;
            sr += src[idx];
            sg += src[idx + 1];
            sb += src[idx + 2];
        }
        for y in 0..h {
            let out = (y * w + x) * 3;
            dst[out] = sr * inv;
            dst[out + 1] = sg * inv;
            dst[out + 2] = sb * inv;
            let add_idx = if y + radius + 1 < h {
                ((y + radius + 1) * w + x) * 3
            } else {
                last
            };
            let sub_idx = if y >= radius {
                ((y - radius) * w + x) * 3
            } else {
                first
            };
            sr += src[add_idx] - src[sub_idx];
            sg += src[add_idx + 1] - src[sub_idx + 1];
            sb += src[add_idx + 2] - src[sub_idx + 2];
        }
    }
}

/// Computes the cover-fitted wallpaper source sub-rectangle corresponding to `win_rect`
/// positioned within `mon_rect` (supports multi-monitor negative coordinates and off-screen drags).
#[must_use]
pub fn compute_cover_crop(img_w: f32, img_h: f32, mon_rect: Rect, win_rect: Rect) -> Rect {
    if img_w <= 1.0 || img_h <= 1.0 || mon_rect.w <= 1.0 || mon_rect.h <= 1.0 {
        return Rect::new(0.0, 0.0, img_w.max(1.0), img_h.max(1.0));
    }
    let mon_aspect = mon_rect.w / mon_rect.h;
    let img_aspect = img_w / img_h;
    let (vis_x, vis_y, vis_w, vis_h) = if img_aspect > mon_aspect {
        let vw = img_h * mon_aspect;
        ((img_w - vw) * 0.5, 0.0, vw, img_h)
    } else {
        let vh = img_w / mon_aspect;
        (0.0, (img_h - vh) * 0.5, img_w, vh)
    };

    let u0 = ((win_rect.x - mon_rect.x) / mon_rect.w).clamp(0.0, 0.99);
    let v0 = ((win_rect.y - mon_rect.y) / mon_rect.h).clamp(0.0, 0.99);
    let u1 = ((win_rect.right() - mon_rect.x) / mon_rect.w).clamp(u0 + 0.01, 1.0);
    let v1 = ((win_rect.bottom() - mon_rect.y) / mon_rect.h).clamp(v0 + 0.01, 1.0);

    let sx = (vis_x + u0 * vis_w).clamp(0.0, (img_w - 1.0).max(0.0));
    let sy = (vis_y + v0 * vis_h).clamp(0.0, (img_h - 1.0).max(0.0));
    let sw = ((u1 - u0) * vis_w).clamp(1.0, (img_w - sx).max(1.0));
    let sh = ((v1 - v0) * vis_h).clamp(1.0, (img_h - sy).max(1.0));
    Rect::new(sx, sy, sw, sh)
}
