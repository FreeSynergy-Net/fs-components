//! The neutral menu and ask types: the default methods of `FormWrite`, nested groups, the null overlays and the gesture flag.
//!
//! Pattern: none (a test file names what it tests).

use std::sync::{Arc, Mutex};

use fs_components_form::ask::{AskField, AskGroup, AskItem, AskKind, AskRefused, CommandAsk};
use fs_components_form::form_write::{
    FormWrite, Gesture, NoWrite, WriteArg, WriteDone, WriteRefused,
};
use fs_components_form::menu::{Asks, MenuLine};
use fs_components_form::overlays::{AskRequest, MenuRequest, NoOverlays, Overlays};

/// An old host: it knows only `menu_entries`, nothing of lines or asks.
struct OldHost;

impl FormWrite for OldHost {
    fn can(&self, _c: &str, _r: Option<&str>) -> bool {
        true
    }
    fn send(&self, _c: &str, _r: Option<&str>, _a: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Ok(WriteDone::default())
    }
    fn menu_entries(&self, _r: Option<&str>) -> Vec<String> {
        vec!["task.edit".to_owned(), "task.delete".to_owned()]
    }
}

fn field(name: &str) -> AskItem {
    AskItem::Field(AskField::new(name, AskKind::Text, name))
}

#[test]
fn an_old_host_gets_plain_lines_and_no_ask() {
    let lines = OldHost.menu_lines(Some("t1"));
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], MenuLine::plain("task.edit".to_owned()));
    assert_eq!(lines[1].label, "task.delete");
    assert!(
        lines
            .iter()
            .all(|l| l.locked.is_none() && l.asks == Asks::None)
    );
    assert_eq!(
        OldHost.ask_of(Gesture::menu_entry("task.edit"), Some("t1")),
        Ok(None)
    );
    assert_eq!(NoWrite.menu_lines(None), Vec::<MenuLine>::new());
}

#[test]
fn a_locked_line_keeps_its_reason_and_what_it_asks() {
    let line = MenuLine::plain("task.delete".to_owned())
        .locked(WriteRefused::new("no-right"))
        .asking(Asks::Confirm { danger: true });
    assert_eq!(
        line.locked.as_ref().map(|r| r.code.as_str()),
        Some("no-right")
    );
    assert_eq!(line.asks, Asks::Confirm { danger: true });
}

#[test]
fn groups_nest_and_the_fields_come_out_in_drawing_order() {
    let ask = CommandAsk {
        title: "Edit".to_owned(),
        items: vec![
            field("title"),
            AskItem::Group(AskGroup {
                title: "When".to_owned(),
                hint: None,
                items: vec![
                    field("start"),
                    AskItem::Group(AskGroup {
                        title: "Inner".to_owned(),
                        hint: None,
                        items: vec![field("due")],
                    }),
                ],
            }),
            field("note"),
        ],
        confirm: None,
    };
    let names: Vec<&str> = ask.fields().iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["title", "start", "due", "note"]);
}

#[test]
fn a_group_has_no_field_of_its_own() {
    let group = AskItem::Group(AskGroup {
        title: "Empty".to_owned(),
        hint: None,
        items: Vec::new(),
    });
    assert_eq!(group.fields().len(), 0);
}

#[test]
fn the_answered_flag_is_off_until_the_reader_answers() {
    let gesture = Gesture::menu_entry("task.edit");
    assert!(!gesture.answered);
    let answered = gesture.answered();
    assert!(answered.answered);
    assert_eq!(answered.entry, Some("task.edit"));
    assert!(!Gesture::new("activate").answered);
}

#[test]
fn the_null_overlays_open_nothing_and_call_nothing() {
    let called = Arc::new(Mutex::new(0_u32));
    let seen = Arc::clone(&called);
    let ask = AskRequest {
        origin: "row-1".to_owned(),
        ask: CommandAsk {
            title: "x".to_owned(),
            items: Vec::new(),
            confirm: None,
        },
        on_submit: Arc::new(move |_| {
            *seen.lock().unwrap() += 1;
            Err(AskRefused {
                field: Some("title".to_owned()),
                reason: "empty".to_owned(),
            })
        }),
        on_cancel: Arc::new(|| {}),
    };
    let menu = MenuRequest {
        origin: "row-1".to_owned(),
        at: (1.0, 2.0),
        lines: Vec::new(),
        on_choose: Arc::new(|_| {}),
    };
    NoOverlays.open_menu(menu);
    NoOverlays.ask(ask);
    NoOverlays.toast("done", true);
    assert_eq!(*called.lock().unwrap(), 0);
}

#[test]
fn a_field_carries_its_bounds_and_the_value_objects_have_defaults() {
    // priority 0..9 of a module parameter: a whole number with bounds (the kind has none of its own)
    let mut priority = AskField::new("priority", AskKind::Integer, "Priority");
    assert_eq!((priority.min, priority.max), (None, None));
    priority.min = Some(0.0);
    priority.max = Some(9.0);
    assert_eq!((priority.min, priority.max), (Some(0.0), Some(9.0)));
    // the struct is non-exhaustive: a later field breaks no caller, which builds with `new` and sets what it knows
    let mut note = AskField::new("note", AskKind::Text, "");
    note.max = Some(500.0);
    assert_eq!(note.kind, AskKind::Text);
    assert_eq!(note.max, Some(500.0));
    assert_eq!(CommandAsk::default().fields().len(), 0);
    assert_eq!(MenuLine::default().asks, Asks::None);
}

#[test]
fn clear_is_its_own_value_and_not_an_empty_text() {
    use fs_components_form::form_write::WriteValue;
    // the one way to say "no value any more", for every kind
    let cleared = WriteArg {
        name: "birthday".to_owned(),
        value: WriteValue::Clear,
    };
    assert_ne!(cleared.value, WriteValue::Text(String::new()));
    assert_eq!(cleared.value, WriteValue::Clear);
}
