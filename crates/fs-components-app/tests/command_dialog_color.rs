//! The colour field of the command dialog (`AskKind::Color`): the default palette, the palette a module declares, a value kept
//! that is no chip of the palette, the keyboard, and nothing chosen.
//!
//! Tests: layout and input like a window (the harness of the menus); the host is recorded by `ask_common`.

#[path = "ask_common/mod.rs"]
mod ask_common;

use ask_common::rig;
use fs_components_form::ask::{AskField, AskItem, AskKind, CommandAsk};
use fs_components_form::form_write::WriteValue;
use fs_components_styles::StyleId;

const SIZE: (f32, f32) = (700.0, 500.0);

fn calendar(palette: Vec<(String, String)>, value: Option<&str>) -> CommandAsk {
    let mut title = AskField::new("title", AskKind::Text, "Title");
    title.required = true;
    let mut color = AskField::new("color", AskKind::Color { palette }, "Colour");
    color.values = value
        .map(|v| WriteValue::Text(v.to_owned()))
        .into_iter()
        .collect();
    CommandAsk {
        title: "New calendar".to_owned(),
        items: vec![AskItem::Field(title), AskItem::Field(color)],
        confirm: None,
    }
}

fn sent(r: &ask_common::Rig) -> Vec<(String, WriteValue)> {
    let done = r.host.submitted.lock().unwrap();
    done.last()
        .map(|a| {
            a.iter()
                .map(|x| (x.name.clone(), x.value.clone()))
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn the_default_palette_has_seven_chips_and_writes_the_css_colour() {
    let mut r = rig(calendar(Vec::new(), None), StyleId::Admin, false, SIZE);
    for hex in [
        "#d93025", "#e8710a", "#f9ab00", "#188038", "#1a73e8", "#8430ce", "#5f6368",
    ] {
        assert!(r.h.has(&format!("ask-f-color-0-{hex}")), "chip {hex}");
    }
    r.type_into("ask-f-title-0", "Home");
    r.h.click("ask-f-color-0-#1a73e8");
    r.h.click("ask-ok");
    assert_eq!(
        sent(&r),
        [
            ("title".to_owned(), WriteValue::Text("Home".to_owned())),
            ("color".to_owned(), WriteValue::Text("#1a73e8".to_owned())),
        ]
    );
}

#[test]
fn a_declared_palette_writes_the_name_of_the_palette() {
    let palette = (0..3)
        .map(|n| (format!("color-{n}"), format!("Colour {n}")))
        .collect();
    let mut r = rig(calendar(palette, None), StyleId::Admin, false, SIZE);
    assert!(r.h.has("ask-f-color-0-color-2") && !r.h.has("ask-f-color-0-color-3"));
    r.type_into("ask-f-title-0", "Work");
    r.h.click("ask-f-color-0-color-2");
    r.h.click("ask-ok");
    assert_eq!(
        sent(&r)[1],
        ("color".to_owned(), WriteValue::Text("color-2".to_owned()))
    );
}

#[test]
fn a_colour_outside_the_palette_is_kept_as_a_chip() {
    let mut r = rig(
        calendar(Vec::new(), Some("#123456")),
        StyleId::Admin,
        false,
        SIZE,
    );
    assert!(
        r.h.has("ask-f-color-0-#123456"),
        "the old colour stays a chip"
    );
    r.type_into("ask-f-title-0", "Old");
    r.h.click("ask-ok");
    let names: Vec<String> = sent(&r).into_iter().map(|(n, _)| n).collect();
    assert_eq!(
        names,
        ["title"],
        "an unchanged value is not sent again (as with every field of an edit)"
    );
}

#[test]
fn nothing_chosen_sends_no_colour() {
    let mut r = rig(calendar(Vec::new(), None), StyleId::Admin, false, SIZE);
    r.type_into("ask-f-title-0", "Plain");
    r.h.click("ask-ok");
    let names: Vec<String> = sent(&r).into_iter().map(|(n, _)| n).collect();
    assert_eq!(
        names,
        ["title"],
        "an optional colour that was not chosen is not written"
    );
}
