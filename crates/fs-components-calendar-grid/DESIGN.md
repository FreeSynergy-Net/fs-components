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
| `view/keys.rs` | Adapter | Blinc key events to `Key` (copy of a private helper of `fs-components-widgets`; move to a shared crate when one exists) |

## Behaviour

- Month: six rows, bars across the days an item covers (cut at week ends), "+N" when the cell is full. Week/day: header, all-day row (all-day and multi-day items), scrolling axis of 24 hours, overlapping items side by side, now line, marked slot, today mark (accent disc).
- Selection: one thing is selected (slot or item). Click on cell/column/bar, arrow keys (month: day, week; timed: day, slot), PageUp/PageDown navigate, Home is today, Enter/Space choose the slot.
- Variant `compact` (place `variant=compact`, month only): the small calendar of a side bar. Strategy `CellPainter` (`view/painter.rs`): `Bars` draws the full month, `Marks` a number and a mark (part `mark`, accent dot) under every day with items; no toolbar, no bar titles; today is the accent disc, the selected day a tinted cell. With `view.week-numbers` the column is narrower and has no head text. Week and day ignore the variant.
- Updates: the toolbar and body live in one `Live` region; a change rebuilds that region only, never per frame.

## Tests

`tests/model.rs`: civil dates, ranges, spans, lanes, minutes/pixels, navigation, keys, source. `tests/view.rs`: drawn offscreen in all four styles, driven by clicks and keys through Blinc's event router.

## Unsupported (named, not built)

- Drag to create/move/resize an item (no gesture API used; resize/long-press avoided on purpose).
- Year view. (The agenda is a mode of the grid: the next days as a list by day; `view.agenda-days` sets the span, default 30, 1 to 366, and the buttons step by it; `view.agenda-empty-days=true` lists days without items too, default off.) (Week numbers: month only, ISO 8601, switch `view.week-numbers`; not in the week and day views. `compact` has no small form of the week and the day: they draw as the full grid. The small month has a slim head with the month name and the buttons `cal-prev`/`cal-next` (same `navigate` as the toolbar and PageUp/PageDown); it has no jump to a chosen month or year.)
- Initial scroll position of the time axis (starts at 00:00; the Blinc scroll offset is not set).
- Locale formats: hour labels are `HH:00` and the year/"+N" are plain numbers; month and weekday names come from `Say`.
- Days of 23 or 25 hours (daylight saving): the axis is always 24 hours of 60 minutes, and an item's minutes are the caller's wall-clock minutes; the host must cut or place such days itself.
- Recurrence, time zones, working-hours shading: the host expands and localises.
- Per-style icon shapes, glass/backdrop effects (only colours, radii, spacing, fonts of the style).
- Buttons are `blinc_cn` buttons; their height is cn's, not the style's.
- Overlap lanes use 30-minute minimum height for lane choice only; a very long title is clipped, not wrapped (open: no ellipsis or tooltip yet).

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
- Words: the head of the small month is the long CLDR month name (`DateNames`), and `DatePicker::shown()` gives the date as a sentence (`DateNames::day_title` plus `datepicker-shown`, year in the order of the language, not added twice when the names write it; English fallback from the catalog). HONEST LIMIT: `shown()` is not drawn anywhere yet; the field itself shows year, month, day in a fixed order (the parts of `fields::Date`, ISO order). The order of the parts by locale is a job of `fields` (card); showing `shown()` as a caption or aria-label is a later small step. The stored form never changes.
- Head of the small month: the long CLDR month name (`November 2026`; the medium form is a number in German, `11/2026`), for every user of `compact`.
- Keyboard: a widget cannot move the keyboard (`FocusTo`). `DatePicker::focus_to(host)` + `open()`: opening asks for `cal-root`, closing for the trigger (`{id}-trigger`, a tab stop), a choice for the field (`{id}-date-year`). Without a host nothing is asked. Tested: the requests (a recording host); NOT tested in a real window: whether the rebuilt field already exists when the host looks for it after a choice, and opening by a mouse click on the trigger asks nothing (the popover has no `on_open`; card: `Popover::on_open` in `fs-components-overlays`, then the picker asks for `cal-root` itself).
- Not done (cards): (a) no flip at the window edge: the popover sits in the flow; `widgets::dropdown::place` is pure geometry for an overlay panel with the anchor rectangle and the window size, so using it means making the popover an overlay (a change in `fs-components-overlays`, not a small one); (b) `FieldInput` cannot set its text after `build`, so the field is built again after a choice (`FieldInput::set_text` in `fields`); (c) no catalog block (contract step); (d) step 2 = time picker (next section).

## Time picker (step 2)

`src/timepicker/`. Pattern: Composite + Adapter. The popover (`fs-components-overlays`), Blinc's `text_input` (through `with_field_font`, as the fields do) and the option classes of the listbox (`fs-components-lists`) are put together. No `blinc_cn` signal, theme or time picker.

- Interface first: port `TimeSink` (`chosen(&str)`: `HH:MM`, 24 hours; ISO 8601 reduced time, because RFC 8984 has no time-only type; empty = cleared; a closure is one); `model` is pure (value-object functions: `read_typed`, `format`, `entry`, `nearest`, `step_from`; a time is the minute of the day, `u16`, the number of `Slot::minute`; the minute check is `start::parse_minute`); `Core` (Mediator) holds time, mark, sink, field, popover, scroll; `TimePicker` is the handle (Facade + Observer).
- Why the field is not a `fields` type: `fields` has `dateTime` (date part plus time part) but no time of day alone; a new `Kind::Time` there is a job of `fields` (card), then the field here is swapped for it. Until then the text is read by `read_typed` and the field shows no error state while half-typed (the date picker keeps the last value in the same case).
- Why the list is built here: the listbox of `fs-components-lists` picks as the cursor moves (selection follows focus); here the arrows only mark and Enter chooses (a choice closes the list and writes the field). Only its classes (`fs-listbox`, `fs-option`, `-current`, `-picked`) and `bind_keys` are used, nothing is copied.
- Behaviour: free typing (`HH:MM`, `H:MM`; minutes always two digits); `24:00` and `12:60` are not times; the nearest entry (half a step up) is marked and the list scrolls so that it stands in the middle (at the ends as far as the list goes); `23:53` and later mark `23:45`, nothing wraps to midnight. Arrow up/down: with the list closed they open it; the mark (the entry nearest the typed or chosen time) then moves one step per press, so the first press already goes one step past the value's entry (without a mark: first entry going down, last going up; no wrap); Home/End in the list. Enter takes the marked entry only if an arrow or Home/End moved the mark after the last typing; otherwise the typed time stands unrounded (`10:07` stays `10:07`) and the list just closes; Escape closes and keeps the time.
- Display: 24 hours only. A locale-dependent 12-hour display (am/pm) is NOT built and nothing here says so; card (words/`DateNames` have the day-period names, the field would need a second reading).
- Keyboard: `TimePicker::focus_to(host)` + `open()`: opening asks for `{id}-list`, closing for the trigger, a choice for the field (`{id}-time`). Tested: the requests (a recording host), the keys of the list in a laid-out tree, the scroll position. NOT tested in a real window: Enter and Escape typed in the text field itself (a key handler on the element around the field) and the arrows there (`on_step`, which Blinc fires for up/down on a text input; the direction is turned so that up is the earlier time); opening by a mouse click asks no focus (the popover has no `on_open`, as in the date picker).
- Pictures (`FS_COMP_SHOTS`, local): the marked time stands in the middle; the last row at `23:45` is cut by the viewport by a few pixels, the close mark of the popover is weak on a dark ground (popover styles, not this module).
- Not done (cards): 12-hour display by locale; `Kind::Time` in `fields`; date plus time as one composite field (a `DatePicker` and a `TimePicker` side by side, one value `YYYY-MM-DDTHH:MM`; small, but it needs a sink that joins two partial values and a rule for a time without a date); popover as overlay with edge flip (same card as the date picker); catalog block (contract step); the sink gets `HH:MM` only, a time zone is not asked.
