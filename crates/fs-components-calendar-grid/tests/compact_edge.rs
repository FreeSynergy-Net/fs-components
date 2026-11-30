//! The small month in 200 x 220 px and the full grid in 320 px: nothing reaches over the edge of the window, the circle of today
//! stays round, the head pages the month.
//!
//! Pattern: Table test (laid-out tree). Needs a graphics adapter like the other layout tests of this crate.
#![allow(clippy::pedantic)]

#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod ui;

#[path = "support/mini.rs"]
mod mini;
mod support;

use fs_components_calendar_grid::form_view::View;
use fs_components_core::form_read::FormRow;
use fs_components_core::form_view::PlaceInfo;
use mini::{ctx, day, indexes, input, mini, tree_of};
use support::texts_under;
use ui::{layout, serial};

/// Every element of the laid-out tree under `id` that reaches over an edge of the window `w` x `h`.
fn outside(tree: &blinc_layout::prelude::RenderTree, id: &str, w: f32, h: f32) -> Vec<String> {
    fn walk(
        tree: &blinc_layout::prelude::RenderTree,
        node: blinc_layout::tree::LayoutNodeId,
        (w, h): (f32, f32),
        out: &mut Vec<String>,
    ) {
        if let Some(b) = tree.get_absolute_bounds(node)
            && (b.x < -0.5 || b.x + b.width > w + 0.5 || b.y < -0.5 || b.y + b.height > h + 0.5)
        {
            out.push(format!("{b:?}"));
        }
        for child in tree.layout().children(node) {
            walk(tree, child, (w, h), out);
        }
    }
    let mut out = Vec::new();
    if let Some(node) = tree.query_by_id(id) {
        walk(tree, node, (w, h), &mut out);
    }
    out
}

#[test]
fn the_small_month_in_200_by_220_has_its_head_marks_and_nothing_over_the_edge() {
    let _g = serial();
    let tree = tree_of(mini(false), 200.0, 220.0);
    assert_eq!(indexes(&tree, "cal-mark"), vec![14, 15, 16, 25]);
    assert!(
        (0..42).all(|i| tree.query_by_id(&format!("cal-bar-{i}")).is_none()),
        "no bars"
    );
    let titles: Vec<String> = texts_under(&tree, "cal-month");
    assert!(
        !titles.iter().any(|t| t == "Offsite" || t == "Call"),
        "no item texts: {titles:?}"
    );
    for id in ["cal-mini-title", "cal-month"] {
        assert!(
            outside(&tree, id, 200.0, 220.0).is_empty(),
            "{id}: {:?}",
            outside(&tree, id, 200.0, 220.0)
        );
    }
    let heads = texts_under(&tree, "cal-month");
    assert!(
        heads.iter().take(7).all(|h| h.chars().count() <= 2),
        "weekday heads short: {heads:?}"
    );
    let name = texts_under(&tree, "cal-mini-title");
    assert!(
        name.iter().any(|t| t.contains("2026")),
        "the month name: {name:?}"
    );
}

#[test]
fn the_buttons_of_the_small_head_page_the_month() {
    let _g = serial();
    let mounted = View.mount_on(&input(), ctx(mini(false), false), day(2026, 11, 10));
    let mut tree = layout(mounted.build(200.0, 220.0), 200.0, 220.0);
    let before = texts_under(&tree, "cal-mini-title");
    let mut pointer = ui::Input::new();
    pointer.click(&mut tree, "cal-next");
    ui::frame(&mut tree, 200.0, 220.0);
    let after = texts_under(&tree, "cal-mini-title");
    assert_ne!(before, after, "the title moved on: {before:?} -> {after:?}");
}

#[test]
fn the_full_grid_in_320_px_wraps_its_bar_and_nothing_reaches_over_the_edge() {
    let _g = serial();
    let (w, h) = (320.0, 520.0);
    let tree = tree_of(PlaceInfo::default(), w, h);
    assert!(
        outside(&tree, "cal-toolbar", w, h).is_empty(),
        "{:?}",
        outside(&tree, "cal-toolbar", w, h)
    );
    let bar = tree
        .get_absolute_bounds(tree.query_by_id("cal-toolbar").unwrap())
        .unwrap();
    let month = tree
        .get_absolute_bounds(tree.query_by_id("cal-month").unwrap())
        .unwrap();
    assert!(
        bar.height > 60.0,
        "the bar has more than one line at 320 px: {bar:?}"
    );
    assert!(
        month.y >= bar.y + bar.height - 0.5,
        "the month starts below the bar: {month:?} / {bar:?}"
    );
    assert!(
        month.y + month.height <= h + 0.5,
        "and ends inside the window"
    );
    // in 900 px it stays one line, as before
    let wide = tree_of(PlaceInfo::default(), 900.0, 640.0);
    let b = wide
        .get_absolute_bounds(wide.query_by_id("cal-toolbar").unwrap())
        .unwrap();
    assert!(b.height < 60.0, "one line: {b:?}");
}

#[test]
fn today_in_the_last_row_keeps_its_circle_and_its_mark_inside_the_window() {
    let _g = serial();
    let mut with_today = input();
    with_today.rows.push(FormRow::of(
        "plan",
        &[
            ("label", "Planning"),
            ("start", "2026-11-30T14:00:00+00:00"),
            ("end", "2026-11-30T15:00:00+00:00"),
        ],
    ));
    for numbers in [false, true] {
        let mounted = View.mount_on(&with_today, ctx(mini(numbers), false), day(2026, 11, 30));
        let tree = layout(mounted.build(200.0, 220.0), 200.0, 220.0);
        for id in ["cal-mini-title", "cal-month"] {
            assert!(
                outside(&tree, id, 200.0, 220.0).is_empty(),
                "{id}: {:?}",
                outside(&tree, id, 200.0, 220.0)
            );
        }
        // Monday 2026-10-26 is cell 0: the 30th of November is cell 35, in the sixth row.
        let cell = tree
            .get_absolute_bounds(tree.query_by_id("cal-cell-35").unwrap())
            .unwrap();
        let mark = tree
            .get_absolute_bounds(tree.query_by_id("cal-mark-35").expect("a mark under today"))
            .unwrap();
        assert!(
            mark.y + mark.height <= cell.y + cell.height + 0.5,
            "the mark lies in its cell: {mark:?} / {cell:?}"
        );
        // The circle of today stays a circle: a row too low squeezes it (flex shrink) and the mark under it crowds it.
        let cell_node = tree.query_by_id("cal-cell-35").unwrap();
        let first = tree.layout().children(cell_node)[0];
        let circle = tree.get_absolute_bounds(first).unwrap();
        assert!(
            (circle.height - circle.width).abs() < 1.5,
            "the circle of today is round: {circle:?}"
        );
        assert!(
            circle.y + circle.height <= mark.y + 0.5,
            "the mark lies under the circle: {circle:?} / {mark:?}"
        );
        assert!(
            cell.y + cell.height <= 220.5,
            "the last row ends inside the window: {cell:?}"
        );
    }
}
