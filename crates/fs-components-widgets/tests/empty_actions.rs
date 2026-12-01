//! The empty state with several actions: the order (the main one first), the id of each button, a click, and the action that
//! `needs` a scope (offered only while the page scope has a choice for it, otherwise not drawn); pictures: one action, two actions,
//! the second with a condition that is not met.
//!
//! Tests: in-process pointer over the built surface; pixel tests (the pictures must differ; `FS_COMP_SHOTS` keeps them).

mod common;

use std::sync::{Arc, Mutex};

use common::{Input, background, draw, ink, layout, serial};
use fs_components_core::page_scope::{MemoryScope, PageScope};
use fs_components_widgets::icon::Glyph;
use fs_components_widgets::states::EmptyState;

const W: u32 = 520;
const H: u32 = 240;

type Log = Arc<Mutex<Vec<&'static str>>>;

fn say(log: &Log, word: &'static str) -> impl Fn() + Send + Sync + 'static + use<> {
    let log = Arc::clone(log);
    move || log.lock().unwrap().push(word)
}

/// Board and task: a task needs a chosen board.
fn two(log: &Log, scope: &MemoryScope) -> EmptyState {
    EmptyState::new("Nothing here yet")
        .id("e")
        .glyph(Glyph::Calendar)
        .text("Make a board first, then tasks.")
        .scope(Arc::new(scope.clone()))
        .named_action("board", "New board", None, say(log, "board"))
        .named_action("task", "New task", Some("boards"), say(log, "task"))
}

#[test]
fn one_action_keeps_its_old_id_and_runs() {
    let _g = serial();
    let log = Log::default();
    let es = EmptyState::new("None")
        .id("e")
        .action("Create", say(&log, "create"));
    let mut tree = layout(es.build(), 480.0, 240.0);
    Input::new().click(&mut tree, "e-action");
    assert_eq!(*log.lock().unwrap(), ["create"]);
}

#[test]
fn a_condition_that_is_not_met_offers_no_button_at_all() {
    let _g = serial();
    let (log, scope) = (Log::default(), MemoryScope::default());
    let tree = layout(two(&log, &scope).build(), 480.0, 240.0);
    assert!(
        tree.query_by_id("e-action").is_some(),
        "the main action is there"
    );
    assert!(
        tree.query_by_id("e-action-task").is_none(),
        "no board is chosen: the task is not offered (not even disabled)"
    );
    // no scope given at all: the same
    let alone =
        EmptyState::new("None")
            .id("n")
            .named_action("task", "New task", Some("boards"), || {});
    assert!(
        layout(alone.build(), 480.0, 240.0)
            .query_by_id("n-action-task")
            .is_none()
    );
}

#[test]
fn a_chosen_scope_offers_the_action_after_the_main_one_and_it_runs() {
    let _g = serial();
    let (log, scope) = (Log::default(), MemoryScope::default());
    scope.choose("boards", Some("urn:b:1"));
    let mut tree = layout(two(&log, &scope).build(), 480.0, 240.0);
    let (a, b) = (
        tree.query_by_id("e-action").expect("main"),
        tree.query_by_id("e-action-task").expect("task"),
    );
    let at = |id| tree.get_absolute_bounds(id).expect("laid out");
    assert!(
        at(a).x < at(b).x,
        "the order of the actions is the order of the buttons"
    );
    let mut input = Input::new();
    input.click(&mut tree, "e-action-task");
    input.click(&mut tree, "e-action");
    assert_eq!(*log.lock().unwrap(), ["task", "board"]);
    // the choice goes away: the next build has no task button
    scope.choose("boards", None);
    assert!(
        layout(two(&log, &scope).build(), 480.0, 240.0)
            .query_by_id("e-action-task")
            .is_none()
    );
}

#[test]
fn the_three_pictures_differ_and_draw_something() {
    let _g = serial();
    let (log, scope) = (Log::default(), MemoryScope::default());
    let one = EmptyState::new("Nothing here yet")
        .id("e")
        .glyph(Glyph::Calendar)
        .text("Make a board first.")
        .action("New board", say(&log, "board"));
    let unmet = draw(
        two(&log, &scope).build(),
        W,
        H,
        "empty-actions-second-unmet.png",
    );
    scope.choose("boards", Some("urn:b:1"));
    let met = draw(two(&log, &scope).build(), W, H, "empty-actions-two.png");
    let pictures = [draw(one.build(), W, H, "empty-actions-one.png"), met, unmet];
    for p in &pictures {
        assert!(
            ink(p, (0, 0, W, H), background(p)) > 600,
            "something is drawn"
        );
    }
    assert_ne!(pictures[0], pictures[1], "two actions differ from one");
    assert_ne!(
        pictures[1], pictures[2],
        "a met condition differs from an unmet one"
    );
}
