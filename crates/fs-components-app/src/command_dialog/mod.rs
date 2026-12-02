//! The dialog of a command that asks for values: a modal around the field groups, and the way to open it.
//!
//! Pattern: Builder and Command (`CommandDialog`) + Mediator in small (`open_ask`). The groups of fields are `crate::field_groups`
//! (the "fields in groups" building block); the neutral description is `CommandAsk` of `fs-components-form`; here it is only wrapped.

mod confirm;
mod dialog;
mod open;
mod styles;

pub use crate::field_groups::{Env, FieldGroups, TEXTS, Words};
pub use dialog::{CommandDialog, OnSubmit};
pub use open::{AskSlot, open_ask};
pub use styles::STYLES;
