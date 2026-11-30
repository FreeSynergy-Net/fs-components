//! A click or Enter on a row (the trigger `activate`) goes the way of a menu line: the host is asked what the command asks first, and a
//! command that asks fires only with the answer. No bare `person.update` goes out without the question.
//!
//! Tests: the fake host and the window of `row_common`.
//!
//! Mutant (turns both red): `FireRow::activate_from` fires at once again, without `Flow::run` (`activate_that_asks_opens_the_dialog_and_fires_nothing`).
#![allow(clippy::assert_is_empty)]

#[path = "row_common/mod.rs"]
mod row_common;

use fs_components_widgets::row_commands::Outcome;
use row_common::rig;

#[test]
fn activate_that_asks_opens_the_dialog_and_fires_nothing() {
    let mut r = rig("t1");
    assert_eq!(r.row.activate(), Outcome::Activated);
    r.h.rebuild();
    r.h.settle();
    assert!(r.h.has("ask"), "the question is open");
    assert!(
        r.logged().is_empty(),
        "nothing was fired without the answer: {:?}",
        r.logged()
    );
    r.type_into("ask-f-title-0", "!");
    r.h.click("ask-ok");
    assert_eq!(
        r.logged(),
        vec![format!("- t1 answered=true {:?}", ["title"])],
        "the answer goes out with the gesture marked answered"
    );
}

#[test]
fn activate_that_asks_nothing_fires_at_once() {
    let mut r = rig("t2");
    assert_eq!(r.row.activate(), Outcome::Activated);
    r.h.rebuild();
    r.h.settle();
    assert!(!r.h.has("ask"));
    assert_eq!(r.logged(), vec!["- t2 answered=false []".to_owned()]);
}
