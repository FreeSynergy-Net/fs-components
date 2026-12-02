//! The command dialog, a source that is not ready (`Ok(None)`): the host says when it is, and the dialog asks again and draws again.
//!
//! Tests: layout and input like a window (the harness of the menus); the source is a test double that is ready after a switch.

#[path = "ask_common/mod.rs"]
mod ask_common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ask_common::rig_choices;
use fs_components_form::ask::{AskField, AskItem, AskKind, AskSource, CommandAsk};
use fs_components_form::choice_source::{ChoiceRefused, ChoiceSource};
use fs_components_form::form_write::WriteValue;

/// Loads: answers `Ok(None)` until `ready` is set (a source behind a socket).
#[derive(Default)]
struct Slow {
    ready: AtomicBool,
}

impl ChoiceSource for Slow {
    fn choices(
        &self,
        _: &AskSource,
        _: &[(String, String)],
    ) -> Result<Option<Vec<(String, String)>>, ChoiceRefused> {
        Ok(self.ready.load(Ordering::SeqCst).then(|| {
            vec![
                ("todo".to_owned(), "To do".to_owned()),
                ("done".to_owned(), "Done".to_owned()),
            ]
        }))
    }
}

fn ask() -> CommandAsk {
    let mut board = AskField::new("board", AskKind::Text, "Board");
    board.values = vec![WriteValue::Text("b1".to_owned())];
    board.hidden = true;
    let mut column = AskField::new("column", AskKind::Text, "Column");
    column.source = Some(AskSource::new(
        "rows@1.0.0",
        "lanes:column:{board}",
        &["board"],
    ));
    CommandAsk {
        title: "New task".to_owned(),
        items: vec![AskItem::Field(board), AskItem::Field(column)],
        confirm: None,
    }
}

#[test]
fn a_source_that_was_not_ready_is_asked_again_on_refresh() {
    let source = Arc::new(Slow::default());
    let mut r = rig_choices(ask(), (700.0, 600.0), source.clone());
    assert!(!r.h.has("ask-f-column-0-todo"), "loading: free text so far");
    source.ready.store(true, Ordering::SeqCst);
    r.env.as_ref().unwrap().refresh();
    r.h.settle();
    assert!(r.h.has("ask-f-column-0-todo"), "the options are drawn now");
}

#[test]
fn refresh_without_news_changes_nothing() {
    let source = Arc::new(Slow::default());
    let mut r = rig_choices(ask(), (700.0, 600.0), source);
    r.env.as_ref().unwrap().refresh();
    r.h.settle();
    assert!(!r.h.has("ask-f-column-0-todo"));
}
