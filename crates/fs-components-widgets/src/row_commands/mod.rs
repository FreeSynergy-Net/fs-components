//! `RowCommands`: what every record row says to its owner, the same two words as the card: `activate` and `menu`.
//!
//! Pattern: Observer ([`RowEvents`], the row's counterpart of `CardEvents`: the owner is told, every method has a default) + Adapter
//! ([`RowCommands`] turns a click, Enter, a right click, Shift+F10 and the Menu key into those two calls, one table for all rows).
//! Deviation from the card: a row names its record by a plain key (a task key, a person key), not by an IRI, so the events take `&str`.
//! The two words are the slots `activate` and `menu` of the blocks `contact-row`, `task-row`, `program-row` and `page-tree-row`
//! (`trigger::ACTIVATE`, `trigger::MENU`, the same as at `card`). The key table is `card::keys` (`is_menu`), not a second one.
//!
//! A locked row (a reason given) or a row the owner does not allow (`allowed`) does nothing and says why: the call comes back as
//! [`Outcome::Refused`] and the owner is told with [`RowEvents::refused`]; the look of a locked row is the `disabled` decorator's.

mod commands;
mod events;
mod fire;
mod flow;
mod row_card;

pub use commands::{RowCommands, below};
pub use events::{NoRowEvents, RowEvents};
pub use fire::{FireRow, OpenMenu, SaidTo};
pub use row_card::{RowCard, Rows};

pub use crate::card::Outcome;
pub use crate::card::{ACTIVATE, MENU};
