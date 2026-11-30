//! The wheel over a board wider than its window scrolls it along x (the board is one scroll area in both directions; its content is as
//! wide as the columns, the columns keep their width and the board scrolls, it does not squeeze them).
//!
//! Tests: input tests over the real layout; the wheel is Blinc's own chain (`on_scroll_nested`, `dispatch_scroll_chain`), deltas are
//! Blinc's (negative = towards the end). The W3C sign of the replay is tested in `fs-components-replay`. Pattern: none; tests of one element.
#![allow(clippy::pedantic)]

mod board_common;

use std::sync::Arc;

use board_common::Rig;
use fs_components_kanban::{BoardBench, Card, Column, Labels, MemoryBoard};

fn rig(window: f32) -> Rig {
    let col = |k: &str| {
        let mut c = Column::new(k, k);
        c.cards = vec![Card::new(&format!("{k}1"), "A card")];
        c
    };
    let board = MemoryBoard::new(["a", "b", "c", "d", "e"].map(col).to_vec());
    let bench = BoardBench::new(Arc::new(board), Labels::default()).id("B");
    Rig::new(bench, window, 500.0)
}

#[test]
fn the_wheel_scrolls_a_board_wider_than_the_window_along_x() {
    let mut rig = rig(1000.0);
    assert_eq!(rig.bench.scroll_offset(), (0.0, 0.0));
    let (_, _, content_w, _) = rig.bounds("B-content");
    assert!(
        content_w > 1000.0,
        "five columns are wider than the window: {content_w}"
    );
    rig.wheel(500.0, 250.0, -300.0, 0.0);
    assert_eq!(rig.bench.scroll_offset(), (300.0, 0.0), "towards the end");
    rig.wheel(500.0, 250.0, 100.0, 0.0);
    assert_eq!(rig.bench.scroll_offset(), (200.0, 0.0), "and back");
}

#[test]
fn a_board_that_fits_does_not_scroll() {
    let mut rig = rig(2000.0);
    rig.wheel(500.0, 250.0, -300.0, 0.0);
    assert_eq!(rig.bench.scroll_offset(), (0.0, 0.0));
}
