//! What one command asks of the reader before it runs: a tree of fields and titled groups, an optional confirmation, and the
//! refusal the host answers a submit with.
//!
//! Pattern: Composite (`AskItem`: a field, or a titled group of items, like FHIR `item` of type `group`) over Value Objects; the
//! whole is the Parameter Object of a dialog. No toolkit type: the dialog that draws it lives in the toolkit part.

use crate::form_write::{WriteRefused, WriteValue};

/// The kind of a field; it mirrors the field kinds of `fs-components-fields` one to one (the mapping stands once, in the toolkit part).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum AskKind {
    /// One line of text.
    #[default]
    Text,
    /// Several lines of text.
    Multiline,
    /// A number (the bounds are `AskField::min` and `max`).
    Number,
    /// A whole number.
    Integer,
    /// Yes or no.
    Flag,
    /// A day.
    Date,
    /// A day and a time.
    DateTime,
    /// A time of day.
    Time,
    /// A length of time.
    Duration,
    /// One of several: `(value, label)`.
    Choice {
        /// The options, value first, then the word.
        options: Vec<(String, String)>,
    },
    /// A person.
    Person,
    /// A reference to a record of `kind`.
    Reference {
        /// The kind of record.
        kind: String,
    },
    /// An e-mail address.
    Email,
    /// A phone number.
    Phone,
    /// A postal address (one field, not a group).
    Address,
    /// A link.
    Link,
    /// Keywords.
    Keywords,
}

/// One field of the dialog.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AskField {
    /// An opaque token of the host, the name of the parameter; it comes back unchanged as `WriteArg.name`.
    pub name: String,
    /// The kind of the field.
    pub kind: AskKind,
    /// The word of the field.
    pub label: String,
    /// A hint under the field.
    pub hint: Option<String>,
    /// The field must be filled.
    pub required: bool,
    /// Several values are allowed (e-mails); a submit sends one `WriteArg` per value under the same name.
    pub repeats: bool,
    /// The values now: from the record when editing, the default when creating.
    pub values: Vec<WriteValue>,
    /// The default (JSON Schema `default`, FHIR `initial`).
    pub default: Vec<WriteValue>,
    /// The least value (a number, a whole number) or the least length (text kinds); `None` = no bound. Same meaning as `min` of a
    /// module parameter, so one place says it.
    pub min: Option<f64>,
    /// The greatest value or the greatest length; `None` = no bound.
    pub max: Option<f64>,
    /// `Some` = drawn but not writable, the reason is said (JSON Schema `readOnly`).
    pub locked: Option<WriteRefused>,
}

impl AskField {
    /// A field of `kind` with the word `label`: not required, one value, empty, not locked.
    #[must_use]
    pub fn new(name: &str, kind: AskKind, label: &str) -> Self {
        Self {
            name: name.to_owned(),
            kind,
            label: label.to_owned(),
            hint: None,
            required: false,
            repeats: false,
            values: Vec::new(),
            default: Vec::new(),
            min: None,
            max: None,
            locked: None,
        }
    }
}

/// A titled group; it has no value and no requirement (FHIR que-8: no `initial` on a group).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AskGroup {
    /// The title of the group.
    pub title: String,
    /// A hint under the title.
    pub hint: Option<String>,
    /// The fields and groups inside, in order.
    pub items: Vec<AskItem>,
}

/// One item of the dialog: a field or a group (groups nest).
#[derive(Clone, Debug, PartialEq)]
pub enum AskItem {
    /// A field.
    Field(AskField),
    /// A titled group of items.
    Group(AskGroup),
}

impl AskItem {
    /// The fields of this item and of every group below it, in drawing order.
    #[must_use]
    pub fn fields(&self) -> Vec<&AskField> {
        match self {
            Self::Field(field) => vec![field],
            Self::Group(group) => group.items.iter().flat_map(Self::fields).collect(),
        }
    }
}

/// The confirmation of a command without fields, or after them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConfirmAsk {
    /// The question, in the reader's words.
    pub message: String,
    /// The command destroys something.
    pub danger: bool,
}

/// What one command asks first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandAsk {
    /// The title of the dialog, e.g. "Edit task".
    pub title: String,
    /// The fields and groups; empty for a pure confirmation.
    pub items: Vec<AskItem>,
    /// `Some` for a confirmation (delete).
    pub confirm: Option<ConfirmAsk>,
}

impl CommandAsk {
    /// Every field of the dialog, groups flattened, in drawing order.
    #[must_use]
    pub fn fields(&self) -> Vec<&AskField> {
        self.items.iter().flat_map(AskItem::fields).collect()
    }
}

/// What the host answered to a submit: the dialog stays open and says the reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AskRefused {
    /// The name of the field the reason belongs to; `None` = the whole dialog.
    pub field: Option<String>,
    /// The reason, a short text the host gives (a code, never a foreign sentence; the dialog turns it into its words).
    pub reason: String,
}
