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
    fn may_drag(
        &self,
        _: fs_components_calendar_grid::DragKind,
        _: Option<&str>,
    ) -> Result<(), Reason> {
        Ok(())
    }
}

struct No;
impl GridEvents for No {
    fn may_drag(
        &self,
        _: fs_components_calendar_grid::DragKind,
        _: Option<&str>,
    ) -> Result<(), Reason> {
        Err(Reason::new("no-right", "no"))
    }
}

fn grid(mode: Mode, events: Arc<dyn GridEvents>) -> CalendarGrid {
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
                "week_same_day",
                slot(2, Some(13 * 60)),
                slot(2, Some(14 * 60 + 30)),
            ),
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

#[test]
fn the_label_of_a_preview_reads_the_start_and_the_end_of_the_whole_range() {
    let _g = serial();
    let g = dragged(
        Mode::Week,
        slot(2, Some(13 * 60)),
        slot(2, Some(14 * 60 + 30)),
    );
    let tree = lay(&g);
    assert_eq!(
        support::texts_under(&tree, "cal-drag-0"),
        vec!["13:00 - 15:00".to_owned()]
    );
    // over midnight both pieces say the same, not "13:00 - 00:00"
    let g = dragged(Mode::Week, slot(2, Some(22 * 60)), slot(3, Some(60)));
    let tree = lay(&g);
    assert_eq!(
        support::texts_under(&tree, "cal-drag-0"),
        vec!["22:00 - 01:30".to_owned()]
    );
    assert_eq!(
        support::texts_under(&tree, "cal-drag-1"),
        vec!["22:00 - 01:30".to_owned()]
    );
}

fn carried(mode: Mode, key: &str, from: Slot, to: Slot) -> CalendarGrid {
    let g = grid(mode, Arc::new(Yes));
    g.drag_begin_item(key, from);
    g.drag_point(to);
    g
}

#[test]
fn a_carried_item_shows_where_it_would_lie() {
    let _g = serial();
    // "sync" is Wed 10:00-11:00; carried to Thu 14:00 (pressed at 10:30, let go at 14:30)
    let g = carried(
        Mode::Week,
        "sync",
        slot(2, Some(10 * 60 + 30)),
        slot(3, Some(14 * 60 + 30)),
    );
    let tree = lay(&g);
    let col = tree
        .get_absolute_bounds(tree.query_by_id("cal-col-3").unwrap())
        .unwrap();
    let b = tree
        .get_absolute_bounds(tree.query_by_id("cal-drag-0").expect("the preview"))
        .unwrap();
    let hour = (col.height / 24.0).round();
    assert!((b.x - col.x).abs() < 1.5);
    assert!((b.y - (col.y + 14.0 * hour)).abs() < 1.5, "{b:?}");
    assert!(
        (b.height - hour).abs() < 1.5,
        "the length stays one hour: {b:?}"
    );
    assert_eq!(
        support::texts_under(&tree, "cal-drag-0"),
        vec!["14:00 - 15:00".to_owned()]
    );
    for dark in [false, true] {
        ui::set_dark(dark);
        let tone = if dark { "dark" } else { "light" };
        let tree = lay(&g);
        let b = tree
            .get_absolute_bounds(tree.query_by_id("cal-drag-0").unwrap())
            .unwrap();
        let img = draw_tree(
            &tree,
            W as u32,
            H as u32,
            &format!("grid_drag_move_week_{tone}.png"),
        );
        let rect = (b.x as u32, b.y as u32, b.width as u32, b.height as u32);
        assert!(ui::ink(&img, rect, ui::background(&img)) > 200);
    }
    ui::set_dark(false);
}

#[test]
fn a_carried_item_in_the_month_and_the_all_day_row_moves_by_days() {
    let _g = serial();
    // the month: a timed item shown on its day moves to another day cell; whole-day preview
    let g = carried(Mode::Month, "sync", slot(2, None), slot(9, None));
    let tree = lay(&g);
    assert!(
        tree.query_by_id("cal-drag-0").is_some(),
        "one block on the day it would lie"
    );
    assert!(tree.query_by_id("cal-drag-1").is_none());
    let img = {
        ui::set_dark(false);
        draw_tree(&tree, W as u32, H as u32, "grid_drag_move_month_light.png")
    };
    let b = tree
        .get_absolute_bounds(tree.query_by_id("cal-drag-0").unwrap())
        .unwrap();
    assert!(
        ui::ink(
            &img,
            (b.x as u32, b.y as u32, b.width as u32, b.height as u32),
            ui::background(&img)
        ) > 200
    );
}

fn gripped(mode: Mode, key: &str, from: Slot, to: Slot) -> CalendarGrid {
    let g = grid(mode, Arc::new(Yes));
    g.drag_begin_grip(key, from);
    g.drag_point(to);
    g
}

#[test]
fn a_grip_lies_on_the_lower_edge_of_a_block_that_is_high_enough_and_on_the_end_of_a_bar() {
    let _g = serial();
    let tree = lay(&grid(Mode::Week, Arc::new(Yes)));
    let block = tree
        .get_absolute_bounds(tree.query_by_id("cal-item-sync").unwrap())
        .unwrap();
    let grip = tree
        .get_absolute_bounds(tree.query_by_id("cal-item-sync-grip").expect("a grip"))
        .unwrap();
    assert!((grip.height - 6.0).abs() < 0.5 && (grip.width - block.width).abs() < 0.5);
    assert!(
        (grip.y + grip.height - (block.y + block.height)).abs() < 0.5,
        "{grip:?} {block:?}"
    );
    assert!(tree.query_by_id("cal-item-blip").is_some());
    assert!(
        tree.query_by_id("cal-item-blip-grip").is_none(),
        "too short: no grip"
    );
    let bar = tree
        .get_absolute_bounds(tree.query_by_id("cal-item-trip").unwrap())
        .unwrap();
    let grip = tree
        .get_absolute_bounds(
            tree.query_by_id("cal-item-trip-grip")
                .expect("a grip on the bar"),
        )
        .unwrap();
    assert!(
        (grip.x + grip.width - (bar.x + bar.width)).abs() < 0.5 && (grip.width - 6.0).abs() < 0.5
    );
    let tree = lay(&grid(Mode::Month, Arc::new(Yes)));
    assert!(
        tree.query_by_id("cal-item-trip-grip").is_some(),
        "the month bar too"
    );
}

#[test]
fn the_resize_preview_ends_where_the_pointer_is_and_the_start_stays() {
    let _g = serial();
    // "sync" is Wed 10:00-11:00; the grip is pulled down to the 12:00 slot: it ends at 12:30
    let g = gripped(
        Mode::Week,
        "sync",
        slot(2, Some(10 * 60 + 30)),
        slot(2, Some(12 * 60)),
    );
    let tree = lay(&g);
    let col = tree
        .get_absolute_bounds(tree.query_by_id("cal-col-2").unwrap())
        .unwrap();
    let b = tree
        .get_absolute_bounds(tree.query_by_id("cal-drag-0").expect("the preview"))
        .unwrap();
    let hour = (col.height / 24.0).round();
    assert!(
        (b.y - (col.y + 10.0 * hour)).abs() < 1.5,
        "the start stays: {b:?}"
    );
    assert!((b.height - 2.5 * hour).abs() < 1.5, "{b:?}");
    assert_eq!(
        support::texts_under(&tree, "cal-drag-0"),
        vec!["10:00 - 12:30".to_owned()]
    );
    for dark in [false, true] {
        ui::set_dark(dark);
        let tone = if dark { "dark" } else { "light" };
        let tree = lay(&g);
        let b = tree
            .get_absolute_bounds(tree.query_by_id("cal-drag-0").unwrap())
            .unwrap();
        let img = draw_tree(
            &tree,
            W as u32,
            H as u32,
            &format!("grid_drag_resize_week_{tone}.png"),
        );
        let rect = (b.x as u32, b.y as u32, b.width as u32, b.height as u32);
        assert!(ui::ink(&img, rect, ui::background(&img)) > 200);
    }
    ui::set_dark(false);
    // the month: the bar of "trip" (Thu 3 .. Sat 5) pulled to Tue 8 Dec: two week rows
    let g = gripped(Mode::Month, "trip", slot(5, None), slot(8, None));
    let tree = lay(&g);
    assert!(tree.query_by_id("cal-drag-0").is_some() && tree.query_by_id("cal-drag-1").is_some());
    assert!(tree.query_by_id("cal-drag-2").is_none());
    let b = tree
        .get_absolute_bounds(tree.query_by_id("cal-drag-1").unwrap())
        .unwrap();
    let img = draw_tree(
        &tree,
        W as u32,
        H as u32,
        "grid_drag_resize_month_light.png",
    );
    assert!(
        ui::ink(
            &img,
            (b.x as u32, b.y as u32, b.width as u32, b.height as u32),
            ui::background(&img)
        ) > 200
    );
}
