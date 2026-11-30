//! `fs-components-steps-graph`: steps (of a workflow or any other flow) as a graph of nodes and
//! edges, one state per step.
//!
//! The component knows no workflow: it takes plain data (`StepNode`, `StepEdge`, optional
//! positions) through a trait (`StepsSource`) and tells the host what the reader did through
//! another (`StepsEvents`). Stage 1 is this interface only; the drawing (an adapter on
//! `blinc_node_editor`) follows in stage 2.
//!
//! Pattern: none — this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]

pub mod graph;
pub mod model;
pub mod source;
pub mod theme;
pub mod view;

pub use model::{Position, StepEdge, StepKind, StepNode, StepState};
pub use source::{NoEvents, StepsEvents, StepsSource, VecSource};
pub use view::StepsGraph;
