//! Pattern: none (tests) — the mapping of steps to the editor's graph, the places and the colours; no window.
#![allow(clippy::pedantic)]
mod support;

use blinc_node_editor::{BadgeKind, ConnectionState};
use fs_components_fields::Look;
use fs_components_steps_graph::graph::{arrange, badge_kind, build, edge_state};
use fs_components_steps_graph::theme::editor_theme;
use fs_components_steps_graph::*;
use fs_components_styles::StyleId;
use support::{edges, nodes};

#[test]
fn every_step_is_placed_and_the_flow_runs_left_to_right() {
    let n = nodes();
    let at = arrange(&n, &edges());
    assert_eq!(at.len(), n.len());
    let x = |id: &str| at[n.iter().position(|s| s.id == id).unwrap()].x;
    for e in edges() {
        assert!(x(&e.from) < x(&e.to), "{} -> {}", e.from, e.to);
    }
    // the two branches of the fork stand one above the other, not on one spot
    let y = |id: &str| at[n.iter().position(|s| s.id == id).unwrap()].y;
    assert!((y("test") - y("lint")).abs() > 10.0);
}

#[test]
fn a_given_position_is_kept_and_the_others_are_still_arranged() {
    let mut n = nodes();
    n[0] = n[0].clone().at(500.0, 500.0);
    let at = arrange(&n, &edges());
    assert_eq!((at[0].x, at[0].y), (500.0, 500.0));
    assert!(at[1..].iter().any(|p| (p.x, p.y) != (0.0, 0.0)));
    let all: Vec<_> = nodes().into_iter().map(|s| s.at(1.0, 2.0)).collect();
    assert!(
        arrange(&all, &edges())
            .iter()
            .all(|p| (p.x, p.y) == (1.0, 2.0))
    );
}

#[test]
fn an_edge_to_an_unknown_step_is_left_out() {
    let mut e = edges();
    e.push(StepEdge::new("build", "nowhere"));
    let (_, conns) = build(&nodes(), &e);
    assert_eq!(conns.len(), edges().len());
}

#[test]
fn state_is_told_by_badge_and_edge_not_by_colour_alone() {
    assert_eq!(badge_kind(StepState::Running), Some(BadgeKind::Running));
    assert_eq!(badge_kind(StepState::Done), Some(BadgeKind::Success));
    assert_eq!(badge_kind(StepState::Failed), Some(BadgeKind::Error));
    assert_eq!(badge_kind(StepState::Waiting), None);
    assert_eq!(edge_state(StepState::Done), ConnectionState::Success);
    assert_eq!(edge_state(StepState::Failed), ConnectionState::Error);
    assert_eq!(edge_state(StepState::Running), ConnectionState::Running);
    let (inst, _) = build(&nodes(), &edges());
    let cancelled = inst.iter().find(|i| i.id.as_str() == "notify").unwrap();
    assert!(cancelled.disabled);
    assert!(inst.iter().filter(|i| i.disabled).count() == 1);
}

#[test]
fn a_fork_is_a_diamond_and_a_word_of_the_host_is_the_subtitle() {
    let n = nodes();
    let (inst, _) = build(&n, &edges());
    let shape = |id: &str| {
        format!(
            "{:?}",
            inst.iter().find(|i| i.id.as_str() == id).unwrap().shape
        )
    };
    assert_eq!(shape("check"), "Some(Diamond)");
    assert_eq!(shape("build"), "Some(Rectangle)");
    // the editor draws the title from `component`; one template serves every step of that title
    let by = |id: &str| inst.iter().find(|i| i.id.as_str() == id).unwrap();
    assert_eq!(by("check").component, "Checks pass?");
    let flow = fs_components_steps_graph::theme::flow(&Look::new(StyleId::Admin, false));
    let count = |s: &[StepNode]| fs_components_steps_graph::graph::templates(s, &flow).len();
    assert_eq!(count(&n), n.len());
    let mut twice = n.clone();
    twice.push(StepNode::new("again", "Build"));
    assert_eq!(count(&twice), n.len());
    assert_eq!(
        inst.iter()
            .find(|i| i.id.as_str() == "sign")
            .unwrap()
            .subtitle
            .as_deref(),
        Some("command")
    );
}

#[test]
fn colours_are_the_palette_of_the_style_in_both_appearances() {
    for id in [
        StyleId::Admin,
        StyleId::Simple,
        StyleId::Apple,
        StyleId::Windows,
    ] {
        let (l, d) = (Look::new(id, false), Look::new(id, true));
        let (tl, td) = (editor_theme(&l), editor_theme(&d));
        assert_eq!(
            tl.edge_success_color,
            Some(Look::color(l.palette().success))
        );
        assert_eq!(td.edge_error_color, Some(Look::color(d.palette().error)));
        assert_eq!(td.node_body_fill, Some(Look::color(d.palette().panel)));
        assert_ne!(
            tl.node_body_fill, td.node_body_fill,
            "{id:?}: dark differs from light"
        );
    }
}
