use crate::model::{BlockDocument, BlockKind, InlineSpan, spans_to_plain_text};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TocHeading {
    pub block_id: String,
    pub level: u8,
    pub text: String,
}

/// Extracts live Table of Contents headings (`H1`..`H3`) from a `BlockDocument`.
#[must_use]
pub fn extract_toc(doc: &BlockDocument) -> Vec<TocHeading> {
    let mut toc = Vec::new();
    for node in &doc.blocks {
        if let BlockKind::Heading { level, spans } = &node.kind {
            let title = spans_to_plain_text(spans).trim().to_string();
            if !title.is_empty() {
                toc.push(TocHeading {
                    block_id: node.id.clone(),
                    level: (*level).clamp(1, 3),
                    text: title,
                });
            }
        }
    }
    toc
}

/// Extracts all unique `[[Target]]` / `[[Target|Alias]]` outgoing links across prose blocks.
#[must_use]
pub fn extract_backlink_targets(doc: &BlockDocument) -> Vec<(String, Option<String>)> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for node in &doc.blocks {
        if let Some(spans) = node.kind.spans() {
            for span in spans {
                if let InlineSpan::WikiLink { target, alias } = span {
                    let clean_target = target.trim();
                    if clean_target.is_empty() {
                        continue;
                    }
                    let key = clean_target.to_lowercase();
                    if seen.insert(key) {
                        out.push((clean_target.to_string(), alias.clone()));
                    }
                }
            }
        }
    }
    out
}

/// Extracts unique `#tag` identifiers using Unicode lowercase deduplication.
#[must_use]
pub fn extract_tags(doc: &BlockDocument) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for node in &doc.blocks {
        if let Some(spans) = node.kind.spans() {
            for span in spans {
                if let InlineSpan::Tag(tag) = span {
                    let clean = tag.trim().trim_start_matches('#');
                    if !clean.is_empty() && seen.insert(clean.to_lowercase()) {
                        out.push(clean.to_string());
                    }
                }
            }
        }
    }
    out
}
