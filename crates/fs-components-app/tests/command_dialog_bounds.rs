//! The command dialog, bounds and clearing: a field keeps to the min/max of its field (numbers, whole numbers, text length), an edit sends
//! only the changed fields, a prefilled field the reader emptied goes as `WriteValue::Clear`.
//!
//! Tests: layout and input like a window (the harness of the menus); the host is recorded by `ask_common`.
//!
//! Mutants (each makes a test here red): the bounds of a whole number are not read (`a_whole_number_keeps_to_the_bounds_of_its_field`); an
//! emptied field goes as an empty text (`a_prefilled_field_the_reader_emptied_is_sent_as_clear`).
#![allow(clippy::assert_is_empty)]

#[path = "ask_common/mod.rs"]
mod ask_common;

use ask_common::rig;
use fs_components_form::ask::{AskField, AskItem, AskKind, CommandAsk};
use fs_components_form::form_write::WriteValue;
use fs_components_styles::StyleId;

const SIZE: (f32, f32) = (700.0, 800.0);

fn args(
    done: &[Vec<fs_components_form::form_write::WriteArg>],
    i: usize,
) -> Vec<(String, WriteValue)> {
    done[i]
        .iter()
        .map(|a| (a.name.clone(), a.value.clone()))
        .collect()
}

/// One bounded field of `kind` in a dialog of its own.
fn bounded(kind: AskKind, min: Option<f64>, max: Option<f64>) -> CommandAsk {
    CommandAsk {
        title: "Bounds".to_owned(),
        items: vec![AskItem::Field({
            let mut f = AskField::new("f", kind, "F");
            f.min = min;
            f.max = max;
            f
        })],
        confirm: None,
    }
}

#[test]
fn a_whole_number_keeps_to_the_bounds_of_its_field() {
    // priority 0..9 of a module parameter: an `Integer` with bounds
    let mut r = rig(
        bounded(AskKind::Integer, Some(0.0), Some(9.0)),
        StyleId::Admin,
        false,
        SIZE,
    );
    r.type_into("ask-f-f-0-number", "12");
    r.h.click("ask-ok");
    assert!(
        r.submitted().is_empty() && r.h.has("ask-f-f-problem"),
        "12 is over 9"
    );
}

#[test]
fn a_whole_number_inside_the_bounds_is_sent() {
    let mut r = rig(
        bounded(AskKind::Integer, Some(0.0), Some(9.0)),
        StyleId::Admin,
        false,
        SIZE,
    );
    r.type_into("ask-f-f-0-number", "5");
    r.h.click("ask-ok");
    assert_eq!(r.submitted().len(), 1, "5 is inside 0..9");
}

#[test]
fn a_text_keeps_to_its_length_bounds() {
    let mut r = rig(
        bounded(AskKind::Text, Some(2.0), Some(4.0)),
        StyleId::Admin,
        false,
        SIZE,
    );
    r.type_into("ask-f-f-0", "abcdef");
    r.h.click("ask-ok");
    assert!(
        r.submitted().is_empty() && r.h.has("ask-f-f-problem"),
        "six characters are over 4"
    );
}

#[test]
fn a_prefilled_field_the_reader_emptied_is_sent_as_clear() {
    // an optional field with a value; the reader takes it away: the host must hear "no value any more", for any kind
    let ask = CommandAsk {
        title: "Edit".to_owned(),
        items: vec![AskItem::Field({
            let mut f = AskField::new("note", AskKind::Text, "Note");
            f.values = vec![WriteValue::Text("a note".to_owned())];
            f
        })],
        confirm: None,
    };
    let mut r = rig(ask, StyleId::Admin, false, SIZE);
    r.h.click("ask-f-note-0");
    for _ in 0.."a note".len() {
        r.press(8); // Backspace
    }
    r.h.click("ask-ok");
    let sent = args(&r.submitted(), 0);
    assert_eq!(
        sent,
        vec![("note".to_owned(), WriteValue::Clear)],
        "{sent:?}"
    );
}
