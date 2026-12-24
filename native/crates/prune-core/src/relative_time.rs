//! "5 minutes ago" in every language (3.x `formatRelativeTime.js`). The words
//! come from `locales/relative-time.json`, which `native/tools/relative-time.mjs`
//! writes from what 3.x itself says. A week or more back it is a date.
use std::collections::HashMap;
use std::sync::LazyLock;

use serde::Deserialize;

const MINUTE: u64 = 60_000;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;

/// A wording with `{n}` for the number, and the numbers that take it: the last
/// form of a unit lists none and is everything else's.
type Forms = Vec<(String, Vec<u64>)>;

#[derive(Deserialize)]
struct Words {
    now: String,
    /// The language's own ten digits, where its wording uses them.
    #[serde(default)]
    digits: String,
    minute: Forms,
    hour: Forms,
    day: Forms,
    date: Option<Medium>,
}

/// A day as the language writes one in a sentence.
#[derive(Deserialize)]
struct Medium {
    /// With `{y}`, `{m}` and `{d}` (or `{dd}`, of two digits).
    form: String,
    months: [String; 12],
    /// How far its year is from ours.
    #[serde(default)]
    years: i32,
}

static WORDS: LazyLock<HashMap<String, Words>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../locales/relative-time.json")).expect("relative-time.json is tested")
});

/// How long before `now_ms` `then_ms` was. A time still to come (the clock was
/// set back) is "just now", as in 3.x.
pub fn ago(lang: &str, then_ms: u64, now_ms: u64) -> String {
    let lang = if WORDS.contains_key(lang) { lang } else { "en" };
    let words = &WORDS[lang];
    let past = now_ms.saturating_sub(then_ms);
    let (forms, n) = match past {
        _ if past < MINUTE => return words.now.clone(),
        _ if past < HOUR => (&words.minute, past / MINUTE),
        _ if past < DAY => (&words.hour, past / HOUR),
        _ if past < 7 * DAY => (&words.day, past / DAY),
        _ => return date(lang, then_ms),
    };
    let form = forms.iter().find(|(_, numbers)| numbers.contains(&n)).or(forms.last()).map_or("", |f| f.0.as_str());
    let own: Vec<char> = words.digits.chars().collect();
    let digit = |c: char| c.to_digit(10).and_then(|d| own.get(d as usize)).copied().unwrap_or(c);
    form.replace("{n}", &n.to_string().chars().map(digit).collect::<String>())
}

/// The day it was here, for a sentence: "Sep 3, 2026".
pub fn medium_date(lang: &str, then_ms: u64) -> String {
    let lang = if WORDS.contains_key(lang) { lang } else { "en" };
    let Some(medium) = &WORDS[lang].date else { return date(lang, then_ms) };
    let day = here(then_ms);
    medium
        .form
        .replace("{y}", &(day.year + medium.years).to_string())
        .replace("{m}", &medium.months[(day.month as usize).clamp(1, 12) - 1])
        .replace("{dd}", &format!("{:02}", day.day))
        .replace("{d}", &day.day.to_string())
}

#[cfg(windows)]
fn here(ms: u64) -> crate::clean::schedule::Civil {
    use crate::clean::schedule::{LocalZone, Zone};
    LocalZone.civil(ms as i64)
}

#[cfg(not(windows))]
fn here(ms: u64) -> crate::clean::schedule::Civil {
    crate::clean::schedule::Civil::from_naive_ms(ms as i64)
}

/// The day it was here, as the language writes one; in English as Windows is set
/// to write it.
#[cfg(windows)]
fn date(lang: &str, then_ms: u64) -> String {
    use windows::Win32::Foundation::SYSTEMTIME;
    use windows::Win32::Globalization::{DATE_SHORTDATE, GetDateFormatEx};
    use windows::core::{HSTRING, PCWSTR};

    let day = here(then_ms);
    let st =
        SYSTEMTIME { wYear: day.year as u16, wMonth: day.month as u16, wDay: day.day as u16, ..Default::default() };
    let locale = HSTRING::from(lang);
    let name = if lang == "en" { PCWSTR::null() } else { PCWSTR(locale.as_ptr()) };
    let mut buf = [0u16; 80];
    // SAFETY: `st`, `locale` and `buf` outlive the call; a null name is the user's.
    let n = unsafe { GetDateFormatEx(name, DATE_SHORTDATE, Some(&st), PCWSTR::null(), Some(&mut buf), PCWSTR::null()) };
    if n > 1 { String::from_utf16_lossy(&buf[..n as usize - 1]) } else { plain(day) }
}

#[cfg(not(windows))]
fn date(_lang: &str, then_ms: u64) -> String {
    plain(here(then_ms))
}

fn plain(day: crate::clean::schedule::Civil) -> String {
    format!("{:04}-{:02}-{:02}", day.year, day.month, day.day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::LANGUAGES;

    const NOW: u64 = 1_798_000_000_000;

    #[test]
    fn every_language_has_every_wording() {
        for lang in LANGUAGES {
            let words = WORDS.get(lang).unwrap_or_else(|| panic!("{lang} has none"));
            assert!(!words.now.is_empty(), "{lang}");
            for (forms, most) in [(&words.minute, 59), (&words.hour, 23), (&words.day, 6)] {
                assert!(forms.last().is_some_and(|f| f.1.is_empty() && f.0.contains("{n}")), "{lang}");
                let taken: Vec<u64> = forms.iter().flat_map(|f| f.1.clone()).collect();
                assert!(taken.iter().all(|n| (1..=most).contains(n)), "{lang}");
                // A wording without its number is for one number only.
                assert!(forms.iter().all(|f| f.0.contains("{n}") || f.1.len() == 1), "{lang}");
            }
        }
    }

    #[test]
    fn it_reads_as_in_3x() {
        let at = |lang: &str, past: u64| ago(lang, NOW - past, NOW);
        for (past, words) in [
            (0, "just now"),
            (MINUTE - 1, "just now"),
            (MINUTE, "1 minute ago"),
            (59 * MINUTE, "59 minutes ago"),
            (HOUR, "1 hour ago"),
            (23 * HOUR, "23 hours ago"),
            (DAY, "1 day ago"),
            (7 * DAY - 1, "6 days ago"),
        ] {
            assert_eq!(at("en", past), words);
        }
        assert_eq!(at("el", 5 * MINUTE), "πριν από 5 λεπτά");
        assert_eq!(at("ru", 21 * MINUTE), "21 минуту назад");
        assert_eq!(at("ru", 22 * MINUTE), "22 минуты назад");
        assert_eq!(at("de", DAY), "gestern");
        assert_eq!(at("ps", 25 * MINUTE), "۲۵ دقيقې مخکې");
        assert_eq!(at("no such language", HOUR), "1 hour ago");
    }

    #[test]
    fn a_clock_set_back_is_just_now_and_a_week_is_a_date() {
        assert_eq!(ago("en", NOW + HOUR, NOW), "just now");
        for lang in LANGUAGES {
            let date = ago(lang, NOW - 7 * DAY, NOW);
            assert!(date.chars().any(char::is_numeric) && !date.contains("{n}"), "{lang}: {date}");
        }
    }

    #[test]
    fn a_day_in_a_sentence_is_written_as_in_3x() {
        // Noon, so that it is the third nearly everywhere.
        let then = 1_788_436_800_000;
        for (lang, words) in [
            ("en", "Sep 3, 2026"),
            ("de", "03.09.2026"),
            ("th", "3 ก.ย. 2569"),
            ("hu", "2026. szept. 3."),
            ("no such language", "Sep 3, 2026"),
        ] {
            assert_eq!(medium_date(lang, then), words);
        }
        for lang in LANGUAGES {
            let date = medium_date(lang, then);
            assert!(date.chars().any(char::is_numeric) && !date.contains('{'), "{lang}: {date}");
        }
    }
}
