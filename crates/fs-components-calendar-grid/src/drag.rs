//! The mouse gestures of the grid: what the grid REPORTS (the intents) and the state of a drag in progress. No Blinc, no drawing.
//!
//! Pattern: Command + State - an intent ([`DragIntent`]) is a request the host may refuse, as the board's `MoveRequest` is: the grid
//! never writes and never decides, it names what the reader meant and the host (the write port, the module) answers with an
//! [`Answer`]. [`Drag`] is the state machine of one gesture (press, move, release, Escape), pure and testable without a window.
//! Deviation: the intents are three value objects under one enum, not one trait, because the host matches on them.
//!
//! The three gestures, all built: **create** (drag over free time or days), **move** (drag an item to another slot or day) and
//! **resize** (drag the lower edge of a block or the right end of a bar). A host that does not know a gesture says so through the
//! default of [`crate::GridEvents::may_drag`] / [`crate::GridEvents::drag`]: `unsupported`, and the grid says it honestly. Adding the
//! intents is additive: no implementer breaks.
//!
//! The file holds the intents; the rest lives next to it and is re-exported here: `drag_span` (the range maths and the pointer-to-slot
//! functions), `drag_carried` (an item carried or stretched) and `drag_machine` (the state of one gesture).
//!
//! Values are near RFC 8984 (JSCalendar): `start` is a `LocalDateTime` ([`local_date_time`]) in the time zone the host shows, plus its
//! `timeZone` when the host told the grid one (`CalendarGrid::with_time_zone`). The grid knows no zone and no daylight saving, as
//! everywhere in this crate: wall-clock values in, wall-clock values out. A timed range ends EXCLUSIVE (the end slot is part of it); an
//! all-day range ends on its LAST day (inclusive), as the reader of `bars-in-time` takes a date `end`.

use crate::Moment;
use fs_components_core::answer::Reason;

pub use crate::drag_carried::Carried;
pub use crate::drag_machine::{Drag, Moved, Outcome};
pub use crate::drag_span::{Piece, Span, day_slot, month_cell, month_rows, timed_slot};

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

/// An item to start somewhere else, keeping its length.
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
