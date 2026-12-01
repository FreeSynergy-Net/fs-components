//! The drag part of the handle: what the pointer events of the views call, and what the host is told.
//!
//! Pattern: Facade (the same handle, a second file: split from `handle.rs` for size) - the methods only drive the pure machine
//! [`Drag`] and tell the host through [`GridEvents`]; the redraw of the preview is the live region `drag_live`, never the grid.

use crate::drag::{
    Carried, CreateIntent, Drag, DragIntent, MoveIntent, Moved, Outcome, ResizeIntent,
};
use crate::handle::CalendarGrid;
use crate::model::Slot;
use crate::view::preview::PreviewGeo;
use fs_components_core::answer::{Answer, Reason};
use std::sync::{MutexGuard, PoisonError};

impl CalendarGrid {
    pub(crate) fn drag_lock(&self) -> MutexGuard<'_, Drag> {
        self.drag.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn preview_geo(&self) -> Option<PreviewGeo> {
        self.preview
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub(crate) fn set_preview_geo(&self, geo: PreviewGeo) {
        *self.preview.lock().unwrap_or_else(PoisonError::into_inner) = Some(geo);
    }

    /// The pointer went down on `at` (a time slot, an all-day cell or a day cell): a drag that creates an item may start. Nothing is
    /// drawn, asked or told yet; a click without a move stays a click.
    pub fn drag_begin(&self, at: Slot) {
        if self.lock().is_mini() {
            return;
        }
        self.drag_lock().begin(at);
    }

    /// The pointer is over `at` now. When it first leaves the slot it went down on, the host is asked once whether it takes the
    /// gesture ([`GridEvents::may_drag`]); a refusal ends the drag at once and is said. Then the preview follows the pointer.
    pub fn drag_point(&self, at: Slot) {
        let moved = self.drag_lock().point(at);
        match moved {
            Moved::Same => {}
            Moved::First => {
                let gesture = self
                    .drag_lock()
                    .gesture()
                    .map(|(k, key)| (k, key.map(str::to_owned)));
                let asked = gesture.map_or(Ok(()), |(kind, key)| {
                    self.events.may_drag(kind, key.as_deref())
                });
                if let Err(reason) = asked {
                    self.drag_lock().cancel();
                    self.say_refused(&reason);
                }
                self.drag_live.refresh();
            }
            Moved::Changed => self.drag_live.refresh(),
        }
    }

    /// The pointer went up: when it moved, the host hears what the reader meant ([`GridEvents::drag`]); the preview goes either way.
    /// A refusal is said, the preview does not come back.
    pub fn drag_end(&self) {
        let snap = self.lock().slot_minutes;
        let outcome = self.drag_lock().release(snap);
        self.drag_live.refresh();
        let Some(outcome) = outcome else {
            return;
        };
        let zone = self.time_zone.clone();
        let intent = match outcome {
            Outcome::Create(span) => DragIntent::Create(CreateIntent::new(span, zone)),
            Outcome::Move {
                key,
                start,
                end,
                all_day,
            } => DragIntent::Move(MoveIntent::new(key, start, end, all_day, zone)),
            Outcome::Resize {
                key,
                start,
                end,
                all_day,
            } => DragIntent::Resize(ResizeIntent::new(key, start, end, all_day, zone)),
        };
        match self.events.drag(&intent) {
            Answer::Accepted => self.live.refresh(),
            Answer::Refused(reason) => self.say_refused(&reason),
            // The grid has no dialog of its own: a host that asks first does it through its overlays and answers `Accepted`.
            Answer::Ask(question) => {
                self.say_refused(&Reason::new("calendar-drag-question", question.text));
            }
        }
    }

    /// The pointer went down on the item `key` at `at` (a time slot, an all-day cell or a day cell): a drag that carries it to another
    /// place may start. A press without a move stays a click (activate). An item the source no longer has starts nothing.
    pub fn drag_begin_item(&self, key: &str, at: Slot) {
        self.begin_item(key, at, Drag::begin_move);
    }

    /// The pointer went down on the grip at the end of the item `key` at `at`: a drag that moves its end may start (same rules).
    pub fn drag_begin_grip(&self, key: &str, at: Slot) {
        self.begin_item(key, at, Drag::begin_resize);
    }

    fn begin_item(&self, key: &str, at: Slot, begin: fn(&mut Drag, Carried, Slot)) {
        let state = self.snapshot();
        if state.is_mini() {
            return;
        }
        let days = state.days();
        let (Some(&first), Some(&last)) = (days.first(), days.last()) else {
            return;
        };
        let item = self
            .source
            .items(first, last)
            .into_iter()
            .find(|i| i.key == key);
        if let Some(i) = item {
            let carried = Carried {
                key: i.key,
                start: i.start,
                end: i.end,
                all_day: i.all_day,
            };
            begin(&mut self.drag_lock(), carried, at);
        }
    }

    /// Give a drag in progress up (Escape): the preview goes, nothing is told. True when there was one.
    pub fn drag_cancel(&self) -> bool {
        let given_up = self.drag_lock().cancel();
        if given_up {
            self.drag_live.refresh();
        }
        given_up
    }

    /// Tell the host why a drag did nothing, with a sentence (the grid's catalog words a code the host left without one).
    fn say_refused(&self, reason: &Reason) {
        let worded = if reason.text.is_empty() {
            Reason::new(reason.code.clone(), self.say.say(&reason.code))
        } else {
            reason.clone()
        };
        self.events.drag_refused(&worded);
    }
}
