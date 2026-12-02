//! The words and palettes an input is given: the colour options, the quiet `Say` of a field input, the choice with its entries.
//!
//! Pattern: Factory functions over `fs-components-fields` (one place for what `ValueInput` hands to the components).

use std::sync::Arc;

use fs_components_fields::controls::SWATCH_PALETTE;
use fs_components_fields::{ChoiceInput, Say};

use super::input::{Ctx, Hook};
use super::words::Words;

/// The options of a colour field: the ones the module declared, or the default palette (the CSS colour, the word of the colour).
pub(super) fn palette_of(palette: &[(String, String)], words: &Words) -> Vec<(String, String)> {
    if !palette.is_empty() {
        return palette.to_vec();
    }
    SWATCH_PALETTE
        .iter()
        .zip(&words.colors)
        .map(|((_, css), word)| ((*css).to_owned(), word.clone()))
        .collect()
}

/// The `Say` of a field input: the caption `field.<type>` is left empty, the dialog draws the word of the field itself (once, also when
/// the field repeats).
pub(super) fn quiet(base: &Arc<dyn Say>, label: &str, words: &Words) -> Arc<dyn Say> {
    let (base, label, words) = (Arc::clone(base), label.to_owned(), words.clone());
    Arc::new(move |key: &str| {
        if key.starts_with("field.") {
            String::new()
        } else if key == "label.flag.flag" {
            // the switch of a yes/no field says the word of the field (the host has no sentence for the key of the kind)
            label.clone()
        } else if let Some(hint) = part_hint(key, &words) {
            // the host has no sentence for the parts of a date-time (it says the key back): the dialog's own words
            let said = base.say(key);
            if said == key { hint } else { said }
        } else {
            base.say(key)
        }
    })
}

/// The dialog's own hint for a part of a date-time input.
fn part_hint(key: &str, words: &Words) -> Option<String> {
    match key {
        "hint.dateTime.date" => Some(words.date_hint.clone()),
        "hint.dateTime.time" => Some(words.time_hint.clone()),
        _ => None,
    }
}

/// The choice: the entries are `(value, word)`; the `Say` of the input answers `<label>.<value>` with the word, and the caption.
pub(super) fn choice(
    options: &[(String, String)],
    label: &str,
    id: &str,
    text: &str,
    ctx: &Ctx,
    hook: Hook,
) -> ChoiceInput {
    let words: Vec<(String, String)> = options.to_vec();
    let (base, caption) = (Arc::clone(&ctx.say), label.to_owned());
    let say: Arc<dyn Say> = Arc::new(move |key: &str| {
        if key == "field.choice" {
            return caption.clone();
        }
        key.strip_prefix("choice.")
            .and_then(|k| words.iter().find(|(v, _)| v == k))
            .map_or_else(|| base.say(key), |(_, word)| word.clone())
    });
    let keys = options.iter().map(|(v, _)| v.clone()).collect();
    ChoiceInput::new(ctx.look, say, "choice", keys)
        .name(id)
        .value(text)
        .on_change(move |k| hook(k))
}
