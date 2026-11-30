//! The arguments of `quick-add` that a click on a free day or time sends: one convention with the reader of `bars-in-time`, which takes a
//! date `end` as the LAST day (inclusive) and adds the day itself, so what is written reads back as the day clicked.
//!
//! Mutants (each makes a test here red): the `end` of a whole day is the day after (`a_whole_day_ends_on_the_same_day_...`); the fixed
//! length of a time slot is 30 minutes, not 60 (`a_time_slot_lasts_an_hour_and_may_pass_midnight`).
#![allow(clippy::pedantic)]

use fs_components_calendar_grid::calendar_core::read_bars;
use fs_components_calendar_grid::write_events::preset;
use fs_components_calendar_grid::{Day, Slot};
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_write::WriteValue;
use fs_components_core::states::Load;

fn texts(slot: Slot) -> Vec<(String, String)> {
    preset(slot)
        .into_iter()
        .map(|a| {
            let v = match a.value {
                WriteValue::Time(t) => t,
                WriteValue::Flag(f) => f.to_string(),
                other => format!("{other:?}"),
            };
            (a.name, v)
        })
        .collect()
}

fn pair(a: &str, b: &str) -> (String, String) {
    (a.to_owned(), b.to_owned())
}

#[test]
fn a_whole_day_ends_on_the_same_day_the_reader_reads_back_as_one_day() {
    let day = Day::new(2026, 11, 13).unwrap();
    let sent = texts(Slot { day, minute: None });
    assert_eq!(
        sent,
        [
            pair("start", "2026-11-13T00:00:00"),
            pair("end", "2026-11-13T00:00:00"),
            pair("all-day", "true")
        ]
    );
    let value = |n: &str| sent.iter().find(|(k, _)| k == n).unwrap().1.clone();
    let input = FormInput {
        form: "bars-in-time@1.1.0".to_owned(),
        rows: vec![FormRow::of(
            "x",
            &[
                ("label", "x"),
                ("start", &value("start")),
                ("end", &value("end")),
                ("all-day", "true"),
            ],
        )],
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    };
    let read = read_bars(&input);
    let e = &read.entries[0];
    assert_eq!(e.start.day, day);
    assert_eq!(
        e.end.day,
        day.add_days(1),
        "the reader's exclusive end is the next day: ONE day"
    );
}

#[test]
fn a_time_slot_lasts_an_hour_and_may_pass_midnight() {
    let day = Day::new(2026, 11, 13).unwrap();
    assert_eq!(
        texts(Slot {
            day,
            minute: Some(9 * 60)
        }),
        [
            pair("start", "2026-11-13T09:00:00"),
            pair("end", "2026-11-13T10:00:00"),
            pair("all-day", "false")
        ]
    );
    assert_eq!(
        texts(Slot {
            day,
            minute: Some(23 * 60 + 30)
        }),
        [
            pair("start", "2026-11-13T23:30:00"),
            pair("end", "2026-11-14T00:30:00"),
            pair("all-day", "false")
        ]
    );
}
