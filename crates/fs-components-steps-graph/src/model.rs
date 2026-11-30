//! The plain data of the steps graph: nodes, edges, state, optional position.
//!
//! Pattern: Value object — small immutable types the host fills; no workflow knowledge, only
//! ids, titles, a kind word, a state and links. The state codes are those of RFC 8984 `progress`
//! (the same as the `state` channel of the form `bars-in-time`), so one source can feed both.

/// The state of one step. Colour comes later from the palette roles of the current style, never
/// from here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepState {
    /// Not started (`needs-action`); the default.
    #[default]
    Waiting,
    /// Running (`in-process`).
    Running,
    /// Done (`completed`).
    Done,
    /// Failed (`failed`).
    Failed,
    /// Skipped or cancelled (`cancelled`).
    Cancelled,
}

impl StepState {
    /// The state for an RFC 8984 `progress` code; any other code is `Waiting`.
    pub fn from_code(code: &str) -> Self {
        match code {
            "in-process" => Self::Running,
            "completed" => Self::Done,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            _ => Self::Waiting,
        }
    }
}

/// What a step is, as the host calls it (a word the host owns: `command`, `branch`, `gate` …).
/// The component only prints it as a small label and may choose a node shape for the few kinds
/// named in [`StepKind`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum StepKind {
    /// An ordinary step (the default).
    #[default]
    Action,
    /// A fork: more than one edge leaves it.
    Branch,
    /// Another word of the host.
    Other(String),
}

/// A place on the canvas, in canvas units. Both values must be finite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    /// Left edge.
    pub x: f32,
    /// Top edge.
    pub y: f32,
}

/// One node.
#[derive(Clone, Debug, PartialEq)]
pub struct StepNode {
    /// Identity, handed back by `select_step`.
    pub id: String,
    /// Title, already text.
    pub title: String,
    /// Kind of the step.
    pub kind: StepKind,
    /// State of the step.
    pub state: StepState,
    /// Place; `None` = the component arranges it (layered layout).
    pub position: Option<Position>,
}

impl StepNode {
    /// An ordinary waiting step without a position.
    pub fn new(id: &str, title: &str) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            kind: StepKind::Action,
            state: StepState::Waiting,
            position: None,
        }
    }

    /// The same step in another state.
    #[must_use]
    pub fn state(mut self, state: StepState) -> Self {
        self.state = state;
        self
    }

    /// The same step of another kind.
    #[must_use]
    pub fn kind(mut self, kind: StepKind) -> Self {
        self.kind = kind;
        self
    }

    /// The same step at a fixed place.
    #[must_use]
    pub fn at(mut self, x: f32, y: f32) -> Self {
        self.position = Some(Position { x, y });
        self
    }
}

/// One edge from a step to the next. An id that is not in the nodes is left out when drawing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepEdge {
    /// Id of the step the edge leaves.
    pub from: String,
    /// Id of the step the edge enters.
    pub to: String,
}

impl StepEdge {
    /// An edge.
    pub fn new(from: &str, to: &str) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
        }
    }
}
