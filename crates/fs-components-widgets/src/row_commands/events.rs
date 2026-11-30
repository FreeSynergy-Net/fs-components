//! The port of a row: what it tells its owner.
//!
//! Pattern: Observer (see `mod.rs`).

use crate::answer::Reason;

/// What a row tells its owner. Every method has a default: nothing happens.
pub trait RowEvents: Send + Sync {
    /// May the gesture `trigger` (`activate` or `menu`) be used now for `key`? `Err` = the row does nothing and the reason is said.
    ///
    /// # Errors
    /// The reason in the reader's words.
    fn allowed(&self, _trigger: &str, _key: &str) -> Result<(), Reason> {
        Ok(())
    }

    /// A click, or Enter, on the row `key` (the trigger `activate`).
    ///
    /// # Errors
    /// The owner did not do it: the reason is said.
    fn activate(&self, _key: &str) -> Result<(), Reason> {
        Ok(())
    }

    /// The same, told with the id of the row's element (where the focus goes back to when a question of the command is done). The
    /// default is [`RowEvents::activate`].
    ///
    /// # Errors
    /// The owner did not do it: the reason is said.
    fn activate_from(&self, key: &str, _origin: &str) -> Result<(), Reason> {
        self.activate(key)
    }

    /// The context menu of the row `key` was asked for (right click, Shift+F10, the Menu key) at `at` (window coordinates).
    ///
    /// # Errors
    /// The owner did not do it: the reason is said.
    fn menu(&self, _key: &str, _at: (f32, f32)) -> Result<(), Reason> {
        Ok(())
    }

    /// The same, told with the id of the row's element (where the focus goes back to when the menu or its dialog is done). The default
    /// is [`RowEvents::menu`].
    ///
    /// # Errors
    /// The owner did not do it: the reason is said.
    fn menu_from(&self, key: &str, _origin: &str, at: (f32, f32)) -> Result<(), Reason> {
        self.menu(key, at)
    }

    /// The row did nothing, and why (a locked row, a refusal): the owner shows the reason.
    fn refused(&self, _key: &str, _reason: &Reason) {}
}

/// The events of a row whose owner wants none.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoRowEvents;

impl RowEvents for NoRowEvents {}
