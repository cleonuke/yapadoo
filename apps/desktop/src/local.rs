//! Numbers, days and times the way people write them where this computer says it is.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use chrono::{Datelike as _, Local, NaiveDate, TimeZone as _};

/// Language and country, such as "en" and "BD".
static PLACE: LazyLock<(String, String)> = LazyLock::new(|| split(&sys_locale::get_locale().unwrap_or_default()));

fn split(locale: &str) -> (String, String) {
    let mut parts = locale.split(['-', '_', '.', '@']);
    let language = parts.next().unwrap_or_default().to_lowercase();
    let country = parts.find(|part| part.len() == 2).unwrap_or_default().to_uppercase();
    (language, country)
}

pub fn number(n: u64) -> String {
    group(n, &PLACE.0, &PLACE.1)
}

fn group(n: u64, language: &str, country: &str) -> String {
    let separator = match language {
        "de" if country == "CH" => "’",
        "da" | "de" | "el" | "es" | "hr" | "id" | "is" | "it" | "nl" | "pt" | "ro" | "sl" | "sr" | "tr" | "vi" => ".",
        "bg" | "cs" | "et" | "fi" | "fr" | "hu" | "lt" | "lv" | "nb" | "nn" | "no" | "pl" | "ru" | "sk" | "sv" | "uk" => "\u{a0}",
        _ => ",",
    };
    let lakhs = country == "IN" || (language == "bn" && country == "BD");
    let digits = n.to_string();
    let mut text = String::new();
    for (i, digit) in digits.chars().enumerate() {
        let left = digits.len() - i;
        let new_group = if lakhs {
            left == 3 || (left > 3 && left % 2 == 1)
        } else {
            left.is_multiple_of(3)
        };
        if i > 0 && new_group {
            text.push_str(separator);
        }
        text.push(digit);
    }
    text
}

/// "1 word", "2 words".
pub fn plural(n: u64, word: &str) -> String {
    format!("{} {word}{}", number(n), if n == 1 { "" } else { "s" })
}

pub fn megabytes(bytes: u64) -> u64 {
    ((bytes + 500_000) / 1_000_000).max(1)
}

/// How long `minutes` are, such as "3 h 49 min".
pub fn duration(minutes: f64) -> String {
    let all = minutes.round() as u64;
    if all < 60 {
        format!("{all} min")
    } else {
        format!("{} h {} min", number(all / 60), all % 60)
    }
}

/// The day of a Unix time in seconds, here.
pub fn day(at: i64) -> NaiveDate {
    Local.timestamp_opt(at, 0).earliest().unwrap_or_default().date_naive()
}

pub fn time(at: i64) -> String {
    const TWELVE: [&str; 16] = [
        "US", "CA", "AU", "NZ", "IN", "BD", "PK", "PH", "EG", "SA", "MY", "CO", "JO", "LK", "NP", "KE",
    ];
    let time = Local.timestamp_opt(at, 0).earliest().unwrap_or_default();
    let twelve = TWELVE.contains(&PLACE.1.as_str()) || PLACE.1.is_empty();
    time.format(if twelve { "%-I:%M %p" } else { "%H:%M" }).to_string()
}

/// "Today", "Yesterday", "Monday" or a date.
pub fn day_name(day: NaiveDate, today: NaiveDate) -> String {
    match (today - day).num_days() {
        ..=0 => "Today".into(),
        1 => "Yesterday".into(),
        2..=6 => day.format("%A").to_string(),
        _ => {
            let american = ["US", ""].contains(&PLACE.1.as_str());
            let this_year = day.year() == today.year();
            let format = match (american, this_year) {
                (true, true) => "%B %-d",
                (true, false) => "%B %-d, %Y",
                (false, true) => "%-d %B",
                (false, false) => "%-d %B %Y",
            };
            day.format(format).to_string()
        }
    }
}

/// How many days in a row something was said, up to now. Today still counts as possible.
pub fn streak(days: &BTreeMap<String, u64>, today: NaiveDate) -> u64 {
    let said = |day: &NaiveDate| days.get(&day.to_string()).is_some_and(|words| *words > 0);
    let back = std::iter::successors(Some(today), NaiveDate::pred_opt);
    back.skip(usize::from(!said(&today))).take_while(said).count() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_digits_by_place() {
        assert_eq!(group(12_480, "en", "US"), "12,480");
        assert_eq!(group(1_234_567, "de", "DE"), "1.234.567");
        assert_eq!(group(1_234_567, "en", "IN"), "12,34,567");
        assert_eq!(group(999, "en", "IN"), "999");
        assert_eq!(group(0, "en", "US"), "0");
        assert_eq!(split("zh-Hant-TW"), ("zh".into(), "TW".into()));
        assert_eq!(split("bn_BD.UTF-8"), ("bn".into(), "BD".into()));
    }

    #[test]
    fn names_days() {
        let date = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let today = date(2027, 1, 1);
        assert_eq!(day_name(today, today), "Today");
        assert_eq!(day_name(date(2026, 12, 31), today), "Yesterday");
        assert_eq!(day_name(date(2026, 12, 28), today), "Monday");
        assert!(day_name(date(2026, 12, 1), today).contains("2026"));
    }

    #[test]
    fn counts_days_in_a_row() {
        let days = |said: &[u32]| said.iter().map(|d| (format!("2027-01-{d:02}"), 5)).collect();
        let today = NaiveDate::from_ymd_opt(2027, 1, 5).unwrap();
        assert_eq!(streak(&days(&[1, 3, 4, 5]), today), 3);
        assert_eq!(streak(&days(&[3, 4]), today), 2);
        assert_eq!(streak(&days(&[1, 2, 3]), today), 0);
    }

    #[test]
    fn writes_durations() {
        assert_eq!(duration(0.4), "0 min");
        assert_eq!(duration(229.0), "3 h 49 min");
    }
}
