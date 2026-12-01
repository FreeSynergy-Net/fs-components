//! The date picker: a field for the date with a small month in a popover under it (step 1: the date only; the time picker comes later).
//!
//! Pattern: Composite + Adapter — three parts that already exist (the `date` field of `fs-components-fields`, the `compact` month of
//! this crate, the popover of `fs-components-overlays`) are put together; the small month's choices come in through an adapter
//! ([`port::Pick`]) and leave through the port [`DateSink`] as the stored text of the date, the RFC 8984 `LocalDate` (`YYYY-MM-DD`).
//! Nothing here is bound to `blinc_cn` signals or its date picker (the engine stays exchangeable).

pub(crate) mod core;
pub mod handle;
pub mod model;
pub mod port;

pub use handle::DatePicker;
pub use model::{Typed, read_typed, shown};
pub use port::DateSink;
