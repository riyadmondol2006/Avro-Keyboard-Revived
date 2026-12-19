//! Today's date in Bangla, offered as suggestions when typing `tarikh`.
//!
//! Platform independent: the frontends pass in the local date. The Bangla
//! calendar is the one Bangladesh uses officially since its 2019 revision
//! (1426 বঙ্গাব্দ):
//!
//! * 1 বৈশাখ is always 14 April;
//! * বৈশাখ to আশ্বিন have 31 days, কার্তিক to মাঘ 30, ফাল্গুন 29 (30 when
//!   the Gregorian year has a 29 February), চৈত্র 30;
//! * the year is the Gregorian year − 593 from 14 April, − 594 before.
//!
//! This puts 21 February on 8 ফাল্গুন, 26 March on 12 চৈত্র and 16 December
//! on 1 পৌষ every year, as the revision intended.

const GREGORIAN_MONTHS: [&str; 12] = [
    "জানুয়ারি",
    "ফেব্রুয়ারি",
    "মার্চ",
    "এপ্রিল",
    "মে",
    "জুন",
    "জুলাই",
    "আগস্ট",
    "সেপ্টেম্বর",
    "অক্টোবর",
    "নভেম্বর",
    "ডিসেম্বর",
];

const BANGLA_MONTHS: [&str; 12] = [
    "বৈশাখ",
    "জ্যৈষ্ঠ",
    "আষাঢ়",
    "শ্রাবণ",
    "ভাদ্র",
    "আশ্বিন",
    "কার্তিক",
    "অগ্রহায়ণ",
    "পৌষ",
    "মাঘ",
    "ফাল্গুন",
    "চৈত্র",
];

/// `n` in Bangla digits.
fn bangla_number(n: i64) -> String {
    let sign = if n < 0 { "-" } else { "" };
    let digits: String = n
        .unsigned_abs()
        .to_string()
        .chars()
        .map(|c| char::from_u32(c as u32 - '0' as u32 + 0x9E6).unwrap_or(c))
        .collect();
    format!("{sign}{digits}")
}

fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(y) => 29,
        2 => 28,
        _ => 0,
    }
}

fn is_valid(y: i32, m: u32, d: u32) -> bool {
    (1..=12).contains(&m) && d >= 1 && d <= days_in_month(y, m)
}

/// Days since 1970-01-01 in the proleptic Gregorian calendar (H. Hinnant's
/// `days_from_civil`).
fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = i64::from(y) - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(m);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The Gregorian date written in Bangla: `২০ ডিসেম্বর ২০২৬`. Empty for an
/// invalid date.
pub fn gregorian_bangla(y: i32, m: u32, d: u32) -> String {
    if !is_valid(y, m, d) {
        return String::new();
    }
    format!(
        "{} {} {}",
        bangla_number(d.into()),
        GREGORIAN_MONTHS[m as usize - 1],
        bangla_number(y.into())
    )
}

/// The Bangla calendar date `(year, month 1-12, day)` of a Gregorian date.
fn bangla_date(y: i32, m: u32, d: u32) -> Option<(i32, u32, u32)> {
    if !is_valid(y, m, d) {
        return None;
    }
    // The Bangla year that contains this date started on 14 April of `start`.
    let start = if (m, d) >= (4, 14) { y } else { y - 1 };
    let mut day = days_from_civil(y, m, d) - days_from_civil(start, 4, 14);
    // ফাল্গুন (mid February to mid March) holds 29 February, if any.
    let falgun = if is_leap(start + 1) { 30 } else { 29 };
    let lengths = [31, 31, 31, 31, 31, 31, 30, 30, 30, 30, falgun, 30];
    for (month, len) in (1u32..).zip(lengths) {
        if day < len {
            return Some((start - 593, month, day as u32 + 1));
        }
        day -= len;
    }
    None
}

/// The Bangla calendar date (Bangladesh, 2019 revision): `৫ পৌষ ১৪৩৩
/// বঙ্গাব্দ`. Empty for an invalid date.
pub fn bangabda(y: i32, m: u32, d: u32) -> String {
    match bangla_date(y, m, d) {
        Some((by, bm, bd)) => format!(
            "{} {} {} বঙ্গাব্দ",
            bangla_number(bd.into()),
            BANGLA_MONTHS[bm as usize - 1],
            bangla_number(by.into())
        ),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gregorian() {
        assert_eq!(gregorian_bangla(2026, 12, 20), "২০ ডিসেম্বর ২০২৬");
        assert_eq!(gregorian_bangla(2027, 1, 5), "৫ জানুয়ারি ২০২৭");
        assert_eq!(gregorian_bangla(2026, 2, 29), "");
        assert_eq!(gregorian_bangla(2026, 13, 1), "");
    }

    #[test]
    fn bangabda_examples() {
        assert_eq!(bangabda(2026, 4, 14), "১ বৈশাখ ১৪৩৩ বঙ্গাব্দ");
        assert_eq!(bangabda(2026, 4, 13), "৩০ চৈত্র ১৪৩২ বঙ্গাব্দ");
        assert_eq!(bangabda(2026, 12, 15), "৩০ অগ্রহায়ণ ১৪৩৩ বঙ্গাব্দ");
        assert_eq!(bangabda(2026, 12, 16), "১ পৌষ ১৪৩৩ বঙ্গাব্দ");
        assert_eq!(bangabda(2026, 12, 20), "৫ পৌষ ১৪৩৩ বঙ্গাব্দ");
        // Days the 2019 revision fixed.
        assert_eq!(bangabda(2027, 2, 21), "৮ ফাল্গুন ১৪৩৩ বঙ্গাব্দ");
        assert_eq!(bangabda(2027, 3, 26), "১২ চৈত্র ১৪৩৩ বঙ্গাব্দ");
        assert_eq!(bangabda(2026, 3, 26), "১২ চৈত্র ১৪৩২ বঙ্গাব্দ");
        assert_eq!(bangabda(2026, 2, 30), "");
    }

    #[test]
    fn month_boundaries() {
        // First day of every month, in a year whose ফাল্গুন has 29 days
        // (1433: February 2027) and one with 30 (1434: February 2028).
        let starts = [
            ((4, 14), 1),
            ((5, 15), 2),
            ((6, 15), 3),
            ((7, 16), 4),
            ((8, 16), 5),
            ((9, 16), 6),
            ((10, 17), 7),
            ((11, 16), 8),
            ((12, 16), 9),
            ((1, 15), 10),
            ((2, 14), 11),
            ((3, 15), 12),
        ];
        for start in [2026, 2027] {
            for ((m, d), month) in starts {
                let y = if m >= 4 { start } else { start + 1 };
                assert_eq!(
                    bangla_date(y, m, d),
                    Some((start - 593, month, 1)),
                    "{y}-{m}-{d}"
                );
            }
        }
        // ফাল্গুন ends on 14 March either way: 29 days, or 30 with 29 Feb.
        assert_eq!(bangla_date(2027, 3, 14), Some((1433, 11, 29)));
        assert_eq!(bangla_date(2028, 3, 14), Some((1434, 11, 30)));
        assert_eq!(bangla_date(2028, 2, 29), Some((1434, 11, 16)));
        // Every day of a few years maps to exactly one valid Bangla date,
        // in order, with 365 or 366 days per Bangla year.
        let mut prev: Option<(i32, u32, u32)> = None;
        let mut year_days = 0;
        for y in 2025..=2030 {
            for m in 1..=12 {
                for d in 1..=days_in_month(y, m) {
                    let b = bangla_date(y, m, d).unwrap();
                    if let Some(p) = prev {
                        if b.0 != p.0 {
                            assert_eq!(b, (p.0 + 1, 1, 1));
                            if p.0 > 1431 {
                                assert!([365, 366].contains(&year_days), "{p:?}");
                            }
                            year_days = 0;
                        } else if b.1 != p.1 {
                            assert_eq!(b, (p.0, p.1 + 1, 1));
                        } else {
                            assert_eq!(b, (p.0, p.1, p.2 + 1));
                        }
                    }
                    year_days += 1;
                    prev = Some(b);
                }
            }
        }
    }
}
