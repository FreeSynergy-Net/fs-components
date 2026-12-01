//! The three pointer events that carry an item (a bar or block) to another place.
//!
//! Pattern: Adapter - Blinc pointer events in, slots out. A bar lies above the columns or cells as their sibling (a click on it must not
//! also select the slot below), so its press is measured from the bar's own corner: `base` is where the corner lies in the coordinates
//! the slot maths takes (the axis, the all-day row, the month body). The slot maths is the one of the create drag (`drag.rs`).

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::Div;

use super::painter::day_of;
use crate::Day;
use crate::drag::{day_slot, timed_slot};
use crate::handle::CalendarGrid;
use crate::model::Slot;

/// Where the pointer went down, in the coordinates of the slot maths, kept until the drag ends.
type Origin = Arc<Mutex<(f32, f32)>>;

fn keep(origin: &Origin, at: (f32, f32)) {
    *origin.lock().unwrap_or_else(PoisonError::into_inner) = at;
}

fn kept(origin: &Origin) -> (f32, f32) {
    *origin.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The three events with a function `slot(local, delta)` that says which slot the pointer is over.
fn events(
    bar: Div,
    grid: &CalendarGrid,
    key: &str,
    base: (f32, f32),
    slot: impl Fn((f32, f32), (f32, f32)) -> Slot + Clone + Send + Sync + 'static,
) -> Div {
    let (down, moved, end) = (grid.clone(), grid.clone(), grid.clone());
    let (key, origin) = (key.to_owned(), Origin::default());
    let (origin_down, slot_down, slot_move) = (Arc::clone(&origin), slot.clone(), slot);
    bar.on_mouse_down(move |ctx| {
        if ctx.mouse_button == 0 {
            let local = (base.0 + ctx.local_x, base.1 + ctx.local_y);
            keep(&origin_down, local);
            down.drag_begin_item(&key, slot_down(local, (0.0, 0.0)));
        }
    })
    .on_drag(move |ctx| {
        moved.drag_point(slot_move(
            kept(&origin),
            (ctx.drag_delta_x, ctx.drag_delta_y),
        ));
    })
    .on_drag_end(move |_| end.drag_end())
}

/// A block on the time axis: `base` is its corner counted from the left edge of the first day column and the top of the axis.
pub fn timed(
    bar: Div,
    grid: &CalendarGrid,
    key: &str,
    days: &[Day],
    base: (f32, f32),
    (col_w, hour, snap): (f32, f32, u16),
) -> Div {
    let days = days.to_vec();
    events(bar, grid, key, base, move |local, delta| {
        timed_slot(&days, 0, local, delta, col_w, hour, snap)
    })
}

/// A bar in the all-day row: `base_x` is its left edge counted from the left edge of the first day column.
pub fn all_day(
    bar: Div,
    grid: &CalendarGrid,
    key: &str,
    days: &[Day],
    base_x: f32,
    col_w: f32,
) -> Div {
    let days = days.to_vec();
    events(bar, grid, key, (base_x, 0.0), move |local, delta| {
        day_slot(&days, 0, local.0, delta.0, col_w)
    })
}

/// A bar in the month: `base` is its corner counted from the top left of the first cell.
pub fn month(
    bar: Div,
    grid: &CalendarGrid,
    key: &str,
    days: &[Day],
    base: (f32, f32),
    cell: (f32, f32),
) -> Div {
    let days = days.to_vec();
    events(bar, grid, key, base, move |local, delta| {
        day_of(&days, 0, local, delta, cell)
    })
}
