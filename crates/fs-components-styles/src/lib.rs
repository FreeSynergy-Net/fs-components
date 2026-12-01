//! `fs-components-styles`: the style system of FreeSynergy (ADR 0066, items 5 and 6).
//!
//! A [`Style`] is plain data: spacing, heights, type, radii, colours (light and dark), effects (glass,
//! backdrop, shadow, focus ring) and an icon set. Four are built in: Admin (SAP Fiori measures),
//! Simple, Apple, Windows. No Blinc widgets here (only `blinc_css`, which reads theme files): views in `fs-components-fields` and others read a style
//! and turn it into elements. [`Style::demands`] lists what a style asks of the GUI engine, so each
//! request can be measured.
//!
//! Pattern: none — this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// A style is one long table of numbers (`styles/*.rs`), not logic: it may exceed 100 lines.
// Colours are written as hex `0xRRGGBB`, the notation of every design sheet; the casts in `Rgba::hex` take one byte each on purpose.
#![allow(
    clippy::must_use_candidate,
    clippy::module_name_repetitions,
    clippy::unreadable_literal,
    clippy::too_many_lines,
    clippy::cast_possible_truncation
)]

pub mod color;
pub mod content_colour;
mod current;
pub mod effects;
mod glyph;
mod glyph_label;
mod glyph_names;
mod icons;
pub mod style;
pub mod styles;
pub mod swatch_palette;
pub mod theme_builtin;
pub mod theme_css;
pub mod theme_dir;
pub mod theme_kind;
pub mod theme_note;
pub mod theme_ref;
pub mod theme_registry;
pub mod theme_stack;
pub mod theme_tokens;
mod theme_values;
pub mod tokens;

pub use color::Rgba;
pub use content_colour::ContentLook;
pub use current::{current_style, set_current_style};
pub use effects::{Effects, FocusRing, Shadow, Surface};
pub use glyph::Glyph;
pub use glyph_names::IconContext;
pub use icons::{Cap, IconSet, Join};
pub use style::{Builtin, Demand, Provenance, Style, StyleCatalog, StyleId, style};
pub use swatch_palette::SWATCH_PALETTE;
pub use theme_builtin::builtin_registry;
pub use theme_css::{CssThemeError, read_from, read_style, style_of, unknown_tokens};
pub use theme_dir::{
    FolderRegistry, SYSTEM_DIR, default_registry, icon_base_dirs, registry_from, registry_of,
    user_dir,
};
pub use theme_note::{Below, StackNote};
pub use theme_registry::{
    Layered, MemoryRegistry, Origin, Resolution, ThemeError, ThemeFile, ThemeKind, ThemeRef,
    ThemeRegistry,
};
pub use theme_stack::{DEFAULT_BOTTOM, Stacked, ThemeStack, read_stack};
pub use tokens::{Heights, Palette, Radii, Spacing, Type};

#[cfg(test)]
mod tests;
