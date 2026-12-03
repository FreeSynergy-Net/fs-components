//! The select as an element and its handle.
//!
//! Pattern: Observer + Facade — a clonable handle over the pure `State`; the choice goes to the `PageScope` (under the name of the
//! scope of the source), the listeners are told, `Live` draws the control again. A choice made from outside (the scope changed)
//! comes back through the listener of the scope.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use blinc_layout::div::div;
use fs_components_core::page_scope::{NoScope, PageScope, Subscription};

use super::after_removal::AfterRemoval;
use super::inner::{Act, Inner, Plain};
use super::labels::Labels;
use super::model::{Entry, Props, State, Wait};
use crate::Element;
use crate::live::Live;
use crate::tooltip::Tooltip;

type OnChange = Arc<dyn Fn(&[String]) + Send + Sync>;
type OnCreate = Arc<dyn Fn(&Select) + Send + Sync>;

/// A select. Clones share the state, the scope and the callbacks.
#[derive(Clone)]
pub struct Select {
    id: String,
    scope_name: String,
    labels: Labels,
    state: Arc<Mutex<State>>,
    scope: Arc<dyn PageScope>,
    inner: Arc<dyn Inner>,
    live: Live,
    on_change: Option<OnChange>,
    on_create: Option<OnCreate>,
    /// Signs this select off from the scope when the last clone is gone (the listener holds only a weak reference).
    #[allow(dead_code, reason = "held for its Drop: it signs the listener off")]
    hearing: Option<Arc<Subscription>>,
}

impl Select {
    /// A select over `entries` (the records of the source whose scope is `scope_name`: `boards`, `calendars`). Ids: `<id>-trigger`,
    /// `<id>-option-<iri>`, `<id>-create`, `<id>-field`.
    pub fn new(scope_name: &str, labels: &Labels, entries: Vec<Entry>, props: Props) -> Self {
        Self {
            id: "select".to_owned(),
            scope_name: scope_name.to_owned(),
            labels: labels.clone(),
            state: Arc::new(Mutex::new(State::new(entries, props))),
            scope: Arc::new(NoScope),
            inner: Arc::new(Plain::new()),
            live: Live::new(),
            on_change: None,
            on_create: None,
            hearing: None,
        }
    }

    /// The prefix of the ids.
    #[must_use]
    pub fn id(mut self, id: &str) -> Self {
        id.clone_into(&mut self.id);
        self
    }

    /// The scope of the page: a choice is written to it; a choice already there is taken (when it is one of the options); an
    /// option that is chosen only because it is the only one is written to it. A choice there that is no option (any more)
    /// is taken back (the scope is told `None`, or the option the way after removal chose). Set [`Self::after_removal`] first.
    /// The scope's listener keeps this select in step.
    #[must_use]
    pub fn scope(mut self, scope: Arc<dyn PageScope>) -> Self {
        let (name, state, live) = (
            self.scope_name.clone(),
            Arc::downgrade(&self.state),
            self.live,
        );
        self.hearing = Some(Arc::new(scope.listen(Arc::new(move |changed, iri| {
            if changed == name
                && let Some(state) = state.upgrade()
            {
                follow(&state, live, iri);
            }
        }))));
        self.scope = scope;
        let (mine, settled) = {
            let mut s = self.slot();
            if let Some(iri) = self.scope.chosen(&self.scope_name)
                && !s.props().multiple
                && !s.choose(&iri)
            {
                s.lost(&iri); // a scope on a record that is no option (any more): the way after removal
            }
            (
                s.chosen_one(),
                !s.props().multiple && *s.wait() == Wait::Ready,
            )
        };
        if settled && mine != self.scope.chosen(&self.scope_name) {
            self.report();
        }
        self
    }

    /// What is chosen when the chosen option is gone (attribute `after-removal`: `first` by default, or `none`); set it before
    /// [`Self::scope`].
    #[must_use]
    pub fn after_removal(self, way: Arc<dyn AfterRemoval>) -> Self {
        self.slot().set_after_removal(way);
        self
    }

    /// What to do when the person presses the offer "New ..." (the trigger `create`: it opens the command dialog). Without it
    /// there is no offer, and an empty select says why.
    #[must_use]
    pub fn on_create(self, handler: impl Fn() + Send + Sync + 'static) -> Self {
        self.on_create_with(move |_| handler())
    }

    /// Like [`Self::on_create`], and the handler gets the select (to choose the record it made, or to set the new options).
    #[must_use]
    pub fn on_create_with(mut self, handler: impl Fn(&Select) + Send + Sync + 'static) -> Self {
        self.on_create = Some(Arc::new(handler));
        self
    }

    /// Call `handler` with the chosen IRIs after every change by the person.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&[String]) + Send + Sync + 'static) -> Self {
        self.on_change = Some(Arc::new(handler));
        self
    }

    /// Swap the inner part (a combobox when Blinc has one with several choices).
    #[must_use]
    pub fn inner(mut self, inner: Arc<dyn Inner>) -> Self {
        self.inner = inner;
        self
    }

    fn slot(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The chosen IRIs now.
    pub fn chosen(&self) -> Vec<String> {
        self.slot().chosen()
    }

    /// True when `filter` was asked for and the inner part cannot do it (the state `unsupported`).
    pub fn unsupported(&self) -> bool {
        self.slot().unsupported()
    }

    /// New options after the source changed (for instance a record was created: it is chosen with [`Self::choose`]).
    pub fn set_entries(&self, entries: Vec<Entry>) {
        {
            let mut s = self.slot();
            s.set_wait(Wait::Ready);
            s.set_entries(entries);
        }
        self.report();
        self.live.refresh_now();
    }

    /// Choose a record from the program (also the one just created); false when it is no option.
    pub fn choose(&self, iri: &str) -> bool {
        let done = self.slot().choose(iri);
        if done {
            self.changed();
        }
        done
    }

    /// How far the reading of the source is (`input.load`). While it is on its way or failed, the options and the choice stay as
    /// they are and the scope is not told; with no option yet nothing is offered to create. Ready again: [`Self::set_entries`].
    pub fn set_wait(&self, wait: Wait) {
        self.slot().set_wait(wait);
        self.live.refresh_now();
    }

    /// Like [`Self::set_wait`], for a select that is built waiting.
    #[must_use]
    pub fn waiting(self, wait: Wait) -> Self {
        self.slot().set_wait(wait);
        self
    }

    fn report(&self) {
        let s = self.slot();
        if !s.props().multiple {
            let one = s.chosen_one();
            drop(s);
            self.scope.choose(&self.scope_name, one.as_deref());
        }
    }

    fn changed(&self) {
        self.report();
        self.live.refresh_now();
        if let Some(handler) = &self.on_change {
            handler(&self.chosen());
        }
    }

    fn act(&self) -> Act {
        let (pick, tick, typed) = (self.clone(), self.clone(), self.clone());
        Act {
            pick: Arc::new(move |iri| {
                pick.choose(iri);
            }),
            tick: Arc::new(move |iri| {
                let done = tick.slot().toggle(iri);
                if done {
                    tick.changed();
                }
            }),
            typed: Arc::new(move |now| {
                let hit = typed.slot().type_text(now);
                if hit.is_some() {
                    typed.report();
                    if let Some(handler) = &typed.on_change {
                        handler(&typed.chosen());
                    }
                }
            }),
            create: self.on_create.clone().map(|handler| {
                let me = self.clone();
                Arc::new(move || handler(&me)) as Arc<dyn Fn() + Send + Sync>
            }),
        }
    }

    fn control(&self) -> blinc_layout::div::Div {
        let (state, act) = (self.slot().clone(), self.act());
        let mut root = div().id(&self.id).class("fs-select").attr(
            "data-select-mode",
            format!("{:?}", state.mode()).to_lowercase(),
        );
        if state.entries().is_empty() {
            root = root.class("fs-select-empty");
        }
        let drawn = self.inner.draw(&self.id, &state, &self.labels, &act);
        if state.unsupported() {
            // ADR 0096 H-K5: no extra line; the reason is in the tooltip of the control, which stays usable
            let tip = Tooltip::new(&self.labels.filter_unsupported)
                .id(&format!("{}-unsupported", self.id));
            root = root
                .class("fs-select-unsupported")
                .attr("data-state", "unsupported")
                .child(tip.attach(drawn));
        } else {
            root = root.child(drawn);
        }
        root
    }

    /// The control, to place in a layout.
    pub fn build(&self) -> impl Element + use<> {
        let me = self.clone();
        self.live.region("select", move || me.control())
    }
}

/// The scope changed from outside: take the choice over (not with `multiple`), draw again when it changed.
fn follow(state: &Mutex<State>, live: Live, iri: Option<&str>) {
    let done = {
        let mut s = state.lock().unwrap_or_else(PoisonError::into_inner);
        if s.props().multiple {
            false
        } else {
            match iri {
                Some(iri) => s.choose(iri),
                None => s.clear(),
            }
        }
    };
    if done {
        live.refresh_now();
    }
}
