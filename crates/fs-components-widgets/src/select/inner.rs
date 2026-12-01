//! The inner part of a select: what is drawn for each mode. The ONLY file of the block that uses Blinc for the control.
//!
//! Pattern: Strategy — [`Inner`] draws the control from the pure state; [`Plain`] is what Blinc has today (a dropdown for one
//! choice, check boxes for several, a text field for a typed name). A combobox with filter and several choices replaces it
//! here, nowhere else.

use std::sync::{Arc, PoisonError};

use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;
use blinc_layout::selector::InputRef;
use blinc_layout::widgets::text_input::{SharedTextInputData, text_input};
use fs_components_primitives::FieldData;

use super::labels::Labels;
use super::model::{Mode, State, Wait};
use crate::disabled::{Disabled, Labels as DisabledLabels, Why};
use crate::dropdown::dropdown;

type Call = Arc<dyn Fn(&str) + Send + Sync>;

/// What the person's hands do: the control reports, the view decides.
#[derive(Clone)]
pub struct Act {
    /// A record was chosen (one choice).
    pub pick: Call,
    /// A record was ticked or unticked (`multiple`).
    pub tick: Call,
    /// Text was typed into the field of `suggest`.
    pub typed: Call,
    /// The offer to create was pressed; `None` when nothing can be created here.
    pub create: Option<Arc<dyn Fn() + Send + Sync>>,
}

/// Draws the control of a select.
pub trait Inner: Send + Sync {
    /// The control for this state. `id` is the prefix of the ids.
    fn draw(&self, id: &str, state: &State, labels: &Labels, act: &Act) -> Div;
}

/// The control Blinc has today.
pub struct Plain {
    data: SharedTextInputData,
    line: InputRef,
    _keep: FieldData,
}

impl Plain {
    /// A plain inner part; the text field keeps its data for the life of the select.
    pub fn new() -> Self {
        let keep = FieldData::new();
        Self {
            data: keep.text_input(),
            line: InputRef::new(),
            _keep: keep,
        }
    }
}

impl Default for Plain {
    fn default() -> Self {
        Self::new()
    }
}

fn mark(on: bool) -> &'static str {
    if on { "\u{2611}" } else { "\u{2610}" }
}

fn button(id: String, label: &str, class: &'static str, press: Arc<dyn Fn() + Send + Sync>) -> Div {
    div()
        .id(id)
        .class(class)
        .attr("role", "button")
        .attr("tabindex", "0")
        .on_click(move |_| press())
        .child(text(label.to_owned()).class("fs-select-label"))
}

impl Plain {
    /// The source is read or failed and there is no option: nothing to create, the reason (or the word "loading") instead.
    fn waiting(id: &str, state: &State, labels: &Labels) -> Div {
        let (words, busy) = match state.wait() {
            Wait::Failed(why) if why.is_empty() => (labels.failed.clone(), false),
            Wait::Failed(why) => (why.clone(), false),
            Wait::Loading | Wait::Ready => (labels.loading.clone(), true),
        };
        let trigger = div()
            .id(format!("{id}-trigger"))
            .class("fs-select-trigger")
            .attr("role", "combobox")
            .attr("data-wait", if busy { "busy" } else { "failed" })
            .child(text(words.clone()).class("fs-select-none"));
        Disabled::new(
            &format!("{id}-trigger"),
            Why::Now(words),
            &DisabledLabels::default(),
        )
        .wrap(if busy {
            trigger.attr("aria-busy", "true")
        } else {
            trigger
        })
    }

    fn single(id: &str, state: &State, labels: &Labels, act: &Act) -> Div {
        let shown = state
            .chosen_one()
            .and_then(|iri| state.label_of(&iri).map(str::to_owned));
        let value = shown.clone().unwrap_or_else(|| labels.none.clone());
        let class = if shown.is_some() {
            "fs-select-value"
        } else {
            "fs-select-none"
        };
        let trigger = move |_open: bool| {
            div()
                .class("fs-select-trigger")
                .attr("role", "combobox")
                .attr("aria-haspopup", "listbox")
                .child(text(value.clone()).class(class))
                .child(text("\u{25BE}").class("fs-select-icon"))
        };
        let mut menu = dropdown(trigger).width(260.0);
        for e in state.entries() {
            let (pick, iri) = (Arc::clone(&act.pick), e.iri.clone());
            let label = if state.is_chosen(&e.iri) {
                format!("\u{2713} {}", e.label)
            } else {
                e.label.clone()
            };
            menu = menu.item(label, move || pick(&iri));
        }
        if let Some(create) = &act.create {
            let create = Arc::clone(create);
            menu = menu.item(labels.create.clone(), move || create());
        }
        div().id(format!("{id}-control")).child(menu.into_element())
    }

    fn several(id: &str, state: &State, labels: &Labels, act: &Act) -> Div {
        let mut list = div()
            .id(format!("{id}-list"))
            .flex_col()
            .attr("role", "group");
        for e in state.entries() {
            let on = state.is_chosen(&e.iri);
            let (tick, iri) = (Arc::clone(&act.tick), e.iri.clone());
            list = list.child(
                div()
                    .id(format!("{id}-option-{}", e.iri))
                    .class("fs-select-option")
                    .attr("role", "checkbox")
                    .attr("aria-checked", if on { "true" } else { "false" })
                    .attr("aria-label", &e.label)
                    .on_click(move |_| tick(&iri))
                    .child(text(mark(on)).class("fs-select-mark"))
                    .child(text(e.label.clone()).class("fs-select-label")),
            );
        }
        if let Some(create) = &act.create {
            list = list.child(button(
                format!("{id}-create"),
                &labels.create,
                "fs-select-option",
                Arc::clone(create),
            ));
        }
        list
    }

    fn field(&self, id: &str, state: &State, labels: &Labels, act: &Act) -> Div {
        {
            let mut data = self.data.lock().unwrap_or_else(PoisonError::into_inner);
            if data.value != state.typed() {
                state.typed().clone_into(&mut data.value);
            }
        }
        let typed = Arc::clone(&act.typed);
        let line = fs_components_primitives::with_field_font(text_input(&self.data))
            .bind(&self.line)
            .id(&format!("{id}-field"))
            .placeholder(&labels.suggest)
            .w_full()
            .on_change(move |now: &str| typed(now));
        div().class("fs-select-field").child(line)
    }
}

impl Inner for Plain {
    fn draw(&self, id: &str, state: &State, labels: &Labels, act: &Act) -> Div {
        match state.mode() {
            Mode::Waiting => Self::waiting(id, state, labels),
            Mode::Empty => match &act.create {
                Some(create) => button(
                    format!("{id}-trigger"),
                    &labels.empty,
                    "fs-select-trigger",
                    Arc::clone(create),
                ),
                None => Disabled::new(
                    &format!("{id}-trigger"),
                    Why::Now(labels.empty_locked.clone()),
                    &DisabledLabels::default(),
                )
                .wrap(
                    div()
                        .id(format!("{id}-trigger"))
                        .class("fs-select-trigger")
                        .attr("role", "combobox")
                        .child(text(labels.none.clone()).class("fs-select-none")),
                ),
            },
            Mode::Single => Self::single(id, state, labels, act),
            Mode::Multiple => Self::several(id, state, labels, act),
            Mode::Suggest => self.field(id, state, labels, act),
        }
    }
}
