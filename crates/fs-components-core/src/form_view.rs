//! The one entry of a component that draws a form. The neutral roots ([`FormView`], [`Mounted`], [`DrawCtx`], [`said_or`]) come
//! from `fs-components-form` under the old paths; the Blinc extensions ([`BlincFormView`], [`BlincMounted`]) are in
//! `form_view_blinc.rs`. Reading comes in as `FormInput`, writing goes out through `FormWrite`, texts through `say` (MF2 keys).
//!
//! Pattern: Extension Interface (neutral root + Blinc extension) over an Abstract Factory; this file only re-exports and names the prelude.

pub use fs_components_form::form_view::{DrawCtx, FormView, Mounted, PlaceInfo, said_or};

pub use crate::form_view_blinc::{BlincFormView, BlincMounted};

/// The names a component that draws a form imports: `use fs_components_core::form_view::prelude::*;`.
pub mod prelude {
    pub use super::{BlincFormView, BlincMounted, DrawCtx, FormView, Mounted, said_or};
}
