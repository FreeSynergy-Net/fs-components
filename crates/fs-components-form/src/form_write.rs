//! The write port of a form (SW-2): what a component asks of the host when the reader changes something,
//! in the words of the form channels (named by channel, not by the fields of a module) (`move`, `create`, `remove`), never in the words of a program.
//!
//! The component knows two things only: whether a channel may be used now for a record (`can`: the host's answer, never a guess
//! of ours; `false` means the control is drawn locked and nothing is sent), and the call itself (`send`) with its answer. The
//! answer carries what the host made or changed (`WriteDone`, the field `result` of `FormSource.invoke`: the record and a short
//! code-like text), or a refusal as a code with parameters (`WriteRefused`), never a sentence of a foreign program.
//!
//! Besides the channels there are the GESTURES (`may_fire`, `fire`, words in [`trigger`]): the component names what the reader did (`drop`),
//! the host finds the `[[action]]` that binds it (at the slot `menu` by the name of the entry, see [`Gesture`]). A gesture no action binds is refused with `gesture-unbound`, a menu without a chosen entry where several actions hang with `gesture-ambiguous`.
//!
//! Pattern: Port (trait) with a Null object (`NoWrite`: nothing may be written).

use crate::ask::CommandAsk;
use crate::menu::MenuLine;

/// One value of an argument. The kinds are those of the form channels (`text`, `number`, `flag`, `time`, `reference`).
///
/// `Clear` is the one way to say "this field has no value any more" for EVERY kind (text, number, date, person, ...): the argument
/// carries the name of the field and `Clear` instead of a value (an empty text is not "clear" - it is an empty text). The host maps it to
/// the removal of the value in the module (JSON `null`, RFC 9553 removal of a property). The dialog sends it for a prefilled field the
/// reader emptied (`Gesture::answered` with the changed fields only).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum WriteValue {
    /// A text (also the id of a column or a reference).
    Text(String),
    /// A number.
    Number(f64),
    /// A flag.
    Flag(bool),
    /// A point in time, as the form writes it (RFC 3339).
    Time(String),
    /// No value any more (see the type): the field is cleared, whatever its kind.
    Clear,
}

/// One argument of a call: the name of the CHANNEL of the form (e.g. `order`), never the field of a module; the host maps it (fs-forms-run, `map`), and the value.
#[derive(Clone, Debug, PartialEq)]
pub struct WriteArg {
    /// The name of the parameter.
    pub name: String,
    /// The value.
    pub value: WriteValue,
}

impl WriteArg {
    /// A text argument.
    pub fn text(name: &str, value: &str) -> Self {
        Self {
            name: name.to_owned(),
            value: WriteValue::Text(value.to_owned()),
        }
    }

    /// A number argument.
    pub fn number(name: &str, value: f64) -> Self {
        Self {
            name: name.to_owned(),
            value: WriteValue::Number(value),
        }
    }
}

/// What a call made or changed (`result` of `FormSource.invoke`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WriteDone {
    /// The record the command made or changed; `None` for a delete.
    pub record: Option<String>,
    /// A short text for people the host gives back (a code, never a foreign sentence); `None` = nothing to say.
    pub text: Option<String>,
}

/// The code the host answers with when the data source wants a confirmation first and the window cannot ask it. The adapter
/// (not the host) turns it into the sentence `kanban.refused.ask-unsupported`.
pub const ASK_UNSUPPORTED: &str = "ask-unsupported";

/// The lock code of a field the module does not let change yet (no `change` channel): drawn as "not finished yet" in a tooltip, not as a
/// sentence. The word is also what [`NoWrite`] refuses with.
pub const UNSUPPORTED: &str = "unsupported";

/// The code of a gesture no `[[action]]` binds at this place (parameter `trigger`).
pub const GESTURE_UNBOUND: &str = "gesture-unbound";

/// The code of a gesture at the slot `menu` that names no entry where several actions hang (parameter `trigger`). The host passes
/// the code, the sentence is the adapter's (`kanban.refused.gesture-ambiguous`).
pub const GESTURE_AMBIGUOUS: &str = "gesture-ambiguous";

/// The trigger words: the names of the command slots (`kind = "command"`) of the blocks, one list for the contract and the host.
pub mod trigger {
    /// A click without a carry, Enter or Space.
    pub const ACTIVATE: &str = "activate";
    /// The context menu: right click, Shift+F10, menu key.
    pub const MENU: &str = "menu";
    /// An entry put at a place, by pointer or by keys.
    pub const DROP: &str = "drop";
    /// A new entry right here (column foot, empty calendar cell).
    pub const QUICK_ADD: &str = "quick-add";
    /// A new record from a choice list (the offer "New ..." of a `select`, also when it is empty).
    pub const CREATE: &str = "create";
    /// Every trigger word, each once, in kebab case.
    pub const ALL: [&str; 5] = [ACTIVATE, MENU, DROP, QUICK_ADD, CREATE];
}

/// What the reader did: the trigger word and, at the slot `menu`, the entry of the context menu. A parameter object, so the entry
/// cannot be mixed up with the record (a second optional text next to it).
///
/// Pattern: Parameter Object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gesture<'a> {
    /// The trigger word (see [`trigger`]).
    pub trigger: &'a str,
    /// The name of the entry of the context menu; only for the trigger `menu`, `None` for every other trigger.
    pub entry: Option<&'a str>,
    /// The reader already answered the dialog of this command (confirmed, or filled the fields; the values come as args). After an edit
    /// only the CHANGED fields come, a field the reader emptied as [`WriteValue::Clear`]; a new record gets every field that was filled.
    pub answered: bool,
}

impl<'a> Gesture<'a> {
    /// A gesture without an entry.
    #[must_use]
    pub const fn new(trigger: &'a str) -> Self {
        Self {
            trigger,
            entry: None,
            answered: false,
        }
    }

    /// The trigger `menu` at the entry `entry` of the context menu.
    #[must_use]
    pub const fn menu_entry(entry: &'a str) -> Self {
        Self {
            trigger: trigger::MENU,
            entry: Some(entry),
            answered: false,
        }
    }

    /// The same gesture after the reader answered the dialog of its command.
    #[must_use]
    pub const fn answered(mut self) -> Self {
        self.answered = true;
        self
    }
}

/// A refusal: a code (the tail of a translation key) and its parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteRefused {
    /// The code.
    pub code: String,
    /// The parameters, in order.
    pub params: Vec<(String, String)>,
}

impl WriteRefused {
    /// A refusal with a code and no parameters.
    pub fn new(code: &str) -> Self {
        Self {
            code: code.to_owned(),
            params: Vec::new(),
        }
    }

    /// A refusal that belongs to one field of the question: `code` with the parameter `field` (the name the host gave the field). The
    /// dialog stays open and says the reason at that field.
    pub fn at_field(code: &str, field: &str) -> Self {
        Self {
            code: code.to_owned(),
            params: vec![("field".to_owned(), field.to_owned())],
        }
    }

    /// `gesture-ambiguous` with the parameter `trigger`.
    pub fn ambiguous(trigger: &str) -> Self {
        Self {
            code: GESTURE_AMBIGUOUS.to_owned(),
            params: vec![("trigger".to_owned(), trigger.to_owned())],
        }
    }

    /// `gesture-unbound` with the parameter `trigger`.
    pub fn unbound(trigger: &str) -> Self {
        Self {
            code: GESTURE_UNBOUND.to_owned(),
            params: vec![("trigger".to_owned(), trigger.to_owned())],
        }
    }
}

/// Pattern: Port (the write side of a form behind the host) with a Null object ([`NoWrite`]); the gesture methods default to the
/// refusal `gesture-unbound`, so no adapter breaks and nothing is sent by a detour through `send`.
pub trait FormWrite: Send + Sync {
    /// May `channel` be used now, for `record` (`None`: the channel is not about one record, like `create`)? The host decides
    /// (rights, state); `false` means: draw the control locked and send nothing.
    fn can(&self, channel: &str, record: Option<&str>) -> bool;

    /// Call `channel` for `record` with `args`.
    ///
    /// # Errors
    /// A [`WriteRefused`] when the host does not do it.
    fn send(
        &self,
        channel: &str,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused>;

    /// May the gesture be used now, for `record`? `Err` = draw the control locked and show the reason (unbound, no right, ...). The
    /// host gives every PLACE its own `FormWrite`, so the place is not a parameter. The entry of the gesture is explained at
    /// [`FormWrite::fire`].
    ///
    /// # Errors
    /// The reason as a code. Default: [`WriteRefused::unbound`].
    fn may_fire(&self, gesture: Gesture<'_>, _record: Option<&str>) -> Result<(), WriteRefused> {
        Err(WriteRefused::unbound(gesture.trigger))
    }

    /// The names of the lines of the context menu of `record` at this place: one per distinct action at the trigger `menu` (the name
    /// of an action is its command). The component opens its menu with these lines and sends the chosen one back as
    /// [`Gesture::menu_entry`]; it never sends `menu` without an entry when there are several (that is [`GESTURE_AMBIGUOUS`]). The
    /// default is no line: the host has no menu for the record (the component's own menu, if any, stays).
    fn menu_entries(&self, _record: Option<&str>) -> Vec<String> {
        Vec::new()
    }

    /// The lines of the context menu of `record` with their words, locks and what each asks first. The default turns the names of
    /// [`FormWrite::menu_entries`] into plain lines (word = name, not locked, asks nothing), so no adapter breaks.
    fn menu_lines(&self, record: Option<&str>) -> Vec<MenuLine> {
        self.menu_entries(record)
            .into_iter()
            .map(MenuLine::plain)
            .collect()
    }

    /// What the gesture asks of the reader first; `Ok(None)` = it runs at once (the default, so nothing changes for old hosts).
    ///
    /// # Errors
    /// The reason as a code, when the gesture may not be used now.
    fn ask_of(
        &self,
        _gesture: Gesture<'_>,
        _record: Option<&str>,
    ) -> Result<Option<CommandAsk>, WriteRefused> {
        Ok(None)
    }

    /// The gesture happened for `record` with `args` (named as the `args` of the slot in the contract). The host finds the
    /// `[[action]]` (this place, this trigger) and runs its command or opens its form. No channel name, no detour.
    ///
    /// The entry (`gesture.entry`) is the name of one line of the context menu, and only the slot `menu` has entries (no other
    /// trigger, also no `<part>-menu` slot, passes one). Several actions may carry the same name: the entry is the name of the
    /// menu line and every action with that name runs. Without an entry the host takes the one action of the place and trigger,
    /// and refuses with [`GESTURE_AMBIGUOUS`] when there are several.
    ///
    /// # Errors
    /// Refused by the host or the module (code and parameters, also `ask-unsupported`). Default: [`WriteRefused::unbound`].
    fn fire(
        &self,
        gesture: Gesture<'_>,
        _record: Option<&str>,
        _args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::unbound(gesture.trigger))
    }
}

/// Writes nothing: no channel may be used, every call is refused (`unsupported`).
#[derive(Clone, Copy, Debug, Default)]
pub struct NoWrite;

impl FormWrite for NoWrite {
    fn can(&self, _channel: &str, _record: Option<&str>) -> bool {
        false
    }

    fn send(
        &self,
        _channel: &str,
        _record: Option<&str>,
        _args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::new(UNSUPPORTED))
    }
}

#[cfg(test)]
mod at_field_tests {
    use super::WriteRefused;

    #[test]
    fn a_refusal_at_a_field_carries_the_parameter_field() {
        let r = WriteRefused::at_field("name-taken", "name");
        assert_eq!(r.code, "name-taken");
        assert_eq!(r.params, [("field".to_owned(), "name".to_owned())]);
    }
}
