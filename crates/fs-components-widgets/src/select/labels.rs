//! The words of the select block. They come from the caller; English by default.
//!
//! Pattern: Factory method (`Localized::for_locale`) over embedded `MessageFormat` 2 files (ADR 0057); `Default` is English.

use fs_components_mf2::{Mf2Texts, Source};
use fs_components_words::{Args, Locale, Localized, TextId, Words};

/// The texts of the select block.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Labels {
    /// The offer when there is nothing to choose and a record can be created ("No board yet - create one").
    pub empty: String,
    /// The reason when there is nothing to choose and no way to create (never a silent empty list).
    pub empty_locked: String,
    /// The last line of the list: the offer to create a record.
    pub create: String,
    /// The trigger when nothing is chosen.
    pub none: String,
    /// The reason in the tooltip of a select that was asked to filter (the inner part cannot yet).
    pub filter_unsupported: String,
    /// The hint of the field of `suggest`.
    pub suggest: String,
    /// The trigger while the source is read and there is no option yet.
    pub loading: String,
    /// The neutral reason when the source could not be read and gave none.
    pub failed: String,
}

/// The two language files; `fs_components_mf2::check_pairs(TEXTS)` must be empty (a test asserts it).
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

impl Labels {
    /// The words in `locale`, `what` being the word of the kind of record ("Board", "Calendar") in the offer to create one.
    pub fn named(locale: &Locale, what: &str) -> Self {
        let t = Mf2Texts::new(TEXTS, locale);
        let args = Args::new().text("what", what);
        Self {
            empty: t.say(&TextId::new("select-empty"), &args).text().to_owned(),
            empty_locked: t.plain("select-empty-locked"),
            create: t.plain("select-create"),
            none: t.plain("select-none"),
            filter_unsupported: t.plain("select-filter-unsupported"),
            suggest: t.plain("select-suggest"),
            loading: t.plain("select-loading"),
            failed: t.plain("select-failed"),
        }
    }
}

impl Localized for Labels {
    /// The words in `locale`, with the neutral word "record" in the offer to create one.
    fn for_locale(locale: &Locale) -> Self {
        Self::named(locale, "record")
    }
}

impl Default for Labels {
    fn default() -> Self {
        Self::for_locale(&Locale::english())
    }
}
