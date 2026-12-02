//! `command-dialog`: the modal dialog of a command that asks for values (create, edit) or for a confirmation (delete).
//!
//! Pattern: Builder (builds the dialog from a `CommandAsk`: the groups of fields, the footer) + Command (`submit`, `cancel` are what
//! the buttons and the keys call), on the dialog frame of `fs-components-overlays` (Template method). The dialog knows no data: a
//! submit hands the values to the host, which answers `Ok` (the dialog is done) or `Err(AskRefused)` (it STAYS open, the reason is said
//! at the field it belongs to, the input is kept) - the behaviour the board's `ask.rs` has for one line, lifted to every command.

use std::sync::Arc;

use blinc_cn::components::button::ButtonVariant;
use blinc_layout::div::{Div, div};
use blinc_layout::prelude::{scroll, text};
use fs_components_form::ask::{AskKind, AskRefused, CommandAsk};
use fs_components_form::form_write::WriteArg;
use fs_components_widgets::dialogs::{Act, Parts, button, frame};

use crate::field_groups::Env;
use crate::field_groups::FieldGroups;

/// What the host does with the values: `Err` keeps the dialog open.
pub type OnSubmit = Arc<dyn Fn(Vec<WriteArg>) -> Result<(), AskRefused> + Send + Sync>;

/// The dialog. Clones share the inputs and the callbacks.
#[derive(Clone)]
pub struct CommandDialog {
    id: String,
    title: String,
    message: Option<String>,
    danger: bool,
    multiline: bool,
    groups: FieldGroups,
    save: String,
    cancel: String,
    on_submit: Option<OnSubmit>,
    on_cancel: Option<Act>,
    on_close: Option<Act>,
    max_body: Option<f32>,
}

impl CommandDialog {
    /// The dialog of `ask`; the fields start with the values of the record, or the defaults.
    pub fn from_ask(ask: &CommandAsk, env: Env) -> Self {
        let words = env.ctx.words.clone();
        Self {
            id: env.id.clone(),
            title: ask.title.clone(),
            message: ask.confirm.as_ref().map(|c| c.message.clone()),
            danger: ask.confirm.as_ref().is_some_and(|c| c.danger),
            multiline: ask.fields().iter().any(|f| f.kind == AskKind::Multiline),
            groups: FieldGroups::new(&ask.items, env),
            save: words.save,
            cancel: words.cancel,
            on_submit: None,
            on_cancel: None,
            on_close: None,
            max_body: None,
        }
    }

    /// Call `handler` with the values on "Save" (or Enter); its `Err` keeps the dialog open and says the reason.
    #[must_use]
    pub fn on_submit(
        mut self,
        handler: impl Fn(Vec<WriteArg>) -> Result<(), AskRefused> + Send + Sync + 'static,
    ) -> Self {
        self.on_submit = Some(Arc::new(handler));
        self
    }

    /// Call `handler` on "Cancel" or Escape.
    #[must_use]
    pub fn on_cancel(mut self, handler: impl Fn() + Send + Sync + 'static) -> Self {
        self.on_cancel = Some(Arc::new(handler));
        self
    }

    /// Call `handler` when the dialog is done (saved or cancelled): the place to close it and to give the keyboard back.
    #[must_use]
    pub fn on_close(mut self, handler: impl Fn() + Send + Sync + 'static) -> Self {
        self.on_close = Some(Arc::new(handler));
        self
    }

    /// The body scrolls when the fields are higher than `height` pixels (the window gives the dialog less than its fields need).
    #[must_use]
    pub fn max_body_height(mut self, height: f32) -> Self {
        self.max_body = Some(height);
        self
    }

    /// The word on the save button ("Create", "Delete").
    #[must_use]
    pub fn save_label(mut self, word: &str) -> Self {
        word.clone_into(&mut self.save);
        self
    }

    /// The fields, to read what is typed or to put a refusal.
    pub fn groups(&self) -> &FieldGroups {
        &self.groups
    }

    /// Send the values. False (the dialog stays) when a required field is empty or a value is not readable, each said at its field, or
    /// when the host refuses; true when the host took them.
    pub fn submit(&self) -> bool {
        self.groups.clear_refusals();
        if !self.groups.problems().is_empty() {
            return false;
        }
        let args = self.groups.values();
        // An edit the reader did not change closes without writing (nothing to send, no call of the host).
        let unchanged = args.is_empty() && self.groups.prefilled();
        if let (false, Some(handler)) = (unchanged, &self.on_submit)
            && let Err(refused) = handler(args)
        {
            self.groups.refuse(&refused);
            return false;
        }
        if let Some(done) = &self.on_close {
            done();
        }
        true
    }

    /// Leave without writing anything.
    pub fn cancel(&self) {
        if let Some(handler) = &self.on_cancel {
            handler();
        }
        if let Some(done) = &self.on_close {
            done();
        }
    }

    fn scrolled(&self, body: Div) -> Div {
        match self.max_body {
            Some(max) if self.groups.estimated_height() > max => {
                div().w_full().child(scroll().w_full().h(max).child(body))
            }
            _ => body,
        }
    }

    /// The element to place in a modal (or in the overlay of the window).
    pub fn build(&self) -> Div {
        let (save, cancel, enter, escape) =
            (self.clone(), self.clone(), self.clone(), self.clone());
        let variant = if self.danger {
            ButtonVariant::Destructive
        } else {
            ButtonVariant::Primary
        };
        let mut body = div().class("fs-ask-body");
        if let Some(message) = &self.message {
            body = body.child(
                text(message.clone())
                    .class("fs-dlg-text")
                    .id(format!("{}-message", self.id)),
            );
        }
        let (states, enter): (Vec<&'static str>, Option<Act>) = (
            if self.danger {
                vec!["danger"]
            } else {
                Vec::new()
            },
            // A many-line field needs Enter for itself; a destructive question never answers to Enter alone.
            (!self.multiline && !self.danger).then(|| -> Act {
                Arc::new(move || {
                    enter.submit();
                })
            }),
        );
        frame(Parts {
            id: self.id.clone(),
            kind: "ask",
            role: "dialog",
            describe: false,
            states,
            title: self.title.clone(),
            body: self.scrolled(body.child(self.groups.build())),
            footer: vec![
                button(
                    &self.id,
                    "cancel",
                    &self.cancel,
                    ButtonVariant::Outline,
                    false,
                    Arc::new(move || cancel.cancel()),
                ),
                button(
                    &self.id,
                    "ok",
                    &self.save,
                    variant,
                    false,
                    Arc::new(move || {
                        save.submit();
                    }),
                ),
            ],
            enter,
            escape: Some(Arc::new(move || escape.cancel())),
        })
    }
}
