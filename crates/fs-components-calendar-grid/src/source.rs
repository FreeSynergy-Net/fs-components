//! The two boundaries to the host: where items come from and who hears of choices.
//!
//! Pattern: Strategy (`GridSource`, `GridEvents`) with a Null object (`NoEvents`). The grid asks
//! the source for the shown range on every build, so the host stays the one owner of its data; the
//! events are plain callbacks, the host decides what a choice means.

use crate::Day;
use crate::drag::{self, DragIntent, DragKind};
use crate::model::{GridItem, Nav, Slot};
use fs_components_core::answer::{Answer, Reason};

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
    /// The reader asked for the menu of the chosen item with the keyboard (the Menu key, Shift+F10): it hangs under the item.
    fn item_menu_key(&self, _key: &str) {}
    /// The reader clicked a free day or time (the trigger `quick-add`: start a new item there). Comes after `select_slot`; a key that
    /// walks the cursor does not tell it.
    fn quick_add(&self, _slot: Slot) {}
    /// The shown range changed through a navigation message; `anchor` is the new day.
    fn navigated(&self, _nav: Nav, _anchor: Day) {}
    /// May the gesture `kind` be started now (for `Move` on the item `key`)? Asked once, when the pointer first leaves the slot it went down on; `Err` = the drag
    /// does not start, the reason is said ([`GridEvents::drag_refused`]). The default is `unsupported`: a host that has not built the
    /// gesture breaks nothing, and the reader hears why nothing happened.
    ///
    /// # Errors
    /// The reason, in the reader's words (an empty sentence is worded from the catalog by its code).
    fn may_drag(&self, _kind: DragKind, _key: Option<&str>) -> Result<(), Reason> {
        Err(drag::unsupported())
    }
    /// The reader let go: this is what the drag meant. The host decides (and may ask the reader first); the grid only reports
    /// (Command, like the board's `MoveRequest`). `Accepted` = the host took it over, the next read shows the result; `Refused` = the
    /// preview goes and the reason is said. The default is `unsupported`.
    fn drag(&self, _intent: &DragIntent) -> Answer {
        Answer::Refused(drag::unsupported())
    }
    /// Say why a drag did nothing (a toast, a line). The reason always has a sentence here. The default says nothing.
    fn drag_refused(&self, _reason: &Reason) {}
}

/// Hears nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoEvents;

impl GridEvents for NoEvents {}
