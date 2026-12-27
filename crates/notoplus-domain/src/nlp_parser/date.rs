use crate::lunar::lunar_to_solar;
use crate::nlp_parser::clock::{
    ParsedClockTime, parse_explicit_clock_time, parse_relative_offset_minutes,
};
use crate::nlp_parser::{
    CharEntry, TextSpan, is_left_delim, is_right_delim, match_any_phrase, match_phrase, read_uint,
    skip_ws, span_of,
};
use crate::recurrence::{local_ms_to_naive_date, naive_date_to_local_midnight_ms};
use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone};

pub(crate) const DEFAULT_REMINDER_MORNING_MINUTES: i64 = 9 * 60;
const MS_PER_MINUTE: i64 = 60_000;

#[derive(Debug, Clone)]
pub(crate) struct ParsedVoiceSchedule {
    pub(crate) scheduled_date: Option<i64>,
    pub(crate) due_date: Option<i64>,
    pub(crate) has_time: bool,
    pub(crate) is_lunar_date: bool,
    pub(crate) reminder_offset_minutes: Option<i64>,
    pub(crate) spans_to_strip: Vec<TextSpan>,
}

struct ParsedCalendarDate {
    day: NaiveDate,
    is_lunar_date: bool,
    spans: Vec<TextSpan>,
}

pub(crate) fn apply_clock_to_local_date(day: NaiveDate, hours: u32, minutes: u32) -> i64 {
    let naive_dt = day
        .and_hms_opt(hours, minutes, 0)
        .unwrap_or_else(|| day.and_hms_opt(0, 0, 0).unwrap_or_default());
    Local
        .from_local_datetime(&naive_dt)
        .earliest()
        .or_else(|| Local.from_local_datetime(&naive_dt).latest())
        .map_or_else(
            || naive_date_to_local_midnight_ms(day) + i64::from(hours * 60 + minutes) * 60_000,
            |dt| dt.timestamp_millis(),
        )
}

fn resolve_next_solar_day(
    day: u32,
    month: u32,
    explicit_year: Option<i32>,
    today: NaiveDate,
) -> Option<NaiveDate> {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let start_year = explicit_year.unwrap_or_else(|| today.year());
    let first = NaiveDate::from_ymd_opt(start_year, month, day);
    if explicit_year.is_some() {
        return first;
    }
    if let Some(d) = first
        && d >= today
    {
        return Some(d);
    }
    for offset in 1..=4 {
        if let Some(d) = NaiveDate::from_ymd_opt(start_year + offset, month, day)
            && d >= today
        {
            return Some(d);
        }
    }
    first
}

fn resolve_next_lunar_solar_day(day: i32, month: i32, today: NaiveDate) -> Option<NaiveDate> {
    if !(1..=12).contains(&month) || !(1..=30).contains(&day) {
        return None;
    }
    let current_year = today.year();
    for yr in (current_year - 1)..=(current_year + 3) {
        if let Some(solar) = lunar_to_solar(yr, month, day, false)
            && solar >= today
        {
            return Some(solar);
        }
    }
    None
}

fn parse_duration_from_now(entries: &[CharEntry], now_ms: i64) -> Option<ParsedVoiceSchedule> {
    let preps = ["vào", "trong", "sau", "in"];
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
        let Some(after_prep) = match_any_phrase(entries, start, &preps) else {
            continue;
        };
        let ws1 = skip_ws(entries, after_prep);
        if ws1 == after_prep {
            continue;
        }
        let Some((val1, after_num)) = read_uint(entries, ws1, 3) else {
            continue;
        };
        if val1 == 0 {
            continue;
        }
        let unit_start = skip_ws(entries, after_num);
        for &(unit_str, is_hour) in units {
            let Some(after_unit) = match_phrase(entries, unit_start, unit_str) else {
                continue;
            };
            if !is_right_delim(entries, after_unit) {
                continue;
            }
            let mut end_idx = after_unit;
            let mut extra_mins = 0_u32;
            let ws2 = skip_ws(entries, after_unit);
            if ws2 > after_unit
                && let Some((m_val, after_m)) = read_uint(entries, ws2, 2)
            {
                let mu_start = skip_ws(entries, after_m);
                if let Some(after_mu) = match_any_phrase(entries, mu_start, &["phút", "p", "m"])
                    && is_right_delim(entries, after_mu)
                {
                    extra_mins = m_val;
                    end_idx = after_mu;
                }
            }
            let delta = i64::from(if is_hour { val1 * 60 } else { val1 } + extra_mins);
            let target_ms = now_ms + delta * MS_PER_MINUTE;
            return Some(ParsedVoiceSchedule {
                scheduled_date: Some(target_ms),
                due_date: Some(target_ms),
                has_time: true,
                is_lunar_date: false,
                reminder_offset_minutes: Some(0),
                spans_to_strip: vec![span_of(entries, start, end_idx)],
            });
        }
    }
    None
}

fn read_lunar_month(entries: &[CharEntry], idx: usize) -> Option<(i32, usize)> {
    if let Some(end) = match_phrase(entries, idx, "giêng") {
        return Some((1, end));
    }
    if let Some(end) = match_phrase(entries, idx, "chạp") {
        return Some((12, end));
    }
    let (m, end) = read_uint(entries, idx, 2)?;
    let mi = i32::try_from(m).ok()?;
    (1..=12).contains(&mi).then_some((mi, end))
}

fn parse_lunar_calendar_date(
    entries: &[CharEntry],
    today: NaiveDate,
) -> Option<ParsedCalendarDate> {
    // 1) "rằm tháng X [âm [lịch]]"
    for start in 0..entries.len() {
        if !is_left_delim(entries, start, &[',', ';']) {
            continue;
        }
        let mut cur = start;
        if let Some(after_ngay) = match_phrase(entries, cur, "ngày") {
            let ws = skip_ws(entries, after_ngay);
            if ws > after_ngay {
                cur = ws;
            }
        }
        let Some(after_ram) = match_phrase(entries, cur, "rằm tháng") else {
            continue;
        };
        let ws = skip_ws(entries, after_ram);
        if ws == after_ram {
            continue;
        }
        let Some((month, after_m)) = read_lunar_month(entries, ws) else {
            continue;
        };
        let mut end = after_m;
        let ws_am = skip_ws(entries, after_m);
        if ws_am > after_m
            && let Some(after_am) = match_any_phrase(entries, ws_am, &["âm lịch", "âm"])
        {
            end = after_am;
        }
        if is_right_delim(entries, end)
            && let Some(solar) = resolve_next_lunar_solar_day(15, month, today)
        {
            return Some(ParsedCalendarDate {
                day: solar,
                is_lunar_date: true,
                spans: vec![span_of(entries, start, end)],
            });
        }
    }

    // 2) "[ngày|mùng|mồng] D (tháng | / | -) M âm [lịch]"
    for start in 0..entries.len() {
        if !is_left_delim(entries, start, &[',', ';']) {
            continue;
        }
        let mut cur = start;
        if let Some(after_pref) = match_any_phrase(entries, cur, &["ngày", "mùng", "mồng"]) {
            let ws = skip_ws(entries, after_pref);
            if ws > after_pref {
                cur = ws;
            }
        }
        let Some((day_u, after_day)) = read_uint(entries, cur, 2) else {
            continue;
        };
        let Ok(day) = i32::try_from(day_u) else {
            continue;
        };
        let ws_sep = skip_ws(entries, after_day);
        let after_sep = if let Some(after_th) = match_phrase(entries, ws_sep, "tháng") {
            let ws_m = skip_ws(entries, after_th);
            if ws_m == after_th {
                continue;
            }
            ws_m
        } else if after_day < entries.len() && matches!(entries[after_day].lc, '/' | '-') {
            after_day + 1
        } else {
            continue;
        };
        let Some((month, after_m)) = read_lunar_month(entries, after_sep) else {
            continue;
        };
        let ws_am = skip_ws(entries, after_m);
        if ws_am == after_m {
            continue;
        }
        let Some(end) = match_any_phrase(entries, ws_am, &["âm lịch", "âm"]) else {
            continue;
        };
        if is_right_delim(entries, end)
            && let Some(solar) = resolve_next_lunar_solar_day(day, month, today)
        {
            return Some(ParsedCalendarDate {
                day: solar,
                is_lunar_date: true,
                spans: vec![span_of(entries, start, end)],
            });
        }
    }
    None
}

fn skip_optional_date_prefixes(entries: &[CharEntry], mut cur: usize) -> usize {
    for prefix in ["vào", "ngày"] {
        if let Some(a) = match_phrase(entries, cur, prefix) {
            let ws = skip_ws(entries, a);
            if ws > a {
                cur = ws;
            }
        }
    }
    cur
}

fn parse_solar_month_word_date(
    entries: &[CharEntry],
    today: NaiveDate,
) -> Option<ParsedCalendarDate> {
    for start in 0..entries.len() {
        if !is_left_delim(entries, start, &[',', ';']) {
            continue;
        }
        let cur = skip_optional_date_prefixes(entries, start);
        let Some((day, after_d)) = read_uint(entries, cur, 2) else {
            continue;
        };
        let sep_s = skip_ws(entries, after_d);
        let Some(after_th) = match_any_phrase(entries, sep_s, &["tháng", "thg"]) else {
            continue;
        };
        let m_start = skip_ws(entries, after_th);
        let Some((month, after_m)) = read_uint(entries, m_start, 2) else {
            continue;
        };
        let mut end = after_m;
        let mut explicit_year = None;
        let yr_sep_s = skip_ws(entries, after_m);
        if let Some(after_yr_sep) = match_any_phrase(entries, yr_sep_s, &["năm", "/", "-"]) {
            let yr_s = skip_ws(entries, after_yr_sep);
            if let Some((y_val, after_y)) = read_uint(entries, yr_s, 4)
                && y_val >= 1000
                && let Ok(yi) = i32::try_from(y_val)
            {
                explicit_year = Some(yi);
                end = after_y;
            }
        }
        if is_right_delim(entries, end)
            && let Some(solar) = resolve_next_solar_day(day, month, explicit_year, today)
        {
            return Some(ParsedCalendarDate {
                day: solar,
                is_lunar_date: false,
                spans: vec![span_of(entries, start, end)],
            });
        }
    }
    None
}

fn parse_solar_slash_date(entries: &[CharEntry], today: NaiveDate) -> Option<ParsedCalendarDate> {
    for start in 0..entries.len() {
        if !is_left_delim(entries, start, &[',', ';']) {
            continue;
        }
        let cur = skip_optional_date_prefixes(entries, start);
        let Some((day, after_d)) = read_uint(entries, cur, 2) else {
            continue;
        };
        if after_d >= entries.len() || !matches!(entries[after_d].lc, '/' | '-') {
            continue;
        }
        let Some((month, after_m)) = read_uint(entries, after_d + 1, 2) else {
            continue;
        };
        let mut end = after_m;
        let mut explicit_year = None;
        if after_m < entries.len()
            && matches!(entries[after_m].lc, '/' | '-')
            && let Some((raw_y, after_y)) = read_uint(entries, after_m + 1, 4)
            && let Ok(yi) = i32::try_from(raw_y)
        {
            explicit_year = Some(if yi < 100 { 2000 + yi } else { yi });
            end = after_y;
        }
        if is_right_delim(entries, end)
            && let Some(solar) = resolve_next_solar_day(day, month, explicit_year, today)
        {
            return Some(ParsedCalendarDate {
                day: solar,
                is_lunar_date: false,
                spans: vec![span_of(entries, start, end)],
            });
        }
    }
    None
}

fn parse_solar_numeric_date(entries: &[CharEntry], today: NaiveDate) -> Option<ParsedCalendarDate> {
    parse_solar_month_word_date(entries, today).or_else(|| parse_solar_slash_date(entries, today))
}

fn parse_relative_or_weekday_date(
    entries: &[CharEntry],
    today: NaiveDate,
) -> Option<ParsedCalendarDate> {
    let rel_phrases: &[(&str, i64)] = &[
        ("cuối tuần này", -1),
        ("cuối tuần", -1),
        ("next week", 7),
        ("tuần sau", 7),
        ("tuần tới", 7),
        ("tomorrow", 1),
        ("ngày mai", 1),
        ("ngày kia", 2),
        ("ngày mốt", 2),
        ("hôm nay", 0),
        ("bữa nay", 0),
        ("today", 0),
        ("mốt", 2),
        ("mai", 1),
    ];
    for start in 0..entries.len() {
        if !is_left_delim(entries, start, &[',', ';']) {
            continue;
        }
        for &(phrase, offset) in rel_phrases {
            if let Some(end) = match_phrase(entries, start, phrase)
                && is_right_delim(entries, end)
            {
                let delta = if offset == -1 {
                    let dow = i64::from(today.weekday().num_days_from_sunday());
                    if dow == 6 { 0 } else { (6 - dow + 7) % 7 }
                } else {
                    offset
                };
                return Some(ParsedCalendarDate {
                    day: today + Duration::days(delta),
                    is_lunar_date: false,
                    spans: vec![span_of(entries, start, end)],
                });
            }
        }
    }

    let weekdays: &[(&str, i64)] = &[
        ("chủ nhật", 0),
        ("chu nhat", 0),
        ("thứ hai", 1),
        ("thứ 2", 1),
        ("thu 2", 1),
        ("thứ ba", 2),
        ("thứ 3", 2),
        ("thu 3", 2),
        ("thứ tư", 3),
        ("thứ 4", 3),
        ("thu 4", 3),
        ("thứ năm", 4),
        ("thứ 5", 4),
        ("thu 5", 4),
        ("thứ sáu", 5),
        ("thứ 6", 5),
        ("thu 6", 5),
        ("thứ bảy", 6),
        ("thứ bẩy", 6),
        ("thứ 7", 6),
        ("thu 7", 6),
        ("cn", 0),
    ];
    for start in 0..entries.len() {
        if !is_left_delim(entries, start, &[',', ';']) {
            continue;
        }
        let mut cur = start;
        if let Some(a) = match_phrase(entries, cur, "vào") {
            let ws = skip_ws(entries, a);
            if ws > a {
                cur = ws;
            }
        }
        for &(word, target_dow) in weekdays {
            let Some(after_dow) = match_phrase(entries, cur, word) else {
                continue;
            };
            let mut end = after_dow;
            let mut is_next = false;
            let ws = skip_ws(entries, after_dow);
            if ws > after_dow {
                if let Some(after_mod) = match_any_phrase(entries, ws, &["tuần sau", "tuần tới"])
                {
                    end = after_mod;
                    is_next = true;
                } else if let Some(after_mod) = match_phrase(entries, ws, "tuần này") {
                    end = after_mod;
                }
            }
            if is_right_delim(entries, end) {
                let today_dow = i64::from(today.weekday().num_days_from_sunday());
                let base_delta = (target_dow - today_dow + 7) % 7;
                let delta = if is_next {
                    if base_delta == 0 { 7 } else { base_delta + 7 }
                } else {
                    base_delta
                };
                return Some(ParsedCalendarDate {
                    day: today + Duration::days(delta),
                    is_lunar_date: false,
                    spans: vec![span_of(entries, start, end)],
                });
            }
        }
    }
    None
}

fn has_reminder_intent_in_entries(entries: &[CharEntry]) -> bool {
    let keywords = [
        "nhắc",
        "báo thức",
        "báo trước",
        "đổ chuông",
        "bật chuông",
        "chuông báo",
        "baothuc",
        "remind",
        "alarm",
    ];
    for i in 0..entries.len() {
        if !is_left_delim(entries, i, &[',', ';', '(', '#', '[']) {
            continue;
        }
        if match_any_phrase(entries, i, &keywords).is_some() {
            return true;
        }
    }
    false
}

fn resolve_combined_timestamp(
    date_res: Option<&ParsedCalendarDate>,
    time_res: Option<&ParsedClockTime>,
    today: NaiveDate,
    now_ms: i64,
) -> (Option<i64>, bool) {
    let target_day = if let Some(d) = date_res {
        Some(d.day)
    } else if let Some(t) = time_res {
        let today_candidate = apply_clock_to_local_date(today, t.hours, t.minutes);
        Some(if today_candidate < now_ms {
            today + Duration::days(1)
        } else {
            today
        })
    } else {
        None
    };

    let Some(day) = target_day else {
        return (None, false);
    };
    if let Some(t) = time_res {
        (
            Some(apply_clock_to_local_date(day, t.hours, t.minutes)),
            true,
        )
    } else {
        (Some(naive_date_to_local_midnight_ms(day)), false)
    }
}

pub(crate) fn parse_voice_schedule_and_reminders(
    entries: &[CharEntry],
    now_ms: i64,
) -> ParsedVoiceSchedule {
    let today = local_ms_to_naive_date(now_ms);
    let has_reminder_intent = has_reminder_intent_in_entries(entries);

    if let Some(dur) = parse_duration_from_now(entries, now_ms) {
        return dur;
    }

    let (explicit_offset, offset_spans) = parse_relative_offset_minutes(entries);
    let date_res = parse_lunar_calendar_date(entries, today)
        .or_else(|| parse_solar_numeric_date(entries, today))
        .or_else(|| parse_relative_or_weekday_date(entries, today));
    let time_res = parse_explicit_clock_time(entries);

    let (scheduled_date, has_time) =
        resolve_combined_timestamp(date_res.as_ref(), time_res.as_ref(), today, now_ms);
    let reminder_offset_minutes = if explicit_offset.is_some() {
        explicit_offset
    } else if scheduled_date.is_some() {
        if has_time {
            Some(0)
        } else if has_reminder_intent {
            Some(DEFAULT_REMINDER_MORNING_MINUTES)
        } else {
            None
        }
    } else {
        None
    };

    let mut spans = offset_spans;
    if let Some(d) = &date_res {
        spans.extend(d.spans.iter().copied());
    }
    if let Some(t) = &time_res {
        spans.extend(t.spans.iter().copied());
    }

    ParsedVoiceSchedule {
        scheduled_date,
        due_date: scheduled_date,
        has_time,
        is_lunar_date: date_res.as_ref().is_some_and(|d| d.is_lunar_date),
        reminder_offset_minutes,
        spans_to_strip: spans,
    }
}
