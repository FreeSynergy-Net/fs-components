# fs-components-kanban - Design

ONE board element (ADR 0066: the program gives data, ports and words; this crate draws). Entry of the board `views()` draws: `View` (`form/view.rs`, over `BoardBench`; feature `form`).

**Pattern: Ports and Adapters (Hexagonal).** The element ([`BoardBench`]) is the core and owns its ports (`BoardSource`, `BoardEvents`, `DetailContent`). It takes data (columns with cards) and gives requests back (`MoveRequest`, `NewCard`); every source is an adapter on those ports. The forms adapter (`FormSource`, `FormEvents`, `View`; directory `src/form/`, feature `form`, on by default) is the only part with channel names; without the feature the crate is the pure element and has no direct dependency on `fs-components-core` (transitively it still arrives through widgets/fields, see `cargo tree -i`; CI: `cargo check -p fs-components-kanban --no-default-features`). `fs-components` feature `views` turns it on. Inside: ONE state machine (enum based, over the shared `Sorter`) + Command (`MoveRequest`); deviation from GoF State: enums, no state objects.

## Pattern map

| Where | Pattern | Why |
|---|---|---|
| `model.rs` | Value object | `Card`, `Column`, `Due`, `Operation`: plain data, texts already in the reader's language |
| `requests.rs` | Value object + Command | `MoveRequest`, `NewCard`, `Answer`, `Reason`, `Question`, `ColumnAction`, `ContextTarget`, `FilterState` |
| `source.rs` | Port (Strategy) + Null object | `BoardSource` (what is shown, what is supported), `BoardEvents` (what the person wants), `NoEvents` |
| `state.rs`, `state_*.rs` | State machine (enum) + Command | `BoardState`: cursor, held card, notice, undo; EVERY way (mouse, key, click, menu command, undo) ends in `place` and yields the same `MoveRequest` |
| `board_grid.rs`, `view_cell.rs`, `bands.rs` | Strategy (`CellView` of the `grid`) + Template method | the columns are the grid's columns, a plain board is one row, lanes are a treegrid (a spanning row per lane); the cell holds the cards and the foot |
| `places.rs`, `sizes.rs`, `scroll.rs` | Adapter (cells and cards to `MeasuredTargets` and `CardEvents` of the `card` component) | the pointer gesture is the card component's (4 px rule, carry, ghost); the places are measured from the laid-out tree; auto-scroll; widths only |
| `commands.rs`, `bench_menu.rs` | Command | menu commands `board.*` |
| `bench.rs`, `bench_*.rs` | Facade + Observer | `BoardBench`: one clonable handle; change state, tell the host, redraw the live area only |
| `bench_guard.rs` | Memento + Proxy | `with_source`: the program is asked on a copy of the state, never under the lock; the guard counts changes |
| `view*.rs`, `card_line.rs` | View function | state in, Blinc elements out; the facts are drawn by the field components (`FieldSlot::compact_view`) |
| `wip.rs`, `quick.rs`, `meta.rs` | none (pure functions) | WIP mark (counts hidden cards, never locks), quick entry (several lines ask first), card text |
| `detail.rs` | Template method + Strategy | the frame at the side; what stands in it is the program's (`DetailContent`) |
| `labels.rs`, `styles.rs`, `texts/` | Factory method | the element brings its own words (`MessageFormat` 2) and its style sheet |
| `memory.rs` | Test double | `MemoryBoard` |
| `form/source.rs`, `form/events.rs`, `form/read.rs`, `form/view.rs`, `form/dialogs.rs`, `form/ask.rs` | Adapter (Ports and Adapters) + Abstract Factory | `FormInput`/`FormWrite` to the ports; channel names live only here; the gesture side (`FormWrite::fire`, core) is not used yet (P5c) |

## Data boundary

`Column` (key, title, `limit` = WIP, cards), `Card` (key, title, subtitle, due, progress, assignees, facts), `Operation` (`AddColumn`, `Rename`, `Limit`, `Move`, `AddCard`). Texts are plain data in the reader's language. `BoardSource::supports(op)` is read on every build: a control of an unsupported operation is drawn disabled in its normal size, the reason in a tooltip (`disabled::wrap`, ADR 0096 H-K5), and unlocks by itself. Card facts: `Card::fact` / `fact_or_more` (limit `DEFAULT_FACTS`, "+ N more" says what did not fit). Channels of the form `cards-in-columns` read as facts (`form/read.rs`): `facts` (one value per mapped field, label `fact.<field>`), plus `assignee` (repeatable, one value per person; the card shows the initials, at most three, then "+N"; a `facts` field also mapped to `assignee` is not drawn twice; a `facts` value count that differs from the field count is drawn under `fact.facts`, never under a wrong label), plus `priority` (`fact.priority`, block `field-integer`) and `estimated` (`fact.estimated`, ISO duration, `field-duration`); the two come first, a `facts` field of the same name wins (no double). The labels are translation keys, translated by the host, not by this crate; frame elements: `DEFAULT_ELEMENTS`.

## Moves

One state machine for every way: mouse (press, 4 px, carry, release; auto-scroll), keys with modifiers (Shift+arrows reorder, Home/End, N; every Ctrl key is left to the host: undo by key is `app.undo`, one undo path, the board has only the "Undo" button), click-to-move (a held card, then a click on a column), the move buttons in the frame at the side and the menu commands `board.to:<column>`. A finished move is a `MoveRequest`; the program answers `Accepted`, `Refused(reason)` or `Ask(question)`. The right to move is asked before every gesture and checked in `place`; a card carried when the right goes is given back, nothing is sent.

## Known limits (named, not hidden)

- Fixed widths (`COLUMN_W`, `HEAD_H`, `FOOT_H`, `DETAIL_W`; a card is as high as its content): the places a card can land are MEASURED from the laid-out tree (`places.rs`), so no height is assumed; the columns stand in one row and the wrapping belongs INTO the element (flow bundle). New code assumes no number of columns.
- `NewCard.top` is not sent: the slot `quick-add` of the contract (block `board`) has the arguments `title`, `column`, `lane` only, so a `top` argument would break the contract; it needs a contract change by the owner (the crate cannot do it alone). `Collapse` has no effect: the board draws no folded column and the forms adapter ignores the action (`form/dialogs.rs`); the board's own menu does not offer it (`column_menu_actions` is a list for hosts). "Moving cards: not finished yet" (`board-move-soon`) is honest: it is shown only when `supports(Move)` is false (test `a_supported_move_never_says_soon_an_unsupported_one_does`); lanes: `BoardSource::lane_plan` (`LanePlan::Off`/`Missing`/`On`) draws a spanning row per lane of the grid (`board_grid.rs`, folding = the grid's open rows, model `swimlanes::lanes_of`); a card is carried between lanes too: the request names `from_lane` and `to_lane` (the lane `-none` = no value), only the field `assignee` groups today. The forms adapter fills the plan from `FormInput::heads` (`None` = Off, `Some(Heads::Missing)` = Missing, `Some(Heads::Rows)` = On with grouping `assignee`; keys of the heads are already matched by the host, nothing is guessed). `Column.lane` stays the interim way for `create`.
- The program is never asked with the state lock held: `BoardBench::with_source` runs `load`, `place`, `key`, `click_cell`, `answered` on a COPY of the state and swaps it in (Memento; a `rev` counter detects a change meanwhile and runs again, after 8 rounds it runs under the lock as before). A host may read the board (`snapshot`, `read`) from inside `columns`, `can_drop`, `locked`, `supports`, `generation` (test `tests/board_reentrant.rs`). A host that WRITES the board state from inside those calls is not covered.

## Blinc notes

Clicks bubble to ancestors and there is no way to stop them. So a click target that has buttons next to it is a transparent layer after the content with the buttons as its siblings, and controls inside a column tell the column through a mark that the click is theirs.

## Tests

`tests/board_*.rs` drive the real element through Blinc's tree and router (`board_common`): moves, keys, click, pointer, reasons, withdrawn rights, limits, facts, progress, locked controls, pictures. `form_events.rs`, `board_form.rs`, `board_mount.rs`: the forms adapter. `lanes.rs`, `limits.rs`: reading of lanes and the facts setting. `board_host/` is the host double the replay and app tests use.
