//! The adapter of `fields-in-groups`: order of the groups and fields, the three states of a field, the kinds.
//!
//! Pattern: Test Double – a `FormWrite` that allows `change` or not stands in for the host; nothing here draws.
//!
//! Tests: Test double (a `FormWrite` that allows `change` or not) over plain records.

use fs_components_form::ask::{AskField, AskItem, AskKind};
use fs_components_form::form_read::{ChannelInfo, FormInput, FormRow};
use fs_components_form::form_write::{FormWrite, WriteArg, WriteDone, WriteRefused, WriteValue};
use fs_components_form::load_state::Load;

use super::adapt::items;

struct Can(bool);

impl FormWrite for Can {
    fn can(&self, channel: &str, record: Option<&str>) -> bool {
        self.0 && channel == "change" && record.is_some()
    }

    fn send(&self, _: &str, _: Option<&str>, _: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::new("no"))
    }
}

fn input(rows: Vec<FormRow>, with_change: bool) -> FormInput {
    let channels = if with_change {
        vec![ChannelInfo {
            name: "change".to_owned(),
            fields: Vec::new(),
            choices: Vec::new(),
        }]
    } else {
        Vec::new()
    };
    FormInput {
        form: "fields-in-groups@1.0.0".to_owned(),
        rows,
        channels,
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

fn row(key: &str, pairs: &[(&str, &str)]) -> FormRow {
    FormRow::of(key, pairs)
}

fn say(key: &str) -> String {
    match key {
        "look" => "Look".to_owned(),
        k => k.to_owned(),
    }
}

fn fields(items: &[AskItem]) -> Vec<&AskField> {
    items.iter().flat_map(AskItem::fields).collect()
}

fn names(items: &[AskItem]) -> Vec<&str> {
    fields(items).iter().map(|f| f.name.as_str()).collect()
}

#[test]
fn a_field_without_a_group_comes_first_and_groups_keep_the_order_of_their_first_field() {
    let rows = vec![
        row("a", &[("group", "look")]),
        row("b", &[("group", "ai")]),
        row("c", &[]),
        row("d", &[("group", "look")]),
    ];
    let out = items(&input(rows, true), &say, &Can(true));
    assert_eq!(out.len(), 3, "one loose field, two groups");
    assert!(matches!(&out[0], AskItem::Field(f) if f.name == "c"));
    assert!(matches!(&out[1], AskItem::Group(g) if g.title == "Look" && g.items.len() == 2));
    assert!(matches!(&out[2], AskItem::Group(g) if g.title == "ai"));
    assert_eq!(names(&out), ["c", "a", "d", "b"]);
}

#[test]
fn order_sorts_inside_a_group_and_a_missing_order_keeps_the_place() {
    let rows = vec![
        row("x", &[("group", "g"), ("order", "2")]),
        row("y", &[("group", "g")]),
        row("z", &[("group", "g"), ("order", "1")]),
        row("w", &[("group", "g")]),
    ];
    let out = items(&input(rows, true), &say, &Can(true));
    assert_eq!(names(&out), ["z", "x", "y", "w"]);
}

#[test]
fn a_locked_field_keeps_the_reason_of_the_module_or_says_locked() {
    let rows = vec![
        row("a", &[("locked", "true"), ("lock-reason", "stored")]),
        row("b", &[("locked", "true")]),
    ];
    let out = items(&input(rows, true), &say, &Can(true));
    let f = fields(&out);
    assert_eq!(
        f[0].locked.as_ref().map(|l| l.code.as_str()),
        Some("stored")
    );
    assert_eq!(
        f[1].locked.as_ref().map(|l| l.code.as_str()),
        Some("locked")
    );
}

#[test]
fn without_a_change_channel_every_field_is_unsupported_but_a_locked_one_keeps_its_reason() {
    let rows = vec![
        row("a", &[]),
        row("b", &[("locked", "true"), ("lock-reason", "stored")]),
    ];
    let out = items(&input(rows, false), &say, &Can(true));
    let f = fields(&out);
    assert_eq!(
        f[0].locked.as_ref().map(|l| l.code.as_str()),
        Some("unsupported")
    );
    assert_eq!(
        f[1].locked.as_ref().map(|l| l.code.as_str()),
        Some("stored")
    );
}

#[test]
fn with_change_but_no_right_the_field_is_locked_not_unsupported_and_with_the_right_it_is_free() {
    let rows = vec![row("a", &[])];
    let no = items(&input(rows.clone(), true), &say, &Can(false));
    assert_eq!(
        fields(&no)[0].locked.as_ref().map(|l| l.code.as_str()),
        Some("locked")
    );
    let yes = items(&input(rows, true), &say, &Can(true));
    assert!(fields(&yes)[0].locked.is_none());
}

#[test]
fn the_basic_word_chooses_the_kind_and_an_unknown_word_is_a_text() {
    let rows = vec![
        row(
            "flag",
            &[("basic", "flag"), ("value", "true"), ("default", "false")],
        ),
        row(
            "n",
            &[
                ("basic", "integer"),
                ("value", "120"),
                ("min", "50"),
                ("max", "300"),
            ],
        ),
        row("m", &[("basic", "multilineText")]),
        row(
            "odd",
            &[("basic", "no-such-type"), ("value", "v"), ("hint", "h")],
        ),
    ];
    let out = items(&input(rows, true), &say, &Can(true));
    let f = fields(&out);
    assert_eq!(f[0].kind, AskKind::Flag);
    assert_eq!(f[0].values, [WriteValue::Flag(true)]);
    assert_eq!(f[0].default, [WriteValue::Flag(false)]);
    assert_eq!(f[1].kind, AskKind::Integer);
    assert_eq!(f[1].values, [WriteValue::Number(120.0)]);
    assert_eq!((f[1].min, f[1].max), (Some(50.0), Some(300.0)));
    assert_eq!(f[2].kind, AskKind::Multiline);
    assert_eq!(f[3].kind, AskKind::Text);
    assert_eq!(f[3].hint.as_deref(), Some("h"));
}

#[test]
fn a_choice_carries_its_options_with_their_words() {
    let rows = vec![
        row("t", &[("basic", "choice"), ("value", "dark")])
            .with_values("choices", &[("t", "default"), ("t", "dark")]),
    ];
    let out = items(&input(rows, true), &say, &Can(true));
    let AskKind::Choice { options } = &fields(&out)[0].kind else {
        panic!("a choice")
    };
    assert_eq!(options.len(), 2);
    assert_eq!(options[1], ("dark".to_owned(), "dark".to_owned()));
}
