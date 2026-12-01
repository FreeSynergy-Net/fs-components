//! The mouse gestures of the grid: what the grid REPORTS (the intents) and the state of a drag in progress. No Blinc, no drawing.
//!
//! Pattern: Command + State - an intent ([`DragIntent`]) is a request the host may refuse, as the board's `MoveRequest` is: the grid
//! never writes and never decides, it names what the reader meant and the host (the write port, the module) answers with an
//! [`Answer`]. [`Drag`] is the state machine of one gesture (press, move, release, Escape), pure and testable without a window.
//! Deviation: the intents are three value objects under one enum, not one trait, because the host matches on them.
//!
//! The three gestures, in the order they are built: **create** (drag over free time or days, built), **move** (drag an item, not yet)
//! and **resize** (drag the lower edge of an item, not yet). A host that does not know a gesture says so through the default of
//! [`crate::GridEvents::may_drag`] / [`crate::GridEvents::drag`]: `unsupported`, and the grid says it honestly. Adding the intents is
//! additive: no implementer breaks.
//!
//! Values are near RFC 8984 (JSCalendar): `start` is a `LocalDateTime` ([`local_date_time`]) in the time zone the host shows, plus its
//! `timeZone` when the host told the grid one (`CalendarGrid::with_time_zone`). The grid knows no zone and no daylight saving, as
//! everywhere in this crate: wall-clock values in, wall-clock values out. A timed range ends EXCLUSIVE (the end slot is part of it); an
//! all-day range ends on its LAST day (inclusive), as the reader of `bars-in-time` takes a date `end`.

use crate::model::Slot;
use crate::{Day, MINUTES_PER_DAY, Moment};
use fs_components_core::answer::Reason;

/// The code of the reason the grid gives when the host does not know a gesture (the catalog says it in words).
pub const DRAG_UNSUPPORTED: &str = "calendar-drag-unsupported";

/// The reason of a gesture the host does not offer (no sentence: the grid words the code from its catalog).
pub fn unsupported() -> Reason {
    Reason::new(DRAG_UNSUPPORTED, "")
}

/// Which of the three gestures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DragKind {
    /// Drag over free time or days: a new item.
    Create,
    /// Drag an item to another start.
    Move,
    /// Drag the end of an item.
    Resize,
}

/// The RFC 8984 `LocalDateTime` (`2026-12-01T09:30:00`, no offset) of a wall-clock moment.
pub fn local_date_time(m: Moment) -> String {
    format!("{}T{:02}:{:02}:00", m.day, m.minute / 60, m.minute % 60)
}

/// A new item over a range: `start` and `end` as [`Span`] says (all-day: `end` is the last day, timed: `end` is exclusive).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateIntent {
    /// Start (all-day: midnight of the first day).
    pub start: Moment,
    /// End (all-day: midnight of the LAST day, inclusive; timed: exclusive).
    pub end: Moment,
    /// A whole-day range (a drag over day cells or the all-day row).
    pub all_day: bool,
    /// The `timeZone` the values are in, when the host told it.
    pub time_zone: Option<String>,
}

impl CreateIntent {
    /// An intent for `span` in `time_zone`.
    pub fn new(span: Span, time_zone: Option<String>) -> Self {
        Self {
            start: span.start,
            end: span.end,
            all_day: span.all_day,
            time_zone,
        }
    }

    /// `start` as a `LocalDateTime`.
    pub fn start_local(&self) -> String {
        local_date_time(self.start)
    }

    /// `end` as a `LocalDateTime`.
    pub fn end_local(&self) -> String {
        local_date_time(self.end)
    }
}

/// An item to start somewhere else (the gesture is not built yet; the type is the interface).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveIntent {
    /// The item (its key in the source).
    pub key: String,
    /// The new start; the length stays.
    pub new_start: Moment,
    /// The new end: the old end moved by as much (timed: exclusive; all-day: the last day, inclusive).
    pub new_end: Moment,
    /// A whole-day item.
    pub all_day: bool,
    /// The `timeZone` the values are in, when the host told it.
    pub time_zone: Option<String>,
}

impl MoveIntent {
    /// Move `key` to `new_start`, ending at `new_end` (the length is kept by the caller).
    pub fn new(
        key: impl Into<String>,
        new_start: Moment,
        new_end: Moment,
        all_day: bool,
        time_zone: Option<String>,
    ) -> Self {
        Self {
            key: key.into(),
            new_start,
            new_end,
            all_day,
            time_zone,
        }
    }

    /// `new_end` as a `LocalDateTime`.
    pub fn new_end_local(&self) -> String {
        local_date_time(self.new_end)
    }

    /// `new_start` as a `LocalDateTime`.
    pub fn new_start_local(&self) -> String {
        local_date_time(self.new_start)
    }
}

/// An item to end somewhere else: its start stays, its end moves (never below one raster slot after the start).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResizeIntent {
    /// The item (its key in the source).
    pub key: String,
    /// The start, unchanged (the host's `drop` slot takes `start` and `end` together).
    pub start: Moment,
    /// The new end (timed: exclusive; all-day: the last day).
    pub new_end: Moment,
    /// A whole-day item.
    pub all_day: bool,
    /// The `timeZone` the values are in, when the host told it.
    pub time_zone: Option<String>,
}

impl ResizeIntent {
    /// Let `key` (starting at `start`) end at `new_end`.
    pub fn new(
        key: impl Into<String>,
        start: Moment,
        new_end: Moment,
        all_day: bool,
        time_zone: Option<String>,
    ) -> Self {
        Self {
            key: key.into(),
            start,
            new_end,
            all_day,
            time_zone,
        }
    }

    /// `start` as a `LocalDateTime`.
    pub fn start_local(&self) -> String {
        local_date_time(self.start)
    }

    /// `new_end` as a `LocalDateTime`.
    pub fn new_end_local(&self) -> String {
        local_date_time(self.new_end)
    }
}

/// What the reader meant by a drag. The host answers with an [`fs_components_core::answer::Answer`].
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DragIntent {
    /// A new item over a range.
    Create(CreateIntent),
    /// An item to another start.
    Move(MoveIntent),
    /// An item to another end.
    Resize(ResizeIntent),
}

impl DragIntent {
    /// Which gesture it is.
    pub fn kind(&self) -> DragKind {
        match self {
            Self::Create(_) => DragKind::Create,
            Self::Move(_) => DragKind::Move,
            Self::Resize(_) => DragKind::Resize,
        }
    }
}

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
        let to = hi.minute + snap.max(1);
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
) -> Slot {
    Slot {
        minute: Some(crate::axis::minute_at(local.1 + delta.1, hour_px, snap)),
        ..day_slot(days, col, local.0, delta.0, col_w)
    }
}

/// The day slot (no minute) of a drag along a row of day columns: pressed in column `col` at `local_x`, moved by `delta_x`; clamped.
pub fn day_slot(days: &[Day], col: usize, local_x: f32, delta_x: f32, col_w: f32) -> Slot {
    let last = days.len().saturating_sub(1);
    let step = ((local_x + delta_x) / col_w.max(1.0)).floor();
    let at = (col as f32 + step).clamp(0.0, last as f32) as usize;
    Slot {
        day: days[at.min(last)],
        minute: None,
    }
}

/// The index of the cell a month drag is over: pressed in cell `index` (a grid `cols` wide, `rows` high) at `local`, moved by `delta`;
/// clamped to the grid.
pub fn month_cell(
    index: usize,
    cols: usize,
    rows: usize,
    local: (f32, f32),
    delta: (f32, f32),
    cell: (f32, f32),
) -> usize {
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

/// The item a move-drag carries: its key and where it lies now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Carried {
    /// The item (its key in the source).
    pub key: String,
    /// Where it starts now.
    pub start: Moment,
    /// Where it ends now (timed: exclusive; all-day: the last day).
    pub end: Moment,
    /// A whole-day item.
    pub all_day: bool,
}

impl Carried {
    /// The item as it lies after the pointer went from `anchor` to `head`: the same length, moved by the days (and, over time slots,
    /// the minutes) between the two slots. An all-day item moves by days only.
    pub fn moved(&self, anchor: Slot, head: Slot) -> (Moment, Moment) {
        let days = head.day.number() - anchor.day.number();
        let minutes = match (anchor.minute, head.minute) {
            (Some(a), Some(h)) if !self.all_day => i64::from(h) - i64::from(a),
            _ => 0,
        };
        let by = days * i64::from(MINUTES_PER_DAY) + minutes;
        let shift = |m: Moment| {
            let n = m.day.number() * i64::from(MINUTES_PER_DAY) + i64::from(m.minute) + by;
            Moment {
                day: Day::from_number(n.div_euclid(i64::from(MINUTES_PER_DAY))),
                minute: u16::try_from(n.rem_euclid(i64::from(MINUTES_PER_DAY))).unwrap_or(0),
            }
        };
        (shift(self.start), shift(self.end))
    }
}

impl Carried {
    /// The end of the item after the pointer let go over `head`. Over a time slot the end is the end of that slot; over a day cell (the
    /// month, the all-day row) the item ends on that day (a timed item keeps its time of day, an all-day item ends on that day). Never
    /// before one raster slot (`snap`) after the start; an all-day item never before its first day.
    pub fn resized(&self, head: Slot, snap: u16) -> Moment {
        let snap = snap.max(1);
        let end = match (self.all_day, head.minute) {
            (true, _) => Moment {
                day: head.day,
                minute: 0,
            },
            (false, Some(m)) => {
                let to = m + snap;
                if to >= MINUTES_PER_DAY {
                    Moment {
                        day: head.day.add_days(1),
                        minute: to - MINUTES_PER_DAY,
                    }
                } else {
                    Moment {
                        day: head.day,
                        minute: to,
                    }
                }
            }
            (false, None) => {
                // the last day shown is `head.day`; a timed item that ended at midnight ends at midnight after it
                let minute = self.end.minute;
                let day = if minute == 0 && self.end.day > self.start.day {
                    head.day.add_days(1)
                } else {
                    head.day
                };
                Moment { day, minute }
            }
        };
        let least = if self.all_day {
            Moment {
                day: self.start.day,
                minute: 0,
            }
        } else {
            let n = self.start.day.number() * i64::from(MINUTES_PER_DAY)
                + i64::from(self.start.minute)
                + i64::from(snap);
            Moment {
                day: Day::from_number(n.div_euclid(i64::from(MINUTES_PER_DAY))),
                minute: u16::try_from(n.rem_euclid(i64::from(MINUTES_PER_DAY))).unwrap_or(0),
            }
        };
        end.max(least)
    }
}

/// What a drag in progress is for.
#[derive(Clone, Debug)]
enum What {
    Create,
    Move(Carried),
    Resize(Carried),
}

#[derive(Clone, Debug)]
struct Active {
    anchor: Slot,
    head: Slot,
    moved: bool,
    what: What,
}

/// What a finished drag meant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A new item over a range.
    Create(Span),
    /// An item that ends elsewhere (the start stays).
    Resize {
        /// The item.
        key: String,
        /// Its start, unchanged.
        start: Moment,
        /// New end.
        end: Moment,
        /// A whole-day item.
        all_day: bool,
    },
    /// An item to another place (the item moved by at least one slot).
    Move {
        /// The item.
        key: String,
        /// New start.
        start: Moment,
        /// New end.
        end: Moment,
        /// A whole-day item.
        all_day: bool,
    },
}

/// A drag in progress: where it started, where the pointer is now, and whether it makes an item or carries one.
///
/// A press without a move is a click: [`Drag::release`] then gives nothing and the click goes its usual way (an item: activate). A drag
/// that moved (and ended, or was given up with Escape) swallows the click that follows it ([`Drag::take_click_suppression`]). "Moved" means
/// the pointer is over another slot than the one it went down on (after Blinc's own drag threshold).
#[derive(Clone, Debug, Default)]
pub struct Drag {
    active: Option<Active>,
    suppress: bool,
}

impl Drag {
    /// The pointer went down on `at`: an item may be made from here.
    pub fn begin(&mut self, at: Slot) {
        self.start(at, What::Create);
    }

    /// The pointer went down on the item `item` at `at`: it may be carried to another place.
    pub fn begin_move(&mut self, item: Carried, at: Slot) {
        self.start(at, What::Move(item));
    }

    /// The pointer went down on the grip at the end of the item `item` at `at`: its end may be dragged.
    pub fn begin_resize(&mut self, item: Carried, at: Slot) {
        self.start(at, What::Resize(item));
    }

    fn start(&mut self, at: Slot, what: What) {
        self.suppress = false;
        self.active = Some(Active {
            anchor: at,
            head: at,
            moved: false,
            what,
        });
    }

    /// The pointer is over `at` now. `Moved::First` the first time it left the slot it went down on (the host is asked then),
    /// `Moved::Changed` when the range changed, `Moved::Same` when nothing did (or nothing is dragged).
    pub fn point(&mut self, at: Slot) -> Moved {
        let Some(a) = &mut self.active else {
            return Moved::Same;
        };
        if a.head == at {
            return Moved::Same;
        }
        a.head = at;
        if a.moved {
            return Moved::Changed;
        }
        a.moved = true;
        Moved::First
    }

    /// Which gesture is going on, and for a move the key of the item.
    pub fn gesture(&self) -> Option<(DragKind, Option<&str>)> {
        self.active.as_ref().map(|a| match &a.what {
            What::Create => (DragKind::Create, None),
            What::Move(c) => (DragKind::Move, Some(c.key.as_str())),
            What::Resize(c) => (DragKind::Resize, Some(c.key.as_str())),
        })
    }

    /// The pointer went up: what it meant, when the pointer moved at all (a carried item that ended where it began means nothing).
    pub fn release(&mut self, snap: u16) -> Option<Outcome> {
        let a = self.active.take()?;
        if !a.moved {
            return None;
        }
        self.suppress = true;
        match &a.what {
            What::Create => Some(Outcome::Create(Span::between(a.anchor, a.head, snap))),
            What::Move(c) => {
                let (start, end) = c.moved(a.anchor, a.head);
                (start != c.start).then(|| Outcome::Move {
                    key: c.key.clone(),
                    start,
                    end,
                    all_day: c.all_day,
                })
            }
            What::Resize(c) => {
                let end = c.resized(a.head, snap);
                (end != c.end).then(|| Outcome::Resize {
                    key: c.key.clone(),
                    start: c.start,
                    end,
                    all_day: c.all_day,
                })
            }
        }
    }

    /// Escape (or a refusal): give the drag up. True when something was given up.
    pub fn cancel(&mut self) -> bool {
        let Some(a) = self.active.take() else {
            return false;
        };
        self.suppress |= a.moved;
        true
    }

    /// The range to draw now (only after the pointer left its first slot): the range being made, or the carried item where it would lie.
    pub fn span(&self, snap: u16) -> Option<Span> {
        let a = self.active.as_ref().filter(|a| a.moved)?;
        Some(match &a.what {
            What::Create => Span::between(a.anchor, a.head, snap),
            What::Move(c) => {
                let (start, end) = c.moved(a.anchor, a.head);
                Span {
                    start,
                    end,
                    all_day: c.all_day,
                    by_day: c.all_day || a.anchor.minute.is_none() || a.head.minute.is_none(),
                }
            }
            What::Resize(c) => Span {
                start: c.start,
                end: c.resized(a.head, snap),
                all_day: c.all_day,
                by_day: c.all_day || a.head.minute.is_none(),
            },
        })
    }

    /// Is a drag in progress (pressed, moved or not)?
    pub fn is_active(&self) -> bool {
        self.active.is_some()
    }

    /// True once after a drag that moved: the click that follows it must not start a quick add or activate an item.
    pub fn take_click_suppression(&mut self) -> bool {
        std::mem::take(&mut self.suppress)
    }
}

/// What a pointer move did to the drag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moved {
    /// Nothing changed (or no drag).
    Same,
    /// The pointer left the slot it went down on for the first time.
    First,
    /// The range changed.
    Changed,
}
