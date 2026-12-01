//! The offer "New ..." of a select: the trigger `create` opens the command dialog of the host, and the record it made is chosen.
//!
//! Pattern: Mediator over the ports `FormWrite` (what the host says and does) and `Overlays` (what the window shows), as the rows do
//! (`fs-components-core::row_commands::flow`): the select knows no dialog. The fields of the command that are `context-bound` start
//! with the choice of the page scope and are hidden (`CommandAsk::bind_scope`); a refusal keeps the dialog open at its field.

use std::sync::Arc;

use fs_components_core::ask::AskRefused;
use fs_components_core::form_read::FormInput;
use fs_components_core::form_view::{DrawCtx, said_or};
use fs_components_core::form_write::{
    GESTURE_UNBOUND, Gesture, WriteArg, WriteDone, WriteRefused, trigger,
};
use fs_components_core::overlays::AskRequest;
use fs_components_core::page_scope::PageScope;

use super::{Entry, Select};

/// The options of the rows of a source: the key is the IRI, the channel `label` the name (the key when it has none).
pub(super) fn entries_of(input: &FormInput) -> Vec<Entry> {
    input
        .rows
        .iter()
        .map(|r| Entry::new(r.key.as_str(), r.get("label").unwrap_or(&r.key)))
        .collect()
}

/// May the person create here (the host binds the trigger `create` at this place)?
pub(super) fn can_create(ctx: &DrawCtx) -> bool {
    ctx.write
        .may_fire(Gesture::new(trigger::CREATE), None)
        .is_ok()
}

/// The refusal as the dialog wants it: the field when the host named one (the parameter `field`).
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

/// The record made is in the source now: read it again, give the select its options and choose the new one.
fn made(ctx: &DrawCtx, select: &Select, done: &WriteDone) {
    select.set_entries(entries_of(&(ctx.reread)()));
    if let Some(iri) = &done.record {
        select.choose(iri);
    }
}

fn say_why(ctx: &DrawCtx, refused: &WriteRefused) {
    if refused.code != GESTURE_UNBOUND {
        let said = said_or((ctx.say)(&refused.code), &refused.code, &refused.code);
        ctx.overlays.toast(&said, false);
    }
}

/// The trigger `create` for `select`: ask what the host asks, then send; nothing asked: send at once. `origin` gets the focus back.
pub(super) fn open(ctx: &DrawCtx, scope: &Arc<dyn PageScope>, select: &Select, origin: &str) {
    let gesture = Gesture::new(trigger::CREATE);
    match ctx.write.ask_of(gesture, None) {
        Err(refused) => say_why(ctx, &refused),
        Ok(None) => match ctx.write.fire(gesture, None, &[]) {
            Ok(done) => made(ctx, select, &done),
            Err(refused) => say_why(ctx, &refused),
        },
        Ok(Some(mut ask)) => {
            ask.bind_scope(&**scope);
            let (held, select) = (ctx.clone(), select.clone());
            let write = Arc::clone(&ctx.write);
            ctx.overlays.ask(AskRequest {
                origin: origin.to_owned(),
                ask,
                on_submit: Arc::new(move |args: Vec<WriteArg>| {
                    write
                        .fire(gesture.answered(), None, &args)
                        .map(|done| made(&held, &select, &done))
                        .map_err(refused_at)
                }),
                on_cancel: Arc::new(|| {}),
            });
        }
    }
}
