# fs-components-calendar-grid - Design

Month grid, week grid and day column (time axis) of a calendar, as one component (ADR 0066: the program gives data, a trait and words; this crate draws). Entry: `CalendarGrid::new(state, source, say, look).events(..).build(width, height)`.

## Data boundary (stable)

| Type | Role |
|---|---|
| `GridItem`, `Tone`, `Day`, `Moment` | plain data, already localised (time zone is the caller's job); no JSCalendar type. All-day items cover `start.day..=end.day`; timed items end exclusive. |
| trait `GridSource` | where items of a range come from (`VecSource` for a fixed list); asked on every build. |
| trait `GridEvents` | `select_slot`, `select_item`, `navigated`; all default to nothing (`NoEvents`). |
| `Nav`, `Mode`, `Slot` | navigation message, month/week/day, a chosen day (+ minute on a time axis). |

Words are ids of the catalog `texts/{en,de}.mf2` (`calendar-view-month|week|day|agenda`, `calendar-today|previous|next|week-short|all-day|empty|more`), answered by the chain host (`ctx.say`), then the catalog, then the key (`texts.rs`). Names of weekdays, months and days are never ours: they come from `DrawCtx.dates` (CLDR over ICU4X, `names.rs`); the week starts with `dates.first_weekday()` unless the place says `view.week-start`. Looks come only from `fs-components-styles` through `Look` (Admin/Fiori, Simple, Apple, Windows all drawn in a test, no extra code).

## Pattern map

| Where | Pattern | Why |
|---|---|---|
| `calendar_core/day.rs`, `model.rs` | Value object | dates and items compare by value |
| `calendar_core/*` | Adapter + Strategy | `read_bars` (rows by channel in, entries out, the one reader of `bars-in-time` for grid and timeline; `color` read by `Rgba::from_css` of the styles), `partial_notice`, `today`; moved here from the dropped `calendar-view` (ADR 0005, 0050) |
| `source.rs` | Strategy + Null object | the host owns data and decides what a choice means |
| `state.rs` | State | one set of transitions for buttons, clicks and keys |
| `layout.rs`, `axis.rs`, `spans.rs` | none (pure functions) | days of a range, side-by-side lanes, bars over several days, minutes to pixels; tested without a window |
| `handle.rs` | Facade + Observer | one clonable handle; a change updates the state, tells the host, redraws the live area only |
| `view/*` | View function / Adapter | state and measures in, Blinc elements out |
| `drag.rs` | Command + State | the three drag gestures as intents the host may refuse (`DragIntent`: Create, Move and Resize, all built) and the pure state of a drag; split over `drag.rs` (the intents), `drag_span.rs` (range and pointer-to-slot maths), `drag_carried.rs` (an item carried or stretched), `drag_machine.rs` (`Drag`, the state of one gesture), `handle_drag.rs` (the handle's drag methods) |
| `view/preview.rs` | Observer | the preview rectangle in its own live region (`drag_live`), so a moving pointer never rebuilds the columns that hold the pressed element |
| `view/keys.rs` | Adapter | Blinc key events to `Key` (copy of a private helper of `fs-components-widgets`; move to a shared crate when one exists) |

## Behaviour

- Month: six rows, bars across the days an item covers (cut at week ends), "+N" when the cell is full. Week/day: header, all-day row (all-day and multi-day items), scrolling axis of 24 hours, overlapping items side by side, now line, marked slot, today mark (accent disc).
- Selection: one thing is selected (slot or item). Click on cell/column/bar, arrow keys (month: day, week; timed: day, slot), PageUp/PageDown navigate, Home is today, Enter/Space choose the slot.
- Variant `compact` (place `variant=compact`, month only): the small calendar of a side bar. Strategy `CellPainter` (`view/painter.rs`): `Bars` draws the full month, `Marks` a number and a mark (part `mark`, accent dot) under every day with items; no toolbar, no bar titles; today is the accent disc, the selected day a tinted cell. With `view.week-numbers` the column is narrower and has no head text. Week and day ignore the variant.
- Updates: the toolbar and body live in one `Live` region; a change rebuilds that region only, never per frame.

## Tests

`tests/drag_state.rs` (no window: range maths, carried item, state machine, what the host hears, Escape, refusal, defaults), `tests/drag_pictures.rs` (the preview laid out and drawn, week and month, light and dark). `tests/model.rs`: civil dates, ranges, spans, lanes, minutes/pixels, navigation, keys, source. `tests/view.rs`: drawn offscreen in all four styles, driven by clicks and keys through Blinc's event router.

## Unsupported (named, not built)

- Drag gestures: create, move and resize are built (section Drag). Not built: auto-scroll at the edge while dragging, drag between the all-day row and the time axis (a block is carried by its own kind of slot), resizing the START of an item, keyboard way of the three gestures. Mouse in the window: proven by the replay test `replay_grid_drag` of `fs-components-replay` (headless, a described input played through `HeadlessDriver`: create, move, resize at the grip, Escape; not a real OS window with a real mouse).
- Initial scroll position of the time axis (starts at 00:00; the Blinc scroll offset is not set).
- Locale formats: hour labels are `HH:00` and the year/"+N" are plain numbers; month and weekday names come from `Say`.
- Days of 23 or 25 hours (daylight saving): the axis is always 24 hours of 60 minutes, and an item's minutes are the caller's wall-clock minutes; the host must cut or place such days itself.
- Recurrence, time zones, working-hours shading: the host expands and localises.
- Per-style icon shapes, glass/backdrop effects (only colours, radii, spacing, fonts of the style).
- Buttons are `blinc_cn` buttons; their height is cn's, not the style's.
- Overlap lanes use 30-minute minimum height for lane choice only; a very long title is clipped, not wrapped (open: no ellipsis or tooltip yet).

## Drag (K1): interface first, `create`, `move` and `resize` built

Pattern: Command + State (`drag.rs`). The grid decides nothing and writes nothing: a drag ends in an INTENT the host may refuse, as the board's `MoveRequest` is refused. `GridEvents` got three methods, all with a default (additive, no implementer breaks): `may_drag(kind, key: Option<&str>) -> Result<(), Reason>` (asked once, when the pointer first leaves its slot; `key` is the item for move and resize; default `unsupported`), `drag(&DragIntent) -> Answer` (when the pointer goes up; default `Refused(unsupported)`) and `drag_refused(&Reason)` (says why; default nothing). The reason `calendar-drag-unsupported` ("That does not work here.", neutral for all three gestures) has no sentence of its own: the handle words it from the catalog (host first, catalog second, key last), so the reader never meets an empty line. `DragIntent` is `Create{start,end,all_day,time_zone}`, `Move{key,new_start,new_end,all_day,time_zone}`, `Resize{key,start,new_end,all_day,time_zone}` (`non_exhaustive`, built by `new`). Values are RFC 8984 near: `start_local()` is a `LocalDateTime`, `time_zone` is what the host told `CalendarGrid::with_time_zone` (the grid knows no zone and no DST); a timed range ends EXCLUSIVE, an all-day range ends on its LAST day (inclusive, as `preset` and `bars-in-time` take it). `Answer::Ask` is said as a refusal with the question (the grid has no dialog; a host that asks first does it through its own overlays and answers `Accepted`). Guards: a raster `slot_minutes` above 1440 is clamped to a day (`1..=1440`) in the range maths; the pointer-to-slot functions return `None` (and a grid without cells index 0) instead of indexing an empty day list. Daylight saving: the grid hands out wall-clock values; the host resolves a time in the gap or in the repeated hour (RFC 8984 leaves it to the receiver).

Create: week and day: press on a time column, move over slots (raster `slot_minutes`, may run over midnight and into the next column), release; the all-day row of the week and the month day cells: whole days. A press without a move stays a click (`select_slot`, quick add); a drag that moved swallows the click after it (`Drag::take_click_suppression`, reset by the next press). Escape (`CalendarGrid::key`) gives it up. `WriteEvents` takes the drag over the existing trigger `quick-add` (`may_fire` asked first; unbound = unsupported) with the arguments `start`, `end`, `all-day` (and `time-zone` when set): the host's dialog opens with the dragged range and may still refuse there; a refusal is said as a toast of the window's overlays. The preview is a block of the style's selected ground with an accent edge (time axis: with the clock range) in a layer of its own; it is gone after a refusal, an Escape and a release. The small month (`compact`) takes no drag.

### Move (K1 step 2)

A press on an item (a block on the axis, a bar in the all-day row or in the month) starts a carry (`Drag::begin_move`, `Carried`); `view/item_drag.rs` measures the pointer from the bar's own corner, because a bar is a sibling above the columns, not their child. The item moves by the slots the pointer went (`Carried::moved`): over time slots by days and minutes (the offset of the item inside its slot stays, so 10:15 stays on the quarter), over day cells or the all-day row by days only (the time of day stays); an all-day item always by days. The length is kept, so `MoveIntent` carries `new_start` AND `new_end` (and `all_day`). The preview is the item where it would lie, in the same layers as the create preview (`Span.by_day` decides: axis block, all-day row, month cells). A press without a move stays a click (the item is activated); a carry that ended where it began tells nothing. `GridEvents::may_drag` got the key of the item (`Option<&str>`, `None` for create). `WriteEvents` uses the slot `drop` of the block (`start`, `end`, record = the item key): `may_fire` first, then `fire`; an unbound place says `unsupported`, a refusal is a toast. Escape and a refusal take the preview away as for create. The label of a preview is the start and end of the WHOLE range on every piece (a range over midnight said `13:00 - 00:00` on the first day before; fixed).

### Resize (K1 step 3)

A grip is a thin strip (6 px) laid over the item as the bar's SIBLING (not its child: a child would also give its press to the bar's own move handler by bubbling, and the item would be moved instead): the lower edge of a block on the time axis, the right end of the last piece of a bar (all-day row, month). It exists only when the item leaves room for it: a block at least 24 px high, a bar at least 36 px wide (`item_drag::MIN_GRIP_*`); a smaller item has no grip and can still be moved. The cursor is `ResizeNS`/`ResizeEW`. Only the END moves (`Carried::resized`): over a time slot it is the end of that slot, over a day cell the item ends on that day (a timed item keeps its time of day, an all-day item ends on that day); never less than one raster slot after the start, an all-day item never before its first day. The intent is `ResizeIntent{key, start (unchanged), new_end, all_day}`; the host hears it through the same slot `drop` as a move (`start` and `end`), `may_fire` first, a refusal is a toast. Same preview layers, Escape, click rules as move (a click on the grip chooses the item; a drag that ends where the item already ends tells nothing).

## Item colour (KG7)

The colour of an item is the content colour of the channel `color` (RFC 8984 section 4.2.11), drawn as given: `GridItem.colour: Option<Rgba>`. The look of it (ground tinted with `Palette.content_tint`, ink for 4.5:1, an outline when the colour is below 3:1 on the ground) is `ContentLook` of `fs-components-styles`; the grid keeps no colour rule of its own (`view/parts.rs::item_look`). An item without a colour and without a role (`Tone::Neutral`, the default) shows the quiet look of the style. A colour that cannot be read, and a colour that is faint in the style, are counted in a notice above the grid (`colour_notice.rs`).

## Where the week opens, the small month, the wrapping bar

Pattern: Strategy (`start::first_minute`, a pure function) + Facade/Observer (one `ScrollRef` in the handle, as in the timeline). The time axis opens at the earliest of `view.day-start` (default 08:00), the first timed item of the shown days and now (when its day is shown), minus one hour; this is put once per range and mode (`start_due`), never on a refresh or a click, because `live.region` builds the scroll node again and a new node starts at the top: the build puts the offset of the ref (`scroll_y`) back on it. `GridState.now` is set by the form view from `DrawCtx.clock` (the minute of the clock, the day the view opens on; UTC, no zone yet). `HeadlessDriver` of `fs-components-replay` needs nothing extra: `Headless::frame` calls `process_pending_scroll_refs` first (blinc_recorder `testing/headless.rs`); the tree tests of this crate call it by hand like the timeline's. The small month gets its head through the same `CellPainter` (`title`, `title_height`, `head_height`, `min_row`): no width threshold, the variant decides. `Width` of the date names has no `Narrow` (only Long, Medium, Short): the weekday heads of the small month take the first two letters of the short name. The full toolbar is a wrapping row of three groups; its height is counted before the build from the letters of the words (`toolbar::height`, on the wide side), so the month below starts under it.

## Making an item: the day clicked, the ids of the bars, the menu key, the empty grid

Pattern: Adapter (`write_events::preset`: the click of a day or time becomes the arguments of `quick-add`) + Factory Method (`parts::item_id`, `Pieces`). `start` and `end` are always an RFC 8984 `LocalDateTime` (JSCalendar section 5.1): a day is `<day>T00:00:00` with `all-day = true` (`showWithoutTime`), a time slot an hour from the minute clicked; the reader of `bars-in-time` also reads a value without offset (`calendar_core::bars::stamp`). The bar of an item is `cal-item-<key>` for its FIRST piece and `cal-item-<key>-<n>` for the next ones (a month over several weeks, a week over several days): one function `item_id`, one counter `Pieces` per drawing, so a menu, a focus return and a script find the item by its key. The bar says the start time (24 h, as the agenda; the locale format comes with mf2) before the title on the day the item starts. The Menu key and Shift+F10 (F10 alone is no context menu) on the chosen item call `GridEvents::item_menu_key` (default: nothing); `WriteEvents` opens the menu of the host under the bar (WCAG 2.1.1: what a right click does, a key does). Contract 0.7.0: the block `calendar-grid` has `empty = "keep"` (a grid with no item stays, because it is where the first item is made; the host puts the `empty-state` beside it).

## Date picker (step 1: the date; the time picker is step 2)

`src/datepicker/`. Pattern: Composite + Adapter. Three existing parts are put together, nothing is drawn or computed twice: the `date` field (`fs-components-fields`, parts year, month, day, stored form `YYYY-MM-DD`), the `compact` small month of this crate, the popover (`fs-components-overlays`, the panel sits under the trigger in the flow, no window-edge flip). No `blinc_cn` signal, theme or date picker (the engine stays exchangeable, third-party code is never changed).

- Interface first: port `DateSink` (`chosen(&str)`: the stored text, RFC 8984 `LocalDate`, empty = cleared; a closure is one); `Pick` adapts `GridEvents` (a chosen cell, `navigated`) to the choice; `Core` (Mediator) holds date, sink, field, popover; `DatePicker` is the handle (Facade + Observer).
- Why here: `fields` -> `calendar-grid` would be a dependency cycle; `calendar-grid` already depends on `fields` and `widgets` (and so on the popover), so no Cargo line changes.
- Keys: the month's own (arrows, PageUp/PageDown, Home = today, Enter chooses); paging moves the cursor with the month (else the next arrow jumps back); Escape closes through the popover; typing in the field stays free (a date that exists is chosen and the month follows).
- Words: the shown form is `DateNames::day_title` plus the sentence `datepicker-shown` (year in the order of the language; not added twice when the names write it), English fallback from the catalog. The stored form never changes.
- Head of the small month: the long CLDR month name (`November 2026`; the medium form is a number in German, `11/2026`), for every user of `compact`.
- Keyboard: a widget cannot move the keyboard (`FocusTo`). `DatePicker::focus_to(host)` + `open()`: opening asks for `cal-root`, closing for the trigger (`{id}-trigger`, a tab stop), a choice for the field (`{id}-date-year`). Without a host nothing is asked. Tested: the requests (a recording host); NOT tested in a real window: whether the rebuilt field already exists when the host looks for it after a choice, and opening by a mouse click on the trigger asks nothing (the popover has no `on_open`; card: `Popover::on_open` in `fs-components-overlays`, then the picker asks for `cal-root` itself).
- Not done (cards): (a) no flip at the window edge: the popover sits in the flow; `widgets::dropdown::place` is pure geometry for an overlay panel with the anchor rectangle and the window size, so using it means making the popover an overlay (a change in `fs-components-overlays`, not a small one); (b) `FieldInput` cannot set its text after `build`, so the field is built again after a choice (`FieldInput::set_text` in `fields`); (c) no catalog block (contract step); (d) step 2 = time picker.
