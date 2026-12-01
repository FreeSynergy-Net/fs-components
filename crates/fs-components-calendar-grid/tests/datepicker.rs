//! Pattern: none (tests) — the date picker: what typing, the keys and a click do to the date; what the host hears; the words.
//!
//! The date goes out as the stored text `YYYY-MM-DD` (RFC 8984 `LocalDate`), shown in the reader's language, kept ISO inside.
#![allow(clippy::pedantic)]

#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod ui;

use std::sync::{Arc, Mutex};

mod support;
use support::texts_under;

use fs_components_calendar_grid::datepicker::{Typed, read_typed, shown};
use fs_components_calendar_grid::texts::Chain;
use fs_components_calendar_grid::{DatePicker, Day, Slot};
use fs_components_fields::{KeysAsText, Look};
use fs_components_mf2::{DateDir, NeutralDateNames, date_names};
use fs_components_styles::StyleId;
use fs_components_words::{DateNames, Locale};
use ui::{Input, frame, layout, serial};

fn d(y: i32, m: u8, dd: u8) -> Day {
    Day::new(y, m, dd).unwrap()
}

type Log = Arc<Mutex<Vec<String>>>;

fn picker(value: Option<Day>, log: &Log) -> DatePicker {
    let log = Arc::clone(log);
    DatePicker::new(
        "dp",
        value,
        Some(d(2026, 11, 30)),
        Look::new(StyleId::Admin, false),
        Arc::new(KeysAsText),
        &Locale::english(),
        Arc::new(NeutralDateNames),
        Some(Arc::new(move |t: &str| {
            log.lock().unwrap().push(t.to_owned())
        })),
    )
}

fn heard(log: &Log) -> Vec<String> {
    log.lock().unwrap().clone()
}

fn german() -> Arc<dyn DateNames> {
    let dir = DateDir::new(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../fs-components-mf2/tests/data/packed"),
    );
    date_names(&dir, &Locale::parse("de").unwrap())
}

#[test]
fn typed_text_is_read_as_a_date_nothing_or_not_yet() {
    assert_eq!(read_typed("2026-11-10"), Typed::Date(d(2026, 11, 10)));
    assert_eq!(read_typed(" "), Typed::Empty);
    assert_eq!(read_typed("2026-11"), Typed::Partial);
    assert_eq!(read_typed("2026-02-30"), Typed::Partial);
}

#[test]
fn typing_chooses_a_date_that_exists_and_the_month_follows() {
    let _g = serial();
    let log: Log = Log::default();
    let p = picker(Some(d(2026, 11, 10)), &log);
    p.typed("2027-01-05");
    assert_eq!(p.value(), Some(d(2027, 1, 5)));
    assert_eq!(p.month().snapshot().anchor, d(2027, 1, 5));
    assert_eq!(p.month().snapshot().slot.unwrap().day, d(2027, 1, 5));
    p.typed("2027-01"); // not a date yet: nothing changes, nothing is said
    assert_eq!(p.value(), Some(d(2027, 1, 5)));
    p.typed("");
    assert_eq!(p.value(), None);
    assert_eq!(heard(&log), ["2027-01-05", ""]);
}

#[test]
fn a_click_on_a_day_chooses_it_and_closes_the_popover() {
    let _g = serial();
    let log: Log = Log::default();
    let p = picker(None, &log);
    p.popover().open();
    p.month().select_slot(Slot {
        day: d(2026, 12, 3),
        minute: None,
    });
    assert_eq!(p.value(), Some(d(2026, 12, 3)));
    assert!(!p.popover().is_open());
    assert_eq!(heard(&log), ["2026-12-03"]);
}

#[test]
fn arrows_page_keys_and_enter_choose_with_the_keyboard() {
    let _g = serial();
    let log: Log = Log::default();
    let p = picker(Some(d(2026, 11, 10)), &log);
    p.popover().open();
    let mut tree = layout(p.build(), 360.0, 320.0);
    let mut input = Input::new();
    input.focus(&tree, "cal-root");
    input.key(&mut tree, 34); // page down: the next month, the cursor goes with it
    frame(&mut tree, 360.0, 320.0);
    assert_eq!(p.month().snapshot().slot.unwrap().day, d(2026, 12, 10));
    input.key(&mut tree, 39); // right
    input.key(&mut tree, 40); // down: a week on
    frame(&mut tree, 360.0, 320.0);
    assert_eq!(p.month().snapshot().anchor, d(2026, 12, 18));
    assert!(heard(&log).is_empty(), "walking chooses nothing");
    input.key(&mut tree, 13); // enter
    assert_eq!(p.value(), Some(d(2026, 12, 18)));
    assert_eq!(heard(&log), ["2026-12-18"]);
}

#[test]
fn escape_closes_the_popover_and_keeps_the_date() {
    let _g = serial();
    let log: Log = Log::default();
    let p = picker(Some(d(2026, 11, 10)), &log);
    p.popover().open();
    let mut tree = layout(p.build(), 360.0, 320.0);
    let mut input = Input::new();
    input.focus(&tree, "cal-root");
    input.key(&mut tree, 27);
    assert!(!p.popover().is_open());
    assert_eq!(p.value(), Some(d(2026, 11, 10)));
}

#[test]
fn the_shown_form_follows_the_language_the_stored_form_stays_iso() {
    let say = Chain::new(Arc::new(KeysAsText), &Locale::parse("de").unwrap());
    let text = shown(german().as_ref(), &say, d(2026, 11, 10));
    assert!(
        text.contains("Dienstag") && text.contains("November"),
        "{text}"
    );
    assert!(text.contains("2026"), "{text}");
    // the neutral names already write the ISO date: no second year
    let neutral = shown(&NeutralDateNames, &say, d(2026, 11, 10));
    assert_eq!(neutral.matches("2026").count(), 1, "{neutral}");
    assert_eq!(d(2026, 11, 10).to_string(), "2026-11-10");
}

#[test]
fn the_words_of_the_picker_are_in_both_catalogs() {
    for (tag, word) in [("en", "Choose a date"), ("de", "Datum wählen")] {
        let say = Chain::new(Arc::new(KeysAsText), &Locale::parse(tag).unwrap());
        assert_eq!(say.say("datepicker-open"), word);
        assert_eq!(say.shown("Tue", 2026), "Tue 2026");
    }
}

#[test]
fn the_head_of_the_month_says_the_month_in_the_language() {
    let _g = serial();
    for (tag, name) in [("de", "November 2026"), ("en", "November 2026")] {
        let locale = Locale::parse(tag).unwrap();
        let dir = DateDir::new(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../fs-components-mf2/tests/data/packed"),
        );
        let p = DatePicker::new(
            "dp",
            Some(d(2026, 11, 10)),
            None,
            Look::new(StyleId::Admin, false),
            Arc::new(KeysAsText),
            &locale,
            date_names(&dir, &locale),
            None,
        );
        p.popover().open();
        let tree = layout(p.build(), 600.0, 330.0);
        let head = texts_under(&tree, "cal-mini-title");
        assert!(head.iter().any(|t| t == name), "{tag}: {head:?}");
    }
}

#[test]
fn the_keyboard_goes_to_the_month_on_opening_and_to_the_field_after_a_choice() {
    let _g = serial();
    let log: Log = Log::default();
    let asked = Arc::clone(&log);
    let p = picker(Some(d(2026, 11, 10)), &Log::default()).focus_to(Arc::new(move |id: &str| {
        asked.lock().unwrap().push(id.to_owned());
    }));
    p.open();
    assert_eq!(heard(&log), ["cal-root"]);
    p.month().select_slot(Slot {
        day: d(2026, 12, 3),
        minute: None,
    });
    // closing asks for the trigger, the choice then for the first part of the field
    assert_eq!(heard(&log), ["cal-root", "dp-trigger", "dp-date-year"]);
}

#[test]
fn leap_day_is_a_date_only_in_a_leap_year() {
    assert_eq!(read_typed("2028-02-29"), Typed::Date(d(2028, 2, 29)));
    assert_eq!(read_typed("2027-02-29"), Typed::Partial);
}

#[test]
fn page_down_in_december_goes_to_january_of_the_next_year() {
    let _g = serial();
    let p = picker(Some(d(2026, 12, 15)), &Log::default());
    p.month().key(fs_components_widgets::Key::PageDown);
    assert_eq!(p.month().snapshot().anchor, d(2027, 1, 15));
    p.month().key(fs_components_widgets::Key::PageUp);
    assert_eq!(p.month().snapshot().anchor, d(2026, 12, 15));
}
