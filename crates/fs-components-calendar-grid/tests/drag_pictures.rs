//! The preview of a create-drag, laid out and drawn offscreen: week (time slots), month (day cells over two rows), and none after a refusal.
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
