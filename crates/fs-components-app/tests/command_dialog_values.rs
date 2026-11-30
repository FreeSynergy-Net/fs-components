//! The command dialog, values side: a locked field, repeating values, prefilled values, numbers, Enter, the confirmation, a person.
//!
//! Tests: layout and input like a window (the harness of the menus); the host is recorded by `ask_common`.
#![allow(clippy::assert_is_empty)]

#[path = "ask_common/mod.rs"]
mod ask_common;

use std::sync::Arc;

use ask_common::menu_common::{ENTER, ESCAPE};
use ask_common::{
    create_person, create_person_filled, delete_person, edit_person, nested, rig, rig_with,
};
use fs_components_form::ask::{AskField, AskItem, AskKind, AskRefused, CommandAsk};
use fs_components_form::form_write::WriteValue;
use fs_components_styles::StyleId;
use fs_components_widgets::person_picker::{Candidate, FakeSource, PersonRef};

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

fn text(v: &str) -> WriteValue {
    WriteValue::Text(v.to_owned())
}

#[test]
fn a_locked_field_is_drawn_with_its_reason_and_never_written() {
    let mut r = rig(edit_person(), StyleId::Admin, false, SIZE);
    assert!(
        r.h.has("ask-f-account-problem"),
        "the reason of the lock is at the field"
    );
    assert!(
        !r.h.has("ask-f-account-0-local") && !r.h.has("ask-f-account-0"),
        "no input to type into"
    );
    r.type_into("ask-f-name-0", "!");
    r.h.click("ask-ok");
    let sent = args(&r.submitted(), 0);
    assert_eq!(
        sent.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
        ["name"],
        "only the changed field goes; the locked one never does"
    );
}

#[test]
fn a_field_that_repeats_adds_and_removes_values_and_sends_one_argument_each() {
    let mut r = rig(create_person(), StyleId::Admin, false, SIZE);
    assert!(r.h.has("ask-f-email-0-local") && !r.h.has("ask-f-email-1-local"));
    assert!(
        !r.h.has("ask-f-email-remove-0"),
        "a single value has nothing to remove"
    );
    r.type_into("ask-f-name-0", "Ada");
    r.type_into("ask-f-email-0-local", "ada@example.org");
    r.h.click("ask-f-email-add");
    assert!(r.h.has("ask-f-email-1-local"), "one more value");
    r.type_into("ask-f-email-1-local", "ada@work.example");
    r.h.click("ask-ok");
    let sent = args(&r.submitted(), 0);
    assert_eq!(
        sent,
        vec![
            ("name".to_owned(), text("Ada")),
            ("email".to_owned(), text("ada@example.org")),
            ("email".to_owned(), text("ada@work.example")),
        ]
    );
}

#[test]
fn removing_a_value_takes_that_input_away() {
    let mut r = rig(create_person_filled(), StyleId::Admin, false, SIZE);
    assert!(r.h.has("ask-f-email-1-local") && r.h.has("ask-f-email-remove-0"));
    r.h.click("ask-f-email-remove-0");
    assert!(
        !r.h.has("ask-f-email-0-local") && r.h.has("ask-f-email-1-local"),
        "the first input is gone, the second stays"
    );
    r.h.click("ask-ok");
    let sent = args(&r.submitted(), 0);
    assert!(sent.contains(&("email".to_owned(), text("ada.lovelace@analytical.example"))));
    assert!(!sent.contains(&("email".to_owned(), text("ada@example.org"))));
}

#[test]
fn an_edit_nobody_changed_closes_without_writing() {
    // decided: nothing changed = nothing to send, so the dialog closes and the host is not called
    let mut r = rig(create_person_filled(), StyleId::Admin, false, SIZE);
    r.h.click("ask-ok");
    r.h.settle();
    assert!(r.submitted().is_empty(), "no call of the host");
    assert!(!r.h.has("ask-ok"), "the dialog is closed");
}

#[test]
fn only_the_changed_field_of_an_edit_is_sent() {
    let mut r = rig(create_person_filled(), StyleId::Admin, false, SIZE);
    r.type_into("ask-f-name-0", "!");
    r.h.click("ask-ok");
    let sent = args(&r.submitted(), 0);
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0].0, "name");
}

#[test]
fn a_number_that_is_no_number_is_refused_at_its_field() {
    let ask = CommandAsk {
        title: "Number".to_owned(),
        items: vec![AskItem::Field(AskField {
            min: Some(0.0),
            max: Some(10.0),
            ..AskField::new("size", AskKind::Number, "Size")
        })],
        confirm: None,
    };
    let mut r = rig(ask, StyleId::Admin, false, SIZE);
    r.type_into("ask-f-size-0", "abc");
    r.h.click("ask-ok");
    assert!(r.submitted().is_empty() && r.h.has("ask-f-size-problem"));
}

#[test]
fn enter_does_not_save_while_a_many_line_field_is_there() {
    let mut r = rig(create_person_filled(), StyleId::Admin, false, SIZE);
    r.press(ENTER);
    assert!(
        r.submitted().is_empty(),
        "Enter belongs to the many-line note"
    );
}

#[test]
fn the_confirmation_is_danger_and_enter_alone_does_nothing() {
    let mut r = rig(delete_person(), StyleId::Admin, false, SIZE);
    assert!(r.h.has("ask") && r.h.has("ask-ok"));
    r.press(ENTER);
    assert!(
        r.submitted().is_empty(),
        "a destructive question never answers to Enter alone"
    );
    r.h.click("ask-ok");
    r.h.settle();
    assert_eq!(r.submitted().len(), 1);
    assert!(
        r.submitted()[0].is_empty(),
        "a confirmation carries no values"
    );
    assert!(!r.h.has("ask"));
    assert_eq!(r.focused(), vec!["row-1".to_owned()]);
}

#[test]
fn a_refused_deletion_stays_open_and_says_why() {
    let mut r = rig(delete_person(), StyleId::Admin, false, SIZE);
    *r.host.refuse.lock().unwrap() = Some(AskRefused {
        field: None,
        reason: "no-right".to_owned(),
    });
    r.h.click("ask-ok");
    assert!(r.h.has("ask"), "refused: still open");
    assert!(r.submitted().is_empty() && r.focused().is_empty());
}

#[test]
fn a_new_question_closes_the_old_one() {
    let mut r = rig(create_person(), StyleId::Admin, false, SIZE);
    assert!(fs_components_app::ask_open());
    r.open(delete_person(), StyleId::Admin, false, None);
    assert!(
        r.h.has("ask-ok") && !r.h.has("ask-f-name-0"),
        "only the second question is there"
    );
}

#[test]
fn a_person_is_chosen_through_the_picker_and_sent_as_its_reference() {
    let source = FakeSource::new(vec![
        Candidate::new(PersonRef::new("p1")).named("Grace Hopper"),
        Candidate::new(PersonRef::new("p2")).named("Alan Turing"),
    ]);
    let ask = CommandAsk {
        title: "Assign".to_owned(),
        items: vec![AskItem::Field(AskField::new(
            "who",
            AskKind::Person,
            "Assignee",
        ))],
        confirm: None,
    };
    let mut r = rig_with(ask, StyleId::Admin, false, SIZE, Some(Arc::new(source)));
    assert!(!r.h.has("ask-f-who-0-picker"), "closed until asked");
    r.h.click("ask-f-who-0-choose");
    assert!(r.h.has("ask-f-who-0-picker"));
    r.h.click("ask-f-who-0-picker-pick-p1");
    r.h.click("ask-f-who-0-picker-confirm");
    assert!(!r.h.has("ask-f-who-0-picker"), "folded away again");
    r.h.click("ask-ok");
    assert_eq!(
        args(&r.submitted(), 0),
        vec![("who".to_owned(), text("p1"))]
    );
}

#[test]
fn the_words_have_a_german_twin_for_every_english_one() {
    assert_eq!(
        fs_components_mf2::check_pairs(fs_components_app::ASK_TEXTS),
        Vec::<String>::new()
    );
}

#[test]
fn enter_saves_when_the_keyboard_is_in_a_field_and_no_note_needs_it() {
    let mut r = rig(nested(), StyleId::Admin, false, SIZE);
    r.type_into("ask-g0-f-a-0", "x");
    r.press(ENTER);
    r.h.settle();
    assert_eq!(args(&r.submitted(), 0), vec![("a".to_owned(), text("x"))]);
}

#[test]
fn escape_that_reaches_only_the_overlay_leaves_once_too() {
    let mut r = rig(create_person(), StyleId::Admin, false, SIZE);
    r.h.key(ESCAPE);
    r.h.settle();
    assert_eq!(r.cancelled(), 1);
    assert!(!r.h.has("ask"));
    assert_eq!(r.focused(), vec!["row-1".to_owned()]);
}

/// One bounded field of `kind` in a dialog of its own.
fn bounded(kind: AskKind, min: Option<f64>, max: Option<f64>) -> CommandAsk {
    CommandAsk {
        title: "Bounds".to_owned(),
        items: vec![AskItem::Field(AskField {
            min,
            max,
            ..AskField::new("f", kind, "F")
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
        items: vec![AskItem::Field(AskField {
            values: vec![WriteValue::Text("a note".to_owned())],
            ..AskField::new("note", AskKind::Text, "Note")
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
