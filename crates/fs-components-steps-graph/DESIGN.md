# fs-components-steps-graph - Design (stage 1: interface)

Steps as a graph (nodes, edges, one state per step). A thin adapter on `project-blinc/blinc_node_editor` follows in stage 2 (Pattern: Adapter; nothing of a graph is rebuilt here). The component knows no workflow: it takes data.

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
| stage 2 view | Adapter | maps these types to `NodeTemplate` / `NodeInstance` / `Connection` of the editor |
