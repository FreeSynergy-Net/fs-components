//! Whether the grid has the keyboard: only then the cursor cell is marked (a grid nobody uses draws no frame on its first cell).
//!
//! Pattern: Observer (the focus and blur of the grid's own element tell the state, the rows are drawn again when it changed).

use blinc_layout::div::Div;

use super::view::Grid;

impl Grid {
    /// The element tells the grid when it gets and loses the keyboard.
    pub(super) fn track_focus(&self, root: Div) -> Div {
        let (on, off) = (self.clone(), self.clone());
        root.on_focus(move |_| on.set_focused(true))
            .on_blur(move |_| off.set_focused(false))
    }

    /// The grid has the keyboard (or was clicked) or lost it; drawn again when that changes the mark.
    pub(super) fn set_focused(&self, focused: bool) {
        let changed = std::mem::replace(&mut self.slot().focused, focused) != focused;
        if changed {
            self.live.refresh_now();
        }
    }
}
