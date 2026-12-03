//! A scope that stands on a record that is no option (any more) is taken back when the select is built (also when it is built again
//! in a refresh): the first option, or `None` when there is none; the scope is told.
//!
//! Pattern: Test double (a memory scope that holds a stale choice).

#![allow(clippy::pedantic)]

mod select_removal_rig;

use fs_components_core::page_scope::PageScope;
use select_removal_rig::{SCOPE, mounted, select};

#[test]
fn a_stale_scope_with_two_options_becomes_the_first() {
    let (s, scope) = select(&["a", "b"], Some("gone"));
    assert_eq!(s.chosen(), vec!["a"]);
    assert_eq!(scope.chosen(SCOPE).as_deref(), Some("a"), "rescope");
}

#[test]
fn a_stale_scope_with_one_option_becomes_that_one() {
    let (s, scope) = select(&["a"], Some("gone"));
    assert_eq!(s.chosen(), vec!["a"]);
    assert_eq!(scope.chosen(SCOPE).as_deref(), Some("a"));
}

#[test]
fn a_stale_scope_without_options_is_emptied() {
    let (s, scope) = select(&[], Some("gone"));
    assert_eq!(s.chosen(), Vec::<String>::new());
    assert_eq!(scope.chosen(SCOPE), None, "rescope(None)");
}

#[test]
fn the_block_takes_back_a_stale_scope_when_it_is_made() {
    let scope = fs_components_core::page_scope::MemoryScope::default();
    scope.choose(SCOPE, Some("gone"));
    let _m = mounted(None, &["x", "y"], &scope);
    assert_eq!(scope.chosen(SCOPE).as_deref(), Some("x"));
}
