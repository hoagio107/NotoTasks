//! Shared Direct2D attachment thumbnail & Arke-inspired file-type badge renderer
//! (SSOT reused by Tasks Desktop list rows, detail drawer, quick-add modal, and Desktop Widget).

use crate::color::{Color, GlassPalette};
use crate::draw::{DrawList, FontWeight, TextAlign, TextStyle};
use crate::geom::Rect;
use notoplus_domain::attachments::{
    AttachmentFileKind, attachment_badge_spec, extra_attachments_badge, primary_preview_attachment,
    vault_storage_filename,
};
use notoplus_domain::models::AttachmentRecord;
use std::path::{Path, PathBuf};

/// Resolves an existing local raster image file path inside `<vault_dir>/attachments/` if cached.
#[must_use]
pub fn cached_image_thumb_path(vault_dir: &Path, att: &AttachmentRecord) -> Option<PathBuf> {
    let spec = attachment_badge_spec(&att.name, &att.mime_type);
    if spec.kind != AttachmentFileKind::Image {
        return None;
    }
    let fname = vault_storage_filename(&att.id, &att.name)?;
    let path = vault_dir.join("attachments").join(fname);
    path.is_file().then_some(path)
}

/// Converts a 24-bit `0xRRGGBB` RGB integer into a Direct2D `Color`.
#[must_use]
pub fn color_from_rgb_u32(rgb: u32) -> Color {
    let r = u8::try_from((rgb >> 16) & 0xFF).unwrap_or(0);
    let g = u8::try_from((rgb >> 8) & 0xFF).unwrap_or(0);
    let b = u8::try_from(rgb & 0xFF).unwrap_or(0);
    Color::rgb_u8(r, g, b)
}

/// Renders either a crisp rounded image thumbnail (when cached locally) OR a colorful miniature
/// file-type badge (`PDF`, `DOC`, `XLS`, `ZIP`, `RS`, etc.) into `rect`.
pub fn draw_attachment_thumb_or_badge(
    draw: &mut DrawList,
    rect: Rect,
    att: &AttachmentRecord,
    vault_dir: &Path,
    palette: &GlassPalette,
) {
    let spec = attachment_badge_spec(&att.name, &att.mime_type);
    let accent = color_from_rgb_u32(spec.accent_rgb);
    let radius = (rect.h * 0.24).clamp(4.0, 7.0);

    if let Some(img_path) = cached_image_thumb_path(vault_dir, att) {
        draw.fill_rect(rect, radius, palette.card);
        draw.image_file(rect, radius, img_path.to_string_lossy().into_owned());
        draw.stroke_rect(rect, radius, 1.0, palette.hairline);
        return;
    }

    draw.fill_rect(
        rect,
        radius,
        accent.alpha(if palette.is_dark { 0.22 } else { 0.14 }),
    );
    draw.stroke_rect(rect, radius, 1.0, accent.alpha(0.55));
    let font_size = if rect.h <= 22.0 {
        7.5
    } else if rect.h <= 28.0 {
        8.5
    } else {
        10.0
    };
    let text_color = if palette.is_dark {
        accent.mix(Color::WHITE, 0.28)
    } else {
        accent.mix(Color::BLACK, 0.12)
    };
    draw.text(
        rect,
        spec.short_label,
        TextStyle::new(font_size, FontWeight::Bold, text_color).align(TextAlign::Center),
    );
}

/// Draws the trailing TickTick-style attachment preview at the right end of a task list row:
/// `[thumb/file-icon] [+N]` (when `attachments.len() > 1`), returning the total horizontal width consumed.
#[must_use]
pub fn draw_task_row_attachments_trail(
    draw: &mut DrawList,
    right_x: f32,
    center_y: f32,
    attachments: &[AttachmentRecord],
    vault_dir: &Path,
    palette: &GlassPalette,
) -> f32 {
    let Some(primary) = primary_preview_attachment(attachments) else {
        return 0.0;
    };
    let thumb_sz = 22.0;
    let extra = extra_attachments_badge(attachments.len());
    let extra_w = extra
        .as_ref()
        .map_or(0.0, |lbl| if lbl.len() >= 3 { 26.0 } else { 22.0 });
    let gap = if extra.is_some() { 4.0 } else { 0.0 };
    let total_w = thumb_sz + gap + extra_w;
    let start_x = right_x - total_w;

    let thumb_r = Rect::new(start_x, center_y - thumb_sz * 0.5, thumb_sz, thumb_sz);
    draw_attachment_thumb_or_badge(draw, thumb_r, primary, vault_dir, palette);

    if let Some(badge) = extra {
        let badge_h = 18.0;
        let badge_r = Rect::new(
            thumb_r.right() + gap,
            center_y - badge_h * 0.5,
            extra_w,
            badge_h,
        );
        draw.fill_rect(badge_r, 5.0, palette.card);
        draw.stroke_rect(badge_r, 5.0, 1.0, palette.hairline);
        draw.text(
            badge_r,
            badge,
            TextStyle::new(10.0, FontWeight::SemiBold, palette.dim)
                .align(TextAlign::Center)
                .tabular(),
        );
    }

    total_w
}
