//! The command dialog, A5: a prefilled date or person the reader took away goes as `WriteValue::Clear`; the compound fields (e-mail,
//! address) keep room for what they show; a question belongs to its window.
//!
//! Tests: layout and input like a window (the harness of the menus); the host is recorded by `ask_common`.
//!
//! Mutants (each makes a test here red): `ValueInput::is_blank` answers false for a date (`a_prefilled_date_the_reader_emptied_is_sent_as_clear`);
//! the "remove" button of a person does nothing (`a_chosen_person_can_be_taken_away_and_goes_as_clear`); the weights of the address segments
//! or the width of the dialog go back to the old values (`the_parts_of_an_address_and_an_email_keep_their_room`); the open question is a
//! global again (`a_question_in_one_window_leaves_the_question_of_another`: the dialog of the first window must stay on the screen).
#![allow(clippy::assert_is_empty)]

#[path = "ask_common/mod.rs"]
mod ask_common;

use std::sync::Arc;

use ask_common::{create_person_filled, rig, rig_with};
use fs_components_app::{AskEnv, AskSlot, AskWords, open_ask};
use fs_components_fields::Look;
use fs_components_form::ask::{AskField, AskItem, AskKind, CommandAsk};
use fs_components_form::form_write::WriteValue;
use fs_components_form::overlays::AskRequest;
use fs_components_styles::StyleId;
use fs_components_widgets::person_picker::{Candidate, FakeSource, PersonRef};

const SIZE: (f32, f32) = (700.0, 900.0);
const BACKSPACE: u32 = 8;

fn edit(field: AskField) -> CommandAsk {
    CommandAsk {
        title: "Edit".to_owned(),
        items: vec![AskItem::Field(field)],
        confirm: None,
    }
}

#[test]
fn a_prefilled_date_the_reader_emptied_is_sent_as_clear() {
    let ask = edit({
        let mut f = AskField::new("due", AskKind::Date, "Due");
        f.values = vec![WriteValue::Time("2026-05-01".to_owned())];
        f
    });
    let mut r = rig(ask, StyleId::Admin, false, SIZE);
    for (part, length) in [("day", 2), ("month", 2), ("year", 4)] {
        // one click per key: the segment redraws the dialog after a change and the keyboard stays where the click put it
        for _ in 0..length {
            r.h.click(&format!("ask-f-due-0-{part}"));
            r.press(BACKSPACE);
        }
    }
    r.h.click("ask-ok");
    let sent: Vec<_> = r.submitted().remove(0);
    assert_eq!(
        sent.len(),
        1,
        "{:?}",
        sent.iter().map(|a| &a.name).collect::<Vec<_>>()
    );
    assert_eq!(sent[0].name, "due");
    assert_eq!(sent[0].value, WriteValue::Clear);
}

#[test]
fn a_chosen_person_can_be_taken_away_and_goes_as_clear() {
    let source = FakeSource::new(vec![
        Candidate::new(PersonRef::new("p1")).named("Grace Hopper"),
    ]);
    let ask = edit({
        let mut f = AskField::new("who", AskKind::Person, "Assignee");
        f.values = vec![WriteValue::Text("p1".to_owned())];
        f
    });
    let mut r = rig_with(ask, StyleId::Admin, false, SIZE, Some(Arc::new(source)));
    assert!(
        r.h.has("ask-f-who-0-remove"),
        "somebody is chosen: the button is there"
    );
    r.h.click("ask-f-who-0-remove");
    assert!(
        !r.h.has("ask-f-who-0-remove"),
        "nobody is chosen: no button"
    );
    r.h.click("ask-ok");
    let sent: Vec<_> = r.submitted().remove(0);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].value, WriteValue::Clear, "{:?}", sent[0].value);
}

#[test]
fn nobody_chosen_has_no_remove_button() {
    let source = FakeSource::new(vec![]);
    let ask = edit(AskField::new("who", AskKind::Person, "Assignee"));
    let r = rig_with(ask, StyleId::Admin, false, SIZE, Some(Arc::new(source)));
    assert!(!r.h.has("ask-f-who-0-remove"));
}

#[test]
fn the_parts_of_an_address_and_an_email_keep_their_room() {
    // the old dialog (460 px, the postcode weighing 2 of 19) cut "ple.org" and "Postal code" at 40 to 60 px
    let ask = CommandAsk {
        title: "Person".to_owned(),
        items: vec![
            AskItem::Field(AskField::new("email", AskKind::Email, "E-mail")),
            AskItem::Field(AskField::new("address", AskKind::Address, "Address")),
        ],
        confirm: None,
    };
    for style in [StyleId::Admin, StyleId::Simple] {
        let r = rig(ask.clone(), style, false, SIZE);
        for part in ["street", "postcode", "region", "country", "locality"] {
            let (_, _, w, _) = r.h.bounds(&format!("ask-f-address-0-{part}"));
            assert!(
                w >= 85.0,
                "{style:?} {part} is {w} px wide: its word does not fit"
            );
        }
        for part in ["local", "domain"] {
            let (_, _, w, _) = r.h.bounds(&format!("ask-f-email-0-{part}"));
            assert!(w >= 120.0, "{part} is {w} px wide: an address does not fit");
        }
    }
}

#[test]
fn a_question_in_one_window_leaves_the_question_of_another() {
    let mut r = rig(create_person_filled(), StyleId::Admin, false, SIZE);
    assert!(r.slot.is_open());
    let other = AskSlot::default();
    let env = AskEnv::new(Look::new(StyleId::Admin, false)).words(AskWords::default());
    let req = AskRequest {
        origin: "x".to_owned(),
        ask: edit(AskField::new("n", AskKind::Text, "N")),
        on_submit: Arc::new(|_| Ok(())),
        on_cancel: Arc::new(|| {}),
    };
    let focus: fs_components_widgets::focus::FocusTo = Arc::new(|_: &str| {});
    open_ask(&req, &env, &focus, &other);
    r.h.rebuild();
    r.h.settle();
    assert!(
        r.h.has("ask-f-name-0"),
        "the dialog of the first window is still OPEN (not only its slot)"
    );
    assert!(other.is_open(), "the second window has its question");
    assert!(r.slot.is_open(), "the first window still has its own");
    other.close();
    r.slot.close();
    assert!(!r.slot.is_open() && !other.is_open());
}

#[test]
fn the_switch_of_a_yes_no_field_says_the_word_of_the_field_not_the_key_of_the_kind() {
    // the host has no sentence for `label.flag.flag`: the dialog must not ask it (M7: the special case in `quiet` is gone -> red)
    let asked: Arc<std::sync::Mutex<Vec<String>>> = Arc::default();
    let seen = Arc::clone(&asked);
    let r = rig(
        edit(AskField::new("all-day", AskKind::Flag, "All day")),
        StyleId::Admin,
        false,
        SIZE,
    );
    let env = AskEnv::new(Look::new(StyleId::Admin, false)).say(Arc::new(move |k: &str| {
        seen.lock().unwrap().push(k.to_owned());
        k.to_owned()
    }));
    let req = AskRequest {
        origin: "x".to_owned(),
        ask: edit(AskField::new("all-day", AskKind::Flag, "All day")),
        on_submit: Arc::new(|_| Ok(())),
        on_cancel: Arc::new(|| {}),
    };
    let focus: fs_components_widgets::focus::FocusTo = Arc::new(|_: &str| {});
    let other = AskSlot::default();
    open_ask(&req, &env, &focus, &other);
    let mut r = r;
    r.h.rebuild();
    r.h.settle();
    let keys = asked.lock().unwrap().clone();
    assert!(
        !keys.iter().any(|k| k == "label.flag.flag"),
        "the key of the kind was asked of the host: {keys:?}"
    );
    other.close();
}
