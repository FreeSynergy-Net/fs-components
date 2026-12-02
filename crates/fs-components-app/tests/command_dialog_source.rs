//! The command dialog, a field with a `source`: the options come from the module, the field is a choice; every failure leaves free text.
//!
//! Tests: layout and input like a window (the harness of the menus); the source is a test double that answers like `planning`:
//! the columns of a board (`lanes:column:<board>`), label = name.

#[path = "ask_common/mod.rs"]
mod ask_common;

use std::sync::{Arc, Mutex};

use ask_common::{Rig, rig_choices};
use fs_components_form::ask::{AskField, AskItem, AskKind, AskSource, CommandAsk};
use fs_components_form::choice_source::{ChoiceRefused, ChoiceSource};
use fs_components_form::form_write::WriteValue;

const SIZE: (f32, f32) = (700.0, 600.0);

/// Answers like planning: the columns of board `b1`, `b2` has two, `empty` none, `huge` too many, `broken` refuses.
#[derive(Default)]
struct Columns {
    asked: Mutex<Vec<String>>,
}

impl ChoiceSource for Columns {
    fn choices(
        &self,
        source: &AskSource,
        args: &[(String, String)],
    ) -> Result<Option<Vec<(String, String)>>, ChoiceRefused> {
        let board = args
            .iter()
            .find(|(n, _)| n == "board")
            .map_or("", |(_, v)| v.as_str());
        self.asked
            .lock()
            .unwrap()
            .push(source.scope.replace("{board}", board));
        let pair = |k: &str, w: &str| (k.to_owned(), w.to_owned());
        match board {
            "b1" => Ok(Some(vec![
                pair("todo", "To do"),
                pair("doing", "Doing"),
                pair("done", "Done"),
                pair("closed", "Closed"),
            ])),
            "b2" => Ok(Some(vec![pair("a", "A"), pair("b", "B")])),
            "empty" => Ok(Some(Vec::new())),
            "huge" => Ok(Some((0..201).map(|n| pair(&n.to_string(), "x")).collect())),
            _ => Err(ChoiceRefused::new("unknown-source")),
        }
    }
}

fn create_task(board: &str, hidden: bool) -> CommandAsk {
    let mut column = AskField::new("column", AskKind::Text, "Column");
    column.source = Some(AskSource::new(
        "rows@1.0.0",
        "lanes:column:{board}",
        &["board"],
    ));
    let mut board_field = AskField::new("board", AskKind::Text, "Board");
    board_field.values = vec![WriteValue::Text(board.to_owned())];
    board_field.hidden = hidden;
    CommandAsk {
        title: "New task".to_owned(),
        items: vec![AskItem::Field(board_field), AskItem::Field(column)],
        confirm: None,
    }
}

fn rig(board: &str) -> (Rig, Arc<Columns>) {
    let source = Arc::new(Columns::default());
    (
        rig_choices(create_task(board, true), SIZE, source.clone()),
        source,
    )
}

#[test]
fn a_field_with_a_source_is_a_choice_with_the_words_of_the_source() {
    let (r, source) = rig("b1");
    assert!(r.h.has("ask-f-column-0-doing"), "a choice is drawn");
    assert_eq!(source.asked.lock().unwrap()[0], "lanes:column:b1");
}

#[test]
fn a_chosen_key_is_sent_not_the_word() {
    let (mut r, _) = rig("b1");
    r.h.click("ask-f-column-0-doing");
    r.h.click("ask-ok");
    let sent = r.submitted();
    assert!(
        sent[0]
            .iter()
            .any(|a| a.name == "column" && a.value == WriteValue::Text("doing".to_owned()))
    );
}

#[test]
fn every_failure_leaves_free_text() {
    for board in ["", "unknown", "empty", "huge"] {
        let (mut r, _) = rig(board);
        r.type_into("ask-f-column-0", "review");
        r.h.click("ask-ok");
        let sent = r.submitted();
        assert!(
            sent[0]
                .iter()
                .any(|a| a.name == "column" && a.value == WriteValue::Text("review".to_owned())),
            "board {board:?}: the column is typed"
        );
    }
}

#[test]
fn another_board_asks_again_and_a_value_of_the_old_list_is_cleared() {
    let source = Arc::new(Columns::default());
    let mut r = rig_choices(create_task("b1", false), SIZE, source.clone());
    r.h.click("ask-f-column-0-doing");
    r.h.click("ask-f-board-0");
    r.press(8); // the click selected the whole text, so Backspace empties it: the column is free text
    r.type_into("ask-f-board-0", "b2");
    assert!(
        r.h.has("ask-f-column-0-b"),
        "the columns of b2 are the options: asked {:?}",
        source.asked.lock().unwrap()
    );
    assert_eq!(
        source.asked.lock().unwrap().last().unwrap(),
        "lanes:column:b2"
    );
    r.h.click("ask-ok");
    assert!(
        r.submitted()[0].iter().all(|a| a.name != "column"),
        "doing is no column of b2: nothing is sent"
    );
}

#[test]
fn a_value_the_list_does_not_know_stays_as_one_more_option_at_first() {
    let mut ask = create_task("b1", true);
    let AskItem::Field(column) = &mut ask.items[1] else {
        unreachable!()
    };
    column.values = vec![WriteValue::Text("review".to_owned())];
    let r = rig_choices(ask, SIZE, Arc::new(Columns::default()));
    assert!(r.h.has("ask-f-column-0-review") && r.h.has("ask-f-column-0-todo"));
}
