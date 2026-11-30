//! The two boundaries to the host: where items come from and who hears of choices.
//!
//! Pattern: Strategy (`GridSource`, `GridEvents`) with a Null object (`NoEvents`). The grid asks
//! the source for the shown range on every build, so the host stays the one owner of its data; the
//! events are plain callbacks, the host decides what a choice means.

use crate::Day;
use crate::model::{GridItem, Nav, Slot};

/// Where the items of a range come from.
pub trait GridSource: Send + Sync {
    /// Items touching `first..=last` (more are fine, the grid cuts).
    fn items(&self, first: Day, last: Day) -> Vec<GridItem>;
}

/// A fixed list.
#[derive(Clone, Debug, Default)]
pub struct VecSource(pub Vec<GridItem>);

impl GridSource for VecSource {
    fn items(&self, first: Day, last: Day) -> Vec<GridItem> {
        self.0
            .iter()
            .filter(|i| i.start.day <= last && i.last_day() >= first)
            .cloned()
            .collect()
    }
}

/// What the grid tells the host. Every method has an empty default.
pub trait GridEvents: Send + Sync {
    /// The reader chose a slot (day cell, all-day row or time slot).
    fn select_slot(&self, _slot: Slot) {}
    /// The reader chose an item.
    fn select_item(&self, _key: &str) {}
    /// The reader clicked an item (the trigger `activate`: open it for editing). Comes after `select_item`.
    fn activate_item(&self, _key: &str) {}
    /// The reader asked for the menu of an item (right click) at `at` (window coordinates).
    fn item_menu(&self, _key: &str, _at: (f32, f32)) {}
    /// The reader asked for the menu of the chosen item with the keyboard (the Menu key, F10, Shift+F10): it hangs under the item.
    fn item_menu_key(&self, _key: &str) {}
    /// The reader clicked a free day or time (the trigger `quick-add`: start a new item there). Comes after `select_slot`; a key that
    /// walks the cursor does not tell it.
    fn quick_add(&self, _slot: Slot) {}
    /// The shown range changed through a navigation message; `anchor` is the new day.
    fn navigated(&self, _nav: Nav, _anchor: Day) {}
}

/// Hears nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoEvents;

impl GridEvents for NoEvents {}
