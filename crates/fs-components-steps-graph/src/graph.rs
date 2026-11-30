//! Plain steps to the node editor's graph: templates, instances, connections, positions.
//!
//! Pattern: Adapter — maps the data types of this crate to `NodeTemplate` / `NodeInstance` /
//! `Connection` of `blinc_node_editor`; nothing of a graph is built here. Pure functions, tested
//! without a window.

use std::collections::HashSet;

use blinc_core::{Color, Point};
use blinc_node_editor::{
    BadgeKind, Connection, ConnectionState, Direction, LayeredConfig, LayoutStrategy, NodeId,
    NodeInstance, NodeShape, NodeTemplate, PortAddress, PortCategory, PortDesc, PortKind,
    StatusBadge, apply_layout,
};

use crate::model::{StepEdge, StepKind, StepNode, StepState};

const IN: &str = "in";
const OUT: &str = "out";

/// The one kind of port: the flow from a step to the next. Only the colour (a slot of the style).
#[derive(Clone, Debug)]
pub struct Flow(pub Color);

impl PortKind for Flow {
    fn compatible_with(&self, _other: &Self) -> bool {
        true
    }
    fn label(&self) -> String {
        String::new()
    }
    fn accent(&self) -> Color {
        self.0
    }
    fn category(&self) -> PortCategory {
        PortCategory::Control
    }
}

/// The templates: one per distinct title. The editor draws the TITLE of a node from its `component` (the template's display name
/// only shows in a palette we do not have), so `component` is the title and the template of that name carries the two ports.
pub fn templates(nodes: &[StepNode], flow: &Flow) -> Vec<NodeTemplate<Flow>> {
    let mut seen = HashSet::new();
    nodes
        .iter()
        .filter(|n| seen.insert(n.title.as_str()))
        .map(|n| {
            NodeTemplate::new(n.title.as_str(), n.title.as_str())
                .with_input(PortDesc::new(IN, IN, Direction::Input, flow.clone()))
                .with_output(PortDesc::new(OUT, OUT, Direction::Output, flow.clone()))
        })
        .collect()
}

/// The shape of a kind of step: a fork is a diamond (the editor reads it from the instance, not from the template).
pub fn shape_of(kind: &StepKind) -> NodeShape {
    match kind {
        StepKind::Branch => NodeShape::Diamond,
        StepKind::Action | StepKind::Other(_) => NodeShape::Rectangle,
    }
}

/// The badge of a state (`Waiting` and `Cancelled` carry none: waiting is the quiet look, cancelled is greyed out).
pub fn badge_of(state: StepState) -> Option<StatusBadge> {
    match state {
        StepState::Running => Some(StatusBadge::running()),
        StepState::Done => Some(StatusBadge::success()),
        StepState::Failed => Some(StatusBadge::error(1)),
        StepState::Waiting | StepState::Cancelled => None,
    }
}

/// The kind of badge of a state, for tests.
pub fn badge_kind(state: StepState) -> Option<BadgeKind> {
    badge_of(state).map(|b| b.kind)
}

/// The edge state that tells where the flow stands: the state of the step it leaves.
pub fn edge_state(from: StepState) -> ConnectionState {
    match from {
        StepState::Running => ConnectionState::Running,
        StepState::Done => ConnectionState::Success,
        StepState::Failed => ConnectionState::Error,
        StepState::Waiting | StepState::Cancelled => ConnectionState::Pending,
    }
}

/// Places of all nodes: the given one where there is one, else the layered layout (left to right).
/// Edges with an unknown id are left out first.
pub fn arrange(nodes: &[StepNode], edges: &[StepEdge]) -> Vec<Point> {
    let known = known_edges(nodes, edges);
    let bare: Vec<NodeInstance<()>> = nodes
        .iter()
        .map(|n| instance(n, Point::new(0.0, 0.0)))
        .collect();
    let laid = if nodes.iter().all(|n| n.position.is_some()) {
        Vec::new()
    } else {
        apply_layout::<(), (), ()>(
            &LayoutStrategy::Layered(LayeredConfig::default()),
            &bare,
            &connections(nodes, &known),
            &[],
        )
    };
    nodes
        .iter()
        .enumerate()
        .map(|(i, n)| match n.position {
            Some(p) if p.x.is_finite() && p.y.is_finite() => Point::new(p.x, p.y),
            _ => laid.get(i).copied().unwrap_or(Point::new(0.0, 0.0)),
        })
        .collect()
}

/// The editor's nodes and connections for the data, ready for `set_graph`.
pub fn build(
    nodes: &[StepNode],
    edges: &[StepEdge],
) -> (Vec<NodeInstance<()>>, Vec<Connection<()>>) {
    let known = known_edges(nodes, edges);
    let at = arrange(nodes, edges);
    let instances = nodes.iter().zip(at).map(|(n, p)| instance(n, p)).collect();
    (instances, connections(nodes, &known))
}

fn known_edges<'a>(nodes: &[StepNode], edges: &'a [StepEdge]) -> Vec<&'a StepEdge> {
    let ids: HashSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    edges
        .iter()
        .filter(|e| ids.contains(e.from.as_str()) && ids.contains(e.to.as_str()))
        .collect()
}

fn instance(n: &StepNode, at: Point) -> NodeInstance<()> {
    let mut i = NodeInstance::new(NodeId::new(n.id.as_str()), n.title.as_str(), at)
        .with_shape(shape_of(&n.kind))
        .with_disabled(n.state == StepState::Cancelled);
    if let StepKind::Other(word) = &n.kind {
        i = i.with_subtitle(word.as_str());
    }
    match badge_of(n.state) {
        Some(b) => i.with_badge(b),
        None => i,
    }
}

fn connections(nodes: &[StepNode], edges: &[&StepEdge]) -> Vec<Connection<()>> {
    edges
        .iter()
        .map(|e| {
            let state = nodes
                .iter()
                .find(|n| n.id == e.from)
                .map_or(StepState::Waiting, |n| n.state);
            Connection::new(
                PortAddress::new(NodeId::new(e.from.as_str()), OUT),
                PortAddress::new(NodeId::new(e.to.as_str()), IN),
            )
            .with_state(edge_state(state))
        })
        .collect()
}

/// The zoom and pan that frame all `at` places (nodes of `size`) in a view of `w` x `h` with a margin; never zoomed in past 1.
/// Pan is in canvas units (screen = (canvas + pan) * zoom). No place: zoom 1, no pan.
pub fn fit(at: &[Point], size: (f32, f32), w: f32, h: f32, margin: f32) -> (f32, Point) {
    let Some(first) = at.first() else {
        return (1.0, Point::new(0.0, 0.0));
    };
    let (mut lo, mut hi) = (*first, Point::new(first.x + size.0, first.y + size.1));
    for p in at {
        lo = Point::new(lo.x.min(p.x), lo.y.min(p.y));
        hi = Point::new(hi.x.max(p.x + size.0), hi.y.max(p.y + size.1));
    }
    let (bw, bh) = ((hi.x - lo.x).max(1.0), (hi.y - lo.y).max(1.0));
    let zoom = ((w - 2.0 * margin) / bw)
        .min((h - 2.0 * margin) / bh)
        .clamp(0.05, 1.0);
    (
        zoom,
        Point::new((w / zoom - bw) / 2.0 - lo.x, (h / zoom - bh) / 2.0 - lo.y),
    )
}
