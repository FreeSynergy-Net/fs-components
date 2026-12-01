//! The words of the command dialog: buttons and the sentences it says itself.
//!
//! Pattern: Factory method (`Localized::for_locale`) over embedded `MessageFormat` 2 files (ADR 0057), like the dialogs of
//! `fs-components-overlays`; `Default` is English. Labels of fields and the reasons of the host are not here: they come with the
//! `CommandAsk` (labels) and through the `Say` of the dialog (reasons, `reason.<code>`).

use fs_components_mf2::{Mf2Texts, Source};
use fs_components_words::{Locale, Localized};

/// The words of the dialog.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    /// Button: send the values.
    pub save: String,
    /// Button: take the answer of a plain question (a confirmation).
    pub ok: String,
    /// Button: take the answer of a destructive question (the confirmation of a delete).
    pub delete: String,
    /// Button: leave without writing.
    pub cancel: String,
    /// A required field is empty.
    pub required: String,
    /// A number field holds no number.
    pub not_number: String,
    /// Button: one more value of a field that repeats.
    pub add: String,
    /// Button: take one value of a repeating field away.
    pub remove: String,
    /// Button: open the choice of a person.
    pub choose: String,
    /// A person field with nobody chosen.
    pub nobody: String,
    /// The mark of a locked field (the reason follows).
    pub locked: String,
    /// The hint in the date part of a date-time input.
    pub date_hint: String,
    /// The hint in the time part of a date-time input.
    pub time_hint: String,
    /// The names of the seven colours of the default palette of a colour field (red, orange, yellow, green, blue, purple, gray).
    pub colors: [String; 7],
}

/// The two language files of the dialog; `fs_components_mf2::check_pairs(TEXTS)` must be empty (a test asserts it).
pub const TEXTS: &[Source] = &[
    Source {
        language: "en",
        text: include_str!("texts/en.mf2"),
    },
    Source {
        language: "de",
        text: include_str!("texts/de.mf2"),
    },
];

impl Localized for Words {
    /// The dialog's words in `locale`.
    fn for_locale(locale: &Locale) -> Self {
        let t = Mf2Texts::new(TEXTS, locale);
        Self {
            save: t.plain("ask-save"),
            ok: t.plain("ask-ok"),
            delete: t.plain("ask-delete"),
            cancel: t.plain("ask-cancel"),
            required: t.plain("ask-required"),
            not_number: t.plain("ask-not-number"),
            add: t.plain("ask-add"),
            remove: t.plain("ask-remove"),
            choose: t.plain("ask-choose"),
            nobody: t.plain("ask-nobody"),
            locked: t.plain("ask-locked"),
            date_hint: t.plain("ask-date-hint"),
            time_hint: t.plain("ask-time-hint"),
            colors: std::array::from_fn(|i| t.plain(&format!("ask-color-{i}"))),
        }
    }
}

impl Default for Words {
    fn default() -> Self {
        Self::for_locale(&Locale::english())
    }
}
