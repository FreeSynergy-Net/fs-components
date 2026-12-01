//! The preview of a move and of a resize, and the grips, laid out and drawn offscreen.
//!
//! Pattern: none (tests). Needs a graphics adapter for the pictures (software Vulkan on the runner); the layout checks do not. The pictures go to
//! `FS_COMP_SHOTS` (local only). The mouse in a real window is not tried here: the state and the drawn preview are.
#![allow(clippy::pedantic, unused_imports)]

#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod ui;

mod drag_common;
mod support;

use std::sync::Arc;

use drag_common::{H, No, W, Yes, carried, dragged, grid, gripped, lay, slot};
use fs_components_calendar_grid::Mode;
use ui::{draw_tree, serial};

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
