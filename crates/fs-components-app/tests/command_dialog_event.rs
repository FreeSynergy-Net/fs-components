//! The dialog of a new event (the main function of the calendar): six fields in a window of 1300 x 760 are all in view without scrolling
//! (title, the group "When" with start, end and all-day in ONE row, place, note) and the note lies inside the window; a start is two inputs (date, time). Pictures light and dark: `FS_COMP_SHOTS=<dir>` keeps them.
//!
//! Tests: layout and input like a window (the harness of the menus); pictures where there is a graphics adapter.
//!
//! Mutants (each makes a test here red): `dateTime` is drawn in seven parts again (`the_start_is_two_inputs_date_and_time`, and the height
//! of `every_field_of_an_event_is_in_view_without_scrolling`); the group "When" is a column again (`start_end_and_all_day_stand_in_one_row`).
#![allow(clippy::pedantic)]

#[path = "ask_common/mod.rs"]
mod ask_common;

use std::path::PathBuf;

use ask_common::menu_common::composed;
use ask_common::{Rig, rig};
use fs_components_form::ask::{AskField, AskGroup, AskItem, AskKind, CommandAsk};
use fs_components_form::form_write::WriteValue;
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;

const SIZE: (f32, f32) = (1300.0, 760.0);

fn field(name: &str, kind: AskKind, label: &str) -> AskItem {
    AskItem::Field(AskField::new(name, kind, label))
}

/// The ask of the host for a new event: six fields, the times in the group "When".
fn event_ask() -> CommandAsk {
    let mut start = AskField::new("start", AskKind::DateTime, "Start");
    start.default = vec![WriteValue::Time("2026-11-27T00:00:00".to_owned())];
    CommandAsk {
        title: "New event".to_owned(),
        items: vec![
            field("label", AskKind::Text, "Title"),
            AskItem::Group(AskGroup {
                title: "When".to_owned(),
                hint: None,
                items: vec![
                    AskItem::Field(start),
                    field("end", AskKind::DateTime, "End"),
                    field("all-day", AskKind::Flag, "All day"),
                ],
            }),
            field("place", AskKind::Text, "Place"),
            field("note", AskKind::Multiline, "Note"),
        ],
        confirm: None,
    }
}

fn inside(r: &Rig, id: &str) {
    // the buttons of the dialog stand below the body: what lies under their top edge is cut off by the scroll area
    let footer = r.h.bounds("ask-ok").1;
    let (x, y, w, h) = r.h.bounds(id);
    assert!(
        x >= 0.0 && y >= 0.0 && x + w <= SIZE.0 && y + h <= footer && w > 0.0 && h > 0.0,
        "{id} at {x},{y} {w}x{h} lies outside {SIZE:?}"
    );
}

#[test]
fn every_field_of_an_event_is_in_view_without_scrolling() {
    let r = rig(event_ask(), StyleId::Admin, false, SIZE);
    for id in [
        "ask-f-label-0",
        "ask-g1-f-start-0-date",
        "ask-g1-f-start-0-time",
        "ask-g1-f-end-0-date",
        "ask-g1-f-end-0-time",
        "ask-f-place-0",
        "ask-f-note-0-text",
    ] {
        inside(&r, id);
    }
}

#[test]
fn the_start_is_two_inputs_date_and_time() {
    let r = rig(event_ask(), StyleId::Admin, false, SIZE);
    assert!(r.h.has("ask-g1-f-start-0-date") && r.h.has("ask-g1-f-start-0-time"));
    assert!(!r.h.has("ask-g1-f-start-0-year") && !r.h.has("ask-g1-f-start-0-hour"));
}

#[test]
fn start_end_and_all_day_stand_in_one_row() {
    let r = rig(event_ask(), StyleId::Admin, false, SIZE);
    let top = |id: &str| r.h.bounds(id).1;
    let (a, b) = (top("ask-g1-f-start-0-date"), top("ask-g1-f-end-0-date"));
    assert!((a - b).abs() < 2.0, "start {a} and end {b} on one line");
    let (x1, x2) = (
        r.h.bounds("ask-g1-f-start-0-date").0,
        r.h.bounds("ask-g1-f-end-0-date").0,
    );
    assert!(x2 > x1 + 100.0, "end right of start");
    assert!(r.h.has("ask-g1-f-all-day-0-flag"));
}

#[test]
fn the_note_takes_text_and_lies_inside_the_window() {
    // PROVEN here: the note is in view with no scrolling and takes text. NOT proven: the keyboard way (Tab) to a text input. Tab reaches only
    // buttons and the switch, probably also in a real window, because `fields/src/view/input.rs` sets no `tabindex` (card in BERICHT.md).
    let mut r = rig(event_ask(), StyleId::Admin, false, SIZE);
    r.type_into("ask-f-note-0-text", "Bring tape");
    inside(&r, "ask-f-note-0-text");
    r.h.click("ask-ok");
    let sent = r.submitted();
    let note = sent[0]
        .iter()
        .find(|a| a.name == "note")
        .expect("the note is sent");
    assert_eq!(note.value, WriteValue::Text("Bring tape".to_owned()));
}

#[test]
fn a_typed_date_and_time_are_sent_as_one_local_date_time() {
    let mut r = rig(event_ask(), StyleId::Admin, false, SIZE);
    r.type_into("ask-f-label-0", "Poster");
    r.h.click("ask-g1-f-start-0-time");
    for _ in 0..5 {
        r.press(8); // Backspace: the time starts as 00:00
    }
    for ch in "10:00".chars() {
        r.h.tree
            .broadcast_text_input_event(ch, false, false, false, false);
        r.h.frame();
    }
    r.h.click("ask-ok");
    let sent = r.submitted();
    let start = sent[0].iter().find(|a| a.name == "start").unwrap();
    assert_eq!(
        start.value,
        WriteValue::Time("2026-11-27T10:00:00".to_owned())
    );
}

#[test]
fn pictures_light_and_dark() {
    for dark in [false, true] {
        let r = rig(event_ask(), StyleId::Admin, dark, SIZE);
        let dir = std::env::var_os("FS_COMP_SHOTS").map_or_else(
            || std::env::temp_dir().join(format!("fs-app-event-{}", std::process::id())),
            PathBuf::from,
        );
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("event-{}.png", if dark { "dark" } else { "light" }));
        let canvas = Canvas::new(SIZE.0 as u32, SIZE.1 as u32, r.h.app.styles());
        match draw_to_png(&canvas, |w, h| composed(&r.h.app, w, h), || {}, &path) {
            Err(RenderError::NoGraphics(why)) => eprintln!("skipped: {why}"),
            other => {
                other.unwrap();
                if std::env::var_os("FS_COMP_SHOTS").is_none() {
                    std::fs::remove_file(&path).unwrap();
                }
            }
        }
    }
}
