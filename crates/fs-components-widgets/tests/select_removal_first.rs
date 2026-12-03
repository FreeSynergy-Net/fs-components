//! The chosen option is removed and two or more are left: the first one left is chosen, the scope is told (rescope).
//!
//! Pattern: Strategy under test (`First`, the default of `after-removal`); a memory scope records what the select reported.

#![allow(clippy::pedantic)]

mod select_removal_rig;

use fs_components_core::page_scope::PageScope;
use select_removal_rig::{SCOPE, entries, select};

#[test]
fn a_removed_choice_with_two_or_more_left_chooses_the_first_left() {
    let (s, scope) = select(&["a", "b", "c"], None);
    assert!(s.choose("b"));
    assert_eq!(scope.chosen(SCOPE).as_deref(), Some("b"));
    s.set_entries(entries(&["a", "c"]));
    assert_eq!(s.chosen(), vec!["a"]);
    assert_eq!(scope.chosen(SCOPE).as_deref(), Some("a"), "rescope");
}

#[test]
fn a_removed_first_choice_chooses_the_new_first() {
    let (s, scope) = select(&["a", "b", "c"], None);
    assert!(s.choose("a"));
    s.set_entries(entries(&["c", "b"]));
    assert_eq!(
        s.chosen(),
        vec!["c"],
        "the first of the options now, not of the old ones"
    );
    assert_eq!(scope.chosen(SCOPE).as_deref(), Some("c"));
}

#[test]
fn a_choice_that_is_still_there_stays() {
    let (s, scope) = select(&["a", "b", "c"], None);
    assert!(s.choose("c"));
    s.set_entries(entries(&["b", "c"]));
    assert_eq!(s.chosen(), vec!["c"]);
    assert_eq!(scope.chosen(SCOPE).as_deref(), Some("c"));
}
