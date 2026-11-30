//! The values of a theme file: lengths, colours, shadows, provenance. (No font and no icon: a theme is only CSS.)
//!
//! Pattern: Adapter (text of a CSS value to a field type of `Style`); each reader gives `None` for what is not a value of its kind,
//! and `theme_css.rs` turns that into an error with the name of the variable.

use crate::color::Rgba;
use crate::effects::Shadow;
use crate::style::Provenance;

pub(crate) fn px(v: &str) -> Option<f32> {
    v.strip_suffix("px").unwrap_or(v).trim().parse().ok()
}

pub(crate) fn colour(v: &str) -> Option<Rgba> {
    Rgba::from_css(v)
}

/// `none`, or the first layer of `dx dy blur spread colour` (a style has one shadow, ADR 0074).
#[allow(clippy::option_option)] // None: not a shadow; Some(None): the word `none`
pub(crate) fn shadow(v: &str) -> Option<Option<Shadow>> {
    if v == "none" {
        return Some(None);
    }
    let (mut depth, mut end) = (0_i32, v.len());
    for (i, ch) in v.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                end = i;
                break;
            }
            _ => {}
        }
    }
    let layer = v[..end].trim();
    let mut numbers = Vec::new();
    let mut rest = layer;
    while numbers.len() < 4 {
        let (word, tail) = rest.split_once(char::is_whitespace)?;
        numbers.push(px(word)?);
        rest = tail.trim_start();
    }
    let color = Rgba::from_css(rest)?;
    Some(Some(Shadow {
        dx: numbers[0],
        dy: numbers[1],
        blur: numbers[2],
        spread: numbers[3],
        color,
    }))
}

pub(crate) fn provenance(v: &str) -> Option<Provenance> {
    match v {
        "sheet" => Some(Provenance::Sheet),
        "partial" => Some(Provenance::Partial),
        _ => None,
    }
}
