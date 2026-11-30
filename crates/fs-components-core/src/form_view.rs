//! The one entry of a component that draws a form: [`FormView`] says which widget it is and makes a [`Mounted`] from a
//! [`FormInput`]; the host keeps the `Mounted` over a rebuild, so the state (selection, search, scroll) stays. Reading comes in as
//! [`FormInput`], writing goes out through [`fs_components_form::form_write::FormWrite`], texts through `say` (MF2 keys), the look only as a style and the scheme.
//!
//! Pattern: Abstract Factory (`FormView`) producing a handle (`Mounted`); the host holds no list of components. `DrawCtx` is a
//! Parameter Object with Dependency Injection (the date names and the clock come in as fields, there is no global access).

use blinc_layout::div::Div;

pub use fs_components_form::form_view::{DrawCtx, PlaceInfo, said_or};

use crate::form_read::FormInput;
use crate::keys::Key;

/// A component that draws a form.
pub trait FormView: Send + Sync {
    /// The widget this view is: the key `widget` of its block in the contract (a test holds both lists equal).
    fn widget(&self) -> &'static str;

    /// Make the component over `input`.
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn Mounted>;
}

/// A mounted component: the handle that keeps the state over a rebuild of the page.
pub trait Mounted: Send + Sync {
    /// The element for this size.
    fn build(&self, width: f32, height: f32) -> Div;

    /// New rows after the module changed. A state the reader made (selection, search) stays where it still makes sense.
    fn refresh(&self, input: FormInput);

    /// A key the component may act on; `false` = not handled.
    fn key(&self, _key: Key) -> bool {
        false
    }
}

/// The names a component that draws a form imports: `use fs_components_core::form_view::prelude::*;`.
pub mod prelude {
    pub use super::{DrawCtx, FormView, Mounted, said_or};
}
