//! The way of a menu line of a record row: the menu of the host's lines, the question the chosen command asks first, the gesture
//! that runs it, and the toast "Undo" after a command that can be taken back. One way for every row (task row, contact row, card).
//!
//! Pattern: Mediator over the ports `FormWrite` (what the host says and does) and `Overlays` (what the window shows): the rows only
//! hand their key, their element id and the point; they know no dialog and no toast. Deviation: a function bundle, not a trait, because
//! the pieces are closures that must outlive the call (the menu and the dialog answer later).
//!
//! Order: `menu_lines` -> `Overlays::open_menu` -> the line comes back -> `ask_of` -> nothing asked: `fire` at once (a toast "Undo" when
//! the line says [`Asks::Undoable`]); asked: `Overlays::ask`, and on submit `fire` with `Gesture::answered` and the values as args. A
//! refusal of the submit keeps the dialog open: it names the field when the host's reason carries the parameter `field`.

use std::sync::Arc;

use crate::ask::AskRefused;
use crate::ask::{AskItem, AskKind};
use crate::form_view::said_or;
use crate::form_write::trigger::{ACTIVATE, QUICK_ADD};
use crate::form_write::{FormWrite, GESTURE_UNBOUND, Gesture, WriteArg, WriteRefused, WriteValue};
use crate::menu::{Asks, MenuLine};
use crate::overlays::{AskRequest, MenuRequest, Overlays};

use super::fire::SaidTo;
use crate::answer::Reason;

type Say = Arc<dyn Fn(&str) -> String + Send + Sync>;

/// The gesture of a menu line, or `activate` without one.
fn gesture_of(entry: Option<&str>) -> Gesture<'_> {
    entry.map_or_else(|| Gesture::new(ACTIVATE), Gesture::menu_entry)
}

/// The field of the refusal, if the host named one (the parameter `field`), for the dialog that stays open.
fn refused_at(refused: WriteRefused) -> AskRefused {
    AskRefused {
        field: refused
            .params
            .iter()
            .find(|(k, _)| k == "field")
            .map(|(_, v)| v.clone()),
        reason: refused.code,
    }
}

/// The names of the fields of `items`, groups opened.
fn names(items: &[AskItem], out: &mut Vec<String>) {
    for item in items {
        match item {
            AskItem::Group(group) => names(&group.items, out),
            AskItem::Field(field) => out.push(field.name.clone()),
        }
    }
}

/// Start the fields of `items` that carry the name of an argument of `preset` with its value (a date field takes the day of a date and
/// time).
fn prefill(items: &mut [AskItem], preset: &[WriteArg]) {
    for item in items {
        match item {
            AskItem::Group(group) => prefill(&mut group.items, preset),
            AskItem::Field(field) => {
                let Some(arg) = preset.iter().find(|a| a.name == field.name) else {
                    continue;
                };
                field.default = vec![match (&field.kind, &arg.value) {
                    (AskKind::Date, WriteValue::Time(t)) => {
                        WriteValue::Time(t.chars().take(10).collect())
                    }
                    (_, v) => v.clone(),
                }];
            }
        }
    }
}

/// What the way needs; cheap to clone.
#[derive(Clone)]
pub(super) struct Flow {
    pub(super) write: Arc<dyn FormWrite>,
    pub(super) say: Say,
    pub(super) overlays: Arc<dyn Overlays>,
    pub(super) said: Option<SaidTo>,
}

impl Flow {
    /// Open the menu of `key` at `at`, with the lines the host offers; `origin` is the element that gets the focus back.
    pub(super) fn open_menu(&self, lines: Vec<MenuLine>, key: &str, origin: &str, at: (f32, f32)) {
        let (flow, row, from) = (self.clone(), key.to_owned(), origin.to_owned());
        let undoable: Vec<String> = lines
            .iter()
            .filter(|l| l.asks == Asks::Undoable)
            .map(|l| l.entry.clone())
            .collect();
        self.overlays.open_menu(MenuRequest {
            origin: origin.to_owned(),
            at,
            lines,
            on_choose: Arc::new(move |entry| {
                flow.run(
                    &row,
                    &from,
                    Some(entry),
                    undoable.iter().any(|u| u == entry),
                );
            }),
        });
    }

    /// Run the gesture of `entry` (`None` = the trigger `activate`) on `key`: ask first when the host says so, else fire at once.
    pub(super) fn run(&self, key: &str, origin: &str, entry: Option<&str>, undoable: bool) {
        let gesture = gesture_of(entry);
        match self.write.ask_of(gesture, Some(key)) {
            Err(refused) => self.say_reason(key, &refused),
            Ok(None) => match self.write.fire(gesture, Some(key), &[]) {
                Ok(_) => self.after(entry.unwrap_or(ACTIVATE), undoable),
                Err(refused) => self.say_reason(key, &refused),
            },
            Ok(Some(ask)) => {
                let (flow, row, name) = (self.clone(), key.to_owned(), entry.map(str::to_owned));
                self.overlays.ask(AskRequest {
                    origin: origin.to_owned(),
                    ask,
                    on_submit: Arc::new(move |args| {
                        let answered = gesture_of(name.as_deref()).answered();
                        match flow.write.fire(answered, Some(&row), &args) {
                            Ok(_) => {
                                flow.after(name.as_deref().unwrap_or(ACTIVATE), undoable);
                                Ok(())
                            }
                            Err(refused) => Err(refused_at(refused)),
                        }
                    }),
                    on_cancel: Arc::new(|| {}),
                });
            }
        }
    }

    /// The trigger `quick-add` (no record): the host's question first, its fields that carry the name of a `preset` argument start with that
    /// value (the day or the time the reader clicked, as a default, so the dialog sends them with the rest); nothing asked: fire with the
    /// preset at once.
    pub(super) fn add(&self, origin: &str, preset: &[WriteArg]) {
        let gesture = Gesture::new(QUICK_ADD);
        match self.write.ask_of(gesture, None) {
            Err(refused) => self.say_reason("", &refused),
            Ok(None) => {
                if let Err(refused) = self.write.fire(gesture, None, preset) {
                    self.say_reason("", &refused);
                }
            }
            Ok(Some(mut ask)) => {
                prefill(&mut ask.items, preset);
                // an argument of the slot that no field of the question carries goes out with the answer (the day clicked is never lost)
                let mut asked = Vec::new();
                names(&ask.items, &mut asked);
                let rest: Vec<WriteArg> = preset
                    .iter()
                    .filter(|a| !asked.contains(&a.name))
                    .cloned()
                    .collect();
                let flow = self.clone();
                self.overlays.ask(AskRequest {
                    origin: origin.to_owned(),
                    ask,
                    on_submit: Arc::new(move |mut args| {
                        args.extend(rest.iter().cloned());
                        flow.write
                            .fire(gesture.answered(), None, &args)
                            .map(drop)
                            .map_err(refused_at)
                    }),
                    on_cancel: Arc::new(|| {}),
                });
            }
        }
    }

    /// The command ran: a toast "Undo" when it can be taken back.
    fn after(&self, entry: &str, undoable: bool) {
        if undoable {
            let key = format!("menu.done.{entry}");
            self.overlays
                .toast(&said_or((self.say)(&key), &key, entry), true);
        }
    }

    fn say_reason(&self, key: &str, refused: &WriteRefused) {
        if refused.code == GESTURE_UNBOUND {
            return;
        }
        if let Some(said) = &self.said {
            said(
                key,
                &Reason::new(refused.code.clone(), (self.say)(&refused.code)),
            );
        }
    }
}
