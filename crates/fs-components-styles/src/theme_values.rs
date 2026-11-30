//! The values of a theme file: lengths, colours, shadows, icon line ends, fonts.
//!
//! Pattern: Adapter (text of a CSS value to a field type of `Style`); each reader gives `None` for what is not a value of its kind,
//! and `theme_css.rs` turns that into an error with the name of the variable.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use crate::color::Rgba;
use crate::effects::Shadow;
use crate::icons::{Cap, Join};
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

pub(crate) fn cap(v: &str) -> Option<Cap> {
    match v {
        "butt" => Some(Cap::Butt),
        "round" => Some(Cap::Round),
        "square" => Some(Cap::Square),
        _ => None,
    }
}

pub(crate) fn join(v: &str) -> Option<Join> {
    match v {
        "miter" => Some(Join::Miter),
        "round" => Some(Join::Round),
        _ => None,
    }
}

pub(crate) fn provenance(v: &str) -> Option<Provenance> {
    match v {
        "sheet" => Some(Provenance::Sheet),
        "partial" => Some(Provenance::Partial),
        _ => None,
    }
}

/// The font names of `--fs-font-family` (`"Inter", "Noto Sans"`), kept for the life of the process: a style holds `&'static`
/// names, so each distinct list is leaked once.
pub(crate) fn fonts(v: &str) -> Option<&'static [&'static str]> {
    static KEPT: Mutex<Option<HashMap<String, &'static [&'static str]>>> = Mutex::new(None);
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let kept = kept.get_or_insert_with(HashMap::new);
    if let Some(found) = kept.get(v) {
        return Some(found);
    }
    let names: Vec<&'static str> = v
        .split(',')
        .map(|n| n.trim().trim_matches(['"', '\'']).trim())
        .filter(|n| !n.is_empty())
        .map(|n| &*Box::leak(n.to_owned().into_boxed_str()))
        .collect();
    if names.is_empty() {
        return None;
    }
    let list: &'static [&'static str] = Box::leak(names.into_boxed_slice());
    kept.insert(v.to_owned(), list);
    Some(list)
}
