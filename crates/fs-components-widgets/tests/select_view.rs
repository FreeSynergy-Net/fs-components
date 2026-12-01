//! `select` as an element: the ids and roles, the offer to create (or the reason there is none), the check boxes, the state
//! `unsupported`, the choice going to the page scope and coming back from it.
//!
//! Tests: attribute reads on the built element, an in-process pointer, `frame` after a press.

mod common;

use std::sync::{Arc, Mutex};

use blinc_layout::prelude::RenderTree;
use common::{Input, attr, frame, layout_with, serial};
use fs_components_core::page_scope::{MemoryScope, PageScope};
use fs_components_widgets::select::{Entry, Labels, Props, STYLES, Select};

type Log = Arc<Mutex<Vec<String>>>;

fn three() -> Vec<Entry> {
    vec![
        Entry::new("urn:b:1", "Home"),
        Entry::new("urn:b:2", "Work"),
        Entry::new("urn:b:3", "Club"),
    ]
}

fn show(s: &Select) -> RenderTree {
    layout_with(s.build(), 500.0, 300.0, STYLES)
}

fn multiple() -> Props {
    Props::default().multiple(true)
}

#[test]
fn an_empty_select_offers_to_create_and_a_press_asks_for_it() {
    let _g = serial();
    let asked = Arc::new(Mutex::new(0));
    let a = Arc::clone(&asked);
    let s = Select::new("boards", &Labels::default(), vec![], Props::default())
        .id("s")
        .on_create(move || *a.lock().unwrap() += 1);
    let mut tree = show(&s);
    assert_eq!(
        attr(&tree, "s", "data-select-mode").as_deref(),
        Some("empty")
    );
    assert_eq!(attr(&tree, "s-trigger", "role").as_deref(), Some("button"));
    Input::new().click(&mut tree, "s-trigger");
    assert_eq!(*asked.lock().unwrap(), 1);
}

#[test]
fn an_empty_select_without_a_way_to_create_says_why() {
    let _g = serial();
    let s = Select::new("boards", &Labels::default(), vec![], Props::default()).id("s");
    let tree = show(&s);
    assert_eq!(
        attr(&tree, "s-trigger", "aria-disabled").as_deref(),
        Some("true")
    );
}

#[test]
fn several_options_are_check_boxes_that_tell_the_ticks() {
    let _g = serial();
    let log = Log::default();
    let l = Arc::clone(&log);
    let s = Select::new("boards", &Labels::default(), three(), multiple())
        .id("s")
        .on_change(move |now| l.lock().unwrap().push(now.join(",")));
    let mut tree = show(&s);
    assert_eq!(
        attr(&tree, "s-option-urn:b:2", "role").as_deref(),
        Some("checkbox")
    );
    assert_eq!(
        attr(&tree, "s-option-urn:b:2", "aria-checked").as_deref(),
        Some("false")
    );
    let mut input = Input::new();
    input.click(&mut tree, "s-option-urn:b:3");
    input.click(&mut tree, "s-option-urn:b:1");
    frame(&mut tree, 500.0, 300.0);
    assert_eq!(
        attr(&tree, "s-option-urn:b:3", "aria-checked").as_deref(),
        Some("true")
    );
    assert_eq!(*log.lock().unwrap(), vec!["urn:b:3", "urn:b:1,urn:b:3"]);
}

#[test]
fn filter_is_said_to_be_unsupported_not_left_out() {
    let _g = serial();
    let props = Props::default().filter(true);
    let s = Select::new("boards", &Labels::default(), three(), props).id("s");
    assert!(s.unsupported());
    let tree = show(&s);
    // the reason is a tooltip on the control (ADR 0096 H-K5), no extra line
    assert!(tree.query_by_id("s-unsupported").is_some());
    assert_eq!(
        attr(&tree, "s", "data-state").as_deref(),
        Some("unsupported")
    );
    assert_eq!(
        attr(&tree, "s-control", "aria-describedby").as_deref(),
        Some("s-unsupported-bubble")
    );
    assert!(
        tree.query_by_id("s-control").is_some(),
        "the control still works"
    );
}

#[test]
fn the_choice_goes_to_the_page_scope_and_a_choice_there_comes_back() {
    let _g = serial();
    let scope = MemoryScope::default();
    let s = Select::new("boards", &Labels::default(), three(), Props::default())
        .id("s")
        .scope(Arc::new(scope.clone()));
    assert_eq!(scope.chosen("boards"), None);
    assert!(s.choose("urn:b:2"));
    assert_eq!(scope.chosen("boards").as_deref(), Some("urn:b:2"));
    scope.choose("boards", Some("urn:b:3"));
    assert_eq!(s.chosen(), vec!["urn:b:3"], "the select follows the scope");
    scope.choose("calendars", Some("urn:b:1"));
    assert_eq!(s.chosen(), vec!["urn:b:3"], "another scope does not matter");
    scope.choose("boards", None);
    assert_eq!(s.chosen(), Vec::<String>::new());
}

#[test]
fn the_only_option_is_chosen_and_written_to_the_scope() {
    let _g = serial();
    let scope = MemoryScope::default();
    let one = vec![Entry::new("urn:b:1", "Home")];
    let s = Select::new("boards", &Labels::default(), one, Props::default())
        .scope(Arc::new(scope.clone()));
    assert_eq!(s.chosen(), vec!["urn:b:1"]);
    assert_eq!(scope.chosen("boards").as_deref(), Some("urn:b:1"));
}

#[test]
fn a_choice_the_scope_already_holds_is_taken_and_a_new_record_can_be_chosen() {
    let _g = serial();
    let scope = MemoryScope::default();
    scope.choose("boards", Some("urn:b:2"));
    let s = Select::new("boards", &Labels::default(), three(), Props::default())
        .scope(Arc::new(scope.clone()));
    assert_eq!(s.chosen(), vec!["urn:b:2"]);
    let mut more = three();
    more.push(Entry::new("urn:b:4", "Created"));
    s.set_entries(more);
    assert!(
        s.choose("urn:b:4"),
        "the record just created becomes the choice"
    );
    assert_eq!(scope.chosen("boards").as_deref(), Some("urn:b:4"));
}

#[test]
fn several_choices_do_not_write_the_page_scope() {
    let _g = serial();
    let scope = MemoryScope::default();
    let s = Select::new("boards", &Labels::default(), three(), multiple())
        .scope(Arc::new(scope.clone()));
    s.choose("urn:b:1");
    assert_eq!(scope.chosen("boards"), None);
    assert_eq!(s.chosen(), vec!["urn:b:1"]);
}
