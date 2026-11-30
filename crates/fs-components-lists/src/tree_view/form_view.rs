//! The tree as a [`FormView`] of the form `tree`: the channels `parent` (the key of the node above, none for a root) and `label`.
//!
//! Pattern: Abstract Factory (`View`) + Adapter (rows by channel in, [`TreeNode`]s out).

use std::sync::{Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::prelude::*;

use super::{TreeNode, TreeView};

/// The widget this view is (`widget` of the block `tree`).
pub const WIDGET: &str = "TreeView";

/// The view of the block `tree`.
#[derive(Clone, Copy, Debug, Default)]
pub struct View;

impl FormView for View {
    fn widget(&self) -> &'static str {
        WIDGET
    }
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, _ctx: DrawCtx) -> Box<dyn BlincMounted> {
        Box::new(MountedTree(Mutex::new(input)))
    }
}

struct MountedTree(Mutex<FormInput>);

impl BlincMounted for MountedTree {
    fn build(&self, width: f32, _height: f32) -> Div {
        let input = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        div()
            .w(width)
            .child(TreeView::new(roots(&input.rows)).build())
    }
}

impl Mounted for MountedTree {
    fn refresh(&self, input: FormInput) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = input;
    }
}

/// The nodes under `parent`: a row seen twice on the way (a loop in the data) is cut, never followed forever.
fn nodes(rows: &[FormRow], parent: Option<&str>, seen: &mut Vec<String>) -> Vec<TreeNode> {
    let mut out = Vec::new();
    for row in rows.iter().filter(|r| r.get("parent") == parent) {
        if seen.contains(&row.key) {
            continue;
        }
        seen.push(row.key.clone());
        let mut node = TreeNode::new(&row.key, row.get("label").unwrap_or(&row.key));
        node.children = nodes(rows, Some(&row.key), seen);
        node.open = true;
        out.push(node);
    }
    out
}

/// The roots: rows without a parent, rows whose parent is not in the data (shown at the top), and then every row still unseen,
/// which can only be a pure loop (a -> b -> a): the first of it becomes a root, the loop is cut there. Never dropped.
fn roots(rows: &[FormRow]) -> Vec<TreeNode> {
    let mut seen = Vec::new();
    let mut out = nodes(rows, None, &mut seen);
    let mut root = |row: &FormRow, seen: &mut Vec<String>| {
        seen.push(row.key.clone());
        let mut node = TreeNode::new(&row.key, row.get("label").unwrap_or(&row.key));
        node.children = nodes(rows, Some(&row.key), seen);
        node.open = true;
        out.push(node);
    };
    for row in rows {
        let orphan = row
            .get("parent")
            .is_some_and(|p| !rows.iter().any(|r| r.key == p));
        if orphan && !seen.contains(&row.key) {
            root(row, &mut seen);
        }
    }
    for row in rows {
        if !seen.contains(&row.key) {
            root(row, &mut seen);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{FormRow, TreeNode, nodes, roots};

    fn row(key: &str, parent: &str) -> FormRow {
        FormRow::of(key, &[("parent", parent), ("label", key)])
    }

    #[test]
    fn the_tree_is_built_from_the_channels_parent_and_label_and_an_orphan_is_a_root() {
        let rows = [row("a", ""), row("b", "a"), row("c", "b"), row("x", "gone")];
        let r = roots(&rows);
        assert_eq!(
            r.iter().map(|n| n.key.as_str()).collect::<Vec<_>>(),
            ["a", "x"]
        );
        assert_eq!(r[0].count(), 3);
    }

    #[test]
    fn a_loop_in_the_data_ends() {
        let rows = [row("a", "b"), row("b", "a")];
        assert!(nodes(&rows, Some("b"), &mut Vec::new()).len() <= 1);
        // a pure loop is not lost: both records are shown, once each
        assert_eq!(roots(&rows).iter().map(TreeNode::count).sum::<usize>(), 2);
    }

    #[test]
    fn a_loop_beside_a_normal_tree_loses_nothing() {
        let rows = [row("a", ""), row("b", "a"), row("x", "y"), row("y", "x")];
        let total: usize = roots(&rows).iter().map(TreeNode::count).sum();
        assert_eq!(total, 4);
    }
}
