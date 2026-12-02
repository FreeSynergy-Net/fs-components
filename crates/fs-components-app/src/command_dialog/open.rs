//! `open_ask`: opens the dialog of an `AskRequest` over the window, the one way the overlays port's `ask` is answered.
//!
//! Pattern: Mediator in small (at most one question is open per window: a new one closes the old one first, as the board has "one
//! question per board") + Adapter (the neutral `AskRequest` to the modal overlay of Blinc). The menu that opened the question must be
//! closed by its opener before this is called (the `BlincOverlays` of the menu bundle does it); this file does not know the menu.
//! Escape and "Cancel" leave without writing and give the keyboard back to the element that asked (`origin`), as a saved dialog does.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use blinc_layout::div::div;
use blinc_layout::overlay_state::overlay_stack;
use blinc_layout::widgets::overlay_stack::{OverlayBuilder, OverlayHandle};
use fs_components_form::overlays::AskRequest;
use fs_components_widgets::dialogs::Act;
use fs_components_widgets::focus::FocusTo;

use super::confirm::{Confirm, confirm};
use super::dialog::CommandDialog;
use crate::field_groups::Env;

/// The width of the dialog; the style's dialog width is a variable of the sheet, the overlay needs a number.
const WIDTH: f32 = 700.0;
/// The room that stays free at the sides of a window narrower than the dialog.
const MARGIN: f32 = 32.0;

/// The question that is open in one window, if any. Clones share it; every window (every `BlincOverlays`) has its own, so a question
/// in one window never closes the question of another.
#[derive(Clone, Debug, Default)]
pub struct AskSlot(Arc<Mutex<Option<u64>>>);

impl AskSlot {
    fn held(&self) -> std::sync::MutexGuard<'_, Option<u64>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Close the open question, if there is one. It was not answered: Blinc reports the close to the overlay, so its `on_cancel` runs
    /// (the caller is about to replace it with another question).
    pub fn close(&self) {
        let raw = self.held().take();
        if let Some(raw) = raw {
            OverlayHandle::from_raw(raw).close();
        }
    }

    /// Is a question open in this window?
    pub fn is_open(&self) -> bool {
        self.held().is_some()
    }
}

/// Open the dialog of `req`: fields (and groups) from `req.ask.items`, a confirmation when it has no fields and a `confirm`. `focus`
/// is what the host runs to give the keyboard to an element; it gets `req.origin` when the dialog is done. Call it on the interface
/// thread. Returns the raw id of the overlay.
pub fn open_ask(req: &AskRequest, env: &Env, focus: &FocusTo, slot: &AskSlot) -> u64 {
    slot.close();
    let raw = overlay_stack()
        .lock()
        .map_or(0, |stack| stack.peek_next_handle_id());
    let done = Arc::new(AtomicBool::new(false));
    let origin = req.origin.clone();
    // Done: close the overlay once and give the keyboard back; the second caller (Escape of the overlay after our own close) does nothing.
    let finish: Act = {
        let (done, focus, origin, slot) = (
            Arc::clone(&done),
            Arc::clone(focus),
            origin.clone(),
            slot.clone(),
        );
        Arc::new(move || {
            if done.swap(true, Ordering::Relaxed) {
                return;
            }
            let mut open = slot.held();
            if *open == Some(raw) {
                *open = None;
            }
            drop(open);
            OverlayHandle::from_raw(raw).close();
            focus(&origin);
        })
    };
    let (submit, cancel) = (Arc::clone(&req.on_submit), Arc::clone(&req.on_cancel));
    let content: Arc<dyn Fn() -> blinc_layout::div::Div + Send + Sync> = match &req.ask.confirm {
        Some(question) if req.ask.items.is_empty() => {
            let (ask, question) = (req.ask.clone(), question.clone());
            let (ctx, id) = (env.ctx.clone(), env.id.clone());
            let (c_cancel, c_close, c_submit) = (
                Arc::clone(&cancel),
                Arc::clone(&finish),
                Arc::clone(&submit),
            );
            Arc::new(move || {
                confirm(
                    &ask,
                    &question,
                    Confirm {
                        id: id.clone(),
                        ctx: ctx.clone(),
                        submit: Arc::clone(&c_submit),
                        cancel: Arc::clone(&c_cancel),
                        close: Arc::clone(&c_close),
                    },
                )
            })
        }
        _ => {
            let room = overlay_stack().lock().map_or(0.0, |s| s.viewport().1);
            let mut dialog = CommandDialog::from_ask(&req.ask, env.clone())
                .on_submit(move |args| submit(args))
                .on_cancel(move || cancel())
                .on_close({
                    let finish = Arc::clone(&finish);
                    move || finish()
                });
            if room > 0.0 {
                dialog = dialog.max_body_height((room - 190.0).max(160.0));
            }
            Arc::new(move || dialog.build())
        }
    };
    // a question with fields has its own slot (no `max-width` of the confirmation dialog): the compound fields need the room
    let class = if req.ask.confirm.is_some() && req.ask.items.is_empty() {
        "fs-dlg-slot"
    } else {
        "fs-ask-slot"
    };
    // the compound fields (an address has five parts) need the room; a window narrower than that gets the dialog at its own width
    let width = overlay_stack()
        .lock()
        .map_or(WIDTH, |s| s.viewport().0)
        .min(WIDTH + MARGIN)
        - MARGIN;
    let width = if width > MARGIN { width } else { WIDTH };
    let (on_escape, cancel) = (Arc::clone(&finish), Arc::clone(&req.on_cancel));
    let handle_done = Arc::clone(&done);
    OverlayBuilder::modal()
        .centered()
        .dismissable_by_escape(true)
        .dismissable_by_click_outside(false)
        .on_close(move |_reason| {
            // Escape of the overlay: nothing is written. When we closed it ourselves `done` is set and nothing happens.
            if !handle_done.load(Ordering::Relaxed) {
                cancel();
                on_escape();
            }
        })
        .content(move || div().class(class).w(width).child(content()))
        .show();
    *slot.held() = Some(raw);
    raw
}
