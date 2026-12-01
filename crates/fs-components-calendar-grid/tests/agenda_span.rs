//! The span of the agenda and its empty days: the words of the place, the days shown, the step of the buttons.
//!
//! Pattern: Table test - places and what they read, then the state they set.
#![allow(clippy::pedantic)]

use fs_components_calendar_grid::layout::{AGENDA_DAYS, shown_days_in, step_in};
use fs_components_calendar_grid::place::{agenda_days_of, agenda_empty_days_of};
use fs_components_calendar_grid::state::GridState;
use fs_components_calendar_grid::{Day, Mode, Nav};
use fs_components_core::form_view::PlaceInfo;

fn d(y: i32, m: u8, dd: u8) -> Day {
    Day::new(y, m, dd).unwrap()
}

#[test]
fn the_place_sets_the_span_and_bad_words_are_the_default() {
    let of = |v: &str| agenda_days_of(&PlaceInfo::default().with_option("view.agenda-days", v));
    assert_eq!(agenda_days_of(&PlaceInfo::default()), AGENDA_DAYS);
    assert_eq!(of("7"), 7);
    assert_eq!(of("90"), 90);
    for bad in ["0", "-3", "x", "", "400"] {
        assert_eq!(of(bad), AGENDA_DAYS, "{bad:?}");
    }
}

#[test]
fn empty_days_are_off_unless_the_place_says_true() {
    let of = |v: &str| {
        agenda_empty_days_of(&PlaceInfo::default().with_option("view.agenda-empty-days", v))
    };
    assert!(!agenda_empty_days_of(&PlaceInfo::default()));
    assert!(of("true"));
    assert!(!of("false") && !of("yes"));
}

#[test]
fn the_span_sets_the_days_shown_and_the_step() {
    let a = d(2026, 11, 10);
    assert_eq!(shown_days_in(Mode::Agenda, a, 0, 7).len(), 7);
    assert_eq!(shown_days_in(Mode::Agenda, a, 0, 0).len(), 1, "never empty");
    assert_eq!(
        shown_days_in(Mode::Month, a, 0, 7).len(),
        42,
        "other modes ignore it"
    );
    assert_eq!(step_in(Mode::Agenda, a, true, 7), a.add_days(7));
    let mut s = GridState::new(Mode::Agenda, a);
    assert_eq!(s.days().len(), 30);
    s.agenda_days = 14;
    s.navigate(Nav::Previous);
    assert_eq!(s.anchor, a.add_days(-14));
    assert_eq!(s.days().len(), 14);
}
