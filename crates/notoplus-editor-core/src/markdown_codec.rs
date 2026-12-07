use crate::model::{
    AttachmentKind, BlockDocument, BlockKind, BlockNode, CalloutTone, parse_inline_markup,
    spans_to_markdown,
};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

const CUSTOM_PREFIX: &str = "<!-- notoplus:custom ";
const CUSTOM_SUFFIX: &str = "-->";

#[derive(Serialize, Deserialize)]
struct RawCustomEnvelope {
    tag: String,
    payload: String,
}

fn serialize_raw_custom(tag: &str, payload: &str) -> String {
    let json = serde_json::to_string(&RawCustomEnvelope {
        tag: tag.to_string(),
        payload: payload.to_string(),
    })
    .unwrap_or_default();
    let b64 = STANDARD.encode(json.as_bytes());
    format!("{CUSTOM_PREFIX}{b64} {CUSTOM_SUFFIX}")
}

fn try_parse_raw_custom(html_fragment: &str) -> Option<BlockKind> {
    let trimmed = html_fragment.trim();
    let rest = trimmed.strip_prefix(CUSTOM_PREFIX)?;
    let b64 = rest.strip_suffix(CUSTOM_SUFFIX)?.trim();
    let bytes = STANDARD.decode(b64).ok()?;
    let env: RawCustomEnvelope = serde_json::from_slice(&bytes).ok()?;
    Some(BlockKind::RawCustom {
        tag: env.tag,
        payload: env.payload,
    })
}

fn format_table_markdown(headers: &[String], rows: &[Vec<String>]) -> String {
    let cols = headers
        .len()
        .max(rows.iter().map(Vec::len).max().unwrap_or(0))
        .max(1);
    let pad_row = |cells: &[String]| -> String {
        let mut line = String::from("|");
        for i in 0..cols {
            let cell = cells.get(i).map_or("", String::as_str).replace('|', "\\|");
            let _ = write!(line, " {cell} |");
        }
        line
    };
    let mut out = Vec::with_capacity(rows.len() + 2);
    out.push(pad_row(headers));
    let mut sep = String::from("|");
    for _ in 0..cols {
        sep.push_str(" --- |");
    }
    out.push(sep);
    for row in rows {
        out.push(pad_row(row));
    }
    out.join("\n")
}

/// Serializes a `BlockDocument` cleanly into UTF-8 Markdown while preserving `RawCustom` blocks.
#[must_use]
pub fn document_to_markdown(doc: &BlockDocument) -> String {
    let mut parts = Vec::with_capacity(doc.blocks.len());
    for node in &doc.blocks {
        let pad = "  ".repeat(usize::from(node.indent));
        let rendered = match &node.kind {
            BlockKind::Paragraph { spans } => spans_to_markdown(spans),
            BlockKind::Heading { level, spans } => {
                let hashes = "#".repeat(usize::from((*level).clamp(1, 3)));
                format!("{hashes} {}", spans_to_markdown(spans))
            }
            BlockKind::BulletItem { spans } => format!("{pad}- {}", spans_to_markdown(spans)),
            BlockKind::OrderedItem { index, spans } => {
                format!("{pad}{index}. {}", spans_to_markdown(spans))
            }
            BlockKind::CheckItem { checked, spans } => {
                let box_mark = if *checked { "x" } else { " " };
                format!("{pad}- [{box_mark}] {}", spans_to_markdown(spans))
            }
            BlockKind::Quote { spans } => {
                let body = spans_to_markdown(spans);
                if body.is_empty() {
                    format!("{pad}> ")
                } else {
                    body.lines()
                        .map(|line| format!("{pad}> {line}"))
                        .collect::<Vec<_>>()
                        .join("\n")
                }
            }
            BlockKind::Callout { tone, title, spans } => {
                let marker = if title.trim().is_empty() {
                    format!("[!{}]", tone.gfm_tag())
                } else {
                    format!("[!{}] {}", tone.gfm_tag(), title.trim())
                };
                let body = spans_to_markdown(spans);
                let quoted_body = if body.is_empty() {
                    ">".to_string()
                } else {
                    body.lines()
                        .map(|line| format!("> {line}"))
                        .collect::<Vec<_>>()
                        .join("\n")
                };
                format!("> {marker}\n{quoted_body}")
            }
            BlockKind::Code { language, content } => {
                format!("```{language}\n{content}\n```")
            }
            BlockKind::Table { headers, rows } => format_table_markdown(headers, rows),
            BlockKind::Math { latex } => format!("$$\n{latex}\n$$"),
            BlockKind::Attachment {
                rel_path,
                alt,
                kind,
            } => {
                if *kind == AttachmentKind::Image {
                    format!("![{alt}]({rel_path})")
                } else {
                    let label = if alt.is_empty() { rel_path } else { alt };
                    format!("[{label}]({rel_path})")
                }
            }
            BlockKind::Divider => "---".to_string(),
            BlockKind::RawCustom { tag, payload } => serialize_raw_custom(tag, payload),
        };
        parts.push(rendered);
    }
    parts.join("\n\n")
}

#[derive(Default)]
struct CodecBuilder {
    blocks: Vec<BlockNode>,
    inline_buf: String,
    active_heading: Option<u8>,
    list_stack: Vec<Option<u64>>,
    item_emitted: Vec<bool>,
    pending_task: Option<bool>,
    in_quote: bool,
    in_code: Option<String>,
    code_buf: String,
    in_table: bool,
    in_table_head: bool,
    table_headers: Vec<String>,
    table_rows: Vec<Vec<String>>,
    current_row: Vec<String>,
    link_target: Option<(String, bool)>,
    link_text: String,
}

impl CodecBuilder {
    fn current_indent(&self) -> u8 {
        u8::try_from(self.list_stack.len().saturating_sub(1)).unwrap_or(4)
    }

    fn push_block(&mut self, kind: BlockKind, indent: u8) {
        if let Some(flag) = self.item_emitted.last_mut() {
            *flag = true;
        }
        self.blocks.push(BlockNode {
            id: uuid::Uuid::new_v4().to_string(),
            kind,
            indent: indent.min(4),
        });
    }

    fn flush_text_block(&mut self) {
        self.flush_text_block_inner(false);
    }

    fn flush_text_block_inner(&mut self, allow_empty_list_item: bool) {
        let trimmed = self.inline_buf.trim().to_string();
        self.inline_buf.clear();
        let keep_empty_list = allow_empty_list_item && !self.list_stack.is_empty();
        if trimmed.is_empty()
            && self.active_heading.is_none()
            && self.pending_task.is_none()
            && !keep_empty_list
        {
            return;
        }
        if let Some(level) = self.active_heading.take() {
            self.push_block(
                BlockKind::Heading {
                    level,
                    spans: parse_inline_markup(&trimmed),
                },
                0,
            );
            return;
        }
        if let Some(checked) = self.pending_task.take() {
            let indent = self.current_indent();
            self.push_block(
                BlockKind::CheckItem {
                    checked,
                    spans: parse_inline_markup(&trimmed),
                },
                indent,
            );
            return;
        }
        if let Some(order_opt) = self.list_stack.last().copied() {
            let indent = self.current_indent();
            let spans = parse_inline_markup(&trimmed);
            let kind = match order_opt {
                Some(idx) => {
                    if let Some(Some(slot)) = self.list_stack.last_mut() {
                        *slot = idx.saturating_add(1);
                    }
                    BlockKind::OrderedItem {
                        index: u32::try_from(idx).unwrap_or(1),
                        spans,
                    }
                }
                None => BlockKind::BulletItem { spans },
            };
            self.push_block(kind, indent);
            return;
        }
        if self.in_quote {
            self.push_quote_or_callout(&trimmed);
            return;
        }
        if let Some(att) = try_parse_standalone_attachment(&trimmed) {
            self.push_block(att, 0);
            return;
        }
        self.push_block(
            BlockKind::Paragraph {
                spans: parse_inline_markup(&trimmed),
            },
            0,
        );
    }

    fn push_quote_or_callout(&mut self, text: &str) {
        let mut lines = text.lines();
        if let Some(first_line) = lines.next()
            && let Some(after) = first_line.trim().strip_prefix("[!")
            && let Some((tag_part, title_rest)) = after.split_once(']')
            && let Some(tone) = CalloutTone::from_marker(tag_part)
        {
            let rest_body = lines.collect::<Vec<_>>().join("\n");
            self.push_block(
                BlockKind::Callout {
                    tone,
                    title: title_rest.trim().to_string(),
                    spans: parse_inline_markup(rest_body.trim()),
                },
                0,
            );
            return;
        }
        self.push_block(
            BlockKind::Quote {
                spans: parse_inline_markup(text),
            },
            0,
        );
    }

    fn handle_start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Heading { level, .. } => {
                self.active_heading = Some(match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 | HeadingLevel::H4 | HeadingLevel::H5 | HeadingLevel::H6 => 3,
                });
            }
            Tag::List(start) => {
                if !self.inline_buf.trim().is_empty() || self.pending_task.is_some() {
                    self.flush_text_block();
                }
                self.list_stack.push(start);
            }
            Tag::Item => {
                self.inline_buf.clear();
                self.item_emitted.push(false);
            }
            Tag::TableCell => self.inline_buf.clear(),
            Tag::BlockQuote(_) => self.in_quote = true,
            Tag::CodeBlock(kind) => {
                let lang = match kind {
                    CodeBlockKind::Fenced(l) => l.trim().to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                self.in_code = Some(lang);
                self.code_buf.clear();
            }
            Tag::Table(_) => {
                self.in_table = true;
                self.table_headers.clear();
                self.table_rows.clear();
            }
            Tag::TableHead => {
                self.in_table_head = true;
                self.current_row.clear();
            }
            Tag::TableRow => self.current_row.clear(),
            Tag::Image { dest_url, .. } => {
                self.link_target = Some((dest_url.to_string(), true));
                self.link_text.clear();
            }
            Tag::Link { dest_url, .. } => {
                self.link_target = Some((dest_url.to_string(), false));
                self.link_text.clear();
            }
            Tag::Strong => self.append_markup("**"),
            Tag::Emphasis => self.append_markup("*"),
            Tag::Strikethrough => self.append_markup("~~"),
            _ => {}
        }
    }

    fn handle_end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Heading(_) | TagEnd::Paragraph => self.flush_text_block(),
            TagEnd::Item => {
                let emitted = self.item_emitted.pop().unwrap_or(true);
                if !self.inline_buf.trim().is_empty() || self.pending_task.is_some() || !emitted {
                    self.flush_text_block_inner(true);
                }
            }
            TagEnd::List(_) => {
                self.list_stack.pop();
            }
            TagEnd::BlockQuote(_) => self.in_quote = false,
            TagEnd::CodeBlock => {
                let lang = self.in_code.take().unwrap_or_default();
                let content = self.code_buf.trim_end_matches('\n').to_string();
                self.code_buf.clear();
                if lang.eq_ignore_ascii_case("math") {
                    self.push_block(BlockKind::Math { latex: content }, 0);
                } else {
                    self.push_block(
                        BlockKind::Code {
                            language: lang,
                            content,
                        },
                        0,
                    );
                }
            }
            TagEnd::TableCell => {
                let cell = std::mem::take(&mut self.inline_buf).trim().to_string();
                self.current_row.push(cell);
            }
            TagEnd::TableHead => {
                self.in_table_head = false;
                self.table_headers = std::mem::take(&mut self.current_row);
            }
            TagEnd::TableRow => {
                let row = std::mem::take(&mut self.current_row);
                self.table_rows.push(row);
            }
            TagEnd::Table => {
                self.in_table = false;
                let headers = std::mem::take(&mut self.table_headers);
                let rows = std::mem::take(&mut self.table_rows);
                self.push_block(BlockKind::Table { headers, rows }, 0);
            }
            TagEnd::Image | TagEnd::Link => {
                if let Some((url, is_img)) = self.link_target.take() {
                    let txt = std::mem::take(&mut self.link_text);
                    if is_img {
                        let _ = write!(self.inline_buf, "![{txt}]({url})");
                    } else {
                        let _ = write!(self.inline_buf, "[{txt}]({url})");
                    }
                }
            }
            TagEnd::Strong => self.append_markup("**"),
            TagEnd::Emphasis => self.append_markup("*"),
            TagEnd::Strikethrough => self.append_markup("~~"),
            _ => {}
        }
    }

    fn append_markup(&mut self, marker: &str) {
        if self.link_target.is_some() {
            self.link_text.push_str(marker);
        } else {
            self.inline_buf.push_str(marker);
        }
    }

    fn append_text(&mut self, txt: &str) {
        if self.in_code.is_some() {
            self.code_buf.push_str(txt);
        } else if self.link_target.is_some() {
            self.link_text.push_str(txt);
        } else {
            self.inline_buf.push_str(txt);
        }
    }
}

fn try_parse_standalone_attachment(line: &str) -> Option<BlockKind> {
    let trimmed = line.trim();
    let (is_image_syntax, after) = if let Some(rest) = trimmed.strip_prefix("![") {
        (true, rest)
    } else if let Some(rest) = trimmed.strip_prefix('[')
        && !trimmed.starts_with("[[")
    {
        (false, rest)
    } else {
        return None;
    };
    let mid = after.find("](")?;
    let alt = &after[..mid];
    let after_mid = &after[mid + 2..];
    if !after_mid.ends_with(')') {
        return None;
    }
    let rel_path = after_mid.trim_end_matches(')').trim();
    if rel_path.is_empty() || rel_path.contains('\n') || rel_path.contains("](") {
        return None;
    }
    if !is_image_syntax
        && !rel_path.starts_with("attachments/")
        && !rel_path.starts_with("./attachments/")
    {
        return None;
    }
    Some(BlockKind::Attachment {
        rel_path: rel_path.to_string(),
        alt: alt.to_string(),
        kind: AttachmentKind::from_path(rel_path),
    })
}

/// Parses UTF-8 Markdown into a `BlockDocument` cleanly using `pulldown-cmark`.
#[must_use]
pub fn markdown_to_document(raw_md: &str) -> BlockDocument {
    let clean = raw_md.strip_prefix('\u{feff}').unwrap_or(raw_md);
    let normalized = clean.replace("\r\n", "\n");
    let opts = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_MATH;
    let parser = Parser::new_ext(&normalized, opts);

    let mut b = CodecBuilder::default();
    for event in parser {
        match event {
            Event::Start(tag) => b.handle_start(tag),
            Event::End(tag) => b.handle_end(tag),
            Event::Text(t) => b.append_text(&t),
            Event::Code(c) => {
                b.append_markup("`");
                b.append_text(&c);
                b.append_markup("`");
            }
            Event::InlineMath(m) => {
                b.append_markup("$");
                b.append_text(&m);
                b.append_markup("$");
            }
            Event::DisplayMath(m) => {
                b.flush_text_block();
                b.push_block(
                    BlockKind::Math {
                        latex: m.trim().to_string(),
                    },
                    0,
                );
            }
            Event::TaskListMarker(checked) => b.pending_task = Some(checked),
            Event::SoftBreak | Event::HardBreak => b.append_text("\n"),
            Event::Rule => {
                b.flush_text_block();
                b.push_block(BlockKind::Divider, 0);
            }
            Event::Html(html) | Event::InlineHtml(html) => {
                if let Some(custom) = try_parse_raw_custom(&html) {
                    b.flush_text_block();
                    b.push_block(custom, 0);
                }
            }
            Event::FootnoteReference(_) => {}
        }
    }
    b.flush_text_block();

    let mut doc = BlockDocument { blocks: b.blocks };
    doc.ensure_non_empty();
    doc
}
