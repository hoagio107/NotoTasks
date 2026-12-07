use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum InlineSpan {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Strike(String),
    Link {
        url: String,
        text: String,
    },
    WikiLink {
        target: String,
        alias: Option<String>,
    },
    Tag(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CalloutTone {
    #[default]
    Info,
    Warning,
    Tip,
    Danger,
}

impl CalloutTone {
    #[must_use]
    pub const fn gfm_tag(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Warning => "WARNING",
            Self::Tip => "TIP",
            Self::Danger => "DANGER",
        }
    }

    #[must_use]
    pub fn from_marker(marker: &str) -> Option<Self> {
        match marker.trim().to_ascii_uppercase().as_str() {
            "INFO" | "NOTE" => Some(Self::Info),
            "WARN" | "WARNING" | "CAUTION" => Some(Self::Warning),
            "TIP" | "SUCCESS" => Some(Self::Tip),
            "DANGER" | "ERROR" | "IMPORTANT" => Some(Self::Danger),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AttachmentKind {
    Image,
    Video,
    Audio,
    #[default]
    File,
}

impl AttachmentKind {
    #[must_use]
    pub fn from_path(path: &str) -> Self {
        let lower = path.to_lowercase();
        if [".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg"]
            .iter()
            .any(|ext| lower.ends_with(ext))
        {
            Self::Image
        } else if [".mp4", ".webm", ".mov", ".mkv"]
            .iter()
            .any(|ext| lower.ends_with(ext))
        {
            Self::Video
        } else if [".mp3", ".wav", ".ogg", ".m4a", ".flac"]
            .iter()
            .any(|ext| lower.ends_with(ext))
        {
            Self::Audio
        } else {
            Self::File
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "blockType", rename_all = "camelCase")]
pub enum BlockKind {
    Paragraph {
        spans: Vec<InlineSpan>,
    },
    Heading {
        level: u8,
        spans: Vec<InlineSpan>,
    },
    BulletItem {
        spans: Vec<InlineSpan>,
    },
    OrderedItem {
        index: u32,
        spans: Vec<InlineSpan>,
    },
    CheckItem {
        checked: bool,
        spans: Vec<InlineSpan>,
    },
    Quote {
        spans: Vec<InlineSpan>,
    },
    Callout {
        tone: CalloutTone,
        title: String,
        spans: Vec<InlineSpan>,
    },
    Code {
        language: String,
        content: String,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Math {
        latex: String,
    },
    Attachment {
        rel_path: String,
        alt: String,
        kind: AttachmentKind,
    },
    Divider,
    RawCustom {
        tag: String,
        payload: String,
    },
}

impl BlockKind {
    #[must_use]
    pub fn paragraph(text: &str) -> Self {
        Self::Paragraph {
            spans: parse_inline_markup(text),
        }
    }

    #[must_use]
    pub fn spans(&self) -> Option<&[InlineSpan]> {
        match self {
            Self::Paragraph { spans }
            | Self::Heading { spans, .. }
            | Self::BulletItem { spans }
            | Self::OrderedItem { spans, .. }
            | Self::CheckItem { spans, .. }
            | Self::Quote { spans }
            | Self::Callout { spans, .. } => Some(spans),
            Self::Code { .. }
            | Self::Table { .. }
            | Self::Math { .. }
            | Self::Attachment { .. }
            | Self::Divider
            | Self::RawCustom { .. } => None,
        }
    }

    #[must_use]
    pub fn editable_text(&self) -> String {
        match self {
            Self::Paragraph { spans }
            | Self::Heading { spans, .. }
            | Self::BulletItem { spans }
            | Self::OrderedItem { spans, .. }
            | Self::CheckItem { spans, .. }
            | Self::Quote { spans }
            | Self::Callout { spans, .. } => spans_to_markdown(spans),
            Self::Code { content, .. } => content.clone(),
            Self::Math { latex } => latex.clone(),
            Self::Attachment { alt, rel_path, .. } => {
                if alt.is_empty() {
                    rel_path.clone()
                } else {
                    alt.clone()
                }
            }
            Self::Table { headers, rows } => {
                let mut lines = Vec::with_capacity(rows.len() + 1);
                lines.push(headers.join(" | "));
                for r in rows {
                    lines.push(r.join(" | "));
                }
                lines.join("\n")
            }
            Self::Divider => "---".to_string(),
            Self::RawCustom { payload, .. } => payload.clone(),
        }
    }

    #[must_use]
    pub fn with_editable_text(&self, raw: &str) -> Self {
        let spans = parse_inline_markup(raw);
        match self {
            Self::Paragraph { .. } => Self::Paragraph { spans },
            Self::Heading { level, .. } => Self::Heading {
                level: (*level).clamp(1, 3),
                spans,
            },
            Self::BulletItem { .. } => Self::BulletItem { spans },
            Self::OrderedItem { index, .. } => Self::OrderedItem {
                index: *index,
                spans,
            },
            Self::CheckItem { checked, .. } => Self::CheckItem {
                checked: *checked,
                spans,
            },
            Self::Quote { .. } => Self::Quote { spans },
            Self::Callout { tone, title, .. } => Self::Callout {
                tone: *tone,
                title: title.clone(),
                spans,
            },
            Self::Code { language, .. } => Self::Code {
                language: language.clone(),
                content: raw.to_string(),
            },
            Self::Math { .. } => Self::Math {
                latex: raw.to_string(),
            },
            Self::Attachment { rel_path, kind, .. } => Self::Attachment {
                rel_path: rel_path.clone(),
                alt: raw.to_string(),
                kind: *kind,
            },
            Self::Table { headers, .. } => {
                let mut rows: Vec<Vec<String>> = raw
                    .lines()
                    .map(|l| l.split('|').map(|c| c.trim().to_string()).collect())
                    .collect();
                let next_headers = if rows.is_empty() {
                    headers.clone()
                } else {
                    rows.remove(0)
                };
                Self::Table {
                    headers: next_headers,
                    rows,
                }
            }
            Self::Divider => Self::Divider,
            Self::RawCustom { tag, .. } => Self::RawCustom {
                tag: tag.clone(),
                payload: raw.to_string(),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockNode {
    pub id: String,
    pub kind: BlockKind,
    #[serde(default)]
    pub indent: u8,
}

impl BlockNode {
    #[must_use]
    pub fn new(kind: BlockKind) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            kind,
            indent: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BlockDocument {
    #[serde(default)]
    pub blocks: Vec<BlockNode>,
}

impl BlockDocument {
    #[must_use]
    pub fn empty_paragraph() -> Self {
        Self {
            blocks: vec![BlockNode::new(BlockKind::paragraph(""))],
        }
    }

    pub fn ensure_non_empty(&mut self) {
        if self.blocks.is_empty() {
            self.blocks.push(BlockNode::new(BlockKind::paragraph("")));
        }
    }
}

/// Flattens inline spans to clean readable plain text (used for TOC & FTS indexing).
#[must_use]
pub fn spans_to_plain_text(spans: &[InlineSpan]) -> String {
    let mut out = String::new();
    for span in spans {
        match span {
            InlineSpan::Text(s)
            | InlineSpan::Bold(s)
            | InlineSpan::Italic(s)
            | InlineSpan::Code(s)
            | InlineSpan::Strike(s) => out.push_str(s),
            InlineSpan::Link { text, .. } => out.push_str(text),
            InlineSpan::WikiLink { target, alias } => {
                out.push_str(alias.as_deref().unwrap_or(target));
            }
            InlineSpan::Tag(tag) => {
                out.push('#');
                out.push_str(tag);
            }
        }
    }
    out
}

/// Serializes inline spans into lossless inline Markdown markup.
#[must_use]
pub fn spans_to_markdown(spans: &[InlineSpan]) -> String {
    let mut out = String::new();
    for span in spans {
        match span {
            InlineSpan::Text(s) => out.push_str(s),
            InlineSpan::Bold(s) => {
                out.push_str("**");
                out.push_str(s);
                out.push_str("**");
            }
            InlineSpan::Italic(s) => {
                out.push('*');
                out.push_str(s);
                out.push('*');
            }
            InlineSpan::Code(s) => {
                out.push('`');
                out.push_str(s);
                out.push('`');
            }
            InlineSpan::Strike(s) => {
                out.push_str("~~");
                out.push_str(s);
                out.push_str("~~");
            }
            InlineSpan::Link { url, text } => {
                out.push('[');
                out.push_str(text);
                out.push_str("](");
                out.push_str(url);
                out.push(')');
            }
            InlineSpan::WikiLink { target, alias } => {
                out.push_str("[[");
                out.push_str(target);
                if let Some(a) = alias.as_deref().filter(|s| !s.is_empty()) {
                    out.push('|');
                    out.push_str(a);
                }
                out.push_str("]]");
            }
            InlineSpan::Tag(tag) => {
                out.push('#');
                out.push_str(tag);
            }
        }
    }
    out
}

fn push_plain_chunk(out: &mut Vec<InlineSpan>, buf: &mut String) {
    if !buf.is_empty() {
        out.push(InlineSpan::Text(std::mem::take(buf)));
    }
}

fn try_parse_delimited<'a>(rest: &'a str, open: &str, close: &str) -> Option<(&'a str, &'a str)> {
    let after_open = rest.strip_prefix(open)?;
    let close_idx = after_open.find(close)?;
    if close_idx == 0 {
        return None;
    }
    let inner = &after_open[..close_idx];
    let after = &after_open[close_idx + close.len()..];
    Some((inner, after))
}

fn try_parse_link(rest: &str) -> Option<(InlineSpan, &str)> {
    let after_open = rest.strip_prefix('[')?;
    if after_open.starts_with('[') {
        return None;
    }
    let mid = after_open.find("](")?;
    let text = &after_open[..mid];
    let after_mid = &after_open[mid + 2..];
    let close = after_mid.find(')')?;
    let url = &after_mid[..close];
    Some((
        InlineSpan::Link {
            url: url.to_string(),
            text: text.to_string(),
        },
        &after_mid[close + 1..],
    ))
}

fn try_parse_wikilink(rest: &str) -> Option<(InlineSpan, &str)> {
    let after_open = rest.strip_prefix("[[")?;
    let close = after_open.find("]]")?;
    let inside = after_open[..close].trim();
    if inside.is_empty() {
        return None;
    }
    let (target, alias) = inside.split_once('|').map_or_else(
        || (inside.to_string(), None),
        |(t, a)| {
            (
                t.trim().to_string(),
                (!a.trim().is_empty()).then(|| a.trim().to_string()),
            )
        },
    );
    Some((
        InlineSpan::WikiLink { target, alias },
        &after_open[close + 2..],
    ))
}

fn try_parse_tag(rest: &str, prev_char: Option<char>) -> Option<(InlineSpan, &str)> {
    if prev_char.is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '#')) {
        return None;
    }
    let after_hash = rest.strip_prefix('#')?;
    if after_hash.is_empty() || after_hash.starts_with('#') {
        return None;
    }
    let mut end_idx = 0_usize;
    for ch in after_hash.chars() {
        if ch.is_alphanumeric() || matches!(ch, '_' | '-' | '/') {
            end_idx += ch.len_utf8();
        } else {
            break;
        }
    }
    if end_idx == 0 {
        return None;
    }
    let tag = after_hash[..end_idx].to_string();
    Some((InlineSpan::Tag(tag), &after_hash[end_idx..]))
}

/// Parses inline Markdown + `[[WikiLink]]` + `#tag` tokens cleanly into `InlineSpan` slices.
#[must_use]
pub fn parse_inline_markup(raw: &str) -> Vec<InlineSpan> {
    if raw.is_empty() {
        return Vec::new();
    }
    let mut spans = Vec::new();
    let mut buf = String::new();
    let mut cursor = raw;
    let mut prev_char: Option<char> = None;

    while !cursor.is_empty() {
        if let Some((span, next)) = try_parse_wikilink(cursor)
            .or_else(|| try_parse_link(cursor))
            .or_else(|| try_parse_tag(cursor, prev_char))
        {
            push_plain_chunk(&mut spans, &mut buf);
            spans.push(span);
            prev_char = None;
            cursor = next;
            continue;
        }
        if let Some((inner, next)) = try_parse_delimited(cursor, "**", "**") {
            push_plain_chunk(&mut spans, &mut buf);
            spans.push(InlineSpan::Bold(inner.to_string()));
            prev_char = None;
            cursor = next;
            continue;
        }
        if let Some((inner, next)) = try_parse_delimited(cursor, "~~", "~~") {
            push_plain_chunk(&mut spans, &mut buf);
            spans.push(InlineSpan::Strike(inner.to_string()));
            prev_char = None;
            cursor = next;
            continue;
        }
        if let Some((inner, next)) = try_parse_delimited(cursor, "`", "`") {
            push_plain_chunk(&mut spans, &mut buf);
            spans.push(InlineSpan::Code(inner.to_string()));
            prev_char = None;
            cursor = next;
            continue;
        }
        if let Some((inner, next)) = try_parse_delimited(cursor, "*", "*") {
            push_plain_chunk(&mut spans, &mut buf);
            spans.push(InlineSpan::Italic(inner.to_string()));
            prev_char = None;
            cursor = next;
            continue;
        }
        let mut chars = cursor.chars();
        if let Some(ch) = chars.next() {
            buf.push(ch);
            prev_char = Some(ch);
            cursor = chars.as_str();
        }
    }
    push_plain_chunk(&mut spans, &mut buf);
    spans
}
