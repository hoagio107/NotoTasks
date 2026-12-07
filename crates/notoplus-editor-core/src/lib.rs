pub mod error;
pub mod export;
pub mod markdown_codec;
pub mod math_svg;
pub mod model;
pub mod outline;
pub mod transactions;

#[cfg(test)]
mod unit_tests;

pub use error::{EditorError, EditorResult};
pub use export::{export_clean_markdown, export_safe_html};
pub use markdown_codec::{document_to_markdown, markdown_to_document};
pub use math_svg::{format_latex_unicode, render_latex_to_svg};
pub use model::{
    AttachmentKind, BlockDocument, BlockKind, BlockNode, CalloutTone, InlineSpan,
    parse_inline_markup, spans_to_markdown, spans_to_plain_text,
};
pub use outline::{TocHeading, extract_backlink_targets, extract_tags, extract_toc};
pub use transactions::{EditorHistory, EditorTransaction, detect_markdown_shortcut};
