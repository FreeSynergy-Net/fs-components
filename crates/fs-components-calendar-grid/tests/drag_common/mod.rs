//! Shared by the picture tests of the drag: a week or a month over three items and a host that takes every gesture (or none).
//!
//! Pattern: Fake (`Yes`, `No`). Needs the `ui` module of the including test (`#[path = ".../common/mod.rs"] mod ui;`).
#![allow(clippy::pedantic, dead_code, unused_imports)]

use std::sync::Arc;

use fs_components_calendar_grid::{
    CalendarGrid, GridEvents, GridItem, GridState, Mode, Slot, VecSource,
};
use fs_components_core::answer::Reason;
use fs_components_fields::{KeysAsText, Look};
use fs_components_styles::StyleId;

use crate::support::{at, d};
use crate::ui::{frame, layout};

pub const W: f32 = 1100.0;
pub const H: f32 = 700.0;

pub struct Yes;
impl GridEvents for Yes {
    fn may_drag(
        &self,
        _: fs_components_calendar_grid::DragKind,
        _: Option<&str>,
    ) -> Result<(), Reason> {
        Ok(())
    }
}

pub struct No;
impl GridEvents for No {
    fn may_drag(
        &self,
        _: fs_components_calendar_grid::DragKind,
        _: Option<&str>,
    ) -> Result<(), Reason> {
        Err(Reason::new("no-right", "no"))
    }
}

pub fn grid(mode: Mode, events: Arc<dyn GridEvents>) -> CalendarGrid {
    let mut st = GridState::new(mode, d(2026, 12, 1));
    st.day_start = 8 * 60;
    let items = vec![
        GridItem::timed(
            "sync",
            "Sync",
            at(d(2026, 12, 2), 10 * 60),
            at(d(2026, 12, 2), 11 * 60),
        ),
        // too short to leave room for a grip
        GridItem::timed(
            "blip",
            "Blip",
            at(d(2026, 12, 3), 9 * 60),
            at(d(2026, 12, 3), 9 * 60 + 10),
        ),
        GridItem::all_day("trip", "Trip", d(2026, 12, 3), d(2026, 12, 5)),
    ];
    CalendarGrid::new(
        st,
        Arc::new(VecSource(items)),
        Arc::new(KeysAsText),
        Look::new(StyleId::Admin, false),
    )
    .events(events)
}

pub fn slot(day: u8, minute: Option<u16>) -> Slot {
    Slot {
        day: d(2026, 12, day),
        minute,
    }
}

pub fn lay(g: &CalendarGrid) -> blinc_layout::prelude::RenderTree {
    let mut tree = layout(g.build(W, H), W, H);
    tree.process_pending_scroll_refs();
    frame(&mut tree, W, H);
    tree
}

pub fn dragged(mode: Mode, from: Slot, to: Slot) -> CalendarGrid {
    let g = grid(mode, Arc::new(Yes));
    g.drag_begin(from);
    g.drag_point(to);
    g
}

pub fn carried(mode: Mode, key: &str, from: Slot, to: Slot) -> CalendarGrid {
    let g = grid(mode, Arc::new(Yes));
    g.drag_begin_item(key, from);
    g.drag_point(to);
    g
}

pub fn gripped(mode: Mode, key: &str, from: Slot, to: Slot) -> CalendarGrid {
    let g = grid(mode, Arc::new(Yes));
    g.drag_begin_grip(key, from);
    g.drag_point(to);
    g
}
