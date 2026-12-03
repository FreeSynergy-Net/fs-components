//! The start is unchanged: a scope that holds an option is taken, with several options and an empty scope nothing is chosen and the
//! scope is not told, an unknown word of `after-removal` is the default.
//!
//! Pattern: Strategy lookup (`after_removal_named`) and State, the start behaviour as before.

#![allow(clippy::pedantic)]

mod select_removal_rig;

use fs_components_core::page_scope::PageScope;
use fs_components_widgets::select::after_removal_named;
use select_removal_rig::{SCOPE, entries, select};

#[test]
fn a_scope_on_an_option_is_taken() {
    let (s, scope) = select(&["a", "b"], Some("b"));
    assert_eq!(s.chosen(), vec!["b"]);
    assert_eq!(scope.chosen(SCOPE).as_deref(), Some("b"));
}

#[test]
fn several_options_and_an_empty_scope_choose_nothing() {
    let (s, scope) = select(&["a", "b"], None);
    assert_eq!(s.chosen(), Vec::<String>::new());
    assert_eq!(scope.chosen(SCOPE), None);
}

#[test]
fn the_words_of_the_attribute() {
    let rest = entries(&["a", "b"]);
    assert_eq!(
        after_removal_named("first").pick(&rest).as_deref(),
        Some("a")
    );
    assert_eq!(after_removal_named("none").pick(&rest), None);
    assert_eq!(
        after_removal_named("nonsense").name(),
        "first",
        "unknown: the default"
    );
    assert_eq!(after_removal_named("").name(), "first");
}
