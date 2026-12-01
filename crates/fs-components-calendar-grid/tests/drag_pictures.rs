//! The preview of a create-drag, laid out and drawn offscreen: week (time slots), month (day cells over two rows), and none after a refusal.
//!
//! Pattern: none (tests). The layout checks need no graphics adapter; the pictures do (software Vulkan on the runner). The pictures go to
//! `FS_COMP_SHOTS` (local only). The mouse in a real window is not tried here: the state and the drawn preview are.
#![allow(clippy::pedantic)]

#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod ui;

mod support;

use std::sync::Arc;

use fs_components_calendar_grid::{
    CalendarGrid, GridEvents, GridItem, GridState, Mode, Slot, VecSource,
};
use fs_components_core::answer::Reason;
use fs_components_fields::{KeysAsText, Look};
use fs_components_styles::StyleId;
use support::{at, d};
use ui::{draw_tree, frame, layout, serial};

const W: f32 = 1100.0;
const H: f32 = 700.0;

struct Yes;
impl GridEvents for Yes {
    fn may_drag(&self, _: fs_components_calendar_grid::DragKind) -> Result<(), Reason> {
        Ok(())
    }
}

struct No;
impl GridEvents for No {
    fn may_drag(&self, _: fs_components_calendar_grid::DragKind) -> Result<(), Reason> {
        Err(Reason::new("no-right", "no"))
    }
}

fn grid(mode: Mode, events: Arc<dyn GridEvents>) -> CalendarGrid {
    let mut st = GridState::new(mode, d(2026, 12, 1));
    st.day_start = 8 * 60;
    let items = vec![GridItem::timed(
        "sync",
        "Sync",
        at(d(2026, 12, 2), 10 * 60),
        at(d(2026, 12, 2), 11 * 60),
    )];
    CalendarGrid::new(
        st,
        Arc::new(VecSource(items)),
        Arc::new(KeysAsText),
        Look::new(StyleId::Admin, false),
    )
    .events(events)
}

fn slot(day: u8, minute: Option<u16>) -> Slot {
    Slot {
        day: d(2026, 12, day),
        minute,
    }
}

fn lay(g: &CalendarGrid) -> blinc_layout::prelude::RenderTree {
    let mut tree = layout(g.build(W, H), W, H);
    tree.process_pending_scroll_refs();
    frame(&mut tree, W, H);
    tree
}

#[test]
fn the_week_preview_lies_over_the_dragged_slots_and_follows_the_pointer() {
    let _g = serial();
    let g = grid(Mode::Week, Arc::new(Yes));
    let tree = lay(&g);
    assert!(
        tree.query_by_id("cal-drag-0").is_none(),
        "no drag, no preview"
    );
    g.drag_begin(slot(1, Some(9 * 60)));
    g.drag_point(slot(1, Some(11 * 60)));
    let tree = lay(&g);
    let col = tree
        .query_by_id("cal-col-1")
        .expect("the column of Tuesday");
    let col = tree.get_absolute_bounds(col).unwrap();
    let block = tree.query_by_id("cal-drag-0").expect("the preview");
    let b = tree.get_absolute_bounds(block).unwrap();
    // 9:00 to 11:30 = 2.5 hours; the preview is as wide as the column and as high as 2.5 hours
    let hour = (col.height / 24.0).round();
    assert!(
        (b.x - col.x).abs() < 1.5 && (b.width - col.width).abs() < 1.5,
        "{b:?} vs {col:?}"
    );
    assert!((b.height - 2.5 * hour).abs() < 1.5, "{b:?} hour {hour}");
    assert!((b.y - (col.y + 9.0 * hour)).abs() < 1.5, "{b:?}");
}

#[test]
fn the_month_preview_is_one_block_per_week_row() {
    let _g = serial();
    let g = grid(Mode::Month, Arc::new(Yes));
    // Thursday 3 Dec .. Tuesday 8 Dec: two week rows
    g.drag_begin(slot(3, None));
    g.drag_point(slot(8, None));
    let tree = lay(&g);
    assert!(tree.query_by_id("cal-drag-0").is_some());
    assert!(
        tree.query_by_id("cal-drag-1").is_some(),
        "the second week row"
    );
    assert!(tree.query_by_id("cal-drag-2").is_none());
}

#[test]
fn a_refusal_or_escape_takes_the_preview_away() {
    let _g = serial();
    let g = grid(Mode::Week, Arc::new(No));
    g.drag_begin(slot(1, Some(9 * 60)));
    g.drag_point(slot(1, Some(11 * 60)));
    assert!(
        lay(&g).query_by_id("cal-drag-0").is_none(),
        "the host refused: nothing is drawn"
    );
    let g = grid(Mode::Week, Arc::new(Yes));
    g.drag_begin(slot(1, Some(9 * 60)));
    g.drag_point(slot(1, Some(11 * 60)));
    assert!(lay(&g).query_by_id("cal-drag-0").is_some());
    assert!(g.key(fs_components_widgets::Key::Escape));
    assert!(lay(&g).query_by_id("cal-drag-0").is_none(), "Escape: gone");
}

#[test]
fn the_previews_are_drawn_light_and_dark() {
    let _g = serial();
    for dark in [false, true] {
        ui::set_dark(dark);
        let tone = if dark { "dark" } else { "light" };
        for (mode, name, from, to) in [
            (
                Mode::Week,
                "week",
                slot(2, Some(13 * 60)),
                slot(3, Some(15 * 60 + 30)),
            ),
            (Mode::Month, "month", slot(3, None), slot(8, None)),
        ] {
            let g = dragged(mode, from, to);
            let tree = lay(&g);
            let block = tree.query_by_id("cal-drag-0").expect("the preview");
            let b = tree.get_absolute_bounds(block).unwrap();
            let img = draw_tree(
                &tree,
                W as u32,
                H as u32,
                &format!("grid_drag_create_{name}_{tone}.png"),
            );
            let rect = (b.x as u32, b.y as u32, b.width as u32, b.height as u32);
            assert!(
                ui::ink(&img, rect, ui::background(&img)) > 200,
                "{name} {tone}: the preview is drawn where the layout says"
            );
        }
    }
    ui::set_dark(false);
}

fn dragged(mode: Mode, from: Slot, to: Slot) -> CalendarGrid {
    let g = grid(mode, Arc::new(Yes));
    g.drag_begin(from);
    g.drag_point(to);
    g
}
