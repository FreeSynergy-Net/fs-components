//! Fields in groups: the building block that draws titled groups of fields from a neutral `AskItem` tree.
//!
//! Pattern: Composite view (`FieldGroups`) – the tree of groups and fields of `fs-components-form::ask`, drawn with the components of
//! `fs-components-fields` (one `AskKind` is one component, the mapping stands once, in `input.rs`). The command dialog and the blocks
//! that show fields in groups both use it; nothing here opens a window.

mod adapt;
mod env;
mod form_view;
mod groups;
mod input;
mod input_parts;
mod kinds;
mod layout;
mod person;
mod shown;
mod sourced;
mod state;
mod words;

#[cfg(test)]
mod adapt_tests;

pub use env::Env;
pub use form_view::{View, WIDGET};
pub use groups::FieldGroups;
pub(crate) use input::Ctx;
pub(crate) use state::reason;
pub use words::{TEXTS, Words};
