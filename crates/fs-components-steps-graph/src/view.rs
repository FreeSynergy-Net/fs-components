//! The component: a read-only view of the steps in the node editor.
//!
//! Pattern: Adapter + Facade — one clonable handle (`StepsGraph`) over a `NodeEditor`; the host
//! gives a source and events, the editor draws. The reader can look, move the view and choose a
//! step; no edge is made or removed (every connection request is rejected, every other request
//! event is dropped, the host's model is the only truth).

use std::sync::Arc;

use blinc_layout::div::Div;
use blinc_node_editor::{
    EditorEvent, LayoutStrategy, MinimapConfig, NodeEditor, ValidationOutcome,
};
use fs_components_fields::Look;

use crate::graph::{Flow, arrange, build, fit, templates};
use crate::source::{NoEvents, StepsEvents, StepsSource};
use crate::theme::{editor_theme, flow};

/// The size of a node the editor draws by default (its theme default), for framing the view.
const NODE_SIZE: (f32, f32) = (180.0, 72.0);

/// The steps graph.
pub struct StepsGraph {
    editor: NodeEditor<Flow, (), (), ()>,
    source: Arc<dyn StepsSource>,
    events: Arc<dyn StepsEvents>,
}

impl StepsGraph {
    /// A graph over `source`, in the colours of `look`. `key` names the view for Blinc's canvas state.
    pub fn new(key: &str, source: Arc<dyn StepsSource>, look: Look) -> Self {
        let nodes = source.nodes();
        let editor = NodeEditor::new(key)
            .with_templates(templates(&nodes, &flow(&look)))
            .with_theme(editor_theme(&look))
            .with_layout(LayoutStrategy::Manual)
            .with_minimap(MinimapConfig {
                enabled: false,
                ..MinimapConfig::default()
            })
            .on_connect_request(|_| ValidationOutcome::Reject {
                reason: String::new(),
            });
        Self {
            editor,
            source,
            events: Arc::new(NoEvents),
        }
    }

    /// Tell `events` what the reader chose.
    #[must_use]
    pub fn events(mut self, events: Arc<dyn StepsEvents>) -> Self {
        self.events = events;
        self
    }

    /// Read the source again and frame it in a view of `w` x `h` (call after the host data changed).
    pub fn refresh(&self, w: f32, h: f32) {
        let (nodes, edges) = (self.source.nodes(), self.source.edges());
        let (instances, connections) = build(&nodes, &edges);
        self.editor
            .set_graph(instances, connections, Vec::new(), Vec::new());
        let (zoom, pan) = fit(&arrange(&nodes, &edges), NODE_SIZE, w, h, 24.0);
        self.editor.set_viewport(zoom, pan);
    }

    /// Pass on the reader's choices and drop every request to change the graph; call once per frame (or after input).
    pub fn pump(&self) {
        for event in self.editor.drain_events() {
            if let EditorEvent::NodeClicked { id, .. } = event {
                self.events.select_step(id.as_str());
            }
        }
    }

    /// The element to mount.
    pub fn element(&mut self, w: f32, h: f32) -> Div {
        self.refresh(w, h);
        self.editor.element()
    }
}
