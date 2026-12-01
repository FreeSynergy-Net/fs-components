//! The time picker: a field for the time of day and a list of times in steps of 15 minutes in a popover under it (step 2 of the date
//! and time picker; the field and the list are free to be used apart from the date picker).
//!
//! Pattern: Composite + Adapter — the popover of `fs-components-overlays`, the single-line text input of Blinc (through our
//! `with_field_font` adapter) and the option classes of the listbox of `fs-components-lists` are put together; the choice leaves
//! through the port [`TimeSink`] as the stored text `HH:MM` (ISO 8601 reduced time; RFC 8984 has no time-only type, its
//! `LocalDateTime` is date plus time). Nothing here is bound to `blinc_cn` signals or its time picker.

pub(crate) mod core;
pub mod handle;
pub mod model;
pub mod port;
mod view;

pub use handle::TimePicker;
pub use model::{ENTRIES, STEP, Typed, entry, format, nearest, read_typed, step_from};
pub use port::TimeSink;
