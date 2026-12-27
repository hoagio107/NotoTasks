//! Pure-Rust Vietnamese & English natural-language task parser matching `packages/tasks`.

mod clock;
mod date;
mod project;

use crate::models::{Priority, ReminderMode, ReminderRecord, RepeatConfig, RepeatUnit, TaskRecord};
use crate::recurrence::{
    calculate_next_occurrence, local_ms_to_naive_date, naive_date_to_local_midnight_ms,
};
use chrono::{Datelike, Duration, Local, TimeZone, Timelike};
use date::{
    DEFAULT_REMINDER_MORNING_MINUTES, apply_clock_to_local_date, parse_voice_schedule_and_reminders,
};
use project::extract_project_from_text;
use std::collections::HashSet;

const MS_PER_MINUTE: i64 = 60_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextSpan {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownProjectRef {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct ParsedNaturalTask {
    pub title: String,
    pub scheduled_date: Option<i64>,
    pub due_date: Option<i64>,
    pub has_time: bool,
    pub is_alarm: bool,
    pub priority: Priority,
    pub tags: Vec<String>,
    pub project_id: Option<String>,
    pub project_name: Option<String>,
    pub is_new_project: bool,
    pub reminders: Vec<ReminderRecord>,
    pub repeat_config: Option<RepeatConfig>,
    pub raw_text: String,
}

#[derive(Debug, Clone, Default)]
pub struct GoogleTaskEnrichOptions {
    pub default_snooze_minutes: Option<i64>,
    pub known_projects: Vec<KnownProjectRef>,
    pub now_ms: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct GoogleTaskEnrichResult {
    pub task: TaskRecord,
    pub was_enriched: bool,
    pub new_project_name: Option<String>,
}

#[derive(Clone, Copy)]
pub(crate) struct CharEntry {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) lc: char,
}

pub(crate) fn build_entries(raw: &str) -> Vec<CharEntry> {
    raw.char_indices()
        .map(|(start, ch)| CharEntry {
            start,
            end: start + ch.len_utf8(),
            lc: ch.to_lowercase().next().unwrap_or(ch),
        })
        .collect()
}

pub(crate) fn skip_ws(entries: &[CharEntry], mut idx: usize) -> usize {
    while idx < entries.len() && entries[idx].lc.is_whitespace() {
        idx += 1;
    }
    idx
}

pub(crate) fn is_left_delim(entries: &[CharEntry], idx: usize, extra: &[char]) -> bool {
    if idx == 0 {
        return true;
    }
    let prev = entries[idx - 1].lc;
    prev.is_whitespace() || extra.contains(&prev)
}

pub(crate) fn is_right_delim(entries: &[CharEntry], idx: usize) -> bool {
    if idx >= entries.len() {
        return true;
    }
    let ch = entries[idx].lc;
    ch.is_whitespace() || matches!(ch, ',' | '.' | ';' | ':' | '!' | '?')
}

pub(crate) fn span_of(entries: &[CharEntry], start_idx: usize, end_idx: usize) -> TextSpan {
    TextSpan {
        start: entries[start_idx].start,
        end: entries[end_idx.saturating_sub(1)].end,
    }
}

pub(crate) fn match_phrase(entries: &[CharEntry], mut idx: usize, phrase: &str) -> Option<usize> {
    let mut chars = phrase.chars().peekable();
    while let Some(pc) = chars.next() {
        if pc.is_whitespace() {
            while chars.peek().is_some_and(|c| c.is_whitespace()) {
                chars.next();
            }
            let next = skip_ws(entries, idx);
            if next == idx {
                return None;
            }
            idx = next;
        } else {
            let expected = pc.to_lowercase().next().unwrap_or(pc);
            if idx >= entries.len() || entries[idx].lc != expected {
                return None;
            }
            idx += 1;
        }
    }
    Some(idx)
}

pub(crate) fn match_any_phrase(
    entries: &[CharEntry],
    idx: usize,
    phrases: &[&str],
) -> Option<usize> {
    for &p in phrases {
        if let Some(end) = match_phrase(entries, idx, p) {
            return Some(end);
        }
    }
    None
}

pub(crate) fn read_uint(
    entries: &[CharEntry],
    start: usize,
    max_digits: usize,
) -> Option<(u32, usize)> {
    let mut idx = start;
    let mut value = 0_u32;
    let mut digits = 0_usize;
    while idx < entries.len() && digits < max_digits {
        let Some(d) = entries[idx].lc.to_digit(10) else {
            break;
        };
        value = value.saturating_mul(10).saturating_add(d);
        idx += 1;
        digits += 1;
    }
    if digits == 0 {
        return None;
    }
    // Reject if more digits immediately follow `max_digits`
    if idx < entries.len() && entries[idx].lc.is_ascii_digit() {
        return None;
    }
    Some((value, idx))
}

fn strip_spans_from_text(raw: &str, spans: &[TextSpan]) -> String {
    if spans.is_empty() {
        return raw.to_string();
    }
    let mut sorted = spans.to_vec();
    sorted.sort_by_key(|s| (s.start, s.end));
    let mut cursor = 0_usize;
    let mut result = String::with_capacity(raw.len());
    for span in sorted {
        let s = span.start.min(raw.len());
        let e = span.end.min(raw.len());
        if s < cursor {
            cursor = cursor.max(e);
            continue;
        }
        result.push_str(&raw[cursor..s]);
        result.push(' ');
        cursor = e;
    }
    result.push_str(&raw[cursor..]);
    result
}

fn try_match_vi_alarm_at(entries: &[CharEntry], start: usize) -> Option<usize> {
    let conns = ["và", "rồi", "với", "kèm", "có", "nhớ", "hãy"];
    let verbs1 = ["bật", "đặt", "hẹn", "mở", "cài", "kèm", "để", "phát"];
    let suffixes1 = [
        "cho tôi",
        "cho mình",
        "cho em",
        "cho anh",
        "cho chị",
        "lên",
        "nhé",
        "nha",
        "đi",
    ];
    let mut cur = start;
    if let Some(a) = match_any_phrase(entries, cur, &conns) {
        let ws = skip_ws(entries, a);
        if ws > a {
            cur = ws;
        }
    }
    let after_conn = cur;
    if let Some(a) = match_any_phrase(entries, cur, &verbs1) {
        cur = skip_ws(entries, a);
    }
    if let Some(a) = match_phrase(entries, cur, "chuông") {
        let ws = skip_ws(entries, a);
        if ws > a {
            cur = ws;
        }
    }
    if let Some(after_bt) = match_phrase(entries, cur, "báo thức") {
        let mut end = after_bt;
        let ws = skip_ws(entries, after_bt);
        if ws > after_bt
            && let Some(after_s) = match_any_phrase(entries, ws, &suffixes1)
        {
            end = after_s;
        }
        if is_right_delim(entries, end) {
            return Some(end);
        }
    }
    // Pattern 2: (bật|đổ|reo|hẹn|mở) chuông [báo thức|lên|nhé|nha]
    let verbs2 = ["bật", "đổ", "reo", "hẹn", "mở"];
    if let Some(a) = match_any_phrase(entries, after_conn, &verbs2) {
        let ws = skip_ws(entries, a);
        if ws > a
            && let Some(after_ch) = match_phrase(entries, ws, "chuông")
        {
            let mut end = after_ch;
            let ws2 = skip_ws(entries, after_ch);
            if ws2 > after_ch
                && let Some(after_s) =
                    match_any_phrase(entries, ws2, &["báo thức", "lên", "nhé", "nha"])
            {
                end = after_s;
            }
            if is_right_delim(entries, end) {
                return Some(end);
            }
        }
    }
    None
}

fn try_match_en_alarm_at(entries: &[CharEntry], start: usize) -> Option<usize> {
    let mut cur = start;
    if let Some(a) = match_any_phrase(entries, cur, &["and", "with"]) {
        let ws = skip_ws(entries, a);
        if ws > a {
            cur = ws;
        }
    }
    if let Some(a) = match_any_phrase(entries, cur, &["turn on", "enable", "ring", "with", "set"]) {
        let ws = skip_ws(entries, a);
        if ws > a {
            cur = ws;
        }
    }
    let after_alarm = match_phrase(entries, cur, "alarm")?;
    let mut end = after_alarm;
    let ws = skip_ws(entries, after_alarm);
    if ws > after_alarm
        && let Some(after_clk) = match_phrase(entries, ws, "clock")
    {
        end = after_clk;
    }
    is_right_delim(entries, end).then_some(end)
}

/// Detects spoken or tagged alarm-clock intent and returns spans to strip from the title.
#[must_use]
pub fn extract_alarm_intent_from_text(text: &str) -> (bool, Vec<TextSpan>) {
    let entries = build_entries(text);
    let mut spans = Vec::new();
    let mut i = 0_usize;
    while i < entries.len() {
        if let Some(end) = match_any_phrase(&entries, i, &["[báo thức]", "[baothuc]", "[alarm]"])
        {
            spans.push(span_of(&entries, i, end));
            i = end;
            continue;
        }
        if is_left_delim(&entries, i, &[',', '.', ';', ':', '!', '?']) {
            if let Some(end) = match_any_phrase(&entries, i, &["#báothức", "#baothuc", "#alarm"])
                && is_right_delim(&entries, end)
            {
                spans.push(span_of(&entries, i, end));
                i = end;
                continue;
            }
            if let Some(end) =
                try_match_vi_alarm_at(&entries, i).or_else(|| try_match_en_alarm_at(&entries, i))
            {
                spans.push(span_of(&entries, i, end));
                i = end;
                continue;
            }
        }
        i += 1;
    }
    (!spans.is_empty(), spans)
}

fn extract_tags(raw: &str, entries: &[CharEntry]) -> (Vec<String>, Vec<TextSpan>) {
    let mut tags = Vec::new();
    let mut spans = Vec::new();
    let mut seen = HashSet::new();
    let mut i = 0_usize;
    while i < entries.len() {
        if entries[i].lc == '#' {
            let mut end = i + 1;
            while end < entries.len()
                && (entries[end].lc.is_alphanumeric() || matches!(entries[end].lc, '_' | '-'))
            {
                end += 1;
            }
            if end > i + 1 {
                let tag_slice = &raw[entries[i + 1].start..entries[end - 1].end];
                let lower = tag_slice.to_lowercase();
                if !matches!(lower.as_str(), "alarm" | "baothuc" | "báothức") && seen.insert(lower)
                {
                    tags.push(tag_slice.to_string());
                }
                spans.push(span_of(entries, i, end));
                i = end;
                continue;
            }
        }
        i += 1;
    }
    (tags, spans)
}

fn extract_priority(entries: &[CharEntry]) -> (Priority, Vec<TextSpan>) {
    let rules: &[(&str, Priority)] = &[
        ("rất gấp", Priority::Urgent),
        ("khẩn cấp", Priority::Urgent),
        ("cực gấp", Priority::Urgent),
        ("urgent", Priority::Urgent),
        ("ưu tiên cao", Priority::High),
        ("quan trọng", Priority::High),
        ("high priority", Priority::High),
        ("ưu tiên trung bình", Priority::Medium),
        ("medium priority", Priority::Medium),
        ("ưu tiên thấp", Priority::Low),
        ("không gấp", Priority::Low),
        ("low priority", Priority::Low),
    ];
    for &(phrase, prio) in rules {
        for i in 0..entries.len() {
            if is_left_delim(entries, i, &[',', ';'])
                && let Some(end) = match_phrase(entries, i, phrase)
                && is_right_delim(entries, end)
            {
                return (prio, vec![span_of(entries, i, end)]);
            }
        }
    }
    (Priority::None, Vec::new())
}

fn extract_repeat(
    entries: &[CharEntry],
    scheduled_date: Option<i64>,
    is_lunar_date: bool,
    now_ms: i64,
) -> (Option<RepeatConfig>, Vec<TextSpan>) {
    let rules: &[(&str, RepeatUnit)] = &[
        ("hằng ngày", RepeatUnit::Day),
        ("hàng ngày", RepeatUnit::Day),
        ("mỗi ngày", RepeatUnit::Day),
        ("every day", RepeatUnit::Day),
        ("daily", RepeatUnit::Day),
        ("hằng tuần", RepeatUnit::Week),
        ("hàng tuần", RepeatUnit::Week),
        ("mỗi tuần", RepeatUnit::Week),
        ("every week", RepeatUnit::Week),
        ("weekly", RepeatUnit::Week),
        ("hằng tháng", RepeatUnit::Month),
        ("hàng tháng", RepeatUnit::Month),
        ("mỗi tháng", RepeatUnit::Month),
        ("every month", RepeatUnit::Month),
        ("monthly", RepeatUnit::Month),
        ("hằng năm", RepeatUnit::Year),
        ("hàng năm", RepeatUnit::Year),
        ("mỗi năm", RepeatUnit::Year),
        ("every year", RepeatUnit::Year),
        ("yearly", RepeatUnit::Year),
    ];
    for &(phrase, unit) in rules {
        for i in 0..entries.len() {
            if is_left_delim(entries, i, &[',', ';'])
                && let Some(end) = match_phrase(entries, i, phrase)
                && is_right_delim(entries, end)
            {
                let start_day = local_ms_to_naive_date(scheduled_date.unwrap_or(now_ms));
                let mut cfg = RepeatConfig {
                    repeat_unit: unit,
                    repeat_interval: 1,
                    start_date: Some(naive_date_to_local_midnight_ms(start_day)),
                    selected_week_days: None,
                    selected_month_days: None,
                    skip_weekends: None,
                    calendar_type: Some(if is_lunar_date {
                        "lunar".to_string()
                    } else {
                        "solar".to_string()
                    }),
                    end_mode: Some("never".to_string()),
                    end_date: None,
                    end_occurrences: None,
                    month_repeat_mode: None,
                    month_on_the_rows: None,
                    year_repeat_mode: None,
                    year_each_rows: None,
                    year_on_the_rows: None,
                    missing_day_strategy: None,
                    excluded_dates: None,
                    extra: std::collections::BTreeMap::new(),
                };
                if unit == RepeatUnit::Week
                    && let Some(sched) = scheduled_date
                {
                    let dow = i32::try_from(
                        local_ms_to_naive_date(sched)
                            .weekday()
                            .num_days_from_sunday(),
                    )
                    .unwrap_or(0);
                    cfg.selected_week_days = Some(vec![dow]);
                }
                return (Some(cfg), vec![span_of(entries, i, end)]);
            }
        }
    }
    (None, Vec::new())
}

fn strip_leading_intent_prefixes(input: &str) -> String {
    let prefixes = [
        "hey nototasks ơi",
        "hey nototasks",
        "hey noto ơi",
        "hey noto",
        "ok nototasks ơi",
        "ok nototasks",
        "ok noto ơi",
        "ok noto",
        "ê nototasks ơi",
        "ê nototasks",
        "ê noto ơi",
        "ê noto",
        "này nototasks ơi",
        "này nototasks",
        "này noto ơi",
        "này noto",
        "mở nototasks và",
        "mở nototasks",
        "mở noto và",
        "mở noto",
        "nototasks và",
        "nototasks",
        "noto và",
        "thêm công việc mới là",
        "thêm công việc mới",
        "thêm công việc là",
        "thêm công việc",
        "tạo công việc mới là",
        "tạo công việc mới",
        "tạo công việc là",
        "tạo công việc",
        "ghi công việc mới",
        "ghi công việc",
        "thêm việc mới là",
        "thêm việc mới",
        "thêm việc",
        "tạo việc mới",
        "tạo việc",
        "nhắc nhở tôi",
        "nhắc nhở mình",
        "nhắc nhở em",
        "nhắc nhở anh",
        "nhắc nhở chị",
        "nhắc nhở giùm",
        "nhắc nhở",
        "nhắc tôi",
        "nhắc mình",
        "nhắc em",
        "nhắc anh",
        "nhắc chị",
        "nhắc giùm",
        "nhắc",
        "báo thức cho tôi",
        "báo thức",
        "remind me to",
        "remind me",
        "add a task to",
        "add a task",
        "add task to",
        "add task",
    ];
    let mut current = input.trim_start().to_string();
    loop {
        let entries = build_entries(&current);
        let mut matched_end = None;
        for &pref in &prefixes {
            if let Some(end) = match_phrase(&entries, 0, pref)
                && (end >= entries.len()
                    || entries[end].lc.is_whitespace()
                    || matches!(entries[end].lc, ',' | '.' | ':' | '-'))
            {
                matched_end = Some(entries[end.saturating_sub(1)].end);
                break;
            }
        }
        let Some(byte_end) = matched_end else {
            break;
        };
        current = current[byte_end..]
            .trim_start_matches(|c: char| c.is_whitespace() || matches!(c, ',' | '.' | ':' | '-'))
            .to_string();
    }
    current
}

fn clean_task_title(raw_remaining: &str) -> String {
    let mut text = strip_leading_intent_prefixes(raw_remaining);
    let entries = build_entries(&text);
    for &lead in &["về việc", "để", "phải", "là"] {
        if let Some(end) = match_phrase(&entries, 0, lead)
            && end < entries.len()
            && entries[end].lc.is_whitespace()
        {
            text = text[entries[end].start..].trim_start().to_string();
            break;
        }
    }
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed
        .trim_matches(|c: char| c.is_whitespace() || matches!(c, ',' | '.' | ':' | ';' | '-'));
    let mut words: Vec<&str> = trimmed.split_whitespace().collect();
    let orphan_trail = ["và", "với", "rồi", "kèm", "lúc", "vào", "and", "with"];
    while let Some(last) = words.last() {
        let lower = last.to_lowercase();
        if orphan_trail.contains(&lower.as_str()) {
            words.pop();
        } else {
            break;
        }
    }
    let final_joined = words.join(" ");
    let final_clean = final_joined
        .trim_matches(|c: char| c.is_whitespace() || matches!(c, ',' | '.' | ':' | ';' | '-'))
        .trim();
    if final_clean.is_empty() {
        return String::new();
    }
    let mut chars = final_clean.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    format!("{}{}", first.to_uppercase(), chars.as_str())
}

/// Parses a Vietnamese or English natural-language task command into structured task fields.
#[must_use]
pub fn parse_natural_task_command(
    raw_text: &str,
    now_ms: i64,
    known_projects: &[KnownProjectRef],
) -> ParsedNaturalTask {
    let trimmed = raw_text.trim();
    let entries = build_entries(trimmed);
    let schedule = parse_voice_schedule_and_reminders(&entries, now_ms);
    let (is_alarm, alarm_spans) = extract_alarm_intent_from_text(trimmed);
    let (tags, tag_spans) = extract_tags(trimmed, &entries);
    let (priority, priority_spans) = extract_priority(&entries);
    let (repeat_config, repeat_spans) = extract_repeat(
        &entries,
        schedule.scheduled_date,
        schedule.is_lunar_date,
        now_ms,
    );

    let mut scheduled_date = schedule.scheduled_date;
    let mut due_date = schedule.due_date;
    let has_time = schedule.has_time;

    if let Some(ref cfg) = repeat_config
        && scheduled_date.is_none()
    {
        let today = local_ms_to_naive_date(now_ms);
        let yesterday_ms = naive_date_to_local_midnight_ms(today - Duration::days(1));
        let first_ms = calculate_next_occurrence(yesterday_ms, cfg, 0)
            .unwrap_or_else(|| naive_date_to_local_midnight_ms(today));
        scheduled_date = Some(first_ms);
        due_date = Some(first_ms);
    }

    let mut base_spans = Vec::new();
    base_spans.extend(schedule.spans_to_strip);
    base_spans.extend(alarm_spans);
    base_spans.extend(tag_spans);
    base_spans.extend(priority_spans);
    base_spans.extend(repeat_spans);

    let proj = extract_project_from_text(trimmed, &entries, &base_spans, known_projects);
    let mut all_spans = base_spans;
    all_spans.extend(proj.spans);

    let remaining = strip_spans_from_text(trimmed, &all_spans);
    let mut title = clean_task_title(&remaining);
    if title.is_empty() {
        title = clean_task_title(trimmed);
    }
    if title.is_empty() {
        title = trimmed.to_string();
    }

    let mut reminders = Vec::new();
    if let (Some(offset), Some(sched_ms)) = (schedule.reminder_offset_minutes, scheduled_date) {
        let anchor_ms = due_date.unwrap_or(sched_ms);
        reminders.push(ReminderRecord {
            id: uuid::Uuid::new_v4().to_string(),
            r#type: "once".to_string(),
            time: anchor_ms + offset * MS_PER_MINUTE,
            reminder_mode: Some(ReminderMode::Relative),
            offset_minutes: Some(offset),
            is_alarm: Some(is_alarm),
            snooze_minutes: None,
            status: Some("pending".to_string()),
            ..ReminderRecord::default()
        });
    }

    ParsedNaturalTask {
        title,
        scheduled_date,
        due_date,
        has_time,
        is_alarm,
        priority,
        tags,
        project_id: proj.project_id,
        project_name: proj.project_name,
        is_new_project: proj.is_new_project,
        reminders,
        repeat_config,
        raw_text: trimmed.to_string(),
    }
}

fn preserve_time_of_day(base_day_ms: i64, clock_source_ms: i64) -> i64 {
    let base_day = local_ms_to_naive_date(base_day_ms);
    let (h, m) = Local
        .timestamp_millis_opt(clock_source_ms)
        .single()
        .map_or((0, 0), |dt| (dt.hour(), dt.minute()));
    apply_clock_to_local_date(base_day, h, m)
}

fn compute_reminder_timestamp(anchor_ms: i64, offset_minutes: i64, has_time: bool) -> i64 {
    let base = if has_time {
        anchor_ms
    } else {
        naive_date_to_local_midnight_ms(local_ms_to_naive_date(anchor_ms))
    };
    base + offset_minutes * MS_PER_MINUTE
}

/// Enriches a newly imported Google Task (e.g., created via Hey Google voice assistant)
/// by extracting natural-language clock time, alarm intent, repeat rule, priority, tags, and project.
#[must_use]
pub fn enrich_imported_google_task(
    fields: &TaskRecord,
    options: &GoogleTaskEnrichOptions,
) -> GoogleTaskEnrichResult {
    let now_ms = options
        .now_ms
        .unwrap_or_else(|| chrono::Utc::now().timestamp_millis());
    let parsed = parse_natural_task_command(&fields.title, now_ms, &options.known_projects);
    let notes_alarm = fields
        .description
        .as_deref()
        .is_some_and(|d| extract_alarm_intent_from_text(d).0);
    let is_alarm = parsed.is_alarm || notes_alarm;

    let has_cue = is_alarm
        || parsed.has_time
        || !parsed.reminders.is_empty()
        || parsed.repeat_config.is_some()
        || parsed.project_name.is_some()
        || parsed.priority != Priority::None
        || !parsed.tags.is_empty();
    if !has_cue {
        return GoogleTaskEnrichResult {
            task: fields.clone(),
            was_enriched: false,
            new_project_name: None,
        };
    }

    let (scheduled_date, has_time) = match (
        fields.scheduled_date,
        parsed.has_time,
        parsed.scheduled_date,
    ) {
        (Some(base), true, Some(parsed_ms)) => (Some(preserve_time_of_day(base, parsed_ms)), true),
        (Some(base), _, _) => (Some(base), fields.has_time.unwrap_or(false)),
        (None, _, _) => (parsed.scheduled_date, parsed.has_time),
    };

    let reminders = scheduled_date.and_then(|anchor| {
        if !parsed.reminders.is_empty() {
            let list: Vec<ReminderRecord> = parsed
                .reminders
                .iter()
                .map(|rem| {
                    let offset = rem.offset_minutes.unwrap_or(if has_time {
                        0
                    } else {
                        DEFAULT_REMINDER_MORNING_MINUTES
                    });
                    let mut next = rem.clone();
                    next.offset_minutes = Some(offset);
                    next.time = compute_reminder_timestamp(anchor, offset, has_time);
                    next.is_alarm = Some(rem.is_alarm.unwrap_or(false) || is_alarm);
                    if next.snooze_minutes.is_none() {
                        next.snooze_minutes = options.default_snooze_minutes;
                    }
                    next
                })
                .collect();
            return Some(list);
        }
        if !is_alarm {
            return None;
        }
        let offset = if has_time {
            0
        } else {
            DEFAULT_REMINDER_MORNING_MINUTES
        };
        Some(vec![ReminderRecord {
            id: uuid::Uuid::new_v4().to_string(),
            r#type: "once".to_string(),
            time: compute_reminder_timestamp(anchor, offset, has_time),
            reminder_mode: Some(ReminderMode::Relative),
            offset_minutes: Some(offset),
            is_alarm: Some(true),
            snooze_minutes: options.default_snooze_minutes,
            status: Some("pending".to_string()),
            ..ReminderRecord::default()
        }])
    });

    let mut enriched = fields.clone();
    if !parsed.title.is_empty() {
        enriched.title = parsed.title;
    }
    enriched.scheduled_date = scheduled_date;
    enriched.due_date = scheduled_date;
    enriched.has_time = Some(has_time);
    if parsed.project_id.is_some() {
        enriched.project_id = parsed.project_id;
    }
    if parsed.priority != Priority::None {
        enriched.priority = Some(parsed.priority);
    }
    if !parsed.tags.is_empty() {
        enriched.tags = Some(parsed.tags);
    }
    if parsed.repeat_config.is_some() {
        enriched.repeat_config = parsed.repeat_config;
    }
    if reminders.is_some() {
        enriched.reminders = reminders;
    }

    GoogleTaskEnrichResult {
        task: enriched,
        was_enriched: true,
        new_project_name: parsed
            .is_new_project
            .then_some(parsed.project_name)
            .flatten(),
    }
}
