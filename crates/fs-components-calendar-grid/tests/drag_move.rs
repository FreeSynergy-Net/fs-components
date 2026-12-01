//! Carrying an item: the maths of the move, the state machine and what the host hears.
//!
//! Pattern: Table test + Fake (`support::drag_host::Host`). No graphics adapter needed.
#![allow(clippy::pedantic, unused_imports)]

mod support;

use std::sync::{Arc, Mutex};

use fs_components_calendar_grid::drag::{
    Carried, DRAG_UNSUPPORTED, Drag, Moved, Outcome, Piece, Span, day_slot, local_date_time,
    month_cell, month_rows, timed_slot,
};
use fs_components_calendar_grid::{
    CalendarGrid, Day, DragIntent, DragKind, GridEvents, GridItem, GridState, Mode, NoEvents, Slot,
    VecSource,
};
use fs_components_core::answer::{Answer, Reason};
use fs_components_fields::{KeysAsText, Look};
use fs_components_styles::StyleId;
use fs_components_widgets::Key;
use support::drag_host::{Host, items, sync, timed, week, whole};
use support::{at, d};

#[test]
fn a_carried_item_keeps_its_length_and_moves_by_the_slots_the_pointer_went() {
    let item = Carried {
        key: "sync".into(),
        start: at(d(2026, 12, 1), 615),
        end: at(d(2026, 12, 1), 705),
        all_day: false,
    };
    let (a, b) = (d(2026, 12, 1), d(2026, 12, 3));
    // pressed at 10:30 (the item starts 10:15), let go at 14:00 two days later
    let (s, e) = item.moved(timed(a, 630), timed(b, 840));
    assert_eq!(
        (s, e),
        (at(b, 825), at(b, 915)),
        "10:15 + 2 days + 3.5 h; 90 minutes long"
    );
    // over the midnight
    let (s, e) = item.moved(timed(a, 630), timed(a, 1410));
    assert_eq!((s, e), (at(a, 1395), at(d(2026, 12, 2), 45)));
    // by day cells (the month): the time of day stays
    let (s, e) = item.moved(whole(a), whole(d(2026, 11, 29)));
    assert_eq!((s, e), (at(d(2026, 11, 29), 615), at(d(2026, 11, 29), 705)));
    // an all-day item moves by days only, even over time slots
    let trip = Carried {
        key: "trip".into(),
        start: at(d(2026, 12, 2), 0),
        end: at(d(2026, 12, 3), 0),
        all_day: true,
    };
    let (s, e) = trip.moved(whole(d(2026, 12, 2)), whole(d(2026, 12, 9)));
    assert_eq!((s, e), (at(d(2026, 12, 9), 0), at(d(2026, 12, 10), 0)));
}

#[test]
fn the_move_machine_clicks_drags_and_gives_up_like_the_create_machine() {
    let day = d(2026, 12, 1);
    let carried = || Carried {
        key: "sync".into(),
        start: at(day, 615),
        end: at(day, 705),
        all_day: false,
    };
    let mut drag = Drag::default();
    drag.begin_move(carried(), timed(day, 630));
    assert_eq!(drag.gesture(), Some((DragKind::Move, Some("sync"))));
    assert_eq!(drag.point(timed(day, 630)), Moved::Same);
    assert_eq!(
        drag.release(30),
        None,
        "a click: the item is activated by the click"
    );
    assert!(!drag.take_click_suppression());

    drag.begin_move(carried(), timed(day, 630));
    assert_eq!(drag.point(timed(day, 690)), Moved::First);
    assert_eq!(
        drag.span(30).map(|s| (s.start, s.end)),
        Some((at(day, 675), at(day, 765)))
    );
    assert!(matches!(drag.release(30), Some(Outcome::Move { start, .. }) if start == at(day, 675)));
    assert!(
        drag.take_click_suppression(),
        "the click after a drag does not activate"
    );

    // out and back to the start: nothing moved, nothing told
    drag.begin_move(carried(), timed(day, 630));
    drag.point(timed(day, 690));
    drag.point(timed(day, 630));
    assert_eq!(drag.release(30), None);

    drag.begin_move(carried(), timed(day, 630));
    drag.point(timed(day, 900));
    assert!(drag.cancel());
    assert_eq!(drag.release(30), None);
}

#[test]
fn the_host_hears_the_moved_item_with_its_kept_length_and_may_refuse() {
    let host = Arc::new(Host {
        allow: true,
        ..Host::default()
    });
    let g = week(host.clone());
    let day = d(2026, 12, 1);
    g.drag_begin_item("sync", timed(day, 630));
    g.drag_point(timed(day.add_days(1), 630));
    g.drag_end();
    assert_eq!(
        host.heard(),
        vec!["move sync 2026-12-02T10:15:00 -> 2026-12-02T11:45:00 all-day=false"]
    );
    // an all-day item over day slots
    g.drag_begin_item("trip", whole(d(2026, 12, 2)));
    g.drag_point(whole(d(2026, 12, 4)));
    g.drag_end();
    assert_eq!(
        host.heard()[1],
        "move trip 2026-12-04T00:00:00 -> 2026-12-05T00:00:00 all-day=true"
    );
    // click, no move: the item is chosen (the click goes on), nothing is told
    g.drag_begin_item("sync", timed(day, 630));
    g.drag_end();
    assert_eq!(host.heard().len(), 2);
    // the host does not allow it: the drag never starts, the reason is said
    let no = Arc::new(Host::default());
    let g = week(no.clone());
    g.drag_begin_item("sync", timed(day, 630));
    g.drag_point(timed(day, 900));
    g.drag_end();
    assert_eq!(no.heard(), vec!["refused no-right / You may not add here."]);
    // a key the source does not have starts nothing
    g.drag_begin_item("ghost", timed(day, 630));
    g.drag_point(timed(day, 900));
    g.drag_end();
    assert_eq!(no.heard().len(), 1);
}

#[test]
fn an_item_click_after_a_move_is_swallowed_once() {
    let host = Arc::new(Host {
        allow: true,
        ..Host::default()
    });
    let g = week(host.clone());
    let day = d(2026, 12, 1);
    g.drag_begin_item("sync", timed(day, 630));
    g.drag_point(timed(day, 900));
    g.drag_end();
    g.select_item("sync");
    g.select_item("sync");
    assert_eq!(
        g.snapshot().item.as_deref(),
        Some("sync"),
        "the second click chose it"
    );
}
