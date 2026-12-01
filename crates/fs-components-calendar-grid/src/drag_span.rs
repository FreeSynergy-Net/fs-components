//! The range a create-drag covers and the maths from a pointer to a slot or a cell.
//!
//! Pattern: Value object (`Span`, `Piece`) + pure functions; no Blinc, no drawing.

use crate::model::Slot;
use crate::{Day, MINUTES_PER_DAY, Moment};

/// The range a create-drag covers, from the first to the last slot, whichever way the reader drew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// Start.
    pub start: Moment,
    /// End (all-day: the last day, inclusive; timed: exclusive).
    pub end: Moment,
    /// A whole-day range.
    pub all_day: bool,
    /// Drawn as whole days (the pointer was over day cells or the all-day row, not over time slots).
    pub by_day: bool,
}

/// One rectangle of a [`Span`] on one day: minutes from `from` to `to` (a whole day for an all-day span: `0..1440`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    /// The day.
    pub day: Day,
    /// First minute.
    pub from: u16,
    /// End minute, exclusive.
    pub to: u16,
}

impl Span {
    /// The range between two slots. Two day slots (no minute) make a whole-day range; timed slots make `first..last + snap`, so the
    /// slot the pointer is in belongs to the range (it may run over midnight).
    pub fn between(a: Slot, b: Slot, snap: u16) -> Self {
        let moment = |s: Slot| Moment {
            day: s.day,
            minute: s.minute.unwrap_or(0),
        };
        let (ma, mb) = (moment(a), moment(b));
        let (lo, hi) = if ma <= mb { (ma, mb) } else { (mb, ma) };
        if a.minute.is_none() || b.minute.is_none() {
            return Self {
                start: Moment {
                    day: lo.day,
                    minute: 0,
                },
                end: Moment {
                    day: hi.day,
                    minute: 0,
                },
                all_day: true,
                by_day: true,
            };
        }
        let to = hi.minute + snap.clamp(1, MINUTES_PER_DAY);
        let end = if to >= MINUTES_PER_DAY {
            Moment {
                day: hi.day.add_days(1),
                minute: to - MINUTES_PER_DAY,
            }
        } else {
            Moment {
                day: hi.day,
                minute: to,
            }
        };
        Self {
            start: lo,
            end,
            all_day: false,
            by_day: false,
        }
    }

    /// The last day it touches (a timed range that ends at midnight does not touch the next day).
    pub fn last_day(&self) -> Day {
        if self.all_day || self.end.minute > 0 || self.end.day == self.start.day {
            self.end.day.max(self.start.day)
        } else {
            self.end.day.add_days(-1)
        }
    }

    /// The rectangles to draw, one per day it touches (empty pieces left out).
    pub fn pieces(&self) -> Vec<Piece> {
        let mut out = Vec::new();
        let mut day = self.start.day;
        while day <= self.end.day {
            let (from, to) = if self.all_day {
                (0, MINUTES_PER_DAY)
            } else {
                (
                    if day == self.start.day {
                        self.start.minute
                    } else {
                        0
                    },
                    if day == self.end.day {
                        self.end.minute
                    } else {
                        MINUTES_PER_DAY
                    },
                )
            };
            if to > from {
                out.push(Piece { day, from, to });
            }
            day = day.add_days(1);
        }
        out
    }
}

/// The slot of a timed drag: the pointer pressed in column `col` at `local` (x, y inside that column) and has moved by `delta` since;
/// `days` are the days of the columns. The column and the minute are clamped to the grid; the minute is on the raster of `snap`.
pub fn timed_slot(
    days: &[Day],
    col: usize,
    local: (f32, f32),
    delta: (f32, f32),
    col_w: f32,
    hour_px: f32,
    snap: u16,
) -> Option<Slot> {
    day_slot(days, col, local.0, delta.0, col_w).map(|s| Slot {
        minute: Some(crate::axis::minute_at(local.1 + delta.1, hour_px, snap)),
        ..s
    })
}

/// The day slot (no minute) of a drag along a row of day columns: pressed in column `col` at `local_x`, moved by `delta_x`; clamped. `None` when there are no days.
pub fn day_slot(days: &[Day], col: usize, local_x: f32, delta_x: f32, col_w: f32) -> Option<Slot> {
    let last = days.len().checked_sub(1)?;
    let step = ((local_x + delta_x) / col_w.max(1.0)).floor();
    let at = (col as f32 + step).clamp(0.0, last as f32) as usize;
    Some(Slot {
        day: days[at.min(last)],
        minute: None,
    })
}

/// The index of the cell a month drag is over: pressed in cell `index` (a grid `cols` wide, `rows` high) at `local`, moved by `delta`;
/// clamped to the grid; 0 for a grid without cells.
pub fn month_cell(
    index: usize,
    cols: usize,
    rows: usize,
    local: (f32, f32),
    delta: (f32, f32),
    cell: (f32, f32),
) -> usize {
    if cols == 0 || rows == 0 {
        return 0;
    }
    let (col, row) = ((index % cols) as f32, (index / cols) as f32);
    let c = (col + ((local.0 + delta.0) / cell.0.max(1.0)).floor()).clamp(0.0, (cols - 1) as f32);
    let r = (row + ((local.1 + delta.1) / cell.1.max(1.0)).floor()).clamp(0.0, (rows - 1) as f32);
    r as usize * cols + c as usize
}

/// The rows of a month preview: for each week row the first and last column the span touches.
pub fn month_rows(span: &Span, days: &[Day], cols: usize) -> Vec<(usize, usize, usize)> {
    let mut out: Vec<(usize, usize, usize)> = Vec::new();
    for (i, day) in days.iter().enumerate() {
        if *day < span.start.day || *day > span.last_day() {
            continue;
        }
        let (row, col) = (i / cols, i % cols);
        match out.last_mut() {
            Some(last) if last.0 == row => last.2 = col,
            _ => out.push((row, col, col)),
        }
    }
    out
}
