//! The pure state of a select.
//!
//! Pattern: State — the options, the choice, what the control has to draw (the choice after a removal is a Strategy, `after_removal.rs`).

use std::sync::Arc;

use super::after_removal::{AfterRemoval, First};

/// One option: a record of the source.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The IRI of the record: the value.
    pub iri: String,
    /// What the person reads (`option-label`).
    pub label: String,
}

impl Entry {
    /// An option.
    pub fn new(iri: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            iri: iri.into(),
            label: label.into(),
        }
    }
}

/// The properties of the contract.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Props {
    /// Several records can be chosen.
    pub multiple: bool,
    /// Typing narrows the list (the inner part cannot yet: state `unsupported`).
    pub filter: bool,
    /// The person types a name (a text field).
    pub suggest: bool,
}

impl Props {
    /// Several records can be chosen.
    #[must_use]
    pub fn multiple(mut self, on: bool) -> Self {
        self.multiple = on;
        self
    }

    /// Typing narrows the list (state `unsupported` for now).
    #[must_use]
    pub fn filter(mut self, on: bool) -> Self {
        self.filter = on;
        self
    }

    /// A typed name with suggestions.
    #[must_use]
    pub fn suggest(mut self, on: bool) -> Self {
        self.suggest = on;
        self
    }
}

/// How far the reading of the source is (`input.load`): while it is not ready there is no word about "no record yet".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Wait {
    /// The source answered (also with nothing).
    #[default]
    Ready,
    /// On its way.
    Loading,
    /// Could not be read; the reason in the person's words (empty: the neutral word).
    Failed(String),
}

/// What the control draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// No option yet and the source is loading or failed: no offer to create, the reason instead.
    Waiting,
    /// No option: the offer to create, or the reason there is none.
    Empty,
    /// One choice from a list (a dropdown).
    Single,
    /// Several choices (check boxes).
    Multiple,
    /// A text field for a typed name.
    Suggest,
}

/// The options and the choice.
#[derive(Clone, Debug)]
pub struct State {
    entries: Vec<Entry>,
    chosen: Vec<String>,
    props: Props,
    typed: String,
    wait: Wait,
    after: Arc<dyn AfterRemoval>,
}

impl Default for State {
    fn default() -> Self {
        Self::new(Vec::new(), Props::default())
    }
}

impl State {
    /// A select over these options; with exactly one option it is chosen.
    pub fn new(entries: Vec<Entry>, props: Props) -> Self {
        let mut me = Self {
            entries,
            chosen: Vec::new(),
            props,
            typed: String::new(),
            wait: Wait::Ready,
            after: Arc::new(First),
        };
        me.settle();
        me
    }

    /// What is chosen when the chosen option is gone (the attribute `after-removal`; default [`First`]).
    pub fn set_after_removal(&mut self, after: Arc<dyn AfterRemoval>) {
        self.after = after;
    }

    /// Is there an option with this IRI.
    pub fn has(&self, iri: &str) -> bool {
        self.label_of(iri).is_some()
    }

    /// The option `gone` is no option (any more) and nothing is chosen: choose what the way after removal says (not with `multiple`,
    /// not while the source is read). True when something was chosen.
    pub fn lost(&mut self, gone: &str) -> bool {
        if self.props.multiple
            || self.wait != Wait::Ready
            || self.has(gone)
            || !self.chosen.is_empty()
        {
            return false;
        }
        match self.after.pick(&self.entries) {
            Some(iri) => self.choose(&iri),
            None => false,
        }
    }

    fn settle(&mut self) {
        let entries = &self.entries;
        self.chosen
            .retain(|iri| entries.iter().any(|e| &e.iri == iri));
        if let [only] = self.entries.as_slice() {
            self.chosen = vec![only.iri.clone()];
        }
    }

    /// The options.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The properties.
    pub fn props(&self) -> Props {
        self.props
    }

    /// What the control draws. `multiple` wins over `suggest`: a typed name is one value.
    pub fn mode(&self) -> Mode {
        if self.entries.is_empty() && self.wait != Wait::Ready {
            Mode::Waiting
        } else if self.entries.is_empty() {
            Mode::Empty
        } else if self.props.multiple {
            Mode::Multiple
        } else if self.props.suggest {
            Mode::Suggest
        } else {
            Mode::Single
        }
    }

    /// How far the reading of the source is.
    pub fn wait(&self) -> &Wait {
        &self.wait
    }

    /// Tell how far the reading is. Options and choice stay as they are (a list being read again keeps what the person sees).
    pub fn set_wait(&mut self, wait: Wait) {
        self.wait = wait;
    }

    /// True when the person asked for `filter` and there is something to filter: the state `unsupported`.
    pub fn unsupported(&self) -> bool {
        self.props.filter && !self.entries.is_empty()
    }

    /// The chosen IRIs, in the order of the options.
    pub fn chosen(&self) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| self.chosen.contains(&e.iri))
            .map(|e| e.iri.clone())
            .collect()
    }

    /// The IRI of the single choice (the first one with `multiple`).
    pub fn chosen_one(&self) -> Option<String> {
        self.chosen().into_iter().next()
    }

    /// Is the record with this IRI chosen.
    pub fn is_chosen(&self, iri: &str) -> bool {
        self.chosen.iter().any(|c| c == iri)
    }

    /// The label of the option with this IRI.
    pub fn label_of(&self, iri: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|e| e.iri == iri)
            .map(|e| e.label.as_str())
    }

    /// What is typed into the field of `suggest`.
    pub fn typed(&self) -> &str {
        &self.typed
    }

    /// Choose this record (the only one, unless `multiple`); false when there is no such option or nothing changed.
    pub fn choose(&mut self, iri: &str) -> bool {
        if self.label_of(iri).is_none() || (self.chosen == [iri] && !self.props.multiple) {
            return false;
        }
        if self.props.multiple {
            return self.toggle(iri);
        }
        self.chosen = vec![iri.to_owned()];
        self.typed = self.label_of(iri).unwrap_or_default().to_owned();
        true
    }

    /// Tick or untick a record (`multiple`); false when there is no such option.
    pub fn toggle(&mut self, iri: &str) -> bool {
        if self.label_of(iri).is_none() {
            return false;
        }
        if let Some(at) = self.chosen.iter().position(|c| c == iri) {
            self.chosen.remove(at);
        } else {
            self.chosen.push(iri.to_owned());
        }
        true
    }

    /// Take the choice back (the scope was emptied from outside); false when nothing was chosen.
    pub fn clear(&mut self) -> bool {
        let before = self.chosen();
        self.chosen.clear();
        self.typed.clear();
        self.settle();
        self.chosen() != before
    }

    /// The field of `suggest` got this text: an option with exactly this label (case aside) is chosen.
    /// Returns the IRI that became the choice.
    pub fn type_text(&mut self, text: &str) -> Option<String> {
        text.clone_into(&mut self.typed);
        let wanted = text.trim().to_lowercase();
        let hit = self
            .entries
            .iter()
            .find(|e| e.label.to_lowercase() == wanted && !wanted.is_empty())?
            .iri
            .clone();
        (self.chosen != [hit.clone()]).then(|| {
            self.chosen = vec![hit.clone()];
            hit
        })
    }

    /// New options after the source changed: a choice that is still there stays; one option is chosen; a choice that is gone is
    /// replaced as the way after removal says (default: the first option left).
    /// (see [`Self::lost`])
    pub fn set_entries(&mut self, entries: Vec<Entry>) {
        let before = self.chosen_one();
        self.entries = entries;
        self.settle();
        if let Some(gone) = before {
            self.lost(&gone);
        }
    }
}
