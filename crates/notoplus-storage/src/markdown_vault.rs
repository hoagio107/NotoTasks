use crate::error::{StorageError, StorageResult};
use notoplus_domain::models::{BacklinkRef, NoteDocument, NoteMeta, NoteStorageFormat};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};

fn split_frontmatter(raw: &str) -> (&str, &str) {
    let trimmed = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let after_open = if let Some(rest) = trimmed.strip_prefix("---\r\n") {
        rest
    } else if let Some(rest) = trimmed.strip_prefix("---\n") {
        rest
    } else {
        return ("", trimmed);
    };

    if after_open == "---" {
        return ("", "");
    }
    if let Some(body) = after_open
        .strip_prefix("---\r\n")
        .or_else(|| after_open.strip_prefix("---\n"))
    {
        return (
            "",
            body.strip_prefix("\r\n")
                .or_else(|| body.strip_prefix('\n'))
                .unwrap_or(body),
        );
    }

    let mut offset = 0_usize;
    for line in after_open.split_inclusive('\n') {
        let bare = line.trim_end_matches(['\r', '\n']);
        if bare == "---" {
            let yaml = after_open[..offset].trim_end_matches(['\r', '\n']);
            let rest = &after_open[offset + line.len()..];
            let body = rest
                .strip_prefix("\r\n")
                .or_else(|| rest.strip_prefix('\n'))
                .unwrap_or(rest);
            return (yaml, body);
        }
        offset += line.len();
    }
    ("", trimmed)
}

fn take_string(map: &mut BTreeMap<String, Value>, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(val) = map.remove(*key)
            && let Some(s) = val.as_str()
        {
            let t = s.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }
    None
}

fn take_bool(map: &mut BTreeMap<String, Value>, keys: &[&str]) -> Option<bool> {
    for key in keys {
        if let Some(val) = map.remove(*key)
            && let Some(b) = val.as_bool()
        {
            return Some(b);
        }
    }
    None
}

fn take_i64(map: &mut BTreeMap<String, Value>, keys: &[&str]) -> Option<i64> {
    for key in keys {
        if let Some(val) = map.remove(*key)
            && let Some(n) = val.as_i64()
        {
            return Some(n);
        }
    }
    None
}

fn take_string_vec(map: &mut BTreeMap<String, Value>, keys: &[&str]) -> Vec<String> {
    for key in keys {
        if let Some(val) = map.remove(*key)
            && let Some(arr) = val.as_array()
        {
            return arr
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                .filter(|s| !s.is_empty())
                .collect();
        }
    }
    Vec::new()
}

/// Extracts `[[Target]]` / `[[Target|Alias]]` wiki-links while skipping fenced code blocks.
#[must_use]
pub fn extract_wiki_links(note_id: &str, markdown: &str) -> Vec<BacklinkRef> {
    let mut out = Vec::new();
    let mut in_fence = false;
    for line in markdown.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let mut cursor = line;
        while let Some(open) = cursor.find("[[") {
            let after_open = &cursor[open + 2..];
            let Some(close) = after_open.find("]]") else {
                break;
            };
            let inside = after_open[..close].trim();
            cursor = &after_open[close + 2..];
            if inside.is_empty() {
                continue;
            }
            let (target_part, alias_part) = inside.split_once('|').unwrap_or((inside, ""));
            let target_title = target_part.trim();
            let raw_link = format!("[[{inside}]]");
            let target_key = alias_part.trim();
            let resolved_key = if target_key.is_empty() {
                target_title.to_lowercase()
            } else {
                target_key.to_lowercase()
            };
            if !target_title.is_empty() {
                out.push(BacklinkRef {
                    source_note_id: note_id.to_string(),
                    target_key: resolved_key,
                    target_title: target_title.to_string(),
                    raw_link,
                });
            }
        }
    }
    out
}

/// Extracts `#inline_tag` tokens from markdown prose while ignoring headings and fenced code blocks.
#[must_use]
pub fn extract_inline_tags(markdown: &str) -> Vec<String> {
    let mut tags = Vec::new();
    let mut seen = HashSet::new();
    let mut in_fence = false;
    for line in markdown.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        for token in line.split_whitespace() {
            let clean =
                token.trim_matches(|c: char| matches!(c, ',' | '.' | ';' | ':' | ')' | '('));
            if let Some(tag_body) = clean.strip_prefix('#') {
                if tag_body.is_empty() || tag_body.starts_with('#') {
                    continue;
                }
                let valid = tag_body
                    .chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '/'));
                if valid && seen.insert(tag_body.to_lowercase()) {
                    tags.push(tag_body.to_string());
                }
            }
        }
    }
    tags
}

/// Parses a Markdown file with optional YAML frontmatter into a lossless `NoteDocument`.
///
/// # Errors
/// Returns `StorageError::Yaml` if the YAML frontmatter block is syntactically invalid.
pub fn parse_markdown_note(
    id_fallback: &str,
    rel_path: &str,
    folder_fallback: &str,
    raw_content: &str,
    mtime_ms: i64,
) -> StorageResult<NoteDocument> {
    let (yaml_src, body) = split_frontmatter(raw_content);
    let mut raw_map: BTreeMap<String, Value> = if yaml_src.trim().is_empty() {
        BTreeMap::new()
    } else {
        serde_yaml_ng::from_str(yaml_src).map_err(|source| StorageError::Yaml {
            context: "note frontmatter",
            source,
        })?
    };

    let id = take_string(&mut raw_map, &["id"]).unwrap_or_else(|| id_fallback.to_string());
    let title = take_string(&mut raw_map, &["title"]).unwrap_or_else(|| {
        body.lines()
            .find_map(|line| line.trim().strip_prefix("# ").map(|h| h.trim().to_string()))
            .unwrap_or_else(|| id.clone())
    });
    let notebook_id = take_string(&mut raw_map, &["notebookId", "notebook_id", "folder"])
        .unwrap_or_else(|| folder_fallback.to_string());
    let created_at = take_i64(&mut raw_map, &["createdAt", "created_at"]).unwrap_or(mtime_ms);
    let updated_at = take_i64(&mut raw_map, &["updatedAt", "updated_at"]).unwrap_or(mtime_ms);
    let tags = take_string_vec(&mut raw_map, &["tags"]);
    let inline_tags = extract_inline_tags(body);
    let outgoing_links = extract_wiki_links(&id, body);

    let meta = NoteMeta {
        id,
        notebook_id,
        title,
        created_at,
        updated_at,
        is_locked: take_bool(&mut raw_map, &["isLocked", "is_locked"]),
        cover_image: take_string(&mut raw_map, &["coverImage", "cover_image"]),
        is_archived: take_bool(&mut raw_map, &["isArchived", "is_archived"]),
        is_trashed: take_bool(&mut raw_map, &["isTrashed", "is_trashed"]),
        is_favorite: take_bool(&mut raw_map, &["isFavorite", "is_favorite"]),
        is_template: take_bool(&mut raw_map, &["isTemplate", "is_template"]),
        tags,
        inline_tags: inline_tags.clone(),
        icon: take_string(&mut raw_map, &["icon"]),
        format: NoteStorageFormat::Markdown,
        rel_path: rel_path.to_string(),
        extra: BTreeMap::new(),
    };

    Ok(NoteDocument {
        meta,
        body_markdown: body.to_string(),
        raw_json: None,
        frontmatter_extra: raw_map,
        outgoing_links,
        inline_tags,
    })
}

/// Serializes a `NoteDocument` back to Markdown + YAML frontmatter while preserving `frontmatter_extra`.
///
/// # Errors
/// Returns `StorageError::Yaml` if YAML serialization fails.
pub fn serialize_markdown_note(doc: &NoteDocument) -> StorageResult<String> {
    let mut map = doc.frontmatter_extra.clone();
    map.insert("id".to_string(), Value::String(doc.meta.id.clone()));
    map.insert("title".to_string(), Value::String(doc.meta.title.clone()));
    if !doc.meta.notebook_id.is_empty() && doc.meta.notebook_id != "default" {
        map.insert(
            "notebookId".to_string(),
            Value::String(doc.meta.notebook_id.clone()),
        );
    }
    map.insert("createdAt".to_string(), Value::from(doc.meta.created_at));
    map.insert("updatedAt".to_string(), Value::from(doc.meta.updated_at));
    if !doc.meta.tags.is_empty() {
        map.insert(
            "tags".to_string(),
            Value::Array(doc.meta.tags.iter().cloned().map(Value::String).collect()),
        );
    }
    if let Some(v) = doc.meta.is_favorite.filter(|b| *b) {
        map.insert("isFavorite".to_string(), Value::Bool(v));
    }
    if let Some(v) = doc.meta.is_trashed.filter(|b| *b) {
        map.insert("isTrashed".to_string(), Value::Bool(v));
    }
    if let Some(v) = doc.meta.is_archived.filter(|b| *b) {
        map.insert("isArchived".to_string(), Value::Bool(v));
    }
    if let Some(v) = doc.meta.is_template.filter(|b| *b) {
        map.insert("isTemplate".to_string(), Value::Bool(v));
    }
    if let Some(v) = doc.meta.is_locked.filter(|b| *b) {
        map.insert("isLocked".to_string(), Value::Bool(v));
    }
    if let Some(icon) = doc.meta.icon.as_deref().filter(|s| !s.is_empty()) {
        map.insert("icon".to_string(), Value::String(icon.to_string()));
    }
    if let Some(cover) = doc.meta.cover_image.as_deref().filter(|s| !s.is_empty()) {
        map.insert("coverImage".to_string(), Value::String(cover.to_string()));
    }

    let yaml = serde_yaml_ng::to_string(&map).map_err(|source| StorageError::Yaml {
        context: "note frontmatter serialize",
        source,
    })?;
    let body = doc.body_markdown.trim_start_matches('\n');
    Ok(format!("---\n{yaml}---\n\n{body}"))
}

/// Extracts readable plain text from legacy `BlockNote` JSON content arrays for full-text indexing.
#[must_use]
pub fn extract_plain_text_from_blocknote(value: &Value) -> String {
    let mut parts = Vec::new();
    collect_text_recursive(value, &mut parts);
    parts.join(" ")
}

fn collect_text_recursive(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Array(items) => {
            for item in items {
                collect_text_recursive(item, out);
            }
        }
        Value::Object(map) => {
            if let Some(Value::String(text)) = map.get("text")
                && !text.trim().is_empty()
            {
                out.push(text.trim().to_string());
            }
            if let Some(content) = map.get("content") {
                collect_text_recursive(content, out);
            }
            if let Some(children) = map.get("children") {
                collect_text_recursive(children, out);
            }
        }
        Value::String(s) => {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                out.push(trimmed.to_string());
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}
