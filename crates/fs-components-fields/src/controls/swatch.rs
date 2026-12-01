//! `swatch-grid`: a grid of colour chips of which one is chosen (the input for a colour; the block `swatch-grid` of the contract).
//!
//! Pattern: Adapter over [`Segmented`] (the state, the keys of a radio group and the single tab stop are the one of the segmented
//! control; only the drawing differs: a chip per option, the colour as given, the name of the colour as the accessible name and
//! the tip, never the colour alone). A chip is drawn in its own colour, so the colour is the one the module or the person gave
//! (RFC 8984 `color`); the names `color-0` to `color-6` are the palette of the theme, here with stand-in values until the styles
//! carry the palette.

use std::sync::Arc;

use blinc_core::Color;
use blinc_layout::div::{Div, div};
use fs_components_styles::{Rgba, SWATCH_PALETTE};

use super::segmented::{Segment, Segmented};

/// The colour of an option value: a CSS colour as written, or a palette name; `None` = neither.
#[must_use]
pub fn colour_of(value: &str) -> Option<[u8; 3]> {
    let css = SWATCH_PALETTE
        .iter()
        .find(|(key, _)| *key == value.trim())
        .map_or(value, |(_, css)| css);
    Rgba::from_css(css).map(|c| [c.r, c.g, c.b])
}

/// The grid for `options` (`(value, name)`); an option whose value is no colour is drawn grey. `chosen` is chosen at the start; a
/// `chosen` that is not an option (a colour written long ago) is added as one more chip, so editing a record never loses it.
#[must_use]
pub fn swatch_grid(options: &[(String, String)], chosen: &str) -> Segmented {
    let mut grid = Segmented::new();
    for (value, name) in options {
        grid = grid.chip(value, name, colour_of(value).unwrap_or([128, 128, 128]));
    }
    let chosen = chosen.trim();
    let kept = (!chosen.is_empty() && options.iter().all(|(v, _)| v != chosen))
        .then(|| colour_of(chosen))
        .flatten();
    if let Some(rgb) = kept {
        grid = grid.chip(chosen, chosen, rgb);
    }
    let grid = grid.unchosen();
    if !chosen.is_empty() {
        grid.set(chosen);
    }
    grid
}

/// The chips of `segments`, one tab stop with the group; `at` is the chosen one.
pub(super) fn render(
    id: &str,
    segments: &[Segment],
    at: Option<usize>,
    disabled: bool,
    pick: &Arc<dyn Fn(&str) + Send + Sync>,
) -> Div {
    let mut row = div().class("fs-swatch-options");
    for (i, segment) in segments.iter().enumerate() {
        let [r, g, b] = segment.chip.unwrap_or([128, 128, 128]);
        let mut chip = div()
            .id(format!("{id}-{}", segment.key))
            .class("fs-swatch")
            .attr("role", "radio")
            .attr("aria-label", &segment.label)
            .attr("title", &segment.label)
            .attr("aria-checked", if at == Some(i) { "true" } else { "false" })
            .bg(Color::rgb(
                f32::from(r) / 255.0,
                f32::from(g) / 255.0,
                f32::from(b) / 255.0,
            ));
        if at == Some(i) {
            chip = chip.class("fs-swatch-on");
        }
        if disabled || segment.disabled {
            chip = chip.class("fs-swatch-off");
        }
        let (pick, key) = (Arc::clone(pick), segment.key.clone());
        row = row.child(chip.on_click(move |_| pick(&key)));
    }
    row
}
