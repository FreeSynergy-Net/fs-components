//! What the select chooses when the chosen option is gone (the attribute `after-removal` of the block `select`).
//!
//! Pattern: Strategy — one trait, one object per way (`first`, `none`); a new way is a new object and one line in [`kinds`], the
//! select and its state never ask which way it is. Unknown words fall back to the default, [`First`].

use std::fmt::Debug;
use std::sync::Arc;

use super::model::Entry;

/// The word of the way that is used when the attribute is not set (or not known).
pub const DEFAULT: &str = "first";

/// The way the select chooses again after the chosen option is gone.
pub trait AfterRemoval: Debug + Send + Sync {
    /// The word of the attribute `after-removal`.
    fn name(&self) -> &'static str;

    /// The IRI to choose out of the options that are left (at least one), or nothing.
    fn pick(&self, remaining: &[Entry]) -> Option<String>;
}

/// `first`: the first option that is left (the select is never empty while there are options).
#[derive(Clone, Copy, Debug, Default)]
pub struct First;

impl AfterRemoval for First {
    fn name(&self) -> &'static str {
        "first"
    }

    fn pick(&self, remaining: &[Entry]) -> Option<String> {
        remaining.first().map(|e| e.iri.clone())
    }
}

/// `none`: nothing is chosen; the person chooses again.
#[derive(Clone, Copy, Debug, Default)]
pub struct Nothing;

impl AfterRemoval for Nothing {
    fn name(&self) -> &'static str {
        "none"
    }

    fn pick(&self, _remaining: &[Entry]) -> Option<String> {
        None
    }
}

/// Every way there is: a new way is added here, nowhere else.
fn kinds() -> [Arc<dyn AfterRemoval>; 2] {
    [Arc::new(First), Arc::new(Nothing)]
}

/// The way with this word; an unknown word gives the default way ([`DEFAULT`]).
#[must_use]
pub fn after_removal_named(word: &str) -> Arc<dyn AfterRemoval> {
    kinds()
        .into_iter()
        .find(|k| k.name() == word.trim())
        .unwrap_or_else(|| Arc::new(First))
}
