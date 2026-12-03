//! The attribute `after-removal = "none"`: nothing is chosen after the removal, in the select, in the mounted block and for a stale scope.
//!
//! Pattern: Strategy under test (`Nothing`), reached through the place option as the block reads it.

#![allow(clippy::pedantic)]

mod select_removal_rig;

use std::sync::Arc;

use fs_components_core::page_scope::{MemoryScope, PageScope};
use fs_components_widgets::select::{Labels, Nothing, Props, Select};
use select_removal_rig::{SCOPE, entries, input, mounted};

#[test]
fn none_leaves_the_select_empty_with_options_left() {
    let scope = MemoryScope::default();
    let s = Select::new(
        SCOPE,
        &Labels::default(),
        entries(&["a", "b", "c"]),
        Props::default(),
    )
    .after_removal(Arc::new(Nothing))
    .scope(Arc::new(scope.clone()));
    assert!(s.choose("b"));
    s.set_entries(entries(&["a", "c"]));
    assert_eq!(s.chosen(), Vec::<String>::new());
    assert_eq!(scope.chosen(SCOPE), None);
}

#[test]
fn the_block_reads_the_attribute_and_a_stale_scope_is_emptied() {
    let scope = MemoryScope::default();
    scope.choose(SCOPE, Some("gone"));
    let _m = mounted(Some("none"), &["a", "b"], &scope);
    assert_eq!(scope.chosen(SCOPE), None, "no first, as asked");
}

#[test]
fn the_block_with_none_chooses_nothing_after_a_refresh_and_the_default_chooses_the_first() {
    for (way, want) in [
        (Some("none"), None),
        (None, Some("a")),
        (Some("first"), Some("a")),
    ] {
        let scope = MemoryScope::default();
        let m = mounted(way, &["a", "b", "c"], &scope);
        scope.choose(SCOPE, Some("b"));
        m.refresh(input(&["a", "c"]));
        assert_eq!(scope.chosen(SCOPE).as_deref(), want, "{way:?}");
    }
}
