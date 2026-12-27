use crate::nlp_parser::{
    CharEntry, TextSpan, is_left_delim, is_right_delim, match_any_phrase, read_uint, skip_ws,
    span_of,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParsedClockTime {
    pub(crate) hours: u32,
    pub(crate) minutes: u32,
    pub(crate) spans: Vec<TextSpan>,
}

const MERIDIEMS: &[(&str, MeridiemKind)] = &[
    ("chiều", MeridiemKind::Pm),
    ("chieu", MeridiemKind::Pm),
    ("khuya", MeridiemKind::Pm),
    ("sáng", MeridiemKind::Am),
    ("sang", MeridiemKind::Am),
    ("trưa", MeridiemKind::Noon),
    ("trua", MeridiemKind::Noon),
    ("tối", MeridiemKind::Pm),
    ("toi", MeridiemKind::Pm),
    ("đêm", MeridiemKind::Pm),
    ("pm", MeridiemKind::Pm),
    ("am", MeridiemKind::Am),
];

#[derive(Clone, Copy)]
enum MeridiemKind {
    Am,
    Pm,
    Noon,
}

fn normalize_hour(hour: u32, meridiem: Option<MeridiemKind>) -> u32 {
    match meridiem {
        Some(MeridiemKind::Pm) if hour < 12 => hour + 12,
        Some(MeridiemKind::Am) if hour == 12 => 0,
        Some(MeridiemKind::Noon) if hour < 10 => hour + 12,
        _ => hour,
    }
}

pub(crate) fn parse_relative_offset_minutes(entries: &[CharEntry]) -> (Option<i64>, Vec<TextSpan>) {
    let triggers = ["remind me", "remind", "nhắc", "báo"];
    let befores = ["trước", "before"];
    let units: &[(&str, bool)] = &[
        ("minutes", false),
        ("minute", false),
        ("hours", true),
        ("tiếng", true),
        ("phút", false),
        ("mins", false),
        ("hour", true),
        ("giờ", true),
        ("min", false),
        ("h", true),
        ("p", false),
    ];

    for start in 0..entries.len() {
        if !is_left_delim(entries, start, &[',', ';']) {
            continue;
        }
        let Some(after_trig) = match_any_phrase(entries, start, &triggers) else {
            continue;
        };
        let ws1 = skip_ws(entries, after_trig);
        if ws1 == after_trig {
            continue;
        }
        let Some(after_before) = match_any_phrase(entries, ws1, &befores) else {
            continue;
        };
        let ws2 = skip_ws(entries, after_before);
        if ws2 == after_before {
            continue;
        }
        let Some((amount, after_num)) = read_uint(entries, ws2, 3) else {
            continue;
        };
        if amount == 0 {
            continue;
        }
        let unit_start = skip_ws(entries, after_num);
        for &(unit_str, is_hour) in units {
            if let Some(after_unit) = crate::nlp_parser::match_phrase(entries, unit_start, unit_str)
                && is_right_delim(entries, after_unit)
            {
                let mins = i64::from(amount) * if is_hour { 60 } else { 1 };
                return (Some(-mins), vec![span_of(entries, start, after_unit)]);
            }
        }
    }
    (None, Vec::new())
}

fn try_parse_full_clock_at(entries: &[CharEntry], start: usize) -> Option<ParsedClockTime> {
    if !is_left_delim(entries, start, &[',', ';']) {
        return None;
    }
    let mut cur = start;
    if let Some(after_prep) = match_any_phrase(entries, cur, &["lúc", "vào", "từ", "at"]) {
        let ws = skip_ws(entries, after_prep);
        if ws > after_prep {
            cur = ws;
        }
    }
    let (raw_hour, after_hour) = read_uint(entries, cur, 2)?;
    if raw_hour > 23 {
        return None;
    }
    let sep_start = skip_ws(entries, after_hour);
    let after_sep = match_any_phrase(entries, sep_start, &["giờ", "g", "h", ":"])?;
    // Prevent matching words like "20 g..." where 'g'/'h' continues into an alphabetic word.
    if after_sep < entries.len() && entries[after_sep].lc.is_alphabetic() {
        return None;
    }

    let mut pos = skip_ws(entries, after_sep);
    let mut raw_min = 0_u32;
    let mut matched_min = false;
    if let Some((min_val, after_min)) = read_uint(entries, pos, 2)
        && min_val <= 59
    {
        let after_min_ws = skip_ws(entries, after_min);
        let after_min_unit =
            match_any_phrase(entries, after_min_ws, &["phút", "p"]).unwrap_or(after_min);
        if is_right_delim(entries, after_min_unit) {
            raw_min = min_val;
            pos = after_min_unit;
            matched_min = true;
        }
    }
    if !matched_min {
        pos = after_sep;
    }

    let mut meridiem = None;
    let mer_start = skip_ws(entries, pos);
    for &(tok, kind) in MERIDIEMS {
        if let Some(after_mer) = crate::nlp_parser::match_phrase(entries, mer_start, tok)
            && is_right_delim(entries, after_mer)
        {
            meridiem = Some(kind);
            pos = after_mer;
            break;
        }
    }

    if !is_right_delim(entries, pos) {
        return None;
    }
    Some(ParsedClockTime {
        hours: normalize_hour(raw_hour, meridiem),
        minutes: raw_min,
        spans: vec![span_of(entries, start, pos)],
    })
}

fn try_parse_period_clock_at(entries: &[CharEntry], start: usize) -> Option<ParsedClockTime> {
    if !is_left_delim(entries, start, &[',', ';']) {
        return None;
    }
    let mut cur = start;
    let mut has_prep = false;
    if let Some(after_prep) = match_any_phrase(entries, cur, &["lúc", "vào", "buổi"]) {
        let ws = skip_ws(entries, after_prep);
        if ws > after_prep {
            cur = ws;
            has_prep = true;
        }
    }
    let periods: &[(&str, u32, u32)] = &[
        ("afternoon", 14, 0),
        ("morning", 8, 0),
        ("evening", 19, 30),
        ("chiều", 14, 0),
        ("chieu", 14, 0),
        ("sáng", 8, 0),
        ("sang", 8, 0),
        ("trưa", 12, 0),
        ("trua", 12, 0),
        ("tối", 19, 30),
        ("toi", 19, 30),
    ];
    for &(word, hours, minutes) in periods {
        let Some(after_word) = crate::nlp_parser::match_phrase(entries, cur, word) else {
            continue;
        };
        if !is_right_delim(entries, after_word) {
            continue;
        }
        let next_ws = skip_ws(entries, after_word);
        let is_adjacent_day = next_ws > after_word
            && match_any_phrase(
                entries,
                next_ws,
                &[
                    "chủ nhật",
                    "tomorrow",
                    "today",
                    "thứ",
                    "nay",
                    "mai",
                    "mốt",
                    "kia",
                    "t2",
                    "t3",
                    "t4",
                    "t5",
                    "t6",
                    "t7",
                ],
            )
            .is_some();
        if !has_prep && !is_adjacent_day {
            continue;
        }
        return Some(ParsedClockTime {
            hours,
            minutes,
            spans: vec![span_of(entries, start, after_word)],
        });
    }
    None
}

pub(crate) fn parse_explicit_clock_time(entries: &[CharEntry]) -> Option<ParsedClockTime> {
    for start in 0..entries.len() {
        if let Some(found) = try_parse_full_clock_at(entries, start) {
            return Some(found);
        }
    }
    for start in 0..entries.len() {
        if let Some(found) = try_parse_period_clock_at(entries, start) {
            return Some(found);
        }
    }
    None
}
