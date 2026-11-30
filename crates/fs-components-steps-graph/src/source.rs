//! The two boundaries to the host: where nodes and edges come from and who hears of choices.
//!
//! Pattern: Strategy (`StepsSource`, `StepsEvents`) with a Null object (`NoEvents`). The view
//! asks the source on every build, so the host stays the one owner of its data. Same shape as
//! `TimelineSource` / `TimelineEvents` of `fs-components-timeline`.

use crate::model::{StepEdge, StepNode};

/// Where nodes and edges come from.
pub trait StepsSource: Send + Sync {
    /// The nodes, in order.
    fn nodes(&self) -> Vec<StepNode>;
    /// The edges (ids not in `nodes` are left out when drawing).
    fn edges(&self) -> Vec<StepEdge>;
}

/// A fixed list.
#[derive(Clone, Debug, Default)]
pub struct VecSource {
    /// The nodes.
    pub nodes: Vec<StepNode>,
    /// The edges.
    pub edges: Vec<StepEdge>,
}

impl StepsSource for VecSource {
    fn nodes(&self) -> Vec<StepNode> {
        self.nodes.clone()
    }
    fn edges(&self) -> Vec<StepEdge> {
        self.edges.clone()
    }
}

/// What the graph tells the host. Every method has an empty default; the graph is read-only for
/// the reader (no edge is made or removed by dragging), so there is no edit event.
pub trait StepsEvents: Send + Sync {
    /// The reader chose a step (click or keys).
    fn select_step(&self, _id: &str) {}
}

/// Hears nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoEvents;

impl StepsEvents for NoEvents {}
