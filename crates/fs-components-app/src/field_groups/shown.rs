//! The value of a field as the groups draw it: the input, or, for a locked field, its text.
//!
//! Pattern: Decorator – a field that cannot be changed yet (`unsupported`) is the same text, wrapped by `Disabled::wrap`
//! (class, `aria-disabled`, tab stop, the reason as a tooltip); nothing is said under it.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;
use fs_components_form::ask::AskKind;
use fs_components_widgets::disabled::{Disabled, Why};

use super::input::Ctx;
use super::state::{Entry, lock};

/// The input of value `n`; a locked field shows its value as text and takes no input; an unsupported one carries its tooltip.
pub(super) fn shown(entry: &Arc<Entry>, n: usize, ctx: &Ctx) -> Div {
    let input = lock(&entry.inputs)[n].clone();
    if entry.field.locked.is_none() {
        return input.build();
    }
    let word = match &entry.field.kind {
        AskKind::Choice { options } => options
            .iter()
            .find(|(v, _)| *v == input.text())
            .map_or_else(|| input.text(), |(_, w)| w.clone()),
        _ => input.text(),
    };
    let value = div().child(
        text(if word.is_empty() {
            "-".to_owned()
        } else {
            word
        })
        .class("fs-ask-fixed"),
    );
    if !entry.unsupported() {
        return value;
    }
    let id = format!(
        "{}-value{}",
        entry.id,
        if n == 0 {
            String::new()
        } else {
            format!("-{n}")
        }
    );
    Disabled::new(&id, Why::Unsupported, &ctx.labels).wrap(
        value
            .id(&id)
            .attr("aria-labelledby", format!("{}-label", entry.id)),
    )
}
