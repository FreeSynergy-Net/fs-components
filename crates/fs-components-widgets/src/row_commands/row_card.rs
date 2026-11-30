//! A card whose two words are those of a record row.
//!
//! Pattern: Adapter ([`RowCommands`] seen as [`CardEvents`]): a tile or a card that is a record of the host click-activates and opens
//! its menu the way a row does (`activate` and `menu` of the write port, through the question of the line), with no second path.

use std::fmt;
use std::sync::Arc;

use super::{RowCommands, RowEvents};
use crate::card::{CardEvents, CardRef};

/// The card events of the record `key` whose element has the id `id`.
#[derive(Clone)]
pub struct RowCard {
    commands: RowCommands,
}

impl RowCard {
    /// Card events that send the two words of the record `key` to `events`.
    pub fn new(id: impl Into<String>, key: impl Into<String>, events: Arc<dyn RowEvents>) -> Self {
        Self {
            commands: RowCommands::new(id, key, events),
        }
    }
}

impl fmt::Debug for RowCard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RowCard")
    }
}

impl CardEvents for RowCard {
    fn activate(&self, _card: &CardRef) {
        // a refusal is already said to the owner by the commands
        let _ = self.commands.activate();
    }

    fn menu(&self, _card: &CardRef, at: (f32, f32)) {
        let _ = self.commands.menu_at(at);
    }
}

/// The row events of a grid of records, kept so the grid stays `Debug`.
#[derive(Clone)]
pub struct Rows(pub Arc<dyn RowEvents>);

impl fmt::Debug for Rows {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Rows")
    }
}
