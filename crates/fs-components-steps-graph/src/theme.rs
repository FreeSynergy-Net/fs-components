//! The colours of the graph: palette roles of the current style, never fixed colours.
//!
//! Pattern: Adapter — `Palette` of `fs-components-styles` (through `Look`) in, `NodeEditorTheme` of
//! the editor out. The state of a step is told by the badge (check, warning sign, pulse), the edge
//! it leaves and a greyed-out body, so colour is never the only sign.

use blinc_node_editor::NodeEditorTheme;
use fs_components_fields::Look;

use crate::graph::Flow;

/// The editor's theme for `look`: panel for the body, border for lines, `success` / `error` / accent for states.
pub fn editor_theme(look: &Look) -> NodeEditorTheme {
    let p = look.palette();
    let c = Look::color;
    NodeEditorTheme {
        node_body_fill: Some(c(p.panel)),
        node_body_stroke: Some(c(p.border)),
        node_header_fill: Some(c(p.panel)),
        node_title_color: Some(c(p.text)),
        node_subtitle_color: Some(c(p.text_weak)),
        node_selected_outline: Some(c(p.focus)),
        port_stroke: Some(c(p.border)),
        edge_default_color: Some(c(p.border)),
        edge_pending_color: Some(c(p.text_weak)),
        edge_running_color: Some(c(p.accent_text)),
        edge_success_color: Some(c(p.success)),
        edge_warning_color: Some(c(p.text_weak)),
        edge_error_color: Some(c(p.error)),
        edge_selected_outline: Some(c(p.focus)),
        badge_info_color: Some(c(p.text_weak)),
        badge_warning_color: Some(c(p.text_weak)),
        badge_error_color: Some(c(p.error)),
        badge_success_color: Some(c(p.success)),
        badge_running_color: Some(c(p.accent_text)),
        ..NodeEditorTheme::default()
    }
}

/// The colour of the ports: the weak text of the style.
pub fn flow(look: &Look) -> Flow {
    Flow(Look::color(look.palette().text_weak))
}
