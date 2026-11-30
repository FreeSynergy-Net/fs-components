//! The command dialog in a window with the real overlay stack: nested groups, required fields, a refusal that keeps it open at the right
//! field, Escape.
//!
//! Tests: layout and input like a window (the harness of the menus); the host is recorded by `ask_common`.
#![allow(clippy::assert_is_empty)]

#[path = "ask_common/mod.rs"]
mod ask_common;

use ask_common::menu_common::ESCAPE;
use ask_common::{create_person, nested, rig};
use fs_components_form::ask::AskRefused;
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

fn text(v: &str) -> WriteValue {
    WriteValue::Text(v.to_owned())
}

#[test]
fn groups_nest_with_title_and_hint() {
    let r = rig(nested(), StyleId::Admin, false, SIZE);
    assert!(
        r.h.has("ask-g0") && r.h.has("ask-g0-title"),
        "outer group with its title"
    );
    assert!(
        r.h.has("ask-g0-g1") && r.h.has("ask-g0-g1-title"),
        "inner group with its title"
    );
    assert_eq!(r.h.attr("ask-g0-g1", "role").as_deref(), Some("group"));
    let (ox, oy, ow, oh) = r.h.bounds("ask-g0");
    let (ix, iy, iw, ih) = r.h.bounds("ask-g0-g1");
    assert!(
        ix >= ox && iy >= oy && ix + iw <= ox + ow + 0.5 && iy + ih <= oy + oh + 0.5,
        "inner lies inside outer"
    );
    assert!(
        r.h.has("ask-g0-f-a-0") && r.h.has("ask-g0-g1-f-b-0"),
        "the fields of both levels"
    );
}

#[test]
fn a_required_field_left_empty_refuses_to_save_and_says_which() {
    let mut r = rig(create_person(), StyleId::Admin, false, SIZE);
    assert!(!r.h.has("ask-f-name-problem"), "no complaint before a try");
    r.h.click("ask-ok");
    assert!(r.submitted().is_empty(), "nothing is sent");
    assert!(r.h.has("ask"), "the dialog stays");
    assert!(
        r.h.has("ask-f-name-problem"),
        "the sentence stands at the field"
    );
    assert!(!r.h.has("ask-f-phone-problem"), "no other field complains");
    r.type_into("ask-f-name-0", "Ada");
    r.h.click("ask-ok");
    assert_eq!(r.submitted().len(), 1);
    assert_eq!(
        args(&r.submitted(), 0),
        vec![("name".to_owned(), text("Ada"))]
    );
}

#[test]
fn a_refusal_keeps_the_dialog_open_with_the_reason_at_the_right_field() {
    let mut r = rig(create_person(), StyleId::Admin, false, SIZE);
    *r.host.refuse.lock().unwrap() = Some(AskRefused {
        field: Some("name".to_owned()),
        reason: "name-taken".to_owned(),
    });
    r.type_into("ask-f-name-0", "Ada");
    r.h.click("ask-ok");
    assert!(r.h.has("ask"), "the dialog is still open after a refusal");
    assert!(r.h.has("ask-f-name-problem"), "the reason is at the name");
    assert!(
        !r.h.has("ask-f-email-problem") && !r.h.has("ask-f-note-problem"),
        "not at another field"
    );
    assert!(
        !r.h.has("ask-f-phone-problem") && !r.h.has("ask-general"),
        "nowhere else"
    );
    assert_eq!(r.cancelled(), 0);
    assert!(r.focused().is_empty(), "the keyboard is not given back yet");
    assert!(r.submitted().is_empty());
    // The input is kept: the host takes it the next time.
    *r.host.refuse.lock().unwrap() = None;
    r.h.click("ask-ok");
    r.h.settle();
    assert_eq!(
        args(&r.submitted(), 0),
        vec![("name".to_owned(), text("Ada"))]
    );
    assert!(!r.h.has("ask"), "an accepted submit closes it");
    assert_eq!(
        r.focused(),
        vec!["row-1".to_owned()],
        "the keyboard goes back to the row"
    );
}

#[test]
fn a_refusal_without_a_field_is_said_for_the_whole_dialog() {
    let mut r = rig(create_person(), StyleId::Admin, false, SIZE);
    *r.host.refuse.lock().unwrap() = Some(AskRefused {
        field: None,
        reason: "no-right".to_owned(),
    });
    r.type_into("ask-f-name-0", "Ada");
    r.h.click("ask-ok");
    assert!(r.h.has("ask") && r.h.has("ask-general"));
    assert!(!r.h.has("ask-f-name-problem"));
}

#[test]
fn a_refusal_naming_no_field_of_the_dialog_is_said_for_the_whole() {
    let mut r = rig(create_person(), StyleId::Admin, false, SIZE);
    *r.host.refuse.lock().unwrap() = Some(AskRefused {
        field: Some("nope".to_owned()),
        reason: "no-right".to_owned(),
    });
    r.type_into("ask-f-name-0", "Ada");
    r.h.click("ask-ok");
    assert!(r.h.has("ask-general"));
}

#[test]
fn escape_leaves_without_writing_and_gives_the_keyboard_back() {
    let mut r = rig(create_person(), StyleId::Admin, false, SIZE);
    r.type_into("ask-f-name-0", "Ada");
    r.press(ESCAPE);
    r.h.settle();
    assert_eq!(r.cancelled(), 1, "the host is told once");
    assert!(r.submitted().is_empty());
    assert!(!r.h.has("ask"));
    assert_eq!(r.focused(), vec!["row-1".to_owned()]);
}

#[test]
fn the_cancel_button_leaves_the_same_way() {
    let mut r = rig(create_person(), StyleId::Admin, false, SIZE);
    r.h.click("ask-cancel");
    r.h.settle();
    assert_eq!(r.cancelled(), 1);
    assert!(!r.h.has("ask"));
    assert_eq!(r.focused(), vec!["row-1".to_owned()]);
}
