//! `field-date-time` as two parts (date, time): the rules, the spreading of a pasted whole, the `full-date`, the UTC form.
//!
//! Pattern: Strategy (the kind under test is one `BasicField`). Mutants: `split` keeps `:00` seconds -> `joined_split_settle_and_utc`
//! fails; `split` puts a `full-date` into one unreadable text -> `a_full_date_fills_the_date_part_only` fails.
#![allow(clippy::pedantic)]

use fs_components_fields::kinds::utc_text;
use fs_components_fields::{BasicField, Kind, Problem};

fn dt() -> &'static dyn BasicField {
    Kind::DateTime.field()
}

fn p(v: [&str; 2]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn rules() {
    assert_eq!(dt().problem(&p([""; 2])), None);
    assert_eq!(dt().problem(&p(["2026-11-10", "14:30+01:00"])), None);
    assert_eq!(
        dt().problem(&p(["2026-11-10", "14:30"])),
        None,
        "no offset: a wall-clock time"
    );
    assert_eq!(dt().problem(&p(["", "14:30"])), Some(Problem::Incomplete));
    assert_eq!(
        dt().problem(&p(["2026-11-10", ""])),
        Some(Problem::Incomplete)
    );
    assert_eq!(
        dt().problem(&p(["2026-11-10", "24:00"])),
        Some(Problem::BadTime)
    );
    assert_eq!(
        dt().problem(&p(["2026-11-10", "14:60"])),
        Some(Problem::BadTime)
    );
    assert_eq!(
        dt().problem(&p(["2026-11-10", "14:30:60"])),
        Some(Problem::BadTime)
    );
    assert_eq!(dt().problem(&p(["2026-11-10", "14:30:59"])), None);
    assert_eq!(
        dt().problem(&p(["2026-11-10", "1x:30"])),
        Some(Problem::NotANumber)
    );
    assert_eq!(
        dt().problem(&p(["2026-02-30", "14:30"])),
        Some(Problem::NoSuchDate)
    );
    assert_eq!(
        dt().problem(&p(["2026-11-10", "14:30+25:00"])),
        Some(Problem::BadOffset)
    );
}

#[test]
fn joined_split_settle_and_utc() {
    assert_eq!(dt().join(&p(["2026-3-9", "7:5z"])), "2026-03-09T07:05:00Z");
    assert_eq!(dt().join(&p([""; 2])), "");
    let back = dt().split("2026-11-10T14:30:00+01:00");
    assert_eq!(
        back,
        p(["2026-11-10", "14:30+01:00"]),
        "seconds only when not 00"
    );
    assert_eq!(dt().join(&back), "2026-11-10T14:30:00+01:00");
    assert_eq!(dt().split("2026-11-10T14:30:15")[1], "14:30:15");
    assert_eq!(
        dt().settle(&p(["2026-11-10T14:30:00Z", ""])),
        p(["2026-11-10", "14:30Z"])
    );
    assert_eq!(utc_text(&back).as_deref(), Some("2026-11-10T13:30:00.000Z"));
    assert_eq!(utc_text(&p(["2026-11-10", ""])), None);
}

#[test]
fn a_full_date_fills_the_date_part_only() {
    // RFC 3339 `full-date`: the date is read, the time is still to be entered
    assert_eq!(dt().split("2026-11-27"), p(["2026-11-27", ""]));
    assert_eq!(dt().settle(&p(["2026-11-27", ""])), p(["2026-11-27", ""]));
    assert_eq!(
        dt().problem(&dt().split("2026-11-27")),
        Some(Problem::Incomplete)
    );
}

#[test]
fn an_unreadable_instant_is_shown_raw_never_padded() {
    let raw = "2026-11-26T12:00:00"; // a wall-clock time: read, shown as written
    assert_eq!(dt().compact(&dt().split(raw)), raw);
    assert_eq!(dt().compact(&dt().split("tomorrow")), "tomorrow");
    let read = "2026-11-26T12:00:00+01:00";
    assert_eq!(dt().compact(&dt().split(read)), read);
    assert_eq!(dt().compact(&dt().split("")), "");
}

/// Partial values stay as they came: date only, time only, date with a time that has no seconds.
#[test]
fn partial_instants_stay_raw() {
    for raw in ["2026-11-26", "12:00:00", "2026-11-26T12:00", "2026-11-26T"] {
        assert_eq!(dt().compact(&dt().split(raw)), raw, "{raw}");
    }
}
