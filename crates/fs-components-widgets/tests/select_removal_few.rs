//! The chosen option is removed and exactly one or none is left: the one is chosen, with none the choice is empty and the scope is told `None`.
//!
//! Pattern: State under test; a memory scope records what the select reported.

#![allow(clippy::pedantic)]

mod select_removal_rig;

use fs_components_core::page_scope::PageScope;
use select_removal_rig::{SCOPE, entries, select};

#[test]
fn exactly_one_left_is_chosen() {
    let (s, scope) = select(&["a", "b"], None);
    assert!(s.choose("b"));
    s.set_entries(entries(&["a"]));
    assert_eq!(s.chosen(), vec!["a"]);
    assert_eq!(scope.chosen(SCOPE).as_deref(), Some("a"));
}

#[test]
fn none_left_is_no_choice_and_the_scope_is_emptied() {
    let (s, scope) = select(&["a", "b"], None);
    assert!(s.choose("b"));
    assert_eq!(scope.chosen(SCOPE).as_deref(), Some("b"));
    s.set_entries(entries(&[]));
    assert_eq!(s.chosen(), Vec::<String>::new());
    assert_eq!(scope.chosen(SCOPE), None, "rescope(None)");
}
