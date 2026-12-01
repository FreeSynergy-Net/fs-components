//! The data of the answer to `app.settings`: groups, entries, kinds and defaults as plain values.
//!
//! Pattern: Value Object (immutable, comparable data; nothing here draws, stores or decides). The answer is built by
//! [`crate::SettingsAnswer`]; a frontend (the form `settings`) only reads it. The words are NOT in it: every text is an MF2
//! key (`label_key`, `about_key`, the key of a choice, the key of a group), the frontend looks them up in its language.
//!
//! The tree: [`SettingsView`] -> [`GroupView`] (one per group id, sorted) -> [`EntryView`] (sorted by key). An empty list
//! of groups is a valid answer (a program without settings, or a key nobody declared).

use fs_settings::{Kind, Place, Raw};

/// The answer to `app.settings`: the groups of the gathered catalog, filtered by the optional `key`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SettingsView {
    /// The groups, sorted by id. May be empty.
    pub groups: Vec<GroupView>,
}

/// One group of settings (`look`, `open`, ...).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupView {
    /// The id of the group as declared.
    pub id: String,
    /// The MF2 key of its name: `setting-group-` and the id.
    pub label_key: String,
    /// Its entries, sorted by key. Never empty.
    pub entries: Vec<EntryView>,
}

/// One declared setting with its default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryView {
    /// The key (`fs.look.theme`).
    pub key: String,
    /// The kind and its limits.
    pub kind: EntryKind,
    /// The default value in its primitive form (boolean, integer, string).
    pub default: Raw,
    /// Kept per device (`true`) or in the profile (`false`).
    pub per_device: bool,
    /// Only a person sees and changes it.
    pub human_only: bool,
    /// The MF2 key of its name.
    pub label_key: String,
    /// The MF2 key of its description.
    pub about_key: String,
}

/// The kind of an entry; mirrors the closed kinds of `fs-settings`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryKind {
    /// Yes or no.
    Flag,
    /// A whole number in `min..=max`.
    Whole {
        /// The smallest allowed.
        min: i64,
        /// The largest allowed.
        max: i64,
    },
    /// One of a list.
    Choice {
        /// The allowed keys, with the MF2 key of each name.
        choices: Vec<ChoiceView>,
    },
    /// A BCP 47 language tag.
    Language,
    /// An IANA time zone name.
    Zone,
    /// One line of text.
    Text {
        /// The most characters allowed.
        max_chars: u32,
    },
    /// A kind this version does not know (the kinds of `fs-settings` may grow); the frontend shows the default only.
    Unknown,
}

/// One choice of a [`EntryKind::Choice`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceView {
    /// The key of the choice (the value that is stored).
    pub key: String,
    /// The MF2 key of its name.
    pub label_key: String,
}

impl EntryKind {
    /// The kind of `kind`; `label_of` gives the MF2 key of a choice.
    pub(crate) fn of(kind: &Kind, label_of: &dyn Fn(&str) -> String) -> Self {
        match kind {
            Kind::Flag => Self::Flag,
            Kind::Whole { min, max } => Self::Whole {
                min: *min,
                max: *max,
            },
            Kind::Choice { keys } => Self::Choice {
                choices: keys
                    .iter()
                    .map(|k| ChoiceView {
                        key: k.clone(),
                        label_key: label_of(k),
                    })
                    .collect(),
            },
            Kind::Language => Self::Language,
            Kind::Zone => Self::Zone,
            Kind::Text { max_chars } => Self::Text {
                max_chars: *max_chars,
            },
            _ => Self::Unknown,
        }
    }
}

/// Whether the place of a declaration is the device.
pub(crate) fn per_device(place: Place) -> bool {
    matches!(place, Place::Device)
}
