use crate::shell::NotoShell;
use crate::shell::sidebar::{pill_chip, svg_icon};
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ObjectFit, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, StyledImage as _, div, img, px,
};
use notoplus_editor_core::AttachmentKind;
use notoplus_platform::resolve_safe_vault_attachment;
use std::path::Path;

pub(crate) fn render_attachment_block_card(
    block_idx: usize,
    rel_path: &str,
    alt: &str,
    kind: AttachmentKind,
    vault_dir: &Path,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let kind_label = match kind {
        AttachmentKind::Image => "IMAGE",
        AttachmentKind::Video => "VIDEO",
        AttachmentKind::Audio => "AUDIO",
        AttachmentKind::File => "FILE",
    };
    let display_name = if alt.trim().is_empty() { rel_path } else { alt };
    let rel_click = rel_path.to_string();
    let image_preview = if kind == AttachmentKind::Image {
        resolve_safe_vault_attachment(vault_dir, rel_path).ok()
    } else {
        None
    };

    let mut card = div()
        .id(SharedString::from(format!("ed-att-{block_idx}")))
        .w_full()
        .px(px(12.))
        .py(px(10.))
        .rounded(px(8.))
        .bg(p.card)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(8.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.hover))
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            inner_cx.stop_propagation();
            this.editor_open_attachment(&rel_click, inner_cx);
        }));

    if let Some(img_path) = image_preview {
        card = card.child(
            div().w_full().flex().justify_start().child(
                img(img_path)
                    .max_h(px(200.))
                    .max_w(px(360.))
                    .rounded(px(6.))
                    .object_fit(ObjectFit::Contain),
            ),
        );
    }

    card.child(
        div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .flex_1()
                    .min_w(px(0.))
                    .child(svg_icon("icons/paperclip.svg", 15.0, p.muted_fg))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w(px(0.))
                            .child(
                                div()
                                    .text_size(px(FS_SM))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(p.foreground)
                                    .child(display_name.to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(FS_XS))
                                    .text_color(p.muted_fg)
                                    .child(rel_path.to_string()),
                            ),
                    ),
            )
            .child(pill_chip(kind_label, p)),
    )
    .into_any_element()
}
