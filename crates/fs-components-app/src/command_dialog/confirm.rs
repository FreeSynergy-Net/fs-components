//! The confirmation of a command without fields (delete): the `ConfirmDialog` of the overlays, `danger` when the host says so.
//!
//! Pattern: Adapter over `ConfirmDialog` (Command + Observer) with State (the sentence). A refusal of the host does not close it: the
//! sentence under the title becomes the reason and the dialog stays, as the dialog with fields does.

use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_form::ask::{CommandAsk, ConfirmAsk};
use fs_components_widgets::dialogs::{Act, ConfirmDialog, Labels};
use fs_components_widgets::live::Live;

use super::dialog::OnSubmit;
use crate::field_groups::Ctx;
use crate::field_groups::reason;

/// What the confirmation needs besides the question.
pub(super) struct Confirm {
    pub id: String,
    pub ctx: Ctx,
    pub submit: OnSubmit,
    pub cancel: Act,
    pub close: Act,
}

/// The dialog of `ask` (its `confirm` is the question).
pub(super) fn confirm(ask: &CommandAsk, question: &ConfirmAsk, c: Confirm) -> Div {
    let message = Arc::new(Mutex::new(question.message.clone()));
    let live = Live::new();
    let (title, danger) = (ask.title.clone(), question.danger);
    let region = live.region("confirm", move || {
        let (yes, no) = (Arc::clone(&c.submit), Arc::clone(&c.cancel));
        let (close_yes, close_no) = (Arc::clone(&c.close), Arc::clone(&c.close));
        let shown = Arc::clone(&message);
        let ctx = c.ctx.clone();
        let mut labels = Labels::default();
        // a destructive question says what it does, not "OK"
        labels.ok.clone_from(if danger {
            &ctx.words.delete
        } else {
            &ctx.words.ok
        });
        labels.cancel.clone_from(&ctx.words.cancel);
        let said = message
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        div().w_full().child(
            ConfirmDialog::new(&labels, &title, &said)
                .id(&c.id)
                .danger(danger)
                .on_confirm(move || match yes(Vec::new()) {
                    Ok(()) => close_yes(),
                    Err(refused) => {
                        *shown.lock().unwrap_or_else(PoisonError::into_inner) =
                            reason(&ctx, &refused.reason);
                        live.refresh_now();
                    }
                })
                .on_cancel(move || {
                    no();
                    close_no();
                })
                .build(),
        )
    });
    div().w_full().child(region)
}
