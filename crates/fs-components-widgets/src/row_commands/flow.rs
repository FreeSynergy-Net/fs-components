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

use fs_components_core::ask::AskRefused;
use fs_components_core::form_view::said_or;
use fs_components_core::form_write::trigger::ACTIVATE;
use fs_components_core::form_write::{FormWrite, GESTURE_UNBOUND, Gesture, WriteRefused};
use fs_components_core::menu::{Asks, MenuLine};
use fs_components_core::overlays::{AskRequest, MenuRequest, Overlays};

use super::fire::SaidTo;
use crate::answer::Reason;

type Say = Arc<dyn Fn(&str) -> String + Send + Sync>;

/// The gesture of a menu line, or `activate` without one.
fn gesture_of(entry: Option<&str>) -> Gesture<'_> {
    entry.map_or_else(|| Gesture::new(ACTIVATE), Gesture::menu_entry)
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
                            Err(refused) => Err(AskRefused {
                                field: refused
                                    .params
                                    .iter()
                                    .find(|(k, _)| k == "field")
                                    .map(|(_, v)| v.clone()),
                                reason: refused.code,
                            }),
                        }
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
