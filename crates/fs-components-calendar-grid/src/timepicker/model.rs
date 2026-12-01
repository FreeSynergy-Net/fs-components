//! The pure part of the time picker: reading typed text, the list of times, the nearest entry, the step of the arrows.
//!
//! Pattern: Value object functions — text and numbers in, a value out; no Blinc, nothing remembered. A time is the minute of the
//! day (`0` to `1439`), the same number the week grid uses (`Slot::minute`).

use crate::MINUTES_PER_DAY;
use crate::start::parse_minute;

/// The distance of two entries of the list, in minutes.
pub const STEP: u16 = 15;

/// How many entries the list has: `00:00` to `23:45`.
pub const ENTRIES: usize = (MINUTES_PER_DAY / STEP) as usize;

/// What the reader typed in the field, as far as it is a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Typed {
    /// Nothing is typed: no time.
    Empty,
    /// A time of day (the minute of the day).
    Time(u16),
    /// Not (yet) a time (`24:00` never is): the picker keeps the last one and waits.
    Partial,
}

/// Read the text of the field: `HH:MM` or `H:MM`, 24 hours; the minutes always have two digits.
pub fn read_typed(text: &str) -> Typed {
    let text = text.trim();
    if text.is_empty() {
        return Typed::Empty;
    }
    let padded;
    let text = if text.find(':') == Some(1) {
        padded = format!("0{text}");
        padded.as_str()
    } else {
        text
    };
    parse_minute(text).map_or(Typed::Partial, Typed::Time)
}

/// The stored text of a minute of the day: `HH:MM`.
pub fn format(minute: u16) -> String {
    format!("{:02}:{:02}", minute / 60 % 24, minute % 60)
}

/// The minute of the day of entry `index` of the list (the last entry is `23:45`; a larger index stays there).
pub fn entry(index: usize) -> u16 {
    u16::try_from(index.min(ENTRIES - 1)).unwrap_or(0) * STEP
}

/// The entry nearest to `minute` (half a step rounds up); `23:53` and later stay at `23:45`, the list does not wrap to midnight.
pub fn nearest(minute: u16) -> usize {
    (usize::from(minute.min(MINUTES_PER_DAY - 1) + STEP / 2) / usize::from(STEP)).min(ENTRIES - 1)
}

/// The entry the arrow leads to: `delta` entries from `cursor`; with no cursor yet the first press stands on the entry nearest to
/// `value`, or (no value) on the first entry going down and the last going up. The list does not wrap.
pub fn step_from(cursor: Option<usize>, value: Option<u16>, delta: i32) -> usize {
    let last = ENTRIES - 1;
    let from = match (cursor, value) {
        (Some(c), _) => c,
        (None, Some(v)) => return nearest(v),
        (None, None) => return if delta < 0 { last } else { 0 },
    };
    let by = usize::try_from(delta.unsigned_abs()).unwrap_or(last);
    if delta < 0 {
        from.saturating_sub(by)
    } else {
        from.saturating_add(by).min(last)
    }
}
