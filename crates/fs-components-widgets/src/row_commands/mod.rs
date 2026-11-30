//! `RowCommands` and `FireRow` live in `fs-components-core` (`fs_components_core::row_commands`, one module for every component that
//! shows records, also the lists below the widgets); this module re-exports them under the old path and adds the card side.
//!
//! Pattern: Facade (re-export) + Adapter ([`RowCard`]: the row's two words as `CardEvents`).

mod row_card;

pub use fs_components_core::row_commands::{
    ACTIVATE, FireRow, MENU, NoRowEvents, OpenMenu, Outcome, RowCommands, RowEvents, SaidTo, below,
};
pub use row_card::{RowCard, Rows};
