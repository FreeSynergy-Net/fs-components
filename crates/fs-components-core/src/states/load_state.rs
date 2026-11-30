//! `Load`: the state of something that is fetched, neutral (no toolkit type).
//!
//! Pattern: State – the enum names the four states besides "ready"; `Surface` (in `load.rs` of `fs-components-core`) decides
//! what is shown for each.

/// The state of something that is fetched.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Load {
    /// On its way.
    Loading,
    /// Fetched, and there is nothing.
    Empty,
    /// Could not be fetched; the reason in the person's words.
    Failed(String),
    /// Some of it arrived; `missing` names what did not, out of `total`.
    Partial {
        /// The names of what could not be shown.
        missing: Vec<String>,
        /// How many there should have been.
        total: usize,
    },
    /// All of it is there.
    Ready,
}
