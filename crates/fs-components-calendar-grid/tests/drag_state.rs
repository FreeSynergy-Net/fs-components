//! The create-drag without a window: the range maths, the state machine and what the handle tells the host.
//!
//! Pattern: Table test + Fake (a host that records what it was told and answers as the test says). No graphics adapter needed.
#![allow(clippy::pedantic)]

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
use support::{at, d};

fn timed(day: Day, minute: u16) -> Slot {
    Slot {
        day,
        minute: Some(minute),
    }
}

fn whole(day: Day) -> Slot {
    Slot { day, minute: None }
}

#[test]
fn a_timed_range_runs_from_the_first_slot_to_the_end_of_the_last_whichever_way_it_was_drawn() {
    let day = d(2026, 12, 1);
    let down = Span::between(timed(day, 540), timed(day, 630), 30);
    let up = Span::between(timed(day, 630), timed(day, 540), 30);
    assert_eq!(down, up, "drawn upwards is the same range");
    assert_eq!(down.start, at(day, 540));
    assert_eq!(down.end, at(day, 660), "the slot under the pointer is in");
    assert!(!down.all_day);
    let one = Span::between(timed(day, 600), timed(day, 600), 15);
    assert_eq!((one.start, one.end), (at(day, 600), at(day, 615)));
}

#[test]
fn a_range_over_midnight_continues_on_the_next_day_in_pieces() {
    let (a, b) = (d(2026, 12, 1), d(2026, 12, 2));
    let span = Span::between(timed(a, 22 * 60), timed(b, 60), 30);
    assert_eq!(span.end, at(b, 90));
    assert_eq!(
        span.pieces(),
        vec![
            Piece {
                day: a,
                from: 1320,
                to: 1440
            },
            Piece {
                day: b,
                from: 0,
                to: 90
            }
        ]
    );
    let late = Span::between(timed(a, 1410), timed(a, 1410), 30);
    assert_eq!(
        late.end,
        at(b, 0),
        "ending at midnight is no piece of the next day"
    );
    assert_eq!(late.pieces().len(), 1);
}

#[test]
fn a_range_over_day_cells_is_whole_days_and_ends_on_the_last_day() {
    let span = Span::between(whole(d(2026, 11, 13)), whole(d(2026, 11, 11)), 30);
    assert!(span.all_day);
    assert_eq!(span.start, at(d(2026, 11, 11), 0));
    assert_eq!(span.end, at(d(2026, 11, 13), 0), "the last day, inclusive");
    assert_eq!(span.pieces().len(), 3);
}

#[test]
fn the_local_date_time_is_rfc_8984() {
    assert_eq!(
        local_date_time(at(d(2026, 12, 1), 9 * 60 + 5)),
        "2026-12-01T09:05:00"
    );
}

#[test]
fn the_pointer_is_put_on_the_raster_and_kept_inside_the_grid() {
    let days: Vec<Day> = (0..7).map(|i| d(2026, 11, 30).add_days(i)).collect();
    // 60 px an hour, 30-minute raster, columns 100 wide; pressed in column 2 at (10, 100) = 01:40 -> 01:30
    let at0 = timed_slot(&days, 2, (10.0, 100.0), (0.0, 0.0), 100.0, 60.0, 30);
    assert_eq!((at0.day, at0.minute), (days[2], Some(90)));
    let right = timed_slot(&days, 2, (10.0, 100.0), (150.0, 200.0), 100.0, 60.0, 30);
    assert_eq!(
        (right.day, right.minute),
        (days[3], Some(300)),
        "10+150 = column 3"
    );
    let left = timed_slot(&days, 2, (10.0, 100.0), (-50.0, -500.0), 100.0, 60.0, 30);
    assert_eq!(
        (left.day, left.minute),
        (days[1], Some(0)),
        "never above midnight"
    );
    let far = timed_slot(&days, 2, (10.0, 100.0), (9000.0, 99999.0), 100.0, 60.0, 30);
    assert_eq!(
        (far.day, far.minute),
        (days[6], Some(1410)),
        "never past the last column or minute"
    );
    assert_eq!(day_slot(&days, 0, 5.0, -50.0, 100.0).day, days[0]);
    // the month: 7 x 6 cells of 100 x 80
    assert_eq!(
        month_cell(8, 7, 6, (10.0, 10.0), (0.0, 0.0), (100.0, 80.0)),
        8
    );
    assert_eq!(
        month_cell(8, 7, 6, (10.0, 10.0), (210.0, 90.0), (100.0, 80.0)),
        17
    );
    assert_eq!(
        month_cell(8, 7, 6, (10.0, 10.0), (-900.0, -900.0), (100.0, 80.0)),
        0
    );
    assert_eq!(
        month_cell(8, 7, 6, (10.0, 10.0), (900.0, 900.0), (100.0, 80.0)),
        41
    );
}

#[test]
fn a_month_range_is_one_rectangle_per_week_row() {
    let first = d(2026, 10, 26); // a Monday
    let days: Vec<Day> = (0..42).map(|i| first.add_days(i)).collect();
    let span = Span::between(whole(d(2026, 11, 5)), whole(d(2026, 11, 10)), 30); // Thu .. Tue
    assert_eq!(month_rows(&span, &days, 7), vec![(1, 3, 6), (2, 0, 1)]);
}

#[test]
fn a_press_without_a_move_is_a_click_and_a_drag_swallows_the_click_after_it() {
    let day = d(2026, 12, 1);
    let mut drag = Drag::default();
    drag.begin(timed(day, 600));
    assert_eq!(drag.point(timed(day, 600)), Moved::Same);
    assert_eq!(drag.span(30), None, "nothing to draw before it moved");
    assert_eq!(drag.release(30), None, "a click gives no range");
    assert!(
        !drag.take_click_suppression(),
        "and its click is not swallowed"
    );

    drag.begin(timed(day, 600));
    assert_eq!(drag.point(timed(day, 660)), Moved::First);
    assert_eq!(drag.point(timed(day, 720)), Moved::Changed);
    assert_eq!(drag.point(timed(day, 720)), Moved::Same);
    assert!(drag.span(30).is_some());
    assert!(matches!(drag.release(30), Some(Outcome::Create(s)) if s.end == at(day, 750)));
    assert!(drag.take_click_suppression());
    assert!(!drag.take_click_suppression(), "once");
}

#[test]
fn escape_gives_the_drag_up_and_nothing_is_left() {
    let day = d(2026, 12, 1);
    let mut drag = Drag::default();
    assert!(!drag.cancel(), "nothing to give up");
    drag.begin(timed(day, 600));
    drag.point(timed(day, 720));
    assert!(drag.cancel());
    assert_eq!(drag.span(30), None);
    assert_eq!(
        drag.release(30),
        None,
        "the pointer going up later gives no range"
    );
    assert!(
        drag.take_click_suppression(),
        "the click that follows it is swallowed"
    );
}

/// A host that records what it was told and answers as told.
#[derive(Default)]
struct Host {
    heard: Mutex<Vec<String>>,
    allow: bool,
    answer: Option<Answer>,
}

impl Host {
    fn say(&self, line: String) {
        self.heard.lock().unwrap().push(line);
    }
    fn heard(&self) -> Vec<String> {
        self.heard.lock().unwrap().clone()
    }
}

impl GridEvents for Host {
    fn select_slot(&self, s: Slot) {
        self.say(format!("slot {:?}", s.minute));
    }
    fn may_drag(&self, _kind: DragKind, _key: Option<&str>) -> Result<(), Reason> {
        if self.allow {
            Ok(())
        } else {
            Err(Reason::new("no-right", "You may not add here."))
        }
    }
    fn drag(&self, intent: &DragIntent) -> Answer {
        if let DragIntent::Create(c) = intent {
            self.say(format!(
                "create {} -> {} all-day={} zone={:?}",
                c.start_local(),
                c.end_local(),
                c.all_day,
                c.time_zone
            ));
        }
        if let DragIntent::Resize(r) = intent {
            self.say(format!(
                "resize {} {} -> {} all-day={}",
                r.key,
                r.start_local(),
                r.new_end_local(),
                r.all_day
            ));
        }
        if let DragIntent::Move(m) = intent {
            self.say(format!(
                "move {} {} -> {} all-day={}",
                m.key,
                m.new_start_local(),
                m.new_end_local(),
                m.all_day
            ));
        }
        self.answer.clone().unwrap_or(Answer::Accepted)
    }
    fn drag_refused(&self, reason: &Reason) {
        self.say(format!("refused {} / {}", reason.code, reason.text));
    }
}

fn items() -> Vec<GridItem> {
    vec![
        GridItem::timed(
            "sync",
            "Sync",
            at(d(2026, 12, 1), 615),
            at(d(2026, 12, 1), 705),
        ),
        GridItem::all_day("trip", "Trip", d(2026, 12, 2), d(2026, 12, 3)),
    ]
}

fn week(events: Arc<dyn GridEvents>) -> CalendarGrid {
    CalendarGrid::new(
        GridState::new(Mode::Week, d(2026, 12, 1)),
        Arc::new(VecSource(items())),
        Arc::new(KeysAsText),
        Look::new(StyleId::Admin, false),
    )
    .with_time_zone("Europe/Berlin")
    .events(events)
}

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
        all[0].text, "Dragging to create is not available here.",
        "worded by the catalog"
    );
}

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

fn sync() -> Carried {
    Carried {
        key: "sync".into(),
        start: at(d(2026, 12, 1), 615),
        end: at(d(2026, 12, 1), 705),
        all_day: false,
    }
}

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
