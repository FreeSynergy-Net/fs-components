//! What the time picker and its parts share: the chosen time, the cursor in the list, the sink, the parts that are drawn again.
//!
//! Pattern: Mediator — one place that knows the field, the popover, the list and the host; a choice goes through it once.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use blinc_layout::selector::ScrollRef;
use blinc_layout::widgets::text_input::SharedTextInputData;
use fs_components_primitives::FieldData;
use fs_components_widgets::focus::FocusTo;
use fs_components_widgets::live::Live;
use fs_components_widgets::popover::Popover;

use super::model::{ENTRIES, Typed, entry, format, nearest, read_typed, step_from};
use super::port::TimeSink;

/// Height of one entry of the list, in pixels.
pub(super) const ROW: f32 = 28.0;
/// Height of the list, in pixels.
pub(super) const LIST: f32 = 224.0;

/// What the picker and its list share.
pub(crate) struct Core {
    pub(super) value: Mutex<Option<u16>>,
    /// The entry that is marked in the list (the one Enter takes), or none.
    pub(super) cursor: Mutex<Option<usize>>,
    /// Whether an arrow moved the mark after the last typing or choice: only then Enter takes the marked entry, else the typed time stands.
    pub(super) walked: AtomicBool,
    pub(super) sink: Option<Arc<dyn TimeSink>>,
    pub(super) field: Live,
    pub(super) list: Live,
    pub(super) popover: Popover,
    pub(super) scroll: ScrollRef,
    /// The text of the field: it lives as long as the picker, the field is drawn again from it.
    pub(super) data: SharedTextInputData,
    pub(super) _keep: FieldData,
    /// How the host gives the keyboard to an element by id; unset: nothing is asked.
    pub(super) focus: Arc<OnceLock<FocusTo>>,
    pub(super) id: String,
    pub(super) field_id: String,
    pub(super) list_id: String,
}

impl Core {
    pub(super) fn value(&self) -> Option<u16> {
        *self.value.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn cursor(&self) -> Option<usize> {
        *self.cursor.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn put_cursor(&self, to: Option<usize>) {
        *self.cursor.lock().unwrap_or_else(PoisonError::into_inner) = to;
    }

    pub(super) fn set(&self, value: Option<u16>) {
        *self.value.lock().unwrap_or_else(PoisonError::into_inner) = value;
        if let Some(sink) = &self.sink {
            sink.chosen(&value.map_or_else(String::new, format));
        }
    }

    /// The reader typed `text`: a time is chosen and marked in the list, an empty field clears, anything else waits.
    pub(super) fn typed(&self, text: &str) {
        self.walked.store(false, Ordering::Relaxed);
        match read_typed(text) {
            Typed::Time(minute) => {
                self.set(Some(minute));
                self.put_cursor(Some(nearest(minute)));
                self.show_cursor();
            }
            Typed::Empty => {
                self.set(None);
                self.put_cursor(None);
                self.list.refresh();
            }
            Typed::Partial => {}
        }
    }

    /// The text of the field now.
    pub(super) fn text(&self) -> String {
        self.data
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .value
            .clone()
    }

    /// An arrow: the mark moves by `delta` entries (the first press opens the list); it does not choose.
    pub(super) fn step(&self, delta: i32) {
        if !self.popover.is_open() {
            self.popover.open();
        }
        self.walked.store(true, Ordering::Relaxed);
        self.put_cursor(Some(step_from(self.cursor(), self.value(), delta)));
        self.show_cursor();
    }

    /// Home and End: the mark goes to the first or the last entry.
    pub(super) fn jump(&self, last: bool) {
        self.walked.store(true, Ordering::Relaxed);
        self.put_cursor(Some(if last { ENTRIES - 1 } else { 0 }));
        self.show_cursor();
    }

    /// Enter: the marked entry is chosen when an arrow moved the mark; otherwise the time as typed stands (`10:07` stays `10:07`)
    /// and the list closes.
    pub(super) fn choose_cursor(&self) {
        match self.cursor() {
            Some(i) if self.walked.load(Ordering::Relaxed) => self.choose(i),
            _ => {
                self.popover.close();
                self.ask(&self.field_id);
            }
        }
    }

    /// The reader chose entry `i`: remember it, tell the host, write it in the field, close the popover.
    pub(super) fn choose(&self, i: usize) {
        self.walked.store(false, Ordering::Relaxed);
        let minute = entry(i);
        self.set(Some(minute));
        self.put_cursor(Some(i));
        {
            let mut d = self.data.lock().unwrap_or_else(PoisonError::into_inner);
            d.value = format(minute);
            d.cursor = d.value.chars().count();
        }
        // the popover gives the keyboard to its trigger when it closes; after a choice the field is the better place
        self.popover.close();
        self.field.refresh_now();
        self.ask(&self.field_id);
    }

    /// Opening: the mark stands on the entry nearest to the time (none: nothing marked), and the list shows it.
    pub(super) fn prepare(&self) {
        if self.cursor().is_none() {
            self.put_cursor(self.value().map(nearest));
        }
        self.scroll_to_cursor();
    }

    fn show_cursor(&self) {
        self.list.refresh_now();
        self.scroll_to_cursor();
    }

    /// Scroll the list so that the marked entry stands in the middle of it (at the ends: as far as the list goes).
    fn scroll_to_cursor(&self) {
        let Some(i) = self.cursor() else {
            return;
        };
        let top = (i as f32 * ROW - (LIST - ROW) / 2.0).clamp(0.0, ENTRIES as f32 * ROW - LIST);
        self.scroll.set_scroll_offset(0.0, top);
    }

    /// Ask the host to give the keyboard to the element `id` (nothing happens without a host).
    pub(super) fn ask(&self, id: &str) {
        if let Some(host) = self.focus.get() {
            host(id);
        }
    }
}
