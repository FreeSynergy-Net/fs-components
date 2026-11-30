//! The Blinc part of the entry of a component that draws a form: [`BlincFormView`] makes a [`BlincMounted`] from a [`FormInput`];
//! the host keeps the handle over a rebuild, so the state (selection, search, scroll) stays. The neutral roots ([`FormView`],
//! [`Mounted`]) live in `fs-components-form`; only here a Blinc type (`Div`) is visible.
//!
//! Pattern: Extension Interface (Blinc extension of `Mounted`) + Abstract Factory (Blinc family: `BlincFormView` makes the handle).
//! Deviation: the extension is not asked at run time (no `QueryInterface`); the trait bound chooses it at build time, a runner
//! knows exactly its toolkit.

use blinc_layout::div::Div;
use fs_components_form::form_read::FormInput;
use fs_components_form::form_view::{DrawCtx, FormView, Mounted};

/// Pattern: Extension Interface (Blinc extension of `Mounted`) – the element for this size.
pub trait BlincMounted: Mounted {
    /// The element for this size.
    fn build(&self, width: f32, height: f32) -> Div;
}

/// Pattern: Extension Interface (Blinc extension of `FormView`) + Abstract Factory – makes the Blinc handle over `input`; deviation: chosen by the trait bound, not asked at run time.
pub trait BlincFormView: FormView {
    /// Make the component over `input`.
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted>;
}
