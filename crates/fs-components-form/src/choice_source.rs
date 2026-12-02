//! Where the options of a field with a source come from: the port [`ChoiceSource`] and its null object [`NoChoices`].
//!
//! Pattern: Strategy (Port) + Null Object `NoChoices` – same shape as `CandidateSource` of the person picker. The dialog calls it
//! when a field has an `AskSource`; the host implements it over the form source of the module that owns the command. A source
//! that must wait on a socket answers `Ok(None)` ("still loading") and the dialog asks again at its next draw, so the interface
//! thread never blocks. Every refusal, an empty list or too long a list leaves the field as declared (free text).

use crate::ask::AskSource;

/// The most options one field shows; a longer answer is no choice but a search, the field stays as declared.
pub const MAX_CHOICES: usize = 200;

/// The source could not answer; the field stays as declared. The code is for the log, the reader sees no error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceRefused {
    /// A short code (`unknown-source`, `no-right`).
    pub code: String,
}

impl ChoiceRefused {
    /// A refusal with `code`.
    #[must_use]
    pub fn new(code: &str) -> Self {
        Self {
            code: code.to_owned(),
        }
    }
}

/// Pattern: Strategy / Port + Null Object (`NoChoices`) – the options of a field with a source.
pub trait ChoiceSource: Send + Sync {
    /// The options for `source`, with the current values of its `needs` as `(name, value)`: `(key, word)` in the order of the
    /// source. `Ok(None)` = not there yet (asked again at the next draw).
    ///
    /// # Errors
    /// The source is unknown or could not answer; the field stays as declared.
    fn choices(
        &self,
        source: &AskSource,
        args: &[(String, String)],
    ) -> Result<Option<Vec<(String, String)>>, ChoiceRefused>;
}

/// Knows no source: every field stays as declared.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoChoices;

impl ChoiceSource for NoChoices {
    fn choices(
        &self,
        _source: &AskSource,
        _args: &[(String, String)],
    ) -> Result<Option<Vec<(String, String)>>, ChoiceRefused> {
        Err(ChoiceRefused::new("unknown-source"))
    }
}
