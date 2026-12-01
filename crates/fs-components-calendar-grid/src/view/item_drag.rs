//! The three pointer events that carry an item (a bar or block) to another place, and the grip that moves its end.
//!
//! Pattern: Adapter - Blinc pointer events in, slots out. A bar lies above the columns or cells as their sibling (a click on it must not
//! also select the slot below), so its press is measured from the bar's own corner: `base` is where the corner lies in the coordinates
//! the slot maths takes (the axis, the all-day row, the month body). The slot maths is the one of the create drag (`drag.rs`).

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::Div;
use blinc_layout::element::CursorStyle;

use super::painter::day_of;
use super::parts::at;
use crate::Day;
use crate::drag::{day_slot, timed_slot};
use crate::handle::CalendarGrid;
use crate::layout::Rect;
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
    slot: impl Fn((f32, f32), (f32, f32)) -> Option<Slot> + Clone + Send + Sync + 'static,
    begin: fn(&CalendarGrid, &str, Slot),
) -> Div {
    let (down, moved, end) = (grid.clone(), grid.clone(), grid.clone());
    let (key, origin) = (key.to_owned(), Origin::default());
    let (origin_down, slot_down, slot_move) = (Arc::clone(&origin), slot.clone(), slot);
    bar.on_mouse_down(move |ctx| {
        if ctx.mouse_button == 0 {
            let local = (base.0 + ctx.local_x, base.1 + ctx.local_y);
            keep(&origin_down, local);
            if let Some(at) = slot_down(local, (0.0, 0.0)) {
                begin(&down, &key, at);
            }
        }
    })
    .on_drag(move |ctx| {
        if let Some(at) = slot_move(kept(&origin), (ctx.drag_delta_x, ctx.drag_delta_y)) {
            moved.drag_point(at);
        }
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
    events(
        bar,
        grid,
        key,
        base,
        move |local, delta| timed_slot(&days, 0, local, delta, col_w, hour, snap),
        CalendarGrid::drag_begin_item,
    )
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
    events(
        bar,
        grid,
        key,
        (base_x, 0.0),
        move |local, delta| day_slot(&days, 0, local.0, delta.0, col_w),
        CalendarGrid::drag_begin_item,
    )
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
    events(
        bar,
        grid,
        key,
        base,
        move |local, delta| day_of(&days, 0, local, delta, cell),
        CalendarGrid::drag_begin_item,
    )
}

/// The thickness of a grip, in pixels.
pub const GRIP: f32 = 6.0;
/// A block on the time axis gets a grip at its lower edge only when it is at least this high (a shorter one is all grip).
pub const MIN_GRIP_HEIGHT: f32 = 24.0;
/// A bar gets a grip at its right end only when it is at least this wide.
pub const MIN_GRIP_WIDTH: f32 = 36.0;

/// The strip that moves the end of an item, laid over `r` as the bar's sibling (so it never takes the bar's own press): `Some` only when
/// the item is big enough to leave room for it (`MIN_GRIP_*`). `vertical`: the lower edge of a block on the axis, else the right end of
/// a bar. A click on it still chooses the item.
pub fn grip(vertical: bool, r: Rect, id: String, grid: &CalendarGrid, key: &str) -> Option<Div> {
    let (strip, cursor) = if vertical {
        (
            (r.h >= MIN_GRIP_HEIGHT).then_some(Rect {
                x: r.x,
                y: r.y + r.h - GRIP,
                w: r.w,
                h: GRIP,
            }),
            CursorStyle::ResizeNS,
        )
    } else {
        (
            (r.w >= MIN_GRIP_WIDTH).then_some(Rect {
                x: r.x + r.w - GRIP,
                y: r.y,
                w: GRIP,
                h: r.h,
            }),
            CursorStyle::ResizeEW,
        )
    };
    let g = grid.clone();
    let k = key.to_owned();
    strip.map(|s| {
        at(s).id(id).cursor(cursor).on_click(move |ctx| {
            if ctx.mouse_button == 0 {
                g.select_item(&k);
            }
        })
    })
}

/// The grip on a block on the time axis (see [`grip`]); `base` is the corner of the BLOCK as for [`timed`].
pub fn timed_grip(
    strip: Div,
    grid: &CalendarGrid,
    key: &str,
    days: &[Day],
    base: (f32, f32),
    block_h: f32,
    (col_w, hour, snap): (f32, f32, u16),
) -> Div {
    let days = days.to_vec();
    events(
        strip,
        grid,
        key,
        (base.0, base.1 + block_h - GRIP),
        move |local, delta| timed_slot(&days, 0, local, delta, col_w, hour, snap),
        CalendarGrid::drag_begin_grip,
    )
}

/// The grip at the right end of a bar in the all-day row; `base_x` is the left edge of the GRIP counted from the first day column.
pub fn all_day_grip(
    strip: Div,
    grid: &CalendarGrid,
    key: &str,
    days: &[Day],
    base_x: f32,
    col_w: f32,
) -> Div {
    let days = days.to_vec();
    events(
        strip,
        grid,
        key,
        (base_x, 0.0),
        move |local, delta| day_slot(&days, 0, local.0, delta.0, col_w),
        CalendarGrid::drag_begin_grip,
    )
}

/// The grip at the right end of a bar in the month; `base` is the corner of the GRIP counted from the first cell.
pub fn month_grip(
    strip: Div,
    grid: &CalendarGrid,
    key: &str,
    days: &[Day],
    base: (f32, f32),
    cell: (f32, f32),
) -> Div {
    let days = days.to_vec();
    events(
        strip,
        grid,
        key,
        base,
        move |local, delta| day_of(&days, 0, local, delta, cell),
        CalendarGrid::drag_begin_grip,
    )
}
