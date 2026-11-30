//! Where the time axis of the week opens, and that the reader's own scrolling stays.
//!
//! Pattern: Table test — the pure choice of the first minute (`start::first_minute`, `place::day_start_of`), then the laid-out week:
//! the item at 14:00 lies inside the viewport at once, a click on a slot (the grid is built again) leaves the offset where it is,
//! and another range starts again at the first minute. Needs a graphics adapter like the other layout tests of this crate.
#![allow(clippy::pedantic)]

#[path = "support/mod.rs"]
mod host;
#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod ui;

use std::sync::Arc;

use fs_components_calendar_grid::axis::y_of;
use fs_components_calendar_grid::place::day_start_of;
use fs_components_calendar_grid::start::{first_minute, parse_minute};
use fs_components_calendar_grid::{CalendarGrid, GridItem, GridState, Mode, Nav, Slot, VecSource};
use fs_components_core::form_view::PlaceInfo;
use fs_components_fields::{KeysAsText, Look};
use fs_components_styles::StyleId;
use host::{at, d};
use ui::{frame, layout, serial};

const W: f32 = 1300.0;
const H: f32 = 760.0;

fn week_state() -> GridState {
    GridState::new(Mode::Week, d(2026, 11, 30))
}

fn at_14() -> Vec<GridItem> {
    vec![GridItem::timed(
        "late",
        "Late",
        at(d(2026, 11, 30), 14 * 60),
        at(d(2026, 11, 30), 15 * 60),
    )]
}

#[test]
fn the_start_is_the_earliest_of_day_start_first_item_and_now_minus_an_hour() {
    let mut s = week_state();
    assert_eq!(
        first_minute(&s, &[]),
        7 * 60,
        "nothing: 08:00 minus an hour"
    );
    assert_eq!(
        first_minute(&s, &at_14()),
        7 * 60,
        "a 14:00 item is later than 08:00"
    );
    s.day_start = 6 * 60;
    assert_eq!(first_minute(&s, &[]), 5 * 60, "the option 06:00");
    s.day_start = 8 * 60;
    let early = vec![GridItem::timed(
        "e",
        "E",
        at(d(2026, 12, 2), 330),
        at(d(2026, 12, 2), 400),
    )];
    assert_eq!(
        first_minute(&s, &early),
        270,
        "an item at 05:30 on a shown day"
    );
    let elsewhere = vec![GridItem::timed(
        "e",
        "E",
        at(d(2026, 12, 9), 330),
        at(d(2026, 12, 9), 400),
    )];
    assert_eq!(
        first_minute(&s, &elsewhere),
        420,
        "an item of another week does not count"
    );
    s.now = Some(at(d(2026, 11, 30), 9 * 60));
    assert_eq!(
        first_minute(&s, &at_14()),
        420,
        "now 09:00 is later than the day start"
    );
    s.now = Some(at(d(2026, 11, 30), 6 * 60 + 30));
    assert_eq!(first_minute(&s, &at_14()), 330, "now 06:30 shown");
    s.now = Some(at(d(2026, 12, 20), 60));
    assert_eq!(
        first_minute(&s, &at_14()),
        420,
        "now on a day not shown does not count"
    );
    s.day_start = 30;
    assert_eq!(first_minute(&s, &[]), 0, "never below midnight");
}

#[test]
fn the_place_option_day_start_reads_hh_mm_and_falls_back_to_eight() {
    let table = [
        (None, 480),
        (Some("06:00"), 360),
        (Some("00:00"), 0),
        (Some("23:59"), 1439),
        (Some(" 07:30 "), 450),
        (Some("8:00"), 480),
        (Some("24:00"), 480),
        (Some("07:60"), 480),
        (Some("early"), 480),
        (Some(""), 480),
    ];
    for (word, want) in table {
        let place = match word {
            Some(w) => PlaceInfo::default().with_option("view.day-start", w),
            None => PlaceInfo::default(),
        };
        assert_eq!(day_start_of(&place), want, "{word:?}");
    }
    assert_eq!(parse_minute("12:05"), Some(725));
}

fn week_grid(items: Vec<GridItem>) -> CalendarGrid {
    CalendarGrid::new(
        week_state(),
        Arc::new(VecSource(items)),
        Arc::new(KeysAsText),
        Look::new(StyleId::Admin, false),
    )
}

/// The offset the axis shows after the view has done what was asked of it (positive).
fn shown(tree: &mut blinc_layout::prelude::RenderTree, w: f32, h: f32) -> f32 {
    tree.process_pending_scroll_refs();
    frame(tree, w, h);
    let node = tree
        .query_by_id("cal-scroll")
        .expect("the scroll of the axis");
    -tree.get_scroll_offset(node).1
}

#[test]
fn the_week_opens_with_the_14_oclock_item_inside_the_viewport() {
    let _g = serial();
    let g = week_grid(at_14());
    let mut tree = layout(g.build(W, H), W, H);
    let offset = shown(&mut tree, W, H);
    let hour = hour();
    assert!(offset > 0.0, "scrolled down from midnight: {offset}");
    assert!((offset - y_of(7 * 60, hour)).abs() < 1.5, "07:00: {offset}");
    let view = tree
        .get_absolute_bounds(tree.query_by_id("cal-scroll").unwrap())
        .unwrap();
    let item = tree
        .get_absolute_bounds(tree.query_by_id("cal-item-late").expect("the item"))
        .unwrap();
    assert!(
        item.y >= view.y && item.y + item.height <= view.y + view.height + 0.5,
        "{item:?} in {view:?}"
    );
}

#[test]
fn a_click_on_a_slot_builds_again_and_the_offset_stays() {
    let _g = serial();
    let g = week_grid(at_14());
    let mut tree = layout(g.build(W, H), W, H);
    let first = shown(&mut tree, W, H);
    // the reader scrolls on, then clicks a slot: the grid is built again
    let node = tree.query_by_id("cal-scroll").unwrap();
    let hour = hour();
    g.set_scroll_y(first + hour * 2.0);
    let moved = shown(&mut tree, W, H);
    assert!(
        (moved - (first + hour * 2.0)).abs() < 1.5,
        "the reader scrolled: {moved}"
    );
    g.select_slot(Slot {
        day: d(2026, 12, 1),
        minute: Some(600),
    });
    frame(&mut tree, W, H);
    let after = shown(&mut tree, W, H);
    let _ = node;
    assert!((after - moved).abs() < 1.5, "kept {moved}, now {after}");
    assert_eq!(g.snapshot().slot.unwrap().day, d(2026, 12, 1));
}

#[test]
fn another_range_starts_again_at_the_first_minute() {
    let _g = serial();
    let g = week_grid(at_14());
    let mut tree = layout(g.build(W, H), W, H);
    let first = shown(&mut tree, W, H);
    let hour = hour();
    g.set_scroll_y(first + hour * 3.0);
    shown(&mut tree, W, H);
    g.navigate(Nav::Next);
    frame(&mut tree, W, H);
    let after = shown(&mut tree, W, H);
    assert!(
        (after - first).abs() < 1.5,
        "next week opens at the start again: {after} vs {first}"
    );
}

/// Pixels per hour of the axis in this style (the view's own rule).
fn hour() -> f32 {
    (Look::new(StyleId::Admin, false).style.heights.row * 1.5).round()
}

#[test]
fn a_late_day_start_does_not_scroll_past_the_end_of_the_axis() {
    let _g = serial();
    let mut state = week_state();
    state.day_start = 23 * 60;
    let g = CalendarGrid::new(
        state,
        Arc::new(VecSource(Vec::new())),
        Arc::new(KeysAsText),
        Look::new(StyleId::Admin, false),
    );
    let mut tree = layout(g.build(W, H), W, H);
    let offset = shown(&mut tree, W, H);
    let view = tree
        .get_absolute_bounds(tree.query_by_id("cal-scroll").unwrap())
        .unwrap();
    let last = 24.0 * hour() - view.height;
    assert!(offset > 0.0, "it did scroll: {offset}");
    assert!(
        offset <= last + 1.5,
        "{offset} is past the end of the axis ({last})"
    );
}
