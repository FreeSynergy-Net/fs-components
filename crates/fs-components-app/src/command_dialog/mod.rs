//! The dialog of a command that asks for values: groups of fields, a modal around them, and the way to open it.
//!
//! Pattern: Composite view (`FieldGroups`) + Builder and Command (`CommandDialog`) + Mediator in small (`open_ask`): the three parts of
//! the "fields in groups" building block. The neutral description is `CommandAsk` of `fs-components-form`; here it is only drawn.
//! One `AskKind` is one component of `fs-components-fields` (the mapping stands once, in `input.rs`); a person is the person picker.

mod confirm;
mod dialog;
mod env;
mod groups;
mod input;
mod open;
mod person;
mod state;
mod styles;
mod words;

pub use dialog::{CommandDialog, OnSubmit};
pub use env::Env;
pub use groups::FieldGroups;
pub use open::{ask_open, close_ask, open_ask};
pub use styles::STYLES;
pub use words::{TEXTS, Words};
