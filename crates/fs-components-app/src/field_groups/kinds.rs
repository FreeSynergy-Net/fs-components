//! The one table from the word of `basic` (a basic type of `types.capnp`) to the kind of an input.
//!
//! Pattern: keines genau (nearest: Adapter) – a pure table, one word to one `AskKind`, without an object because a value is mapped to a
//! value. The words are those of `fs_components_catalog::basic_key`; no third table of words.

use fs_components_catalog::basic_from_key;
use fs_components_form::ask::AskKind;
use fs_types::BasicType;

/// The kind of input for the basic type `word`; a word nobody knows is a plain text. `options` (value, word) are those of a choice.
pub(super) fn ask_kind(word: &str, options: Vec<(String, String)>) -> AskKind {
    let Some(basic) = basic_from_key(word) else {
        return AskKind::Text;
    };
    match basic {
        BasicType::MultilineText => AskKind::Multiline,
        BasicType::Email => AskKind::Email,
        BasicType::Phone => AskKind::Phone,
        BasicType::Address => AskKind::Address,
        BasicType::Date => AskKind::Date,
        BasicType::DateTime => AskKind::DateTime,
        BasicType::Link => AskKind::Link,
        BasicType::Keywords => AskKind::Keywords,
        BasicType::Reference => AskKind::Reference {
            kind: String::new(),
        },
        BasicType::Integer | BasicType::Whole => AskKind::Integer,
        BasicType::Flag => AskKind::Flag,
        BasicType::Duration => AskKind::Duration,
        BasicType::Choice => AskKind::Choice { options },
        _ => AskKind::Text,
    }
}
