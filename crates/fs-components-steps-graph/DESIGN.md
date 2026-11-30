# fs-components-steps-graph - Design

Steps as a graph (nodes, edges, one state per step). A thin adapter on `project-blinc/blinc_node_editor` (rev 248be85d, pinned; Pattern: Adapter; nothing of a graph is rebuilt here). Entry: `StepsGraph::new(key, source, look).events(events).element(w, h)`. The component knows no workflow: it takes data.

## Data boundary (stable)

| Type | Role |
|---|---|
| `StepNode` (id, title, `StepKind`, `StepState`, `Option<Position>`) | one node; no position = arranged by the layered layout of the editor |
| `StepEdge` (from, to) | one edge; unknown ids are left out |
| `StepState` | Waiting, Running, Done, Failed, Cancelled = RFC 8984 `progress` codes (`StepState::from_code`), same codes as `bars-in-time` `state` |
| trait `StepsSource` | `nodes()`, `edges()`; read on every build; `VecSource` for a fixed list |
| trait `StepsEvents` | `select_step`; default does nothing (`NoEvents`) |

## Contract sketch (for C2, form `steps-graph`)

Forms: `steps-graph@^1.0.0`, channels `label` (title), `kind`, `state` (RFC 8984 progress code), `next` (ids of the following steps = edges), optional `x`/`y`. Standard shown: RFC 8984 `progress` for the state. Colours: only slots of the current style (palette roles), never fixed colours. Read-only for the reader; changes go through the host's module commands. The block entry `[block.steps-graph]` in `contract/blocks/widgets.toml` is added in stage 2 together with the parts the view really has.

## Pattern map

| Where | Pattern | Why |
|---|---|---|
| `model.rs` | Value object | small immutable data |
| `source.rs` | Strategy + Null object | the host owns data and decides what a choice means |
| `graph.rs` | Adapter (pure functions) | steps to `NodeInstance` / `Connection`; places (layered layout where none is given), framing of the view; tested without a window |
| `theme.rs` | Adapter | `Palette` (through `Look`) to `NodeEditorTheme`; no fixed colour |
| `view.rs` | Adapter + Facade | one handle over `NodeEditor`; read-only for the reader |

## How the editor is used (stage 2, facts from the source at rev 248be85d)

- **Read-only without editing the editor:** the editor has no read-only switch; it only emits request events and the host applies them. So every connect request is rejected (`on_connect_request`), and `pump()` hands on only `NodeClicked` and drops the rest. Moving a node on screen is the editor's own view state and does not touch the data.
- **Title and shape:** the editor draws the title of a node from `NodeInstance::component` (the template's display name is only for a palette) and the shape from the instance. So `component` is the step title (one template per distinct title) and the shape is set per instance (fork = diamond).
- **State:** badge (running pulse, done check, failed sign), the colour of the edge leaving the step (state of the step), and a greyed-out body for `Cancelled` (`disabled`); waiting is the quiet look. Colours from the palette roles (`panel`, `border`, `text`, `accent_text`, `success`, `error`, `text_weak`, `focus`) of the current style, light and dark.
- **View:** minimap off; the zoom and pan are computed from the places (`graph::fit`) because `zoom_to_fit` needs a first paint. Layered layout runs left to right (layer 240, in layer 96) for steps without a position.
- **Pin:** `[patch."https://github.com/project-blinc/Blinc.git"]` in the workspace root bends the editor's Blinc crates to the fork tag `fs-blinc-3.2` (`cargo tree -d`: one `blinc_core`). A program that depends on this crate needs the same `[patch]` at its top. Text of a state word on the node is not drawn (the editor has no slot for it without its content portal); the state is told by badge and edge.

## Tests

`tests/graph.rs` (no window): places, order left to right, a fork's branches apart, kept positions, unknown edges, badge and edge per state, shape, title, colours from the palette in four styles light and dark. `tests/view_pictures.rs` (graphics adapter): all four styles, light and dark, pictures into `FS_COMP_SHOTS`; the host hears nothing until the reader chooses.
