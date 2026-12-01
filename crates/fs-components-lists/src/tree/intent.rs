//! What a person wants from a tree, told to the host as data.
//!
//! Pattern: Command/Intent + Observer – the tree never changes the data behind it; it says what was asked and the host answers. Only
//! the view state (open, cursor, pick) is the tree's own. Deviation: the observer is a trait with empty defaults, so a host listens
//! to the intents it knows and every other one costs nothing.

use super::model::{Outcome, State};
use crate::keys::Key;

/// One thing a person asked of the tree. `key` is the key the caller gave the node.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeIntent {
    /// The node was selected (click, Space).
    Select(String),
    /// A parent opened or closed by the person (arrows, `*`).
    Toggle {
        /// The parent.
        key: String,
        /// Whether it is open now.
        open: bool,
    },
    /// The default action of the node (Enter).
    Activate(String),
    /// The context menu was asked for (the menu key).
    Menu(String),
    /// Move the node under `to_parent` (none = top) at `index`. A type only: the tree never sends it today; a host that wants it
    /// needs the data source port that does not exist yet (see `TreeEvents::supports_move`).
    Move {
        /// The node.
        key: String,
        /// The new parent, none for the top.
        to_parent: Option<String>,
        /// The place among its new siblings.
        index: usize,
    },
}

/// The host's side: told every intent. Closures `Fn(&TreeIntent)` are one (blanket impl).
pub trait TreeEvents: Send + Sync {
    /// An intent happened. Default: nothing.
    fn on_intent(&self, _intent: &TreeIntent) {}

    /// Whether the host can carry out a [`TreeIntent::Move`]. Default: no, so a tree offers no moving.
    fn supports_move(&self) -> bool {
        false
    }
}

impl<F: Fn(&TreeIntent) + Send + Sync> TreeEvents for F {
    fn on_intent(&self, intent: &TreeIntent) {
        self(intent);
    }
}

/// The picked key (what `on_pick` gets) and the intents an outcome of a key means.
pub(super) fn from_outcome(
    state: &State,
    outcome: Outcome,
    pressed: Key,
) -> (Option<String>, Vec<TreeIntent>) {
    let of = |n: usize| state.key_of(n).to_owned();
    let open = |n: usize, open: bool| TreeIntent::Toggle { key: of(n), open };
    match outcome {
        Outcome::Picked(n) if pressed == Key::Space => {
            (Some(of(n)), vec![TreeIntent::Select(of(n))])
        }
        Outcome::Picked(n) => (Some(of(n)), vec![TreeIntent::Activate(of(n))]),
        Outcome::Opened(n) => (None, vec![open(n, true)]),
        Outcome::Closed(n) => (None, vec![open(n, false)]),
        Outcome::Menu(n) => (None, vec![TreeIntent::Menu(of(n))]),
        Outcome::Siblings(_) => (
            None,
            state.last_opened().iter().map(|&n| open(n, true)).collect(),
        ),
        Outcome::Ignored | Outcome::Moved(_) => (None, Vec::new()),
    }
}
