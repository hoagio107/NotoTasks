use crate::shell::sidebar::pill_chip;
use crate::theme::{FS_SM, NotoPalette};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

pub(crate) fn render_code_block_card(language: &str, content: &str, p: NotoPalette) -> AnyElement {
    let lang_badge = if language.trim().is_empty() {
        "plain".to_string()
    } else {
        language.to_string()
    };
    div()
        .w_full()
        .p(px(10.))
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
                .child(pill_chip(lang_badge, p)),
        )
        .child(
            div()
                .w_full()
                .text_size(px(FS_SM))
                .text_color(p.foreground)
                .child(if content.trim().is_empty() {
                    "// ...".to_string()
                } else {
                    content.to_string()
                }),
        )
        .into_any_element()
}
