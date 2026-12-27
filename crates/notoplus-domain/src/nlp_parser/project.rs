use crate::nlp_parser::{
    CharEntry, KnownProjectRef, TextSpan, is_left_delim, match_any_phrase, match_phrase, skip_ws,
};

#[derive(Debug, Clone, Default)]
pub(crate) struct ParsedVoiceProject {
    pub(crate) project_id: Option<String>,
    pub(crate) project_name: Option<String>,
    pub(crate) is_new_project: bool,
    pub(crate) spans: Vec<TextSpan>,
}

fn normalize_key(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn is_word_boundary_byte(text: &str, byte_idx: usize) -> bool {
    if byte_idx >= text.len() {
        return true;
    }
    let Some(ch) = text[byte_idx..].chars().next() else {
        return true;
    };
    ch.is_whitespace() || matches!(ch, ',' | '.' | ';' | ':' | '!' | '?' | '#' | ')' | ']')
}

fn find_project_trigger_span(entries: &[CharEntry]) -> Option<(usize, usize)> {
    let vi_connectors = ["và", "rồi"];
    let vi_verbs = ["cho", "đưa", "lưu", "thêm", "xếp", "gắn", "bỏ"];
    let vi_preps = ["vào dự án", "trong dự án", "thuộc dự án", "ở dự án"];
    let en_connectors = ["and", "then"];
    let en_verbs = ["add", "move", "put", "save"];
    let en_preps = ["into project", "to project", "in project"];

    for start in 0..entries.len() {
        if !is_left_delim(entries, start, &[',', '.', ';', ':', '!', '?']) {
            continue;
        }
        // Try Vietnamese trigger
        let mut cur = start;
        if let Some(a) = match_any_phrase(entries, cur, &vi_connectors) {
            let ws = skip_ws(entries, a);
            if ws > a {
                cur = ws;
            }
        }
        if let Some(a) = match_any_phrase(entries, cur, &vi_verbs) {
            let ws = skip_ws(entries, a);
            if ws > a {
                cur = ws;
            }
        }
        if let Some(after_prep) = match_any_phrase(entries, cur, &vi_preps) {
            let ws = skip_ws(entries, after_prep);
            if ws > after_prep {
                return Some((start, ws));
            }
        }
        // Try English trigger
        let mut en_cur = start;
        if let Some(a) = match_any_phrase(entries, en_cur, &en_connectors) {
            let ws = skip_ws(entries, a);
            if ws > a {
                en_cur = ws;
            }
        }
        if let Some(a) = match_any_phrase(entries, en_cur, &en_verbs) {
            let ws = skip_ws(entries, a);
            if ws > a {
                en_cur = ws;
            }
        }
        if let Some(after_prep) = match_any_phrase(entries, en_cur, &en_preps) {
            let ws = skip_ws(entries, after_prep);
            if ws > after_prep {
                return Some((start, ws));
            }
        }
    }
    None
}

fn find_matching_known_prefix<'a>(
    raw_text: &str,
    entries: &[CharEntry],
    value_entry_idx: usize,
    max_byte_end: usize,
    known_projects: &'a [KnownProjectRef],
) -> Option<(&'a KnownProjectRef, usize)> {
    if known_projects.is_empty() || value_entry_idx >= entries.len() {
        return None;
    }
    let mut sorted: Vec<&KnownProjectRef> = known_projects
        .iter()
        .filter(|p| !p.name.trim().is_empty())
        .collect();
    sorted.sort_by_key(|p| std::cmp::Reverse(p.name.trim().chars().count()));

    for proj in sorted {
        let clean_name = proj.name.trim();
        if let Some(after_idx) = match_phrase(entries, value_entry_idx, clean_name) {
            let end_byte = entries[after_idx - 1].end;
            if end_byte <= max_byte_end && is_word_boundary_byte(raw_text, end_byte) {
                return Some((proj, end_byte));
            }
        }
    }
    None
}

fn find_capture_limit(
    raw_text: &str,
    value_start_byte: usize,
    boundary_spans: &[TextSpan],
) -> usize {
    let mut limit = raw_text.len();
    for span in boundary_spans {
        if span.start >= value_start_byte && span.start < limit {
            limit = span.start;
        }
    }
    if let Some(rel_stop) =
        raw_text[value_start_byte..limit].find([',', '.', ';', ':', '!', '?', '#'])
    {
        limit = limit.min(value_start_byte + rel_stop);
    }
    limit
}

fn clean_captured_project_name(raw_capture: &str) -> String {
    let trailing_connectors = ["và", "với", "rồi", "kèm", "nhé", "nha", "đi", "and", "with"];
    let mut words: Vec<&str> = raw_capture
        .trim_matches(|c: char| c.is_whitespace() || matches!(c, ',' | '.' | ':' | ';' | '-'))
        .split_whitespace()
        .collect();
    while let Some(last) = words.last() {
        let lower = last.to_lowercase();
        if trailing_connectors.contains(&lower.as_str()) {
            words.pop();
        } else {
            break;
        }
    }
    let joined = words.join(" ");
    let cleaned = joined
        .trim_matches(|c: char| c.is_whitespace() || matches!(c, ',' | '.' | ':' | ';' | '-'))
        .trim();
    if cleaned.is_empty() {
        return String::new();
    }
    let mut chars = cleaned.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    format!("{}{}", first.to_uppercase(), chars.as_str())
}

fn extract_at_project(
    raw_text: &str,
    entries: &[CharEntry],
    known_projects: &[KnownProjectRef],
) -> Option<ParsedVoiceProject> {
    if known_projects.is_empty() {
        return None;
    }
    for i in 0..entries.len() {
        if entries[i].lc != '@' || !is_left_delim(entries, i, &[',', ';', '(']) {
            continue;
        }
        let val_idx = i + 1;
        if val_idx >= entries.len() || entries[val_idx].lc.is_whitespace() {
            continue;
        }
        if let Some((proj, end_byte)) =
            find_matching_known_prefix(raw_text, entries, val_idx, raw_text.len(), known_projects)
        {
            return Some(ParsedVoiceProject {
                project_id: Some(proj.id.clone()),
                project_name: Some(proj.name.clone()),
                is_new_project: false,
                spans: vec![TextSpan {
                    start: entries[i].start,
                    end: end_byte,
                }],
            });
        }
    }
    None
}

pub(crate) fn extract_project_from_text(
    raw_text: &str,
    entries: &[CharEntry],
    boundary_spans: &[TextSpan],
    known_projects: &[KnownProjectRef],
) -> ParsedVoiceProject {
    let Some((trig_start_idx, value_start_idx)) = find_project_trigger_span(entries) else {
        return extract_at_project(raw_text, entries, known_projects).unwrap_or_default();
    };
    if value_start_idx >= entries.len() {
        return ParsedVoiceProject::default();
    }
    let trig_start_byte = entries[trig_start_idx].start;
    let value_start_byte = entries[value_start_idx].start;
    let capture_limit = find_capture_limit(raw_text, value_start_byte, boundary_spans);
    if capture_limit <= value_start_byte {
        return ParsedVoiceProject::default();
    }

    if let Some((proj, end_byte)) = find_matching_known_prefix(
        raw_text,
        entries,
        value_start_idx,
        capture_limit,
        known_projects,
    ) {
        return ParsedVoiceProject {
            project_id: Some(proj.id.clone()),
            project_name: Some(proj.name.clone()),
            is_new_project: false,
            spans: vec![TextSpan {
                start: trig_start_byte,
                end: end_byte,
            }],
        };
    }

    let cleaned_name = clean_captured_project_name(&raw_text[value_start_byte..capture_limit]);
    if cleaned_name.is_empty() {
        return ParsedVoiceProject::default();
    }
    let clean_key = normalize_key(&cleaned_name);
    if let Some(exact) = known_projects
        .iter()
        .find(|p| normalize_key(&p.name) == clean_key)
    {
        return ParsedVoiceProject {
            project_id: Some(exact.id.clone()),
            project_name: Some(exact.name.clone()),
            is_new_project: false,
            spans: vec![TextSpan {
                start: trig_start_byte,
                end: capture_limit,
            }],
        };
    }

    ParsedVoiceProject {
        project_id: None,
        project_name: Some(cleaned_name),
        is_new_project: true,
        spans: vec![TextSpan {
            start: trig_start_byte,
            end: capture_limit,
        }],
    }
}
