# fs-components-form - Design

The neutral part of the contract between a component and its host: no toolkit type, no `blinc*` crate (checked with `cargo tree -p fs-components-form | grep -i blinc`, which must be empty). Dependencies: `fs-components-mf2`, `-styles`, `-words`.

## Pattern, chosen first (and why)

- **Parameter Object + Dependency Injection** (`DrawCtx`): the host hands the language, the date names, the clock and the write side in as fields; a component reads nothing global.
- **Strategy / Port** (`Clock`, `FormWrite`): the host decides what "now" is and what a write does.
- **Extension Interface** (`FormView`, `Mounted`): the root traits are neutral; each toolkit adds its own extension on top (`BlincMounted: Mounted`). Deviation: the extension is chosen by the trait bound at build time, not asked at run time.
- **Composite** (`AskItem`: a field or a titled group of items, groups nest; FHIR `item` type `group`) + **Value Object** (`MenuLine`, `CommandAsk`, `AskField`, `AskGroup`, `ConfirmAsk`; all have `Default`, so a later field breaks no literal): what a command asks before it runs. `AskField` carries what a module parameter carries (`min`, `max`, `repeats`, `default`, `locked`); `AskRefused { field, reason }` is the host's answer to a submit.
- **Port + Null object** (`Overlays`, `NoOverlays`): the one way a component reaches the menus, dialogs and toasts of its window; `DrawCtx.overlays`. `FormWrite::menu_lines` and `ask_of` have defaults (plain lines, nothing asked), so an old host keeps working.
- **Value Object** (`FormInput`, `FormRow`, `PlaceInfo`, `Key`, `Load`): plain data; `Key` and `Load` are the neutral names the toolkit part (`fs-components-core`: `bind_keys`, `Surface`) builds on.

## Why a crate of its own

ADR 0009 keeps Blinc behind the component layer. A form contract that mentions `Div` binds every host to Blinc; cut here, a second toolkit needs only this crate (see `.scratch/sonnet/c4/ENTWURF-neutral-mounted.md`). `fs-components-core` re-exports every module (`pub use`), so the old paths stay valid. The roots `FormView` (`widget`) and `Mounted` (`refresh`, `key`) are here; the Blinc extensions `BlincFormView` (`mount`) and `BlincMounted` (`build`) are in `fs-components-core` (`form_view_blinc.rs`). A `dyn BlincMounted` upcasts to `dyn Mounted` (supertrait), so a host that only refreshes holds the root.
