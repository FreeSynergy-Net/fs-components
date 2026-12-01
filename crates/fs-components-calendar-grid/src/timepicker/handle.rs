//! The time picker as one handle: the field, the trigger, and the popover with the list of times.
//!
//! Pattern: Facade + Observer — a clonable handle over the chosen time; a choice (click, Enter, typing) changes it once, tells the
//! [`TimeSink`], and draws again only the part that shows it (the field, the list). Popover = `fs-components-overlays`, list = the
//! option classes of `fs-components-lists`, field = Blinc's text input in our look.

use std::sync::{Arc, Mutex, OnceLock};

use blinc_layout::div::{Div, div};
use fs_components_fields::{Look, Say};
use fs_components_primitives::{FieldData, scroll_ref};
use fs_components_widgets::focus::FocusTo;
use fs_components_widgets::live::Live;
use fs_components_widgets::popover::{Labels, Popover};
use fs_components_widgets::{Glyph, Tone, icon_stroked};
use fs_components_words::{Locale, Localized};

use super::core::Core;
use super::model::{self, Typed, format};
use super::port::TimeSink;
use super::view;
use crate::texts::Chain;

/// Width of the field: five characters and the room around them.
const FIELD_WIDTH: f32 = 120.0;

/// A time picker. Cheap to clone; clones share the time.
#[derive(Clone)]
pub struct TimePicker {
    core: Arc<Core>,
    look: Look,
    words: Arc<Chain>,
}

impl TimePicker {
    /// A picker with `value` (the minute of the day, none: the field is empty). `id` prefixes the ids of the parts (`{id}-time`
    /// the field, `{id}-trigger`, `{id}-panel`, `{id}-list`, `{id}-opt-HHMM`), `say` answers the host's sentences first, `sink` hears
    /// each choice.
    pub fn new(
        id: &str,
        value: Option<u16>,
        look: Look,
        say: Arc<dyn Say>,
        locale: &Locale,
        sink: Option<Arc<dyn TimeSink>>,
    ) -> Self {
        let words = Arc::new(Chain::new(say, locale));
        let focus: Arc<OnceLock<FocusTo>> = Arc::new(OnceLock::new());
        let back = Arc::clone(&focus);
        let popover = Popover::new(&Labels::for_locale(locale), &words.say("timepicker-open"))
            .id(id)
            .focus_to(move |to| {
                if let Some(host) = back.get() {
                    host(to);
                }
            });
        let keep = FieldData::new();
        let data = keep.text_input();
        if let Some(minute) = value {
            let mut d = data
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            d.value = format(minute);
            d.cursor = d.value.chars().count();
        }
        let core = Arc::new(Core {
            value: Mutex::new(value),
            cursor: Mutex::new(value.map(model::nearest)),
            walked: std::sync::atomic::AtomicBool::new(false),
            sink,
            field: Live::new(),
            list: Live::new(),
            popover,
            scroll: scroll_ref(),
            data,
            _keep: keep,
            focus,
            id: id.to_owned(),
            field_id: format!("{id}-time"),
            list_id: format!("{id}-list"),
        });
        Self { core, look, words }
    }

    /// The chosen time of day, as the minute of the day.
    pub fn value(&self) -> Option<u16> {
        self.core.value()
    }

    /// The chosen time as the stored text `HH:MM`; empty when none.
    pub fn text(&self) -> String {
        self.value().map_or_else(String::new, format)
    }

    /// The entry of the list that is marked now (the one Enter takes), as its minute of the day.
    pub fn marked(&self) -> Option<u16> {
        self.core.cursor().map(model::entry)
    }

    /// How the host gives the keyboard to an element by id (a widget cannot move it itself, see `FocusTo`). With it:
    /// [`TimePicker::open`] puts the keyboard on the list, closing gives it back to the trigger, a choice puts it on the field.
    #[must_use]
    pub fn focus_to(self, host: FocusTo) -> Self {
        let _ = self.core.focus.set(host);
        self
    }

    /// Open the popover and ask the host for the keyboard in the list, so the arrows work at once.
    pub fn open(&self) {
        self.core.popover.open();
        self.core.ask(&self.core.list_id);
    }

    /// The popover (open, close, ask whether it is open).
    pub fn popover(&self) -> &Popover {
        &self.core.popover
    }

    /// The reader typed `text` into the field. A time that exists is chosen and marked in the list; an empty field clears;
    /// anything else (also `24:00`) waits for more typing and changes nothing.
    pub fn typed(&self, text: &str) {
        self.core.typed(text);
    }

    /// An arrow in the field or the list: the mark moves by `delta` entries (a press with the list closed opens it); nothing is chosen.
    pub fn step(&self, delta: i32) {
        self.core.step(delta);
    }

    /// Enter: choose the marked entry if an arrow moved the mark since the last typing; else the typed time stands and the list closes.
    pub fn choose_marked(&self) {
        self.core.choose_cursor();
    }

    /// What the field says now, read as a time.
    pub fn reading(&self) -> Typed {
        model::read_typed(&self.core.text())
    }

    /// The element: the field and, beside it, the trigger with the popover under it.
    pub fn build(&self) -> Div {
        let (core, look, hint) = (
            Arc::clone(&self.core),
            self.look,
            self.words.say("timepicker-hint"),
        );
        let (panel, name) = (Arc::clone(&self.core), self.words.say("timepicker-list"));
        let label = self.words.say("timepicker-open");
        let trigger = move || {
            div()
                .w(32.0)
                .h(32.0)
                .flex_row()
                .items_center()
                .justify_center()
                .attr("role", "button")
                .attr("tabindex", "0")
                .attr("aria-label", label.clone())
                .child(icon_stroked(Glyph::History, 16.0, Tone::Normal, None))
        };
        div()
            .id(format!("{}-picker", self.core.id))
            .flex_row()
            .items_center()
            .gap(8.0)
            .child(self.core.field.view("time-field", move || {
                view::field(&core, look, &hint, FIELD_WIDTH)
            }))
            .child(
                self.core
                    .popover
                    .build(trigger, move || view::panel(&panel, &name)),
            )
    }
}
