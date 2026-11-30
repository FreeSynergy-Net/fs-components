//! The one way a component reaches the menus, dialogs and toasts of its window.
//!
//! Pattern: Port with a Null object ([`NoOverlays`]) – the toolkit part makes the real one (a Mediator that keeps at most one
//! overlay open); a host or a test without windows gets the null one and nothing opens.

use std::sync::Arc;

use crate::ask::{AskRefused, CommandAsk};
use crate::form_write::WriteArg;
use crate::menu::MenuLine;

/// A request to open the context menu of a record.
#[derive(Clone)]
pub struct MenuRequest {
    /// The id of the element that opened it; the focus goes back there.
    pub origin: String,
    /// The point to open at, in window coordinates.
    pub at: (f32, f32),
    /// The lines; locked ones are drawn with their reason.
    pub lines: Vec<MenuLine>,
    /// Called with the `entry` of the chosen line.
    pub on_choose: Arc<dyn Fn(&str) + Send + Sync>,
}

/// A request to ask the reader before a command runs.
#[derive(Clone)]
pub struct AskRequest {
    /// The id of the element that asked; the focus goes back there.
    pub origin: String,
    /// What to ask.
    pub ask: CommandAsk,
    /// Called with the values; `Err` keeps the dialog open and says the reason at the field.
    pub on_submit: Arc<dyn Fn(Vec<WriteArg>) -> Result<(), AskRefused> + Send + Sync>,
    /// Called when the reader cancels.
    pub on_cancel: Arc<dyn Fn() + Send + Sync>,
}

/// The menus, dialogs and toasts of one window.
pub trait Overlays: Send + Sync {
    /// Open the context menu.
    fn open_menu(&self, req: MenuRequest);

    /// Open the dialog (or the confirmation) of `req`.
    fn ask(&self, req: AskRequest);

    /// Say `text` for a moment; `undo` adds the line "Undo" that runs the standard command `app.undo`.
    fn toast(&self, text: &str, undo: bool);
}

/// Opens nothing: the default of a context without windows.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoOverlays;

impl Overlays for NoOverlays {
    fn open_menu(&self, _req: MenuRequest) {}

    fn ask(&self, _req: AskRequest) {}

    fn toast(&self, _text: &str, _undo: bool) {}
}
