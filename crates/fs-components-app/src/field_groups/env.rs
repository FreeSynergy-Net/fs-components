//! The environment of the field groups: look, words, where people come from.
//!
//! Pattern: Parameter Object with a Builder (`Env::new(look).say(..).words(..).people(..)`); nothing here draws.

use std::sync::Arc;

use fs_components_fields::{KeysAsText, Look, Say};
use fs_components_form::choice_source::{ChoiceSource, NoChoices};
use fs_components_widgets::disabled::Labels;
use fs_components_widgets::live::Live;
use fs_components_widgets::person_picker::CandidateSource;

use super::input::Ctx;
use super::sourced::Changed;
use super::words::Words;

/// What the groups need besides the items: the look, the words, where people come from.
#[derive(Clone)]
pub struct Env {
    pub(crate) ctx: Ctx,
    pub(crate) id: String,
}

impl Env {
    /// The environment for `look`: words in English, the keys as text for the field sentences, no people source.
    pub fn new(look: Look) -> Self {
        Self {
            ctx: Ctx {
                look,
                say: Arc::new(KeysAsText),
                words: Words::default(),
                labels: Labels::default(),
                people: None,
                choices: Arc::new(NoChoices),
                changed: Changed::default(),
                live: Live::new(),
            },
            id: "ask".to_owned(),
        }
    }

    /// Ask the sources again for the fields they could not answer yet (`Ok(None)`: "not there yet") and draw the dialog again when an
    /// answer came. A host keeps a clone of the `Env` it opened the dialog with and calls this when the answer of its source is ready; the
    /// clone reaches the dialog that was opened last with this `Env`. Nothing happens before a dialog exists. Pattern: Observer (the same
    /// way a typed value tells the dialog) - nothing new.
    ///
    /// Call it from the UI thread only: it builds Blinc inputs and calls `refresh_now`.
    pub fn refresh(&self) {
        self.ctx.changed.notify(&self.ctx);
    }

    /// The look (style, light or dark) the fields are drawn in: a window whose theme is known only after the dialog was made sets it
    /// again at each opening ([`crate::BlincOverlays::with_style`]).
    #[must_use]
    pub fn look(mut self, look: Look) -> Self {
        self.ctx.look = look;
        self
    }

    /// The sentences of the fields (`problem.*`, `hint.*`) and of the host's reasons (`reason.<code>`).
    #[must_use]
    pub fn say(mut self, say: Arc<dyn Say>) -> Self {
        self.ctx.say = say;
        self
    }

    /// The words of the dialog itself.
    #[must_use]
    pub fn words(mut self, words: Words) -> Self {
        self.ctx.words = words;
        self
    }

    /// The words of the tooltip over a field that cannot be changed yet.
    #[must_use]
    pub fn unsupported_words(mut self, labels: Labels) -> Self {
        self.ctx.labels = labels;
        self
    }

    /// Where the people of a person field come from (without it a person field takes the reference as text).
    #[must_use]
    pub fn people(mut self, source: Arc<dyn CandidateSource>) -> Self {
        self.ctx.people = Some(source);
        self
    }

    /// Where the options of a field with a source come from (without it such a field stays as the module declared it).
    #[must_use]
    pub fn choices(mut self, source: Arc<dyn ChoiceSource>) -> Self {
        self.ctx.choices = source;
        self
    }

    /// The prefix of the element ids (several dialogs in one window).
    #[must_use]
    pub fn id(mut self, id: &str) -> Self {
        id.clone_into(&mut self.id);
        self
    }
}
