use crate::markdown_codec::document_to_markdown;
use crate::math_svg::render_latex_to_svg;
use crate::model::{AttachmentKind, BlockDocument, BlockKind, InlineSpan};
use std::fmt::Write as _;

/// Escapes HTML special characters to prevent XSS in exported documents.
#[must_use]
pub fn escape_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

fn sanitize_href(url: &str) -> String {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("attachments/")
        || trimmed.starts_with('#')
    {
        escape_html(trimmed)
    } else {
        "#".to_string()
    }
}

fn render_spans_html(spans: &[InlineSpan]) -> String {
    let mut out = String::new();
    for span in spans {
        match span {
            InlineSpan::Text(s) => out.push_str(&escape_html(s)),
            InlineSpan::Bold(s) => {
                let _ = write!(out, "<strong>{}</strong>", escape_html(s));
            }
            InlineSpan::Italic(s) => {
                let _ = write!(out, "<em>{}</em>", escape_html(s));
            }
            InlineSpan::Code(s) => {
                let _ = write!(out, "<code>{}</code>", escape_html(s));
            }
            InlineSpan::Strike(s) => {
                let _ = write!(out, "<del>{}</del>", escape_html(s));
            }
            InlineSpan::Link { url, text } => {
                let safe_url = sanitize_href(url);
                let _ = write!(
                    out,
                    "<a href=\"{safe_url}\" rel=\"noopener noreferrer\">{}</a>",
                    escape_html(text)
                );
            }
            InlineSpan::WikiLink { target, alias } => {
                let label = alias.as_deref().unwrap_or(target);
                let _ = write!(
                    out,
                    "<span class=\"wikilink\">{}</span>",
                    escape_html(label)
                );
            }
            InlineSpan::Tag(tag) => {
                let _ = write!(out, "<span class=\"tag\">#{}</span>", escape_html(tag));
            }
        }
    }
    out
}

fn render_block_html(kind: &BlockKind) -> String {
    match kind {
        BlockKind::Paragraph { spans } => format!("<p>{}</p>", render_spans_html(spans)),
        BlockKind::Heading { level, spans } => {
            let lvl = (*level).clamp(1, 3);
            format!("<h{lvl}>{}</h{lvl}>", render_spans_html(spans))
        }
        BlockKind::BulletItem { spans } => {
            format!("<ul><li>{}</li></ul>", render_spans_html(spans))
        }
        BlockKind::OrderedItem { index, spans } => {
            format!(
                "<ol start=\"{index}\"><li>{}</li></ol>",
                render_spans_html(spans)
            )
        }
        BlockKind::CheckItem { checked, spans } => {
            let attr = if *checked { " checked" } else { "" };
            format!(
                "<p><label><input type=\"checkbox\" disabled{attr}/> {}</label></p>",
                render_spans_html(spans)
            )
        }
        BlockKind::Quote { spans } => {
            format!("<blockquote>{}</blockquote>", render_spans_html(spans))
        }
        BlockKind::Callout { tone, title, spans } => {
            let hdr = if title.trim().is_empty() {
                tone.gfm_tag().to_string()
            } else {
                escape_html(title)
            };
            format!(
                "<div class=\"callout\"><strong>{hdr}</strong><div>{}</div></div>",
                render_spans_html(spans)
            )
        }
        BlockKind::Code { language, content } => format!(
            "<pre><code class=\"lang-{}\">{}</code></pre>",
            escape_html(language),
            escape_html(content)
        ),
        BlockKind::Table { headers, rows } => render_table_html(headers, rows),
        BlockKind::Math { latex } => {
            format!("<div class=\"math\">{}</div>", render_latex_to_svg(latex))
        }
        BlockKind::Attachment {
            rel_path,
            alt,
            kind,
        } => {
            let safe = sanitize_href(rel_path);
            let label = escape_html(alt);
            if *kind == AttachmentKind::Image {
                format!("<p><img src=\"{safe}\" alt=\"{label}\"/></p>")
            } else {
                format!("<p><a href=\"{safe}\">{label}</a></p>")
            }
        }
        BlockKind::Divider => "<hr/>".to_string(),
        BlockKind::RawCustom { tag, payload } => format!(
            "<div class=\"raw-custom\" data-tag=\"{}\">{}</div>",
            escape_html(tag),
            escape_html(payload)
        ),
    }
}

fn render_table_html(headers: &[String], rows: &[Vec<String>]) -> String {
    let mut html = String::from("<table><thead><tr>");
    for h in headers {
        let _ = write!(html, "<th>{}</th>", escape_html(h));
    }
    html.push_str("</tr></thead><tbody>");
    for row in rows {
        html.push_str("<tr>");
        for cell in row {
            let _ = write!(html, "<td>{}</td>", escape_html(cell));
        }
        html.push_str("</tr>");
    }
    html.push_str("</tbody></table>");
    html
}

/// Exports clean standalone Markdown text with normalized heading when `title` is provided.
#[must_use]
pub fn export_clean_markdown(title: &str, doc: &BlockDocument) -> String {
    let body = document_to_markdown(doc);
    let clean_title = title.trim();
    if clean_title.is_empty() {
        body
    } else {
        format!("# {clean_title}\n\n{body}")
    }
}

/// Exports an XSS-safe standalone HTML document ready for browser print or sharing.
#[must_use]
pub fn export_safe_html(title: &str, doc: &BlockDocument) -> String {
    let safe_title = escape_html(title.trim());
    let mut body = String::new();
    for node in &doc.blocks {
        body.push_str(&render_block_html(&node.kind));
        body.push('\n');
    }
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\"/>\n\
         <title>{safe_title}</title>\n\
         <style>body{{font-family:system-ui,sans-serif;max-width:780px;margin:2rem auto;padding:0 1rem;color:#171717;line-height:1.6}}\
         pre,code{{background:#f5f5f5;border-radius:6px;padding:2px 6px}}pre{{padding:12px;overflow:auto}}\
         blockquote,.callout{{border-left:3px solid #737373;padding:8px 14px;background:#f5f5f5;margin:12px 0}}\
         table{{border-collapse:collapse;width:100%;margin:12px 0}}th,td{{border:1px solid #e5e5e5;padding:6px 10px;text-align:left}}\
         .wikilink,.tag{{background:#f5f5f5;border:1px solid #e5e5e5;border-radius:999px;padding:1px 8px;font-size:12px}}</style>\n\
         </head>\n<body>\n<h1>{safe_title}</h1>\n{body}</body>\n</html>"
    )
}
