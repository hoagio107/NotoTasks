use crate::theme::{FS_XS, NotoPalette};
use gpui::{IntoElement, ParentElement, Render, Styled, div, px};

#[derive(Clone)]
pub(crate) struct DraggedBlockIdx(pub(crate) usize);

pub(crate) struct BlockDragGhost {
    pub(crate) label: String,
    pub(crate) p: NotoPalette,
}

impl Render for BlockDragGhost {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        div()
            .px(px(10.))
            .py(px(6.))
            .rounded(px(6.))
            .bg(self.p.card)
            .border_1()
            .border_color(self.p.ring)
            .text_size(px(FS_XS))
            .text_color(self.p.foreground)
            .child(self.label.clone())
    }
}

pub(crate) fn block_drag_summary(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return "Block".to_string();
    }
    let truncated: String = trimmed.chars().take(32).collect();
    if trimmed.chars().count() > 32 {
        format!("{truncated}...")
    } else {
        truncated
    }
}
