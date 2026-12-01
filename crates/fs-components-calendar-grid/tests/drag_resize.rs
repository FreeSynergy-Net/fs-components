//! Moving the end of an item: the end under the pointer, the state machine and what the host hears.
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
fn the_end_of_an_item_is_the_end_of_the_slot_under_the_pointer_and_never_less_than_one_slot() {
    let day = d(2026, 12, 1);
    assert_eq!(
        sync().resized(timed(day, 780), 30),
        at(day, 810),
        "13:00 slot ends 13:30"
    );
    assert_eq!(
        sync().resized(timed(day, 540), 30),
        at(day, 645),
        "above the start: one slot after 10:15"
    );
    assert_eq!(sync().resized(timed(day, 615), 15), at(day, 630));
    assert_eq!(
        sync().resized(timed(day, 1410), 30),
        at(day.add_days(1), 0),
        "the last slot of the day ends at midnight"
    );
    // over day cells a timed item keeps its time of day and ends on that day
    assert_eq!(
        sync().resized(whole(day.add_days(2)), 30),
        at(day.add_days(2), 705)
    );
    let trip = Carried {
        key: "trip".into(),
        start: at(d(2026, 12, 2), 0),
        end: at(d(2026, 12, 3), 0),
        all_day: true,
    };
    assert_eq!(
        trip.resized(whole(d(2026, 12, 6)), 30),
        at(d(2026, 12, 6), 0)
    );
    assert_eq!(
        trip.resized(whole(d(2026, 11, 20)), 30),
        at(d(2026, 12, 2), 0),
        "never before its first day"
    );
}

#[test]
fn the_resize_machine_clicks_drags_and_gives_up() {
    let day = d(2026, 12, 1);
    let mut drag = Drag::default();
    drag.begin_resize(sync(), timed(day, 690));
    assert_eq!(drag.gesture(), Some((DragKind::Resize, Some("sync"))));
    assert_eq!(drag.point(timed(day, 690)), Moved::Same);
    assert_eq!(
        drag.release(30),
        None,
        "a click on the grip: the item is chosen"
    );
    assert!(!drag.take_click_suppression());

    drag.begin_resize(sync(), timed(day, 690));
    assert_eq!(drag.point(timed(day, 780)), Moved::First);
    let span = drag.span(30).unwrap();
    assert_eq!((span.start, span.end), (at(day, 615), at(day, 810)));
    assert!(matches!(
        drag.release(30),
        Some(Outcome::Resize { end, start, .. }) if end == at(day, 810) && start == at(day, 615)
    ));
    assert!(drag.take_click_suppression());

    // out and back: the end is rounded up to the end of the slot (10:15 + 90 min ends at 11:45, the slot of 11:30 ends at 12:00)
    drag.begin_resize(sync(), timed(day, 690));
    drag.point(timed(day, 780));
    drag.point(timed(day, 690));
    assert!(matches!(drag.release(30), Some(Outcome::Resize { end, .. }) if end == at(day, 720)));

    drag.begin_resize(sync(), timed(day, 690));
    drag.point(timed(day, 780));
    assert!(drag.cancel());
    assert_eq!(drag.release(30), None);
}

#[test]
fn the_host_hears_the_resized_item_with_its_start_and_may_refuse() {
    let host = Arc::new(Host {
        allow: true,
        ..Host::default()
    });
    let g = week(host.clone());
    let day = d(2026, 12, 1);
    g.drag_begin_grip("sync", timed(day, 690));
    g.drag_point(timed(day, 780));
    g.drag_end();
    assert_eq!(
        host.heard(),
        vec!["resize sync 2026-12-01T10:15:00 -> 2026-12-01T13:30:00 all-day=false"]
    );
    g.drag_begin_grip("trip", whole(d(2026, 12, 3)));
    g.drag_point(whole(d(2026, 12, 6)));
    g.drag_end();
    assert_eq!(
        host.heard()[1],
        "resize trip 2026-12-02T00:00:00 -> 2026-12-06T00:00:00 all-day=true"
    );
    // a click on the grip tells nothing, and the next click is a click again
    g.drag_begin_grip("sync", timed(day, 690));
    g.drag_end();
    assert_eq!(host.heard().len(), 2);
    let no = Arc::new(Host::default());
    let g = week(no.clone());
    g.drag_begin_grip("sync", timed(day, 690));
    g.drag_point(timed(day, 780));
    g.drag_end();
    assert_eq!(no.heard(), vec!["refused no-right / You may not add here."]);
}
