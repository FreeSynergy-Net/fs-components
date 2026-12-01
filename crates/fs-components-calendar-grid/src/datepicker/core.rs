//! What the date picker and the small month's events share: the chosen date, the sink, the parts that are drawn again.
//!
//! Pattern: Mediator — one place that knows the field, the popover, the small month and the host; a choice goes through it once.

use std::sync::Arc;
use std::sync::{Mutex, OnceLock, PoisonError};

use fs_components_fields::FieldInput;
use fs_components_widgets::focus::FocusTo;
use fs_components_widgets::live::Live;
use fs_components_widgets::popover::Popover;

use super::model::follow;
use super::port::DateSink;
use crate::{CalendarGrid, Day};

/// What the picker and the small month's events share.
pub(crate) struct Core {
    pub(super) value: Mutex<Option<Day>>,
    pub(super) sink: Option<Arc<dyn DateSink>>,
    pub(super) field: Live,
    pub(super) popover: Popover,
    pub(super) grid: OnceLock<CalendarGrid>,
    /// The field now drawn: it owns the text of its parts, so it lives as long as it is on screen (the next draw replaces it).
    pub(super) input: Mutex<Option<FieldInput>>,
    /// How the host gives the keyboard to an element by id (a widget cannot); unset: nothing is asked, the picker works with the mouse.
    pub(super) focus: Arc<OnceLock<FocusTo>>,
    /// The id of the first part of the field (`{id}-date-year`): where the keyboard goes back to after a choice.
    pub(super) field_id: String,
}

impl Core {
    pub(super) fn set(&self, value: Option<Day>) {
        *self.value.lock().unwrap_or_else(PoisonError::into_inner) = value;
        if let Some(sink) = &self.sink {
            sink.chosen(&value.map_or_else(String::new, |d| d.to_string()));
        }
    }

    pub(super) fn grid(&self) -> Option<CalendarGrid> {
        self.grid.get().cloned()
    }

    /// The shown month moved to `anchor`: the cursor (not the chosen date) goes there.
    pub(crate) fn follow_cursor(&self, anchor: Day) {
        if let Some(grid) = self.grid() {
            follow(&mut grid.lock(), anchor);
        }
    }

    /// The reader chose `day` in the small month: remember it, tell the host, show it in the field, close the popover.
    pub(crate) fn choose(&self, day: Day) {
        self.set(Some(day));
        // the popover gives the keyboard to its trigger when it closes; after a choice the field is the better place
        self.popover.close();
        self.field.refresh_now();
        self.ask(&self.field_id);
    }

    /// Ask the host to give the keyboard to the element `id` (nothing happens without a host).
    pub(super) fn ask(&self, id: &str) {
        if let Some(host) = self.focus.get() {
            host(id);
        }
    }
}
