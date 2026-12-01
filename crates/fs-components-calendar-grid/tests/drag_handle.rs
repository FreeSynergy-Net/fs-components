//! What the handle tells the host during a create-drag: once at the end, refusals, Escape, the defaults.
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
fn the_host_hears_the_range_once_when_the_pointer_goes_up() {
    let host = Arc::new(Host {
        allow: true,
        ..Host::default()
    });
    let g = week(host.clone());
    let day = d(2026, 12, 1);
    g.drag_begin(timed(day, 540));
    g.drag_point(timed(day, 600));
    g.drag_point(timed(day, 630));
    assert!(
        host.heard().is_empty(),
        "nothing is told while the pointer is down"
    );
    g.drag_end();
    assert_eq!(
        host.heard(),
        vec![
            "create 2026-12-01T09:00:00 -> 2026-12-01T11:00:00 all-day=false zone=Some(\"Europe/Berlin\")"
        ]
    );
    // the click that comes after the mouse-up is no quick add
    g.select_slot(timed(day, 630));
    assert_eq!(host.heard().len(), 1, "the click after a drag is swallowed");
    g.select_slot(timed(day, 630));
    assert_eq!(host.heard().len(), 2, "the next click is a click again");
}

#[test]
fn a_press_without_a_move_tells_the_host_no_drag() {
    let host = Arc::new(Host {
        allow: true,
        ..Host::default()
    });
    let g = week(host.clone());
    let day = d(2026, 12, 1);
    g.drag_begin(timed(day, 540));
    g.drag_end();
    assert!(host.heard().is_empty());
}

#[test]
fn a_host_that_does_not_take_the_gesture_ends_the_drag_with_its_reason() {
    let host = Arc::new(Host::default());
    let g = week(host.clone());
    let day = d(2026, 12, 1);
    g.drag_begin(timed(day, 540));
    g.drag_point(timed(day, 600));
    g.drag_point(timed(day, 660));
    g.drag_end();
    assert_eq!(
        host.heard(),
        vec!["refused no-right / You may not add here."]
    );
}

#[test]
fn a_host_that_refuses_at_the_end_is_heard_and_the_range_was_still_reported() {
    let host = Arc::new(Host {
        allow: true,
        answer: Some(Answer::Refused(Reason::new("busy", ""))),
        ..Host::default()
    });
    let g = week(host.clone());
    let day = d(2026, 12, 1);
    g.drag_begin(whole(day));
    g.drag_point(whole(day.add_days(2)));
    g.drag_end();
    let heard = host.heard();
    assert_eq!(heard.len(), 2);
    assert!(heard[0].starts_with("create 2026-12-01T00:00:00 -> 2026-12-03T00:00:00 all-day=true"));
    assert_eq!(
        heard[1], "refused busy / busy",
        "no sentence: the code is said, never nothing"
    );
}

#[test]
fn escape_cancels_and_the_host_hears_nothing() {
    let host = Arc::new(Host {
        allow: true,
        ..Host::default()
    });
    let g = week(host.clone());
    let day = d(2026, 12, 1);
    g.drag_begin(timed(day, 540));
    g.drag_point(timed(day, 660));
    assert!(g.key(Key::Escape), "the grid used the key");
    g.drag_end();
    assert!(host.heard().is_empty());
    assert!(!g.key(Key::Escape), "no drag: Escape is not the grid's");
}

#[test]
fn a_host_that_built_nothing_says_unsupported_by_default() {
    struct Said(Mutex<Vec<Reason>>);
    impl GridEvents for Said {
        fn drag_refused(&self, r: &Reason) {
            self.0.lock().unwrap().push(r.clone());
        }
    }
    // the defaults: nothing built, additive
    assert!(NoEvents.may_drag(DragKind::Create, None).is_err());
    assert!(matches!(
        NoEvents.drag(&DragIntent::Create(fs_components_calendar_grid::CreateIntent::new(
            Span::between(whole(d(2026, 12, 1)), whole(d(2026, 12, 1)), 30),
            None
        ))),
        Answer::Refused(r) if r.code == DRAG_UNSUPPORTED
    ));
    let said = Arc::new(Said(Mutex::default()));
    let g = week(said.clone());
    let day = d(2026, 12, 1);
    g.drag_begin(timed(day, 540));
    g.drag_point(timed(day, 600));
    g.drag_end();
    let all = said.0.lock().unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].code, DRAG_UNSUPPORTED);
    assert_eq!(
        all[0].text, "That does not work here.",
        "worded by the catalog"
    );
}
