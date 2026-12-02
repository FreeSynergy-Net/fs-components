# fs-components-catalog: what a building block accepts

**This is a building block. It is why a frontend described in fs-forms can bind a board, a form field or a menu to any program's data and be told, before anything is drawn, which part does not fit and why.**

The block contract of fs-components (0.10.0) gives every block the key `accepts`: its slots. A slot says what it takes: a value (basic types, role input, display, compact or cell, single or multiple), the records of a type, a grouping, an order, a command or a lock; whether it is required, which records slot it belongs to (`within`) and how often it may be bound (`repeat`). A command slot may list the names of its `args`: the stable argument schema of a gesture (the slot name is the trigger of `[[action]]`; the gesture slots are the words `activate`, `menu`, `drop`, `quick-add` or `<part>-<word>`; `board` declares `drop` with `column`, `lane`, `after`, `before` and `quick-add` with `title`, `column`, `lane`; the block `card` only `activate` and `menu`). Frames without data have `accepts = []`.

`BlockCatalog::read` reads the contract files; `check` tests the bindings of one block against the block, the provider's type catalog (`TypeCatalog.describe`) and its record shapes (`Records.shape`, crate `fs-records`). Every problem is returned as a code with parameters (`accepts-error-*`), never a sentence; an empty result means the block can be drawn from the description alone. A binding names a capability with a version range (`tasks@>=0.2.0, <0.3.0`), never a program.

Versions follow one rule (SemVer 2.0.0, read with the crate `semver`): what something IS (a contract, the block contract `0.10.0`) is three parts `x.y.z`; what something NEEDS is `name@<req>` in Cargo grammar with a comma, e.g. `tasks@>=0.2.0, <0.3.0` (`ContractRange`) or `tree@^1.0.0` (key `forms`, `FormRef`). Only full needs are read (no `*`, no `0.2`, no pre-release); for `0.x` a minor step breaks, as in Cargo (caret).

Since 0.4 a block that draws a field also says `renders` (basic type, the targets of a reference, the roles), and `BlockCatalog::choose(field, role)` returns the one block for it: the host keeps no table of types and blocks, and a style never changes the choice. No block for a type and role is the visible code `renders-none`; a type this reader does not know is drawn by `field-text`, locked.

Written with the help of Claude (Anthropic). License: MIT OR Apache-2.0.
