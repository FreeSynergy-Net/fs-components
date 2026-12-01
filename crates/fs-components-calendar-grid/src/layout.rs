//! Which days a grid shows, and plain rectangles.
//!
//! Pattern: none — pure functions of days; the views take their positions from here.

use crate::Day;
use crate::model::Mode;

/// How many days the agenda shows.
pub const AGENDA_DAYS: u16 = 30;

/// A rectangle in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// Left.
    pub x: f32,
    /// Top.
    pub y: f32,
    /// Width.
    pub w: f32,
    /// Height.
    pub h: f32,
}

/// The first day of the week holding `day`; `week_start` is 0 (Monday) .. 6 (Sunday).
pub fn week_of(day: Day, week_start: u8) -> Day {
    let back = (i64::from(day.weekday()) - i64::from(week_start % 7)).rem_euclid(7);
    day.add_days(-back)
}

/// The days a grid in `mode` shows around `anchor`: 42 (month), 7 (week), 1 or the default agenda span.
pub fn shown_days(mode: Mode, anchor: Day, week_start: u8) -> Vec<Day> {
    shown_days_in(mode, anchor, week_start, AGENDA_DAYS)
}

/// As [`shown_days`], with the agenda showing `agenda_days` days (at least one).
pub fn shown_days_in(mode: Mode, anchor: Day, week_start: u8, agenda_days: u16) -> Vec<Day> {
    let (first, n) = match mode {
        Mode::Month => (week_of(anchor.first_of_month(), week_start), 42),
        Mode::Week => (week_of(anchor, week_start), 7),
        Mode::Day => (anchor, 1),
        Mode::Agenda => (anchor, i64::from(agenda_days.max(1))),
    };
    (0..n).map(|i| first.add_days(i)).collect()
}

/// The anchor one step on (back when `forward` is false).
pub fn step(mode: Mode, anchor: Day, forward: bool) -> Day {
    step_in(mode, anchor, forward, AGENDA_DAYS)
}

/// As [`step`], the agenda stepping by its own span `agenda_days`.
pub fn step_in(mode: Mode, anchor: Day, forward: bool, agenda_days: u16) -> Day {
    let sign: i32 = if forward { 1 } else { -1 };
    match mode {
        Mode::Month => anchor.add_months(sign),
        Mode::Week => anchor.add_days(7 * i64::from(sign)),
        Mode::Day => anchor.add_days(i64::from(sign)),
        Mode::Agenda => anchor.add_days(i64::from(sign) * i64::from(agenda_days.max(1))),
    }
}

/// Rectangle of cell `index` in a grid of `cols` columns whose cells are `w` x `h`, below `top`.
#[allow(clippy::cast_precision_loss)] // a few dozen cells
pub fn cell_rect(index: usize, cols: usize, w: f32, h: f32, top: f32) -> Rect {
    Rect {
        x: (index % cols) as f32 * w,
        y: top + (index / cols) as f32 * h,
        w,
        h,
    }
}

/// The height of one of the six week rows of the month grid in `height` below a head row of `head`; never under `min_row`.
/// The cells and the week-number column take their rows from here, so they cannot drift apart.
pub fn month_row_height(height: f32, head: f32, min_row: f32) -> f32 {
    ((height - head) / 6.0).max(min_row)
}
