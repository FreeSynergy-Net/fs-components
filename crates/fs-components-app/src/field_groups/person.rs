//! The person field: the name of the chosen person and a button that opens the `person-picker` below it.
//!
//! Pattern: Adapter over the `person-picker` of the widgets (a Strategy `CandidateSource` behind it) with State (open or closed). The
//! picker's own "confirm" takes the choice and folds it away, its "cancel" folds it away. The dialog keeps only the reference (an
//! opaque `PersonRef`, never a name); the name shown is what the source releases now (`display_of`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use blinc_cn::components::button::{ButtonBuilder, ButtonVariant};
use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;
use fs_components_widgets::live::Live;
use fs_components_widgets::person_picker::{
    CandidateSource, Outcome, PersonPicker, PersonRef, Selection,
};

use super::input::Ctx;

/// The person input of one value.
#[derive(Clone)]
pub(super) struct PersonInput {
    id: String,
    source: Arc<dyn CandidateSource>,
    chosen: Arc<Mutex<Option<PersonRef>>>,
    open: Arc<AtomicBool>,
    picker: PersonPicker,
    live: Live,
    choose: String,
    remove: String,
    nobody: String,
}

impl PersonInput {
    /// An input starting with the reference `initial` (empty: nobody).
    pub fn new(source: Arc<dyn CandidateSource>, id: &str, initial: &str, ctx: &Ctx) -> Self {
        let chosen = Arc::new(Mutex::new(
            (!initial.is_empty()).then(|| PersonRef::new(initial)),
        ));
        let open = Arc::new(AtomicBool::new(false));
        let (take, fold, live) = (Arc::clone(&chosen), Arc::clone(&open), ctx.live);
        let picker = PersonPicker::new(Arc::clone(&source))
            .id(format!("{id}-picker"))
            .allow_me(false)
            .selection(Selection::Single)
            .on_outcome(Arc::new(move |outcome| match outcome {
                Outcome::Confirmed(people) => {
                    *take.lock().unwrap_or_else(PoisonError::into_inner) = people.first().cloned();
                    fold.store(false, Ordering::Relaxed);
                    live.refresh_now();
                }
                Outcome::Cancelled => {
                    fold.store(false, Ordering::Relaxed);
                    live.refresh_now();
                }
                _ => {}
            }));
        Self {
            id: id.to_owned(),
            source,
            chosen,
            open,
            picker,
            live: ctx.live,
            choose: ctx.words.choose.clone(),
            remove: ctx.words.remove.clone(),
            nobody: ctx.words.nobody.clone(),
        }
    }

    /// The reference chosen now (empty: nobody).
    pub fn text(&self) -> String {
        self.chosen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map(|p| p.as_str().to_owned())
            .unwrap_or_default()
    }

    /// The button that takes the chosen person away (nobody is chosen then).
    fn remove_button(&self) -> impl blinc_layout::ElementBuilder + 'static {
        let (this, id) = (self.clone(), format!("{}-remove", self.id));
        ButtonBuilder::with_key(id.clone(), self.remove.clone())
            .variant(ButtonVariant::Outline)
            .on_click(move |_| {
                *this.chosen.lock().unwrap_or_else(PoisonError::into_inner) = None;
                this.live.refresh_now();
            })
            .build_component()
            .id(&id)
    }

    /// The name line, the button, and the picker while it is open.
    pub fn build(&self) -> Div {
        let who = self
            .chosen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let word = match &who {
            Some(p) => self
                .source
                .display_of(p)
                .unwrap_or_else(|| p.as_str().to_owned()),
            None => self.nobody.clone(),
        };
        let (this, id) = (self.clone(), format!("{}-choose", self.id));
        let button = ButtonBuilder::with_key(id.clone(), self.choose.clone())
            .variant(ButtonVariant::Outline)
            .on_click(move |_| {
                this.open.store(true, Ordering::Relaxed);
                this.live.refresh_now();
            })
            .build_component()
            .id(&id);
        let mut row = div()
            .class("fs-ask-person")
            .child(
                text(word)
                    .class("fs-ask-person-name")
                    .id(format!("{}-name", self.id)),
            )
            .child(button);
        // a chosen person can be taken away again: the value is then empty (a prefilled field becomes `WriteValue::Clear`)
        if who.is_some() {
            row = row.child(self.remove_button());
        }
        let mut column = div().w_full().flex_col().gap_px(8.0).child(row);
        if self.open.load(Ordering::Relaxed) {
            column = column.child(self.picker.build());
        }
        column
    }
}
