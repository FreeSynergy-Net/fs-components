//! Where the time axis of the week and the day opens: the first minute that must be in view.
//!
//! Pattern: Strategy (the choice of the start, a pure function) — the earliest of the start of the working day, the first item of the
//! shown days and "now" (when today is shown), one hour of air above it. Testable without a window; the handle asks it once per range.

use crate::MINUTES_PER_DAY;
use crate::axis::day_segments;
use crate::model::GridItem;
use crate::state::GridState;

/// The start of the working day when the place says nothing: 08:00 (the contract default of `view.day-start`).
pub const DAY_START_DEFAULT: u16 = 8 * 60;

/// The air above the first thing in view, in minutes.
const AIR: u16 = 60;

/// The minute of an `HH:MM` text (`00:00` to `23:59`); anything else is `None`.
pub fn parse_minute(text: &str) -> Option<u16> {
    let (h, m) = text.trim().split_once(':')?;
    if h.len() != 2 || m.len() != 2 {
        return None;
    }
    let (h, m): (u16, u16) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// The minute the time axis starts at: the earliest of `state.day_start`, the first timed item on a shown day and now (when its
/// day is shown), minus an hour.
pub fn first_minute(state: &GridState, items: &[GridItem]) -> u16 {
    let days = state.days();
    let first_item = days
        .iter()
        .flat_map(|d| day_segments(items, *d))
        .map(|s| s.start)
        .min();
    let now = state
        .now
        .filter(|n| days.contains(&n.day))
        .map(|n| n.minute);
    [Some(state.day_start), first_item, now]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(DAY_START_DEFAULT)
        .saturating_sub(AIR)
        .min(MINUTES_PER_DAY - 1)
}
