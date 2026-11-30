//! Date and clock time with an optional offset, as TWO parts: the date (`YYYY-MM-DD`) and the time (`HH:MM`, seconds only when not 00,
//! then the offset when there is one: `14:30+01:00`).
//!
//! Pattern: Strategy (one [`BasicField`] implementation) over the rule of the contract crate: whether the text is a value is asked of
//! `fs_types::DateTime::parse` and `LocalDateTime::parse` (the standard is the type's, not ours). The stored form is RFC 3339 and keeps
//! the offset the person wrote (`2026-11-10T14:30:00+01:00`); [`utc_text`] gives the same instant normalised to UTC (`...Z`). A value
//! without offset is a wall-clock time (RFC 8984 `LocalDateTime`): shown as written, never given a `Z`, never converted. A bare
//! `full-date` (`2026-11-27`) fills the date part only; the time stays to be entered. The date part follows [`Date`].

use fs_components_styles::Glyph;
use fs_types::{BasicValue, DateTime as Instant, LocalDateTime, Utc};

use super::date::Date;
use super::email::padded;
use crate::field::{BasicField, Segment, is_blank};
use crate::problem::Problem;

/// The date-time type.
#[derive(Debug, Clone, Copy)]
pub struct DateTime;

const SEGMENTS: [Segment; 2] = [
    Segment {
        key: "date",
        weight: 5,
        required: true,
    },
    Segment {
        key: "time",
        weight: 4,
        required: true,
    },
];

/// The clock part of a time text and what follows it (the offset: `Z`, `+01:00`).
fn clock_and_offset(time: &str) -> (&str, &str) {
    let t = time.trim();
    t.split_at(t.find(['Z', 'z', '+', '-']).unwrap_or(t.len()))
}

fn offset_word(text: &str) -> String {
    if text.eq_ignore_ascii_case("z") {
        "Z".to_owned()
    } else {
        text.to_owned()
    }
}

/// The date text as the three parts of [`Date`] (a missing one is empty).
fn date_parts(date: &str) -> Vec<String> {
    let mut v: Vec<String> = date
        .trim()
        .split('-')
        .map(|p| p.trim().to_owned())
        .collect();
    v.resize(v.len().max(3), String::new());
    v
}

/// The clock text as hour, minute, second (a missing one is empty).
fn clock_parts(clock: &str) -> Vec<String> {
    let mut v: Vec<String> = clock.split(':').map(|p| p.trim().to_owned()).collect();
    v.resize(v.len().max(3), String::new());
    v
}

fn digits_ok(text: &str) -> bool {
    text.len() <= 2 && text.chars().all(|c| c.is_ascii_digit())
}

fn small(text: &str) -> u32 {
    text.parse().unwrap_or(0)
}

/// Whether the text is an instant (with an offset) or a wall-clock time (RFC 8984 `LocalDateTime`).
fn reads(text: &str) -> bool {
    Instant::parse(text).is_ok() || LocalDateTime::parse(text).is_ok()
}

/// The instant normalised to UTC (`YYYY-MM-DDTHH:MM:SS.mmmZ`); `None` while the parts are not a value.
pub fn utc_text(parts: &[String]) -> Option<String> {
    Utc::parse(&DateTime.join(parts)).ok()?.to_rfc3339()
}

impl BasicField for DateTime {
    fn key(&self) -> &'static str {
        "dateTime"
    }

    fn glyph(&self) -> Glyph {
        Glyph::Calendar
    }

    fn segments(&self) -> &'static [Segment] {
        &SEGMENTS
    }

    /// A whole value pasted into the date part is spread over date and time.
    fn settle(&self, parts: &[String]) -> Vec<String> {
        let parts = padded(parts, 2);
        if parts[1].trim().is_empty() && !parts[0].trim().is_empty() {
            let spread = self.split(&parts[0]);
            if !spread[1].is_empty() {
                return spread;
            }
        }
        parts
    }

    fn problem(&self, parts: &[String]) -> Option<Problem> {
        let parts = padded(parts, 2);
        if is_blank(&parts) {
            return None;
        }
        let date = date_parts(&parts[0]);
        let (clock, offset) = clock_and_offset(&parts[1]);
        let c = clock_parts(clock);
        if date.len() > 3 || c.len() > 3 || !c.iter().all(|p| digits_ok(p)) {
            return Some(Problem::NotANumber);
        }
        if is_blank(&date) {
            return Some(Problem::Incomplete);
        }
        if let Some(p) = Date.problem(&date) {
            return Some(p);
        }
        if c[0].is_empty() || c[1].is_empty() {
            return Some(Problem::Incomplete);
        }
        if small(&c[0]) > 23 || small(&c[1]) > 59 || small(&c[2]) > 59 {
            return Some(Problem::BadTime);
        }
        let joined = self.join(&parts);
        if offset.is_empty() {
            // no zone, no offset: a wall-clock time (RFC 8984 LocalDateTime), valid as it is
            return LocalDateTime::parse(&joined)
                .is_err()
                .then_some(Problem::BadTime);
        }
        Instant::parse(&joined)
            .is_err()
            .then_some(Problem::BadOffset)
    }

    fn split(&self, text: &str) -> Vec<String> {
        let text = text.trim();
        if text.len() == 10 && chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d").is_ok() {
            return vec![text.to_owned(), String::new()]; // a `full-date`: the time is still to be entered
        }
        let canon = match (Instant::parse(text), LocalDateTime::parse(text)) {
            (Ok(parsed), _) => parsed.canonical(),
            (_, Ok(local)) => local.canonical(),
            _ => return vec![text.to_owned(), String::new()],
        };
        let (date, rest) = canon.split_once('T').unwrap_or((&canon, ""));
        let (clock, offset) = clock_and_offset(rest);
        let c = clock_parts(clock);
        let second = c[2].split('.').next().unwrap_or("");
        let seconds = if second.is_empty() || second == "00" {
            String::new()
        } else {
            format!(":{second}")
        };
        vec![
            date.to_owned(),
            format!("{}:{}{seconds}{offset}", c[0], c[1]),
        ]
    }

    fn join(&self, parts: &[String]) -> String {
        let parts = padded(parts, 2);
        if is_blank(&parts) {
            return String::new();
        }
        let d = date_parts(&parts[0]);
        let (clock, offset) = clock_and_offset(&parts[1]);
        let c = clock_parts(clock);
        let second = if c[2].is_empty() { "00" } else { &c[2] };
        format!(
            "{:0>4}-{:0>2}-{:0>2}T{:0>2}:{:0>2}:{second:0>2}{}",
            d[0],
            d[1],
            d[2],
            c[0],
            c[1],
            offset_word(offset)
        )
    }

    /// Only a completely read instant is shown in its composed form; anything else stays as it came, raw and never padded.
    fn compact(&self, parts: &[String]) -> String {
        let joined = self.join(parts);
        if joined.is_empty() || (self.problem(parts).is_none() && reads(&joined)) {
            return joined;
        }
        parts
            .iter()
            .map(|p| p.trim())
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }
}
