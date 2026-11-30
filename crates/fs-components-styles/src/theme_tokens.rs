//! The CSS variable names a theme file may set, and which of them it must set.
//!
//! Pattern: Registry (a table of names). Why: the reader and the test of a theme file read the same list, so a name is spelled once.
//! Blinc's token names (`--background`, `--surface`, `--radius-*`, `--space-*`, `--text-*`) where Blinc has one; ours start with `--fs-`.

/// Colours of one appearance (a `<name>.light.css` or `<name>.dark.css`).
pub const COLOURS: &[&str] = &[
    "--background",
    "--surface",
    "--input-bg",
    "--text-primary",
    "--text-secondary",
    "--border",
    "--accent",
    "--text-link",
    "--text-inverse",
    "--border-focus",
    "--accent-subtle",
    "--selection",
    "--error",
    "--success",
];

/// Colours that have a rule when missing: the cursor is the focus colour.
pub const COLOURS_OPTIONAL: &[&str] = &["--fs-cursor"];

/// Measures (the common file `<name>.css`).
pub const MEASURES: &[&str] = &[
    "--space-1",
    "--space-2",
    "--space-3",
    "--space-4",
    "--space-6",
    "--fs-height-control",
    "--fs-height-control-dense",
    "--fs-height-row",
    "--fs-height-row-dense",
    "--fs-height-head",
    "--text-xs",
    "--text-base",
    "--fs-line-body",
    "--text-xl",
    "--text-2xl",
    "--fs-label-weight",
    "--radius-default",
    "--radius-lg",
    "--radius-xl",
    "--fs-font-family",
    "--fs-icon-stroke",
    "--fs-icon-cap",
    "--fs-icon-join",
    "--fs-icon-size",
];

/// Effects; may be set per appearance.
pub const EFFECTS: &[&str] = &[
    "--shadow-sm",
    "--shadow-lg",
    "--fs-focus-width",
    "--fs-focus-offset",
];

/// Optional, with a default: `--fs-content-tint` (per mille, 250) and `--fs-provenance` (`sheet` or `partial`, default partial).
pub const WITH_DEFAULT: &[&str] = &["--fs-content-tint", "--fs-provenance"];

/// Names Blinc itself reads (its `Theme` tokens); accepted, but our reader does not need them.
pub const BLINC: &[&str] = &["--primary", "--warning", "--info"];

/// Name prefixes of tokens of a component that other parts read (not ours to judge): the timeline.
pub const PREFIXES: &[&str] = &["--fs-timeline-", "--cn-"];

/// Is this a name a theme file may use?
pub fn is_known(name: &str) -> bool {
    [
        COLOURS,
        COLOURS_OPTIONAL,
        MEASURES,
        EFFECTS,
        WITH_DEFAULT,
        BLINC,
    ]
    .iter()
    .any(|list| list.contains(&name))
        || PREFIXES.iter().any(|p| name.starts_with(p))
}
