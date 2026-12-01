//! The two boundaries of the date picker: what it tells the host, and what the small month tells it.
//!
//! Pattern: Port + Adapter — [`DateSink`] is the port to the host (a `LocalDate` text goes out, the same shape as the
//! `on_change` of a `FieldInput`); [`Pick`] adapts the grid's events (`GridEvents`) to a choice of the picker.

use std::sync::Arc;

use super::core::Core;
use crate::Day;
use crate::model::{Nav, Slot};
use crate::source::GridEvents;

/// Where a chosen date goes: the stored text of the date type, `YYYY-MM-DD` (RFC 8984 `LocalDate`), or empty when the reader
/// cleared the field. A closure `Fn(&str)` is a sink.
pub trait DateSink: Send + Sync {
    /// The date changed; `local_date` is its stored text, or empty for none.
    fn chosen(&self, local_date: &str);
}

impl<F: Fn(&str) + Send + Sync> DateSink for F {
    fn chosen(&self, local_date: &str) {
        self(local_date);
    }
}

/// The small month's events as a choice of the picker: a click on a cell, or Enter on the cell the arrows walked to.
pub(crate) struct Pick(pub(crate) Arc<Core>);

impl GridEvents for Pick {
    fn select_slot(&self, slot: Slot) {
        self.0.choose(slot.day);
    }

    /// Page keys, Home and the buttons move the shown month: the cursor goes with it (it would be left behind out of sight, and
    /// the next arrow would jump back to it).
    fn navigated(&self, _nav: Nav, anchor: Day) {
        self.0.follow_cursor(anchor);
    }
}
