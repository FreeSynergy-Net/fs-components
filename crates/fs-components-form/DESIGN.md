# fs-components-form - Design

The neutral part of the contract between a component and its host: no toolkit type, no `blinc*` crate (checked with `cargo tree -p fs-components-form | grep -i blinc`, which must be empty). Dependencies: `fs-components-mf2`, `-styles`, `-words`.

## Pattern, chosen first (and why)

- **Parameter Object + Dependency Injection** (`DrawCtx`): the host hands the language, the date names, the clock and the write side in as fields; a component reads nothing global.
- **Strategy / Port** (`Clock`, `FormWrite`): the host decides what "now" is and what a write does.
- **Value Object** (`FormInput`, `FormRow`, `PlaceInfo`, `Key`, `Load`): plain data; `Key` and `Load` are the neutral names the toolkit part (`fs-components-core`: `bind_keys`, `Surface`) builds on.

## Why a crate of its own

ADR 0009 keeps Blinc behind the component layer. A form contract that mentions `Div` binds every host to Blinc; cut here, a second toolkit needs only this crate (see `.scratch/sonnet/c4/ENTWURF-neutral-mounted.md`). `fs-components-core` re-exports every module (`pub use`), so the old paths stay valid. The traits `FormView` and `Mounted` follow in the next steps (toolkit-neutral root, Blinc extension in core).
