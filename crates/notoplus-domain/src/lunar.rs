//! Astronomical Lunar Calendar calculation (Vietnamese UTC+7 timezone).

use chrono::{Datelike, NaiveDate};
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LunarDate {
    pub year: i32,
    pub month: i32,
    pub day: i32,
    pub is_leap: bool,
    pub days_in_month: i32,
}

const VIETNAMESE_TZ_HOURS: f64 = 7.0;

#[expect(
    clippy::cast_possible_truncation,
    reason = "Astronomical Julian day calculation produces exact small integer day counts"
)]
fn floor_i32(val: f64) -> i32 {
    val.floor() as i32
}

#[must_use]
pub fn jd_from_date(dd: i32, mm: i32, yy: i32) -> i32 {
    let a = (14 - mm) / 12;
    let y = yy + 4800 - a;
    let m = mm + 12 * a - 3;
    let mut jd = dd + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045;
    if jd < 2_299_161 {
        jd = dd + (153 * m + 2) / 5 + 365 * y + y / 4 - 32083;
    }
    jd
}

#[must_use]
pub fn jd_to_date(jd: i32) -> Option<NaiveDate> {
    let (century, rem_century_days) = if jd > 2_299_160 {
        let alpha = jd + 32044;
        let century = (4 * alpha + 3) / 146_097;
        let rem = alpha - (century * 146_097) / 4;
        (century, rem)
    } else {
        (0, jd + 32082)
    };
    let four_years = (4 * rem_century_days + 3) / 1461;
    let rem_days = rem_century_days - (1461 * four_years) / 4;
    let month_idx = (5 * rem_days + 2) / 153;
    let day = rem_days - (153 * month_idx + 2) / 5 + 1;
    let month = month_idx + 3 - 12 * (month_idx / 10);
    let year = century * 100 + four_years - 4800 + (month_idx / 10);
    let u_month = u32::try_from(month).ok()?;
    let u_day = u32::try_from(day).ok()?;
    NaiveDate::from_ymd_opt(year, u_month, u_day)
}

fn new_moon_day(k: i32, time_zone: f64) -> i32 {
    let kf = f64::from(k);
    let t = kf / 1236.85;
    let t2 = t * t;
    let t3 = t2 * t;
    let dr = PI / 180.0;

    let mut jd1 = 2_415_020.759_33 + 29.530_588_68 * kf + 0.000_117_8 * t2 - 0.000_000_155 * t3;
    jd1 += 0.000_33 * ((166.56 + 132.87 * t - 0.009_173 * t2) * dr).sin();

    let m = 359.2242 + 29.105_356_08 * kf - 0.000_033_3 * t2 - 0.000_003_47 * t3;
    let mpr = 306.0253 + 385.816_918_06 * kf + 0.010_730_6 * t2 + 0.000_012_36 * t3;
    let f = 21.2964 + 390.670_506_46 * kf - 0.001_652_8 * t2 - 0.000_002_39 * t3;

    let mut c1 = (0.1734 - 0.000_393 * t) * (m * dr).sin() + 0.0021 * (2.0 * m * dr).sin();
    c1 = c1 - 0.4068 * (mpr * dr).sin() + 0.0161 * (2.0 * mpr * dr).sin();
    c1 -= 0.0004 * (3.0 * mpr * dr).sin();
    c1 = c1 + 0.0104 * (2.0 * f * dr).sin() - 0.0051 * ((m + mpr) * dr).sin();
    c1 = c1 - 0.0074 * ((m - mpr) * dr).sin() + 0.0004 * ((2.0 * f + m) * dr).sin();
    c1 = c1 - 0.0004 * ((2.0 * f - m) * dr).sin() - 0.0006 * ((2.0 * f + mpr) * dr).sin();
    c1 = c1 + 0.0010 * ((2.0 * f - mpr) * dr).sin() + 0.0005 * ((2.0 * mpr + m) * dr).sin();

    let delta_t = if t < -11.0 {
        0.001 + 0.000_839 * t + 0.000_226_1 * t2 - 0.000_008_45 * t3 - 0.000_000_081 * t * t3
    } else {
        -0.000_278 + 0.000_265 * t + 0.000_262 * t2
    };

    let jd_new = jd1 + c1 - delta_t;
    floor_i32(jd_new + 0.5 + time_zone / 24.0)
}

fn sun_longitude_sector(jdn: i32, time_zone: f64) -> i32 {
    let t = (f64::from(jdn) - 2_451_545.5 - time_zone / 24.0) / 36525.0;
    let t2 = t * t;
    let dr = PI / 180.0;
    let m = 357.529_10 + 35_999.050_30 * t - 0.000_155_9 * t2 - 0.000_000_48 * t * t2;
    let l0 = 280.466_45 + 36_000.769_83 * t + 0.000_303_2 * t2;
    let mut dl = (1.914_600 - 0.004_817 * t - 0.000_014 * t2) * (dr * m).sin();
    dl += (0.019_993 - 0.000_101 * t) * (dr * 2.0 * m).sin() + 0.000_290 * (dr * 3.0 * m).sin();
    let mut l = (l0 + dl) * dr;
    l -= 2.0 * PI * (l / (2.0 * PI)).floor();
    floor_i32(l / PI * 6.0)
}

fn lunar_month_11(yy: i32, time_zone: f64) -> i32 {
    let off = jd_from_date(31, 12, yy) - 2_415_021;
    let k = floor_i32(f64::from(off) / 29.530_588_853);
    let mut nm = new_moon_day(k, time_zone);
    let sun_long = sun_longitude_sector(nm, time_zone);
    if sun_long >= 9 {
        nm = new_moon_day(k - 1, time_zone);
    }
    nm
}

fn leap_month_offset(a11: i32, time_zone: f64) -> i32 {
    let k = floor_i32(f64::from(a11 - 2_415_021) / 29.530_588_853 + 0.5);
    let mut i = 1;
    let mut arc = sun_longitude_sector(new_moon_day(k + i, time_zone), time_zone);
    loop {
        let last = arc;
        i += 1;
        arc = sun_longitude_sector(new_moon_day(k + i, time_zone), time_zone);
        if arc == last || i >= 14 {
            break;
        }
    }
    i - 1
}

#[must_use]
pub fn solar_to_lunar(date: NaiveDate) -> LunarDate {
    let dd = i32::try_from(date.day()).unwrap_or(1);
    let mm = i32::try_from(date.month()).unwrap_or(1);
    let yy = date.year();
    let day_number = jd_from_date(dd, mm, yy);

    let k = floor_i32(f64::from(day_number - 2_415_021) / 29.530_588_853);
    let mut month_start = new_moon_day(k + 1, VIETNAMESE_TZ_HOURS);
    if month_start > day_number {
        month_start = new_moon_day(k, VIETNAMESE_TZ_HOURS);
    }
    let next_month_start = if month_start == new_moon_day(k + 1, VIETNAMESE_TZ_HOURS) {
        new_moon_day(k + 2, VIETNAMESE_TZ_HOURS)
    } else {
        new_moon_day(k + 1, VIETNAMESE_TZ_HOURS)
    };
    let days_in_month = (next_month_start - month_start).clamp(29, 30);

    let mut a11 = lunar_month_11(yy, VIETNAMESE_TZ_HOURS);
    let mut b11 = a11;
    let lunar_year = if a11 >= month_start {
        a11 = lunar_month_11(yy - 1, VIETNAMESE_TZ_HOURS);
        yy
    } else {
        b11 = lunar_month_11(yy + 1, VIETNAMESE_TZ_HOURS);
        yy + 1
    };

    let lunar_day = day_number - month_start + 1;
    let diff = floor_i32(f64::from(month_start - a11) / 29.0);
    let mut lunar_leap = false;
    let mut lunar_month = diff + 11;

    if b11 - a11 > 365 {
        let leap_month_diff = leap_month_offset(a11, VIETNAMESE_TZ_HOURS);
        if diff >= leap_month_diff {
            lunar_month = diff + 10;
            if diff == leap_month_diff {
                lunar_leap = true;
            }
        }
    }

    let mut out_year = lunar_year;
    if lunar_month > 12 {
        lunar_month -= 12;
    }
    if lunar_month >= 11 && diff < 4 {
        out_year -= 1;
    }

    LunarDate {
        year: out_year,
        month: lunar_month,
        day: lunar_day,
        is_leap: lunar_leap,
        days_in_month,
    }
}

#[must_use]
pub fn lunar_to_solar(
    lunar_year: i32,
    lunar_month: i32,
    lunar_day: i32,
    lunar_leap: bool,
) -> Option<NaiveDate> {
    let (a11, b11) = if lunar_month < 11 {
        (
            lunar_month_11(lunar_year - 1, VIETNAMESE_TZ_HOURS),
            lunar_month_11(lunar_year, VIETNAMESE_TZ_HOURS),
        )
    } else {
        (
            lunar_month_11(lunar_year, VIETNAMESE_TZ_HOURS),
            lunar_month_11(lunar_year + 1, VIETNAMESE_TZ_HOURS),
        )
    };

    let k = floor_i32(0.5 + f64::from(a11 - 2_415_021) / 29.530_588_853);
    let mut off = lunar_month - 11;
    if off < 0 {
        off += 12;
    }
    if b11 - a11 > 365 {
        let leap_off = leap_month_offset(a11, VIETNAMESE_TZ_HOURS);
        let mut leap_month = leap_off - 2;
        if leap_month < 0 {
            leap_month += 12;
        }
        if lunar_leap && lunar_month != leap_month {
            return None;
        }
        if lunar_leap || off >= leap_off {
            off += 1;
        }
    }

    let month_start = new_moon_day(k + off, VIETNAMESE_TZ_HOURS);
    jd_to_date(month_start + lunar_day - 1)
}

#[must_use]
pub fn format_lunar_badge(date: NaiveDate) -> String {
    let lunar = solar_to_lunar(date);
    let leap_suffix = if lunar.is_leap { "N" } else { "" };
    if lunar.day == 1 || lunar.day == 15 {
        format!("{}/{}{}", lunar.day, lunar.month, leap_suffix)
    } else {
        format!("{}{}", lunar.day, leap_suffix)
    }
}

/// Formats full lunar day and month (e.g. `12/4` or `12/4N`) regardless of day of month.
#[must_use]
pub fn format_lunar_full(date: NaiveDate) -> String {
    let lunar = solar_to_lunar(date);
    let leap_suffix = if lunar.is_leap { "N" } else { "" };
    format!("{}/{}{}", lunar.day, lunar.month, leap_suffix)
}
