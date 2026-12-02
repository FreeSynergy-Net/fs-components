//! The asks the tests open: create a person, edit with a locked field, nested groups, delete.
//!
//! Tests: Test fixture (data only).

use fs_components_form::ask::{AskField, AskGroup, AskItem, AskKind, CommandAsk, ConfirmAsk};
use fs_components_form::form_write::{WriteRefused, WriteValue};

pub fn text(name: &str, label: &str) -> AskField {
    AskField::new(name, AskKind::Text, label)
}

fn field(f: AskField) -> AskItem {
    AskItem::Field(f)
}

fn with(mut f: AskField, set: impl FnOnce(&mut AskField)) -> AskField {
    set(&mut f);
    f
}

/// Create a person: name, e-mails (repeat), phone, an address in the group "Address", a note.
pub fn create_person() -> CommandAsk {
    CommandAsk {
        title: "New person".to_owned(),
        items: vec![
            field(with(text("name", "Name"), |f| f.required = true)),
            field(with(
                AskField::new("email", AskKind::Email, "E-mail"),
                |f| f.repeats = true,
            )),
            field(AskField::new("phone", AskKind::Phone, "Phone")),
            AskItem::Group(AskGroup {
                title: "Address".to_owned(),
                hint: Some("Where the person can be reached by post.".to_owned()),
                items: vec![field(AskField::new(
                    "address",
                    AskKind::Address,
                    "Postal address",
                ))],
            }),
            field(AskField::new("note", AskKind::Multiline, "Note")),
        ],
        confirm: None,
    }
}

/// The same with example data, as the picture shows it.
pub fn create_person_filled() -> CommandAsk {
    let mut ask = create_person();
    let set = |ask: &mut CommandAsk, name: &str, values: Vec<&str>| {
        for item in &mut ask.items {
            fill(item, name, &values);
        }
    };
    set(&mut ask, "name", vec!["Ada Lovelace"]);
    set(
        &mut ask,
        "email",
        vec!["ada@example.org", "ada.lovelace@analytical.example"],
    );
    set(&mut ask, "phone", vec!["+441632960123"]);
    ask
}

fn fill(item: &mut AskItem, name: &str, values: &[&str]) {
    match item {
        AskItem::Field(f) if f.name == name => {
            f.values = values
                .iter()
                .map(|v| WriteValue::Text((*v).to_owned()))
                .collect();
        }
        AskItem::Field(_) => {}
        AskItem::Group(g) => g.items.iter_mut().for_each(|i| fill(i, name, values)),
    }
}

/// Edit: a locked field with its reason, a prefilled choice.
pub fn edit_person() -> CommandAsk {
    CommandAsk {
        title: "Edit person".to_owned(),
        items: vec![
            field(with(text("name", "Name"), |f| {
                f.required = true;
                f.values = vec![WriteValue::Text("Ada Lovelace".to_owned())];
            })),
            field(with(text("account", "Account"), |f| {
                f.values = vec![WriteValue::Text("ada@accounts.example".to_owned())];
                f.locked = Some(WriteRefused::new("stored"));
            })),
            field(with(
                AskField::new(
                    "kind",
                    AskKind::Choice {
                        options: vec![
                            ("friend".into(), "Friend".into()),
                            ("work".into(), "Work".into()),
                        ],
                    },
                    "Relation",
                ),
                |f| f.values = vec![WriteValue::Text("work".to_owned())],
            )),
        ],
        confirm: None,
    }
}

/// Nested groups.
pub fn nested() -> CommandAsk {
    CommandAsk {
        title: "Nested".to_owned(),
        items: vec![AskItem::Group(AskGroup {
            title: "Outer".to_owned(),
            hint: None,
            items: vec![
                field(text("a", "A")),
                AskItem::Group(AskGroup {
                    title: "Inner".to_owned(),
                    hint: Some("inner hint".to_owned()),
                    items: vec![field(text("b", "B"))],
                }),
            ],
        })],
        confirm: None,
    }
}

pub fn delete_person() -> CommandAsk {
    CommandAsk {
        title: "Delete person".to_owned(),
        items: Vec::new(),
        confirm: Some(ConfirmAsk {
            message: "Delete Ada Lovelace? The person and all their contact data are removed."
                .to_owned(),
            danger: true,
        }),
    }
}

/// Two fields the module does not let change yet (`unsupported`) next to one locked for a reason of its own.
pub fn not_yet() -> CommandAsk {
    let value = |v: &str| vec![WriteValue::Text(v.to_owned())];
    CommandAsk {
        title: "Settings".to_owned(),
        items: vec![AskItem::Group(AskGroup {
            title: "Appearance".to_owned(),
            hint: None,
            items: vec![
                field(with(text("theme", "Theme"), |f| {
                    f.values = value("dark");
                    f.locked = Some(WriteRefused::new("unsupported"));
                })),
                field(with(text("account", "Account"), |f| {
                    f.values = value("ada@accounts.example");
                    f.locked = Some(WriteRefused::new("stored"));
                })),
            ],
        })],
        confirm: None,
    }
}
