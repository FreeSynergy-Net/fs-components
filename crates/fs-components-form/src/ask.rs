//! What one command asks of the reader before it runs: a tree of fields and titled groups, an optional confirmation, and the
//! refusal the host answers a submit with.
//!
//! Pattern: Composite (`AskItem`: a field, or a titled group of items, like FHIR `item` of type `group`) over Value Objects; the
//! whole is the Parameter Object of a dialog. No toolkit type: the dialog that draws it lives in the toolkit part.

use crate::form_write::{WriteRefused, WriteValue};
use crate::page_scope::PageScope;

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
    /// A colour, chosen from a palette of chips. The options are `(value, name)`: the value is what is written (a CSS colour, RFC 8984
    /// `color`, or a palette name `color-0` to `color-6` of the theme), the name is the word of the colour. No options = the default
    /// palette of the dialog. A module declares it either as `choices` of a parameter (the options) or as a parameter named `color` with
    /// no choices (the default palette); the host maps both to this kind (`kind_of` of `fs-forms-run`: `Color`).
    Color {
        /// The options, value first, then the word; empty = the default palette.
        palette: Vec<(String, String)>,
    },
}

/// One field of the dialog.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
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
    /// `context-bound`: the name of the scope (`boards`, `calendars`) whose chosen record is this parameter's value; `None` = a
    /// field like any other. [`CommandAsk::bind_scope`] fills the value from the host's `PageScope`.
    pub context: Option<String>,
    /// Not drawn at all; the value stays and is sent with the submit (state `hidden` of the block `command-dialog`).
    pub hidden: bool,
    /// Where the options come from (see [`AskSource`]); `None` = the field is as declared.
    pub source: Option<AskSource>,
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
            context: None,
            hidden: false,
            source: None,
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
// A dialog has a few dozen items: boxing the field would change the public enum for no gain.
#[allow(clippy::large_enum_variant)]
pub enum AskItem {
    /// A field.
    Field(AskField),
    /// A titled group of items.
    Group(AskGroup),
}

impl AskItem {
    /// The fields of this item and of every group below it, in drawing order, to change.
    fn fields_mut(&mut self) -> Vec<&mut AskField> {
        match self {
            Self::Field(field) => vec![field],
            Self::Group(group) => group.items.iter_mut().flat_map(Self::fields_mut).collect(),
        }
    }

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

    /// Fill every `context`-bound field from the choice the host keeps for its scope: the value is set and the field is hidden
    /// (the value is still sent). A scope with no choice leaves the field as it is, drawn and to be filled by the reader, so a
    /// required value is never lost behind a hidden field.
    pub fn bind_scope(&mut self, scope: &dyn PageScope) {
        for field in self.items.iter_mut().flat_map(AskItem::fields_mut) {
            let Some(iri) = field.context.as_deref().and_then(|name| scope.chosen(name)) else {
                continue;
            };
            field.values = vec![WriteValue::Text(iri)];
            field.hidden = true;
        }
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

/// Where the options of a field come from: a form of a module, asked for a scope (`AskField::source`). The dialog never reads
/// the scope: it hands it, with the values of `needs`, to a [`ChoiceSource`](crate::choice_source::ChoiceSource).
///
/// Pattern: Value Object; nearest standard: FHIR SDC `answerValueSet` / `x-fhir-query`. Deviation: the query is opaque here, its
/// template (`{param}`) is read only by the module that declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct AskSource {
    /// The form that answers (`rows@1.0.0`).
    pub form: String,
    /// The scope in that form, opaque to the dialog (`lanes:column:{board}`).
    pub scope: String,
    /// The names of the fields whose values the scope needs; when one changes, the options are asked again.
    pub needs: Vec<String>,
}

impl AskSource {
    /// A source of `form` for `scope`, depending on the fields `needs`.
    #[must_use]
    pub fn new(form: &str, scope: &str, needs: &[&str]) -> Self {
        Self {
            form: form.to_owned(),
            scope: scope.to_owned(),
            needs: needs.iter().map(|n| (*n).to_owned()).collect(),
        }
    }
}
