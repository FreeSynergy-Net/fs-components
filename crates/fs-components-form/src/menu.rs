//! One line of the context menu of a record, as the host offers it: the name of the command, the word, a lock with its reason
//! and what the line asks before it runs.
//!
//! Pattern: Value Object – plain data the host fills and a toolkit draws; a locked line is drawn, never hidden.

use crate::form_write::WriteRefused;

/// What choosing a line asks of the reader before the command runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Asks {
    /// Nothing: the command runs at once.
    #[default]
    None,
    /// A confirmation; `danger` marks a destructive command (delete).
    Confirm {
        /// The command destroys something.
        danger: bool,
    },
    /// A dialog with fields (the line is drawn with a closing "...").
    Fields,
    /// Nothing is asked and the command can be taken back (the host has a `revert`): it runs at once and a toast offers "Undo".
    Undoable,
}

/// One line of the menu.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MenuLine {
    /// The command name; it goes back as `Gesture::menu_entry(entry)`.
    pub entry: String,
    /// The word of the line, already in the reader's language (the host says it).
    pub label: String,
    /// `Some` = drawn locked and the reason is said; never hidden.
    pub locked: Option<WriteRefused>,
    /// What the line asks first.
    pub asks: Asks,
}

impl MenuLine {
    /// A line that only has a name: the word is the name, nothing is locked, nothing is asked (the bridge from `menu_entries`).
    #[must_use]
    pub fn plain(entry: String) -> Self {
        Self {
            label: entry.clone(),
            entry,
            locked: None,
            asks: Asks::None,
        }
    }

    /// The same line, locked with `reason`.
    #[must_use]
    pub fn locked(mut self, reason: WriteRefused) -> Self {
        self.locked = Some(reason);
        self
    }

    /// The same line with `asks`.
    #[must_use]
    pub fn asking(mut self, asks: Asks) -> Self {
        self.asks = asks;
        self
    }
}
