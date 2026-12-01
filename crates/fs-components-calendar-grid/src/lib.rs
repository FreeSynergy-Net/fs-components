//! `fs-components-calendar-grid`: month grid, week grid and day column of a calendar.
//!
//! Plain data in (`GridItem`, already localised, no time zone, no JSCalendar types), a trait for
//! the data (`GridSource`) and one for what the reader chose (`GridEvents`), a pure model and
//! layout maths, and a Blinc view in the look of `fs-components-styles`. Texts are translation
//! keys answered by `Say`. Entry point: [`CalendarGrid::build`].
//!
//! Pattern: none — this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]
// Pixel arithmetic over a few dozen cells and lanes (counts far below 2^23) and short names for the
// style, palette and sizes in the view functions: the casts cannot lose anything that matters here.
#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::many_single_char_names,
    clippy::similar_names
)]

pub mod axis;
pub mod calendar_core;
pub mod colour_notice;
pub mod datepicker;
pub mod drag;
mod drag_carried;
mod drag_machine;
mod drag_span;
pub mod form_view;
pub mod handle;
mod handle_drag;
pub mod iso_week;
pub mod layout;
pub mod model;
pub mod names;
pub mod place;
pub mod source;
pub mod spans;
pub mod start;
pub mod state;
pub mod texts;
pub mod timepicker;
pub mod view;
pub mod write_events;

// One `Day` and one `Moment` for every calendar: the ones of the shared core.
pub use calendar_core::{Day, MINUTES_PER_DAY, Moment};
pub use datepicker::{DatePicker, DateSink};
pub use drag::{CreateIntent, DragIntent, DragKind, MoveIntent, ResizeIntent};
pub use handle::CalendarGrid;
pub use model::{GridItem, Mode, Nav, Slot, Tone, Variant};
pub use source::{GridEvents, GridSource, NoEvents, VecSource};
pub use state::{GridState, KeyOutcome};
pub use timepicker::{TimePicker, TimeSink};
