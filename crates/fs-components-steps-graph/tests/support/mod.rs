//! Test support: one flow of eight steps with a fork, in every state.
//!
//! Pattern: none (tests).
#![allow(clippy::pedantic, dead_code)]

use fs_components_steps_graph::*;

pub fn nodes() -> Vec<StepNode> {
    vec![
        StepNode::new("build", "Build").state(StepState::Done),
        StepNode::new("check", "Checks pass?")
            .kind(StepKind::Branch)
            .state(StepState::Done),
        StepNode::new("test", "Test").state(StepState::Running),
        StepNode::new("lint", "Lint").state(StepState::Failed),
        StepNode::new("package", "Package"),
        StepNode::new("sign", "Sign").kind(StepKind::Other("command".into())),
        StepNode::new("publish", "Publish"),
        StepNode::new("notify", "Notify").state(StepState::Cancelled),
    ]
}

pub fn edges() -> Vec<StepEdge> {
    [
        ("build", "check"),
        ("check", "test"),
        ("check", "lint"),
        ("test", "package"),
        ("lint", "package"),
        ("package", "sign"),
        ("sign", "publish"),
        ("publish", "notify"),
    ]
    .iter()
    .map(|(a, b)| StepEdge::new(a, b))
    .collect()
}

pub fn source() -> VecSource {
    VecSource {
        nodes: nodes(),
        edges: edges(),
    }
}
