//! The create-drag without a window: the range maths and the state machine.
//!
//! Pattern: Table test. No graphics adapter needed.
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
    let at0 = timed_slot(&days, 2, (10.0, 100.0), (0.0, 0.0), 100.0, 60.0, 30).unwrap();
    assert_eq!((at0.day, at0.minute), (days[2], Some(90)));
    let right = timed_slot(&days, 2, (10.0, 100.0), (150.0, 200.0), 100.0, 60.0, 30).unwrap();
    assert_eq!(
        (right.day, right.minute),
        (days[3], Some(300)),
        "10+150 = column 3"
    );
    let left = timed_slot(&days, 2, (10.0, 100.0), (-50.0, -500.0), 100.0, 60.0, 30).unwrap();
    assert_eq!(
        (left.day, left.minute),
        (days[1], Some(0)),
        "never above midnight"
    );
    let far = timed_slot(&days, 2, (10.0, 100.0), (9000.0, 99999.0), 100.0, 60.0, 30).unwrap();
    assert_eq!(
        (far.day, far.minute),
        (days[6], Some(1410)),
        "never past the last column or minute"
    );
    assert_eq!(day_slot(&days, 0, 5.0, -50.0, 100.0).unwrap().day, days[0]);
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

#[test]
fn a_raster_larger_than_a_day_and_an_empty_grid_do_not_break_the_maths() {
    let day = d(2026, 12, 1);
    // a raster of 5000 minutes is a day at most: the end is a valid moment (below 1440 minutes)
    let span = Span::between(timed(day, 600), timed(day, 600), 5000);
    assert!(span.end.minute < 1440, "{span:?}");
    assert_eq!(span.end, at(day.add_days(1), 600));
    let carried = Carried {
        key: "x".into(),
        start: at(day, 600),
        end: at(day, 660),
        all_day: false,
    };
    let end = carried.resized(timed(day, 30), 5000);
    assert!(end.minute < 1440, "{end:?}");
    // no days, no cells: nothing to point at, and no panic
    assert_eq!(day_slot(&[], 0, 5.0, 5.0, 100.0), None);
    assert_eq!(
        timed_slot(&[], 0, (1.0, 1.0), (1.0, 1.0), 100.0, 60.0, 30),
        None
    );
    assert_eq!(
        month_cell(0, 0, 6, (1.0, 1.0), (1.0, 1.0), (100.0, 80.0)),
        0
    );
    assert_eq!(
        month_cell(0, 7, 0, (1.0, 1.0), (1.0, 1.0), (100.0, 80.0)),
        0
    );
}
