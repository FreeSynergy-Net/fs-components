//! Pattern: none (tests) — the time picker: what typing, the keys and the list do to the time; what the host hears; the words.
//!
//! The time goes out as the stored text `HH:MM` (24 hours); the list has 96 entries, `00:00` to `23:45`.
#![allow(clippy::pedantic)]

#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod ui;

use std::sync::{Arc, Mutex};

use fs_components_calendar_grid::TimePicker;
use fs_components_calendar_grid::texts::Chain;
use fs_components_calendar_grid::timepicker::{
    ENTRIES, Typed, entry, format, nearest, read_typed, step_from,
};
use fs_components_fields::{KeysAsText, Look};
use fs_components_styles::StyleId;
use fs_components_words::Locale;
use ui::{Input, attr, frame, layout, serial};

type Log = Arc<Mutex<Vec<String>>>;

fn picker(value: Option<u16>, log: &Log) -> TimePicker {
    let log = Arc::clone(log);
    TimePicker::new(
        "tp",
        value,
        Look::new(StyleId::Admin, false),
        Arc::new(KeysAsText),
        &Locale::english(),
        Some(Arc::new(move |t: &str| {
            log.lock().unwrap().push(t.to_owned())
        })),
    )
}

fn heard(log: &Log) -> Vec<String> {
    log.lock().unwrap().clone()
}

#[test]
fn typed_text_is_read_as_a_time_nothing_or_not_yet() {
    assert_eq!(read_typed("14:30"), Typed::Time(14 * 60 + 30));
    assert_eq!(read_typed("9:05"), Typed::Time(9 * 60 + 5));
    assert_eq!(read_typed(" 07:00 "), Typed::Time(7 * 60));
    assert_eq!(read_typed(" "), Typed::Empty);
    assert_eq!(read_typed(""), Typed::Empty);
    for bad in [
        "14", "14:", "14:3", "14:300", "1:2:3", "a:bc", "9:5", "-1:00", "14.30",
    ] {
        assert_eq!(read_typed(bad), Typed::Partial, "{bad}");
    }
}

#[test]
fn midnight_is_a_time_and_24_00_is_none() {
    assert_eq!(read_typed("00:00"), Typed::Time(0));
    assert_eq!(read_typed("0:00"), Typed::Time(0));
    assert_eq!(read_typed("23:59"), Typed::Time(23 * 60 + 59));
    assert_eq!(read_typed("24:00"), Typed::Partial);
    assert_eq!(read_typed("12:60"), Typed::Partial);
    assert_eq!(read_typed("99:99"), Typed::Partial);
}

#[test]
fn the_list_is_96_entries_from_midnight_to_a_quarter_to_midnight() {
    assert_eq!(ENTRIES, 96);
    assert_eq!(format(entry(0)), "00:00");
    assert_eq!(format(entry(1)), "00:15");
    assert_eq!(format(entry(95)), "23:45");
    assert_eq!(format(entry(500)), "23:45");
    assert_eq!(format(0), "00:00");
    assert_eq!(format(9 * 60 + 5), "09:05");
}

#[test]
fn the_nearest_entry_rounds_half_up_and_stops_at_the_end() {
    assert_eq!(nearest(0), 0);
    assert_eq!(nearest(7), 0);
    assert_eq!(nearest(8), 1); // 00:08 is nearer to 00:15
    assert_eq!(format(entry(nearest(14 * 60 + 29))), "14:30");
    assert_eq!(format(entry(nearest(14 * 60 + 52))), "14:45");
    assert_eq!(format(entry(nearest(14 * 60 + 53))), "15:00");
    assert_eq!(nearest(23 * 60 + 45), 95);
    assert_eq!(nearest(23 * 60 + 59), 95, "23:59 does not wrap to midnight");
}

#[test]
fn the_arrows_do_not_wrap_at_either_end() {
    assert_eq!(step_from(Some(0), None, -1), 0);
    assert_eq!(step_from(Some(95), None, 1), 95);
    assert_eq!(step_from(Some(10), None, 1), 11);
    assert_eq!(
        step_from(None, Some(14 * 60 + 29), 1),
        nearest(14 * 60 + 29)
    );
    assert_eq!(step_from(None, None, 1), 0);
    assert_eq!(step_from(None, None, -1), 95);
}

#[test]
fn typing_chooses_a_time_that_exists_and_the_list_marks_the_nearest() {
    let _g = serial();
    let log: Log = Log::default();
    let p = picker(None, &log);
    p.typed("14:37");
    assert_eq!(p.value(), Some(14 * 60 + 37));
    assert_eq!(p.marked(), Some(14 * 60 + 30), "14:37 is nearer to 14:30");
    p.typed("9:05");
    assert_eq!(p.text(), "09:05");
    assert_eq!(p.marked(), Some(9 * 60));
    p.typed("24:00"); // never a time: nothing changes, nothing is said
    p.typed("14:");
    assert_eq!(p.value(), Some(9 * 60 + 5));
    p.typed("");
    assert_eq!(p.value(), None);
    assert_eq!(p.marked(), None);
    assert_eq!(heard(&log), ["14:37", "09:05", ""]);
}

#[test]
fn midnight_and_the_end_of_the_list_can_be_typed() {
    let _g = serial();
    let log: Log = Log::default();
    let p = picker(None, &log);
    p.typed("00:00");
    assert_eq!(p.value(), Some(0));
    assert_eq!(p.marked(), Some(0));
    p.typed("23:45");
    assert_eq!(p.marked(), Some(23 * 60 + 45));
    p.typed("23:59");
    assert_eq!(p.marked(), Some(23 * 60 + 45), "the list ends at 23:45");
    assert_eq!(heard(&log), ["00:00", "23:45", "23:59"]);
}

#[test]
fn an_arrow_opens_the_list_moves_the_mark_and_chooses_nothing() {
    let _g = serial();
    let log: Log = Log::default();
    let p = picker(Some(10 * 60), &log);
    assert!(!p.popover().is_open());
    p.step(1); // the first press stands on the entry of the value, one further
    assert!(p.popover().is_open());
    assert_eq!(p.marked(), Some(10 * 60 + 15));
    p.step(-1);
    p.step(-1);
    assert_eq!(p.marked(), Some(9 * 60 + 45));
    assert!(heard(&log).is_empty(), "walking chooses nothing");
    p.choose_marked();
    assert_eq!(p.value(), Some(9 * 60 + 45));
    assert_eq!(p.text(), "09:45");
    assert!(!p.popover().is_open());
    assert_eq!(heard(&log), ["09:45"]);
}

#[test]
fn the_keys_of_the_list_walk_and_enter_chooses() {
    let _g = serial();
    let log: Log = Log::default();
    let p = picker(Some(23 * 60 + 30), &log);
    p.popover().open();
    let mut tree = layout(p.build(), 360.0, 320.0);
    let mut input = Input::new();
    input.focus(&tree, "tp-list");
    input.key(&mut tree, 40); // down: 23:30 is the entry, one further
    input.key(&mut tree, 40);
    input.key(&mut tree, 40); // at the end: it stays at 23:45
    frame(&mut tree, 360.0, 320.0);
    assert_eq!(p.marked(), Some(23 * 60 + 45));
    assert!(heard(&log).is_empty());
    input.key(&mut tree, 13);
    assert_eq!(p.value(), Some(23 * 60 + 45));
    assert_eq!(heard(&log), ["23:45"]);
}

#[test]
fn escape_closes_the_list_and_keeps_the_time() {
    let _g = serial();
    let log: Log = Log::default();
    let p = picker(Some(8 * 60), &log);
    p.popover().open();
    let mut tree = layout(p.build(), 360.0, 320.0);
    let mut input = Input::new();
    input.focus(&tree, "tp-list");
    input.key(&mut tree, 40);
    input.key(&mut tree, 27);
    assert!(!p.popover().is_open());
    assert_eq!(p.value(), Some(8 * 60));
    assert!(heard(&log).is_empty());
}

#[test]
fn the_list_has_96_options_and_tells_the_chosen_and_the_marked() {
    let _g = serial();
    let log: Log = Log::default();
    let p = picker(Some(14 * 60 + 30), &log);
    p.popover().open();
    let tree = layout(p.build(), 360.0, 320.0);
    assert_eq!(
        attr(&tree, "tp-opt-1430", "aria-selected").as_deref(),
        Some("true")
    );
    assert_eq!(
        attr(&tree, "tp-opt-1445", "aria-selected").as_deref(),
        Some("false")
    );
    assert_eq!(attr(&tree, "tp-list", "role").as_deref(), Some("listbox"));
    for id in ["tp-opt-0000", "tp-opt-2345"] {
        assert_eq!(attr(&tree, id, "role").as_deref(), Some("option"), "{id}");
    }
}

#[test]
fn the_keyboard_goes_where_the_host_is_asked() {
    let _g = serial();
    let asked = Arc::new(Mutex::new(Vec::<String>::new()));
    let rec = Arc::clone(&asked);
    let p = picker(Some(8 * 60), &Log::default()).focus_to(Arc::new(move |to: &str| {
        rec.lock().unwrap().push(to.to_owned());
    }));
    p.open();
    assert_eq!(*asked.lock().unwrap(), ["tp-list"]);
    p.step(1);
    p.choose_marked();
    assert_eq!(
        asked.lock().unwrap().last().map(String::as_str),
        Some("tp-time")
    );
}

#[test]
fn the_words_of_the_picker_are_in_both_catalogs() {
    for (tag, open, list) in [
        ("en", "Choose a time", "Times"),
        ("de", "Uhrzeit wählen", "Uhrzeiten"),
    ] {
        let say = Chain::new(Arc::new(KeysAsText), &Locale::parse(tag).unwrap());
        assert_eq!(say.say("timepicker-open"), open);
        assert_eq!(say.say("timepicker-list"), list);
        assert_eq!(say.say("timepicker-hint"), "HH:MM");
    }
}

#[test]
fn the_list_scrolls_to_the_marked_time_and_stops_at_the_ends() {
    let _g = serial();
    // entry height 28, list height 224: the marked entry stands in the middle, as far as the list goes
    for (minute, want) in [
        (0_u16, 0.0_f32),
        (14 * 60 + 30, 58.0 * 28.0 - 98.0),
        (23 * 60 + 45, 96.0 * 28.0 - 224.0),
    ] {
        let p = picker(Some(minute), &Log::default());
        p.popover().open();
        let mut tree = layout(p.build(), 460.0, 330.0);
        tree.process_pending_scroll_refs();
        frame(&mut tree, 460.0, 330.0);
        let node = tree
            .query_by_id("tp-scroll")
            .expect("the scroll of the list");
        let shown = -tree.get_scroll_offset(node).1;
        assert!((shown - want).abs() < 1.0, "{minute}: {shown}");
    }
}

#[test]
fn enter_keeps_the_typed_time_unless_an_arrow_moved_the_mark() {
    let _g = serial();
    let log: Log = Log::default();
    let p = picker(None, &log);
    p.popover().open();
    p.typed("10:07");
    p.choose_marked(); // Enter: the typed time stands, it is not rounded to 10:00
    assert_eq!(p.value(), Some(10 * 60 + 7));
    assert_eq!(p.text(), "10:07");
    assert!(!p.popover().is_open());
    assert_eq!(heard(&log), ["10:07"]);
    p.popover().open();
    p.typed("10:07");
    p.step(1); // the mark is walked: 10:07 marks 10:00, one further is 10:15
    p.choose_marked();
    assert_eq!(p.value(), Some(10 * 60 + 15));
    assert_eq!(heard(&log), ["10:07", "10:07", "10:15"]);
    p.popover().open();
    p.step(-1);
    p.typed("11:11"); // typing after the walk: the typed time stands again
    p.choose_marked();
    assert_eq!(p.value(), Some(11 * 60 + 11));
}
