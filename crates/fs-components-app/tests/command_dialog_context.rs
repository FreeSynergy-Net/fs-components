//! The command dialog, `context-bound` parameters: the value comes from the `PageScope`, the field is not drawn, the value is sent.
//!
//! Tests: layout and input like a window (the harness of the menus); the host is recorded by `ask_common`.

#[path = "ask_common/mod.rs"]
mod ask_common;

use ask_common::rig;
use fs_components_form::ask::{AskField, AskItem, AskKind, CommandAsk};
use fs_components_form::form_write::WriteValue;
use fs_components_form::page_scope::{MemoryScope, NoScope, PageScope};
use fs_components_styles::StyleId;

const SIZE: (f32, f32) = (700.0, 600.0);

fn create_task() -> CommandAsk {
    CommandAsk {
        title: "New task".to_owned(),
        items: vec![
            AskItem::Field(required(AskField::new("title", AskKind::Text, "Title"))),
            AskItem::Field({
                let mut f = required(AskField::new(
                    "board",
                    AskKind::Reference {
                        kind: "Board".to_owned(),
                    },
                    "Board",
                ));
                f.context = Some("boards".to_owned());
                f
            }),
        ],
        confirm: None,
    }
}

#[test]
fn a_bound_parameter_is_hidden_and_its_value_is_sent() {
    let scope = MemoryScope::default();
    scope.choose("boards", Some("urn:board:1"));
    let mut ask = create_task();
    ask.bind_scope(&scope);
    let mut r = rig(ask, StyleId::Admin, false, SIZE);
    assert!(r.h.has("ask-f-title-0"), "the other field is drawn");
    assert!(!r.h.has("ask-f-board"), "the bound field is not drawn");
    r.type_into("ask-f-title-0", "Write");
    r.h.click("ask-ok");
    let sent = r.submitted();
    assert_eq!(sent.len(), 1, "the dialog was submitted");
    let args: Vec<_> = sent[0]
        .iter()
        .map(|a| (a.name.as_str(), a.value.clone()))
        .collect();
    assert_eq!(
        args,
        vec![
            ("title", WriteValue::Text("Write".to_owned())),
            ("board", WriteValue::Text("urn:board:1".to_owned())),
        ]
    );
}

#[test]
fn without_a_choice_the_field_stays_for_the_reader() {
    let mut ask = create_task();
    ask.bind_scope(&NoScope);
    assert!(
        ask.fields()
            .iter()
            .all(|f| !f.hidden && f.values.is_empty())
    );
    let r = rig(ask, StyleId::Admin, false, SIZE);
    assert!(r.h.has("ask-f-board"), "nothing chosen: the field is drawn");
}

#[test]
fn binding_sets_value_and_hidden_only_for_bound_fields() {
    let scope = MemoryScope::default();
    scope.choose("boards", Some("urn:board:2"));
    scope.choose("calendars", Some("urn:cal:1"));
    let mut ask = create_task();
    ask.bind_scope(&scope);
    let fields = ask.fields();
    assert!(!fields[0].hidden && fields[0].values.is_empty());
    assert!(fields[1].hidden);
    assert_eq!(
        fields[1].values,
        vec![WriteValue::Text("urn:board:2".to_owned())]
    );
}

fn required(mut field: AskField) -> AskField {
    field.required = true;
    field
}
