pub mod auth_engine;
pub mod dto_auth;
pub mod dto_habits;
pub mod dto_tasks;
pub mod error;
mod habits_helpers;
pub mod keystore_bridge;
mod runtime;
pub mod tasks_engine;
mod tasks_helpers;
pub mod updater_bridge;

#[cfg(test)]
mod unit_tests;

uniffi::setup_scaffolding!();

use crate::dto_tasks::LunarYmdDto;
use crate::runtime::parse_locale;
use notoplus_domain::lunar::{
    format_lunar_badge, format_lunar_full, lunar_to_solar, solar_to_lunar,
};
use notoplus_domain::models::RepeatConfig;
use notoplus_domain::recurrence::{
    format_repeat_summary, local_ms_to_naive_date, naive_date_to_local_midnight_ms,
};

/// Formats the Vietnamese Lunar calendar badge (e.g. `15/8` or `12`) for calendar cells.
#[uniffi::export]
#[must_use]
pub fn format_lunar_badge_for_ms(epoch_ms: i64) -> String {
    format_lunar_badge(local_ms_to_naive_date(epoch_ms))
}

/// Formats full Vietnamese Lunar day and month (e.g. `12/4` or `12/4N`) for headings and pickers.
#[uniffi::export]
#[must_use]
pub fn format_lunar_full_for_ms(epoch_ms: i64) -> String {
    format_lunar_full(local_ms_to_naive_date(epoch_ms))
}

/// Converts a local epoch timestamp to Vietnamese Lunar year/month/day components.
#[uniffi::export]
#[must_use]
pub fn solar_ms_to_lunar_ymd(epoch_ms: i64) -> LunarYmdDto {
    let l = solar_to_lunar(local_ms_to_naive_date(epoch_ms));
    LunarYmdDto {
        year: l.year,
        month: l.month,
        day: l.day,
        is_leap: l.is_leap,
        days_in_month: l.days_in_month,
    }
}

/// Converts Vietnamese Lunar year/month/day back to local midnight epoch milliseconds.
#[uniffi::export]
#[must_use]
pub fn lunar_to_solar_ms(
    lunar_year: i32,
    lunar_month: i32,
    lunar_day: i32,
    lunar_leap: bool,
) -> Option<i64> {
    lunar_to_solar(lunar_year, lunar_month, lunar_day, lunar_leap)
        .map(naive_date_to_local_midnight_ms)
}

/// Formats a bilingual VI/EN human-readable recurrence summary from a lossless `RepeatConfig` JSON string.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI exported functions accept owned String parameters"
)]
pub fn format_repeat_summary_from_json(repeat_config_json: String, locale: String) -> String {
    let Ok(cfg) = serde_json::from_str::<RepeatConfig>(&repeat_config_json) else {
        return String::new();
    };
    format_repeat_summary(&cfg, parse_locale(&locale))
}
