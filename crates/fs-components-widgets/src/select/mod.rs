//! `select`: a control that shows the chosen record of a source and lets the person choose another; the choice is the scope of the page.
//!
//! Pattern: State (`model.rs`, pure: the options, the choice, what is drawn) + Observer (`view.rs`: the choice goes to `PageScope`, the
//! listeners are told, `Live` draws the control again) + Adapter; Strategy for the inner part (`inner.rs`, the ONLY file that uses
//! Blinc for the control: today a plain dropdown, check boxes, a text field; swapped when Blinc has a combobox with several choices).
//! Open UI `select`, WAI-ARIA APG (combobox, select-only). Properties of the contract (`contract/blocks/general.toml`): `multiple`
//! (check boxes), `suggest` (a text field), `filter` (state `unsupported` until the inner part can). The value is the IRI of the record.
//! One option is chosen at once; no option is the state `empty` with the offer to create (trigger `create`), or the reason when
//! nothing can be created. Limits: with `multiple` the choice is not written to the page scope (it is no single scope); the
//! keyboard is that of the dropdown and the check boxes (type-ahead comes with a combobox).

mod after_removal;
mod form_create;
pub mod form_view;
mod inner;
mod labels;
mod model;
mod styles;
mod view;

pub use after_removal::{
    AfterRemoval, DEFAULT as AFTER_REMOVAL_DEFAULT, First, Nothing, after_removal_named,
};
pub use labels::{Labels, TEXTS};
pub use model::{Entry, Mode, Props, State, Wait};
pub use styles::STYLES;
pub use view::Select;
