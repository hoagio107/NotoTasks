use crate::shell::sidebar::{pill_chip, svg_icon};
use crate::theme::{FS_MD, FS_XS, NotoPalette};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use notoplus_editor_core::{format_latex_unicode, render_latex_to_svg};

pub(crate) fn render_math_block_card(latex: &str, p: NotoPalette) -> AnyElement {
    let svg_markup = render_latex_to_svg(latex);
    let preview = format_latex_unicode(latex);
    div()
        .w_full()
        .p(px(12.))
        .rounded(px(8.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(svg_icon("icons/math.svg", 14.0, p.muted_fg))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.muted_fg)
                                .child("LaTeX Math"),
                        ),
                )
                .child(pill_chip(format!("SVG {} B", svg_markup.len()), p)),
        )
        .child(
            div()
                .px(px(10.))
                .py(px(8.))
                .rounded(px(6.))
                .bg(p.card)
                .text_size(px(FS_MD))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(p.foreground)
                .child(if preview.is_empty() {
                    "E = mc^2".to_string()
                } else {
                    preview
                }),
        )
        .into_any_element()
}
