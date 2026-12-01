//! The date picker as one handle: the field, the trigger, and the popover with the small month.
//!
//! Pattern: Facade + Observer — a clonable handle over the chosen date; a choice (click, Enter, typing) changes it once, tells the
//! [`DateSink`], and draws again only the part that shows it (the field, the small month). Popover = `fs-components-overlays`,
//! small month = [`CalendarGrid`] in the variant `compact`, field = the `date` type of `fs-components-fields`.

use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_fields::{FieldInput, Kind, Look, Say};
use fs_components_widgets::focus::FocusTo;
use fs_components_widgets::live::Live;
use fs_components_widgets::popover::{Labels, Popover};
use fs_components_widgets::{Glyph, Tone, icon_stroked};
use fs_components_words::{DateNames, Locale, Localized};

use super::core::Core;
use super::model::{Typed, follow, read_typed, seed, shown};
use super::port::{DateSink, Pick};
use crate::texts::Chain;
use crate::{CalendarGrid, Day, VecSource};

/// Width of the field: the three parts of the date (year, month, day) and the signs between them.
const FIELD_WIDTH: f32 = 240.0;

/// Width and height of the small month in the popover.
const MONTH: (f32, f32) = (200.0, 220.0);

/// A date picker. Cheap to clone; clones share the date.
#[derive(Clone)]
pub struct DatePicker {
    core: Arc<Core>,
    grid: CalendarGrid,
    id: String,
    look: Look,
    say: Arc<dyn Say>,
    words: Arc<Chain>,
    dates: Arc<dyn DateNames>,
}

impl DatePicker {
    /// A picker with `value` chosen (none: the field is empty and the month is today's). `id` prefixes the ids of the parts
    /// (`{id}-trigger`, `{id}-panel`), `today` marks the day in the small month, `say` answers the host's sentences first, the names of
    /// weekdays and months are `dates`' in `locale`, `sink` hears each choice.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: &str,
        value: Option<Day>,
        today: Option<Day>,
        look: Look,
        say: Arc<dyn Say>,
        locale: &Locale,
        dates: Arc<dyn DateNames>,
        sink: Option<Arc<dyn DateSink>>,
    ) -> Self {
        let words = Arc::new(Chain::new(Arc::clone(&say), locale));
        let focus: Arc<OnceLock<FocusTo>> = Arc::new(OnceLock::new());
        let back = Arc::clone(&focus);
        let popover = Popover::new(&Labels::for_locale(locale), &words.say("datepicker-open"))
            .id(id)
            .focus_to(move |to| {
                if let Some(host) = back.get() {
                    host(to);
                }
            });
        let core = Arc::new(Core {
            value: Mutex::new(value),
            sink,
            field: Live::new(),
            popover,
            grid: OnceLock::new(),
            input: Mutex::new(None),
            focus,
            field_id: format!("{id}-date-year"),
        });
        let fallback = today.or(value).unwrap_or_else(|| Day::from_number(0));
        let grid = CalendarGrid::new(
            seed(value, today, fallback, dates.as_ref()),
            Arc::new(VecSource::default()),
            Arc::clone(&say),
            look,
        )
        .localised(locale, Arc::clone(&dates))
        .events(Arc::new(Pick(Arc::clone(&core))));
        core.grid.get_or_init(|| grid.clone());
        Self {
            core,
            grid,
            id: id.to_owned(),
            look,
            say,
            words,
            dates,
        }
    }

    /// The chosen date.
    pub fn value(&self) -> Option<Day> {
        *self
            .core
            .value
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// The chosen date in the reader's language (`Dienstag, 10. November, 2026`); empty when none.
    pub fn shown(&self) -> String {
        self.value()
            .map_or_else(String::new, |d| shown(self.dates.as_ref(), &self.words, d))
    }

    /// How the host gives the keyboard to an element by id (a widget cannot move it itself, see `FocusTo`). With it: [`DatePicker::open`] puts
    /// the keyboard on the small month, closing gives it back to the trigger, a choice puts it on the field. Without it nothing is asked.
    #[must_use]
    pub fn focus_to(self, host: FocusTo) -> Self {
        let _ = self.core.focus.set(host);
        self
    }

    /// Open the popover and ask the host for the keyboard in the small month (`cal-root`), so the arrows work at once.
    pub fn open(&self) {
        self.core.popover.open();
        self.core.ask("cal-root");
    }

    /// The popover (open, close, ask whether it is open).
    pub fn popover(&self) -> &Popover {
        &self.core.popover
    }

    /// The small month inside the popover.
    pub fn month(&self) -> CalendarGrid {
        self.grid.clone()
    }

    /// The reader typed `text` into the field (its stored form). A date that exists is chosen and the month goes there; an empty
    /// field clears; anything else waits for more typing and changes nothing.
    pub fn typed(&self, text: &str) {
        match read_typed(text) {
            Typed::Date(day) => {
                self.core.set(Some(day));
                if let Some(grid) = self.core.grid() {
                    follow(&mut grid.lock(), day);
                    grid.live.refresh();
                }
            }
            Typed::Empty => self.core.set(None),
            Typed::Partial => {}
        }
    }

    /// The element: the field and, beside it, the trigger with the popover under it.
    pub fn build(&self) -> Div {
        let (field, popover) = (self.clone(), self.clone());
        let trigger = move || {
            div()
                .w(32.0)
                .h(32.0)
                .flex_row()
                .items_center()
                .justify_center()
                .attr("role", "button")
                .attr("tabindex", "0")
                .attr("aria-label", popover.words.say("datepicker-open"))
                .child(icon_stroked(Glyph::Calendar, 16.0, Tone::Normal, None))
        };
        let month = self.month();
        let panel = move || div().child(month.build(MONTH.0, MONTH.1));
        div()
            .id(format!("{}-picker", self.id))
            .flex_row()
            .items_center()
            .gap(8.0)
            .child(self.core.field.view("date-field", move || field.field()))
            .child(self.core.popover.build(trigger, panel))
    }

    fn field(&self) -> Div {
        let me = self.clone();
        let text = self.value().map_or_else(String::new, |d| d.to_string());
        let input = FieldInput::new(Kind::Date, self.look, Arc::clone(&self.say))
            .value(&text)
            .name(&format!("{}-date", self.id))
            .on_change(move |t| me.typed(t));
        let shown = div().w(FIELD_WIDTH).child(input.build());
        *self
            .core
            .input
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(input);
        shown
    }
}
