//! The pure part of the date picker: reading typed text, the shown form of a date, the state of the small month.
//!
//! Pattern: Value object functions — text and names in, a value out; no Blinc, nothing remembered.

use fs_components_words::{DateNames, Width};

use crate::Day;
use crate::model::{Mode, Slot, Variant};
use crate::names::{day_title, week_start};
use crate::state::GridState;
use crate::texts::Chain;

/// What the reader typed in the field, as far as it is a date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Typed {
    /// Nothing is typed: no date.
    Empty,
    /// A date that exists.
    Date(Day),
    /// Not (yet) a date: the picker keeps the last one and waits.
    Partial,
}

/// Read the stored text of the date field (`YYYY-MM-DD`, or empty).
pub fn read_typed(text: &str) -> Typed {
    let text = text.trim();
    if text.is_empty() {
        return Typed::Empty;
    }
    Day::parse(text).map_or(Typed::Partial, Typed::Date)
}

/// `day` in the reader's language ("Dienstag, 10. November, 2026"): the weekday and month names are the CLDR names of `dates`, the
/// order of the two parts is the sentence `datepicker-shown` of the catalog. The stored form stays ISO.
pub fn shown(dates: &dyn DateNames, say: &Chain, day: Day) -> String {
    let title = day_title(dates, day, Width::Long);
    // a language whose title already carries the year (the neutral names write the whole ISO date) gets no second one
    if title.contains(&day.year().to_string()) {
        title
    } else {
        say.shown(&title, day.year())
    }
}

/// The state of the small month: the month of `value` (else of `today`, else of `fallback`), the cell of `value` chosen.
pub fn seed(
    value: Option<Day>,
    today: Option<Day>,
    fallback: Day,
    dates: &dyn DateNames,
) -> GridState {
    let mut state = GridState::new(Mode::Month, value.or(today).unwrap_or(fallback));
    state.variant = Variant::Compact;
    state.today = today;
    state.week_start = week_start(dates);
    state.slot = value.map(|day| Slot { day, minute: None });
    state
}

/// Put the small month on `value` (a typed or chosen date): its month is shown, its cell chosen.
pub fn follow(state: &mut GridState, value: Day) {
    state.anchor = value;
    state.slot = Some(Slot {
        day: value,
        minute: None,
    });
}
