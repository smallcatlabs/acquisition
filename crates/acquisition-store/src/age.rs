//! C53 (ages are text, epochs are JSON, and an age the text prints stands
//! in words beside its epoch in the JSON) and C163 (every time a document
//! carries has its words beside it): the one vocabulary every age is said
//! in, on every surface, held once beside [`crate::now`].
//!
//! The words ([`SAID`]) stand in a document under a sibling key named for
//! their epoch, its own name and `_age` (`fetched_at_age` beside
//! `fetched_at`), and are made at the answer's own time: the epoch is the
//! fact a program keeps, the words what the answer says of it when it was
//! made. The key is absent until the answer's maker calls the row's
//! `aged` with that time.

/// What an age's words are, said once for every surface that glosses a
/// document's keys (C146: the MCP's `describe` entry `ages`).
pub const SAID: &str = "beside a time (seconds since 1970, UTC) that the text says as an age, the age stands in words under the time's own name and `_age` (`fetched_at_age` beside `fetched_at`): `45s ago`, `12m ago`, `5h ago` or `9d ago` — the unit changes at 90 seconds, 90 minutes and 48 hours, rounded down — or `never` where the time is null. The words are made when the answer was, so they are that answer's and go stale with it; the time is the fact. Where the text measures an age from a time of the document's own instead of the answer's, the words name that time: a plan's listing ages read `3h before generated_at`";

/// A span of seconds in the vocabulary: `45s` under 90 seconds, `12m`
/// under 90 minutes, `5h` under 48 hours, else `9d`; whole units,
/// rounded down, a negative span read as none.
pub fn span(seconds: i64) -> String {
    let s = seconds.max(0);
    if s < 90 {
        format!("{s}s")
    } else if s < 5400 {
        format!("{}m", s / 60)
    } else if s < 172_800 {
        format!("{}h", s / 3600)
    } else {
        format!("{}d", s / 86400)
    }
}

/// A window of seconds as a person writes one, exact where [`span`]
/// rounds: `2d`, `6h` or `90m` in the largest unit it is a whole number
/// of, and `45s` where it is no whole minute.
pub fn window(seconds: u32) -> String {
    let whole = |unit: u32| seconds >= unit && seconds.is_multiple_of(unit);
    if whole(86_400) {
        format!("{}d", seconds / 86_400)
    } else if whole(3_600) {
        format!("{}h", seconds / 3_600)
    } else if whole(60) {
        format!("{}m", seconds / 60)
    } else {
        format!("{seconds}s")
    }
}

/// The seconds of a window a person wrote, `90m`, `6h` or `2d`: a whole
/// number and its unit, [`window`]'s inverse for every whole minute. The
/// one reader of an age a command takes, and its one refusal.
pub fn read_window(text: &str) -> Result<u32, String> {
    let read = || {
        let unit = match text.chars().last()? {
            'm' => 60,
            'h' => 3_600,
            'd' => 86_400,
            _ => return None,
        };
        let number = &text[..text.len() - 1];
        // a sign parses as a number's, and is none here
        let digits = number.bytes().all(|b| b.is_ascii_digit());
        let number: u32 = digits.then(|| number.parse().ok())??;
        number.checked_mul(unit)
    };
    read().ok_or_else(|| {
        format!(
            "{text:?} is no age: write a whole number and m, h or d, such as 90m, 6h or 2d, \
             of at most {}",
            window(u32::MAX / 86_400 * 86_400)
        )
    })
}

/// An epoch's age at `now`: `{span} ago`, or `never` where there is no
/// epoch. An epoch after `now` (a clock set back) reads `0s ago`; the
/// difference saturates, so no epoch a store holds overflows it (C47).
pub fn ago(now: i64, at: Option<i64>) -> String {
    match at {
        None => "never".into(),
        Some(at) => span_ago(now.saturating_sub(at)),
    }
}

/// A span of seconds already measured as an age: `{span} ago`.
pub fn span_ago(seconds: i64) -> String {
    format!("{} ago", span(seconds))
}

/// An epoch's age at another epoch of the same document, named by its
/// field: `{span} before {basis}`, or `never` where there is no epoch;
/// the difference saturates, as [`ago`]'s.
pub fn before(basis: &str, basis_at: i64, at: Option<i64>) -> String {
    match at {
        None => "never".into(),
        Some(at) => format!("{} before {basis}", span(basis_at.saturating_sub(at))),
    }
}

/// The window, read once for the planner's fetches and listings, the
/// shop's freshness and a list's age ([`Age::takes`]): `Ok(age)` past it,
/// `Err(age)` inside it, where an age equal to the window is inside. The
/// age saturates: a corrupt store timestamp reads as very stale, never
/// wraps into fresh, never panics (C47).
pub fn past_window(at: i64, window: i64, now: i64) -> Result<i64, i64> {
    let age = now.saturating_sub(at).max(0);
    if age > window { Ok(age) } else { Err(age) }
}

/// The age a refresh request or a list gives (C240, a refresh fetches
/// what its request selects): what was fetched longer ago than a span of
/// seconds, or what was never fetched. The tool has none of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Age {
    /// Fetched longer ago than this many seconds, or never.
    OlderThan(u32),
    /// Never fetched.
    NeverFetched,
}

/// Both age words given where one is taken ([`Age::of`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BothAges;

impl std::fmt::Display for BothAges {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.said(&|word| format!("`{word}`")))
    }
}

impl BothAges {
    /// The refusal, each word in it as `word` spells it from its name in a
    /// document.
    pub fn said(self, word: &dyn Fn(&str) -> String) -> String {
        format!(
            "{} and {} are both given: an age is one of the two, so leave one out",
            word("older_than"),
            word("never_fetched")
        )
    }
}

impl std::error::Error for BothAges {}

impl Age {
    /// The age two words give, each as a surface takes it: one, or none;
    /// both together are refused, here for every reader of them.
    pub fn of(older_than: Option<u32>, never_fetched: bool) -> Result<Option<Age>, BothAges> {
        match (older_than, never_fetched) {
            (Some(_), true) => Err(BothAges),
            (Some(seconds), false) => Ok(Some(Age::OlderThan(seconds))),
            (None, true) => Ok(Some(Age::NeverFetched)),
            (None, false) => Ok(None),
        }
    }

    /// The two words an age is given by: [`Age::of`]'s inverse.
    pub fn words(age: Option<Age>) -> (Option<u32>, bool) {
        match age {
            Some(Age::OlderThan(seconds)) => (Some(seconds), false),
            Some(Age::NeverFetched) => (None, true),
            None => (None, false),
        }
    }

    /// Whether a thing last fetched at `fetched_at` is of this age at
    /// `now`: what a list under an age keeps. By the planner's own
    /// boundary ([`past_window`]), so a list and a plan part at the same
    /// second; a plan under `OlderThan` also fetches what a newer listing
    /// disputes, which no list shows (C241).
    pub fn takes(self, fetched_at: Option<i64>, now: i64) -> bool {
        match (self, fetched_at) {
            (_, None) => true,
            (Age::NeverFetched, Some(_)) => false,
            (Age::OlderThan(window), Some(at)) => past_window(at, i64::from(window), now).is_ok(),
        }
    }
}

/// A time GGG gives as ISO 8601 UTC text (`2026-11-02T20:00:00Z`, a
/// decimal fraction of a second allowed and dropped) as seconds since
/// 1970; none where the text is not a calendar date and time of that
/// shape (C47: a malformed time is no time, never a panic). Howard
/// Hinnant's days_from_civil, without a date crate.
pub fn parse_utc(text: &str) -> Option<i64> {
    let text = text.strip_suffix('Z')?;
    let (date, time) = text.split_once('T')?;
    let time = match time.split_once('.') {
        Some((whole, fraction))
            if !fraction.is_empty() && fraction.bytes().all(|b| b.is_ascii_digit()) =>
        {
            whole
        }
        Some(_) => return None,
        None => time,
    };
    let number = |part: &str, digits: usize| -> Option<i64> {
        (part.len() == digits && part.bytes().all(|b| b.is_ascii_digit()))
            .then(|| part.parse().ok())
            .flatten()
    };
    let mut d = date.split('-');
    let (y, m, day) = (
        number(d.next()?, 4)?,
        number(d.next()?, 2)?,
        number(d.next()?, 2)?,
    );
    let mut t = time.split(':');
    let (h, min, s) = (
        number(t.next()?, 2)?,
        number(t.next()?, 2)?,
        number(t.next()?, 2)?,
    );
    if d.next().is_some() || t.next().is_some() {
        return None;
    }
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days_in_month = match m {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if !(1..=12).contains(&m) || !(1..=days_in_month).contains(&day) || h > 23 || min > 59 || s > 60
    {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + h * 3600 + min * 60 + s)
}

/// An epoch as its UTC date and time to the second, `sep` between the two:
/// [`parse_utc`]'s inverse, Howard Hinnant's civil_from_days.
pub fn civil_text(epoch: i64, sep: char) -> String {
    let (days, second) = (epoch.div_euclid(86_400), epoch.rem_euclid(86_400));
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let doe = shifted.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    let (h, min, s) = (second / 3_600, second % 3_600 / 60, second % 60);
    format!("{year:04}-{month:02}-{day:02}{sep}{h:02}:{min:02}:{s:02}")
}

#[cfg(test)]
#[path = "../unit/tests/age.rs"]
mod tests;
