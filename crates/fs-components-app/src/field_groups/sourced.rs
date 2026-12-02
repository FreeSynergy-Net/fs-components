//! Fields whose options come from a source: asked when the dialog opens and again when a field they need changes.
//!
//! Pattern: Observer (a change of a value tells `Changed`; the dialog asks again for the fields that depend on it) + Strategy (the
//! `ChoiceSource` port answers). A field with a source becomes a choice while the source answers with a usable list; in every other
//! case (a needed value is empty, the source refuses, the list is empty or longer than `MAX_CHOICES`, or there is no source at all) it
//! stays as the module declared it, mostly free text. Nothing here draws.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_form::ask::AskKind;
use fs_components_form::choice_source::MAX_CHOICES;
use fs_components_form::form_write::WriteValue;

use super::input::{Ctx, ValueInput};
use super::state::{Entry, lock, marked};

type Hook = Arc<dyn Fn(&Ctx) + Send + Sync>;

/// Told when the reader changed a value; the dialog sets what it does about it once its fields stand.
#[derive(Clone, Default)]
pub(crate) struct Changed(Arc<Mutex<Option<Hook>>>);

impl Changed {
    pub(super) fn set(&self, hook: Hook) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(hook);
    }

    /// A value changed; the lock is not held while the hook runs.
    pub(super) fn notify(&self, ctx: &Ctx) {
        let hook = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        if let Some(hook) = hook {
            hook(ctx);
        }
    }
}

/// What was asked and what is shown for one field.
#[derive(Default)]
pub(super) struct Loaded {
    /// The values the options were last asked for; `None` = never.
    asked: Option<Vec<(String, String)>>,
    /// The options now shown as a choice; `None` = the field stands as declared.
    shown: Option<Vec<(String, String)>>,
}

impl Loaded {
    /// Is the field drawn as a choice from its source now?
    pub fn is_choice(&self) -> bool {
        self.shown.is_some()
    }
}

/// Ask again for every field whose needed values changed; true when something is drawn differently now.
pub(super) fn reload(entries: &[Arc<Entry>], ctx: &Ctx) -> bool {
    entries
        .iter()
        .fold(false, |changed, e| reload_one(e, entries, ctx) | changed)
}

fn value_of(entries: &[Arc<Entry>], name: &str) -> String {
    entries
        .iter()
        .find(|e| e.field.name == name)
        .and_then(|e| lock(&e.inputs).first().map(|i| i.text().trim().to_owned()))
        .unwrap_or_default()
}

fn reload_one(entry: &Arc<Entry>, all: &[Arc<Entry>], ctx: &Ctx) -> bool {
    let Some(source) = entry
        .field
        .source
        .as_ref()
        .filter(|_| entry.field.locked.is_none() && !entry.field.repeats)
    else {
        return false;
    };
    let args: Vec<(String, String)> = source
        .needs
        .iter()
        .map(|n| (n.clone(), value_of(all, n)))
        .collect();
    let mut loaded = lock(&entry.loaded);
    if loaded.asked.as_ref() == Some(&args) {
        return false;
    }
    let list = if args.iter().any(|(_, v)| v.is_empty()) {
        None
    } else {
        match ctx.choices.choices(source, &args) {
            Ok(None) => return false, // not there yet: asked again at the next draw
            Ok(Some(list)) if !list.is_empty() && list.len() <= MAX_CHOICES => Some(list),
            _ => None,
        }
    };
    let first = loaded.asked.is_none();
    loaded.asked = Some(args);
    if list == loaded.shown {
        return false;
    }
    let mut current = lock(&entry.inputs)
        .first()
        .map(|i| i.text().trim().to_owned())
        .unwrap_or_default();
    let kind = match list.clone() {
        Some(mut options) => {
            let known = options.iter().any(|(k, _)| *k == current);
            if !known && first && !current.is_empty() {
                // the first answer keeps a value the list does not know, as one more option with its key
                options.push((current.clone(), current.clone()));
            } else if !known {
                current.clear(); // another list: a value of the old one is not an answer any more
            }
            AskKind::Choice { options }
        }
        None => entry.field.kind.clone(),
    };
    loaded.shown = list;
    let initial = (!current.is_empty()).then_some(WriteValue::Text(current));
    let input = ValueInput::new(
        &kind,
        (entry.field.min, entry.field.max),
        &marked(&entry.field),
        &format!("{}-0", entry.id),
        initial.as_ref(),
        ctx,
    );
    *lock(&entry.inputs) = vec![input];
    true
}
