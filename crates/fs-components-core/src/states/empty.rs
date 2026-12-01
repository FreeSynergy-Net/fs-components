//! `empty-state`: what a list or a page shows when there is nothing: a glyph, a title, a line of text, optionally actions.
//!
//! Pattern: Builder + Adapter. The words are the caller's (they say what is missing and what to do); the surface knows none. Several
//! actions stand in the order they were added (the first is the main one); an action that `needs` a scope is offered only while the
//! [`PageScope`] has a choice for it (a task needs a board), otherwise it is not drawn at all (no disabled button, no noise).

use std::sync::Arc;

use blinc_cn::components::button::{ButtonBuilder, ButtonVariant};
use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;
use fs_components_form::page_scope::{NoScope, PageScope};

use crate::Element;
use crate::icon::icon;
use crate::icon::{Glyph, Tone};

type Handler = Arc<dyn Fn() + Send + Sync>;

/// One action of the surface.
#[derive(Clone)]
struct Action {
    /// The name of the action (kebab case): the part of the id of its button.
    name: String,
    label: String,
    /// The scope that must have a choice for the action to be offered; `None` = always.
    needs: Option<String>,
    handler: Handler,
}

/// The empty surface.
#[derive(Clone)]
pub struct EmptyState {
    id: String,
    glyph: Option<Glyph>,
    title: String,
    text: Option<String>,
    actions: Vec<Action>,
    scope: Arc<dyn PageScope>,
}

impl EmptyState {
    /// A surface with a `title` ("No appointments in this period").
    pub fn new(title: &str) -> Self {
        Self {
            id: "empty-state".to_owned(),
            glyph: None,
            title: title.to_owned(),
            text: None,
            actions: Vec::new(),
            scope: Arc::new(NoScope),
        }
    }

    /// The prefix of the ids of the parts.
    #[must_use]
    pub fn id(mut self, id: &str) -> Self {
        id.clone_into(&mut self.id);
        self
    }

    /// A glyph above the title.
    #[must_use]
    pub fn glyph(mut self, glyph: Glyph) -> Self {
        self.glyph = Some(glyph);
        self
    }

    /// A line below the title.
    #[must_use]
    pub fn text(mut self, text: &str) -> Self {
        self.text = Some(text.to_owned());
        self
    }

    /// An action: a button with `label` ("Create appointment", "Clear search") that runs `handler`; always offered. The first action
    /// added is the main one (its button has the id `<id>-action`).
    #[must_use]
    pub fn action(self, label: &str, handler: impl Fn() + Send + Sync + 'static) -> Self {
        self.named_action("action", label, None, handler)
    }

    /// An action with a `name` (its button has the id `<id>-action-<name>`; the first action keeps `<id>-action`). With `needs` =
    /// `Some(scope)` it is offered only while the page scope has a choice for `scope` (see [`EmptyState::scope`]).
    #[must_use]
    pub fn named_action(
        mut self,
        name: &str,
        label: &str,
        needs: Option<&str>,
        handler: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        self.actions.push(Action {
            name: name.to_owned(),
            label: label.to_owned(),
            needs: needs.map(str::to_owned),
            handler: Arc::new(handler),
        });
        self
    }

    /// The page scope the `needs` of the actions are read from (default: none, so an action with a `needs` is not offered).
    #[must_use]
    pub fn scope(mut self, scope: Arc<dyn PageScope>) -> Self {
        self.scope = scope;
        self
    }

    /// The element.
    pub fn build(&self) -> impl Element + use<> {
        self.render()
    }

    /// The actions that are offered now, in the order they were added.
    fn offered(&self) -> impl Iterator<Item = &Action> {
        self.actions.iter().filter(|a| {
            a.needs
                .as_deref()
                .is_none_or(|scope| self.scope.chosen(scope).is_some())
        })
    }

    pub(super) fn render(&self) -> Div {
        let mut root = div().id(&self.id).class("fs-empty");
        if let Some(glyph) = self.glyph {
            root = root.child(
                div()
                    .class("fs-empty-icon")
                    .child(icon(glyph, 32.0, Tone::Muted)),
            );
        }
        root = root.child(
            text(self.title.clone())
                .id(format!("{}-title", self.id))
                .class("fs-empty-title"),
        );
        if let Some(line) = &self.text {
            root = root.child(
                text(line.clone())
                    .id(format!("{}-text", self.id))
                    .class("fs-empty-text"),
            );
        }
        let first = self.actions.first().map(|a| a.name.as_str());
        let mut row = div().class("fs-empty-actions");
        let mut any = false;
        for (n, action) in self.offered().enumerate() {
            let act = Arc::clone(&action.handler);
            // the main action is the first one added, also when it is not offered; the id of the first stays `<id>-action`
            let key = if Some(action.name.as_str()) == first {
                format!("{}-action", self.id)
            } else {
                format!("{}-action-{}", self.id, action.name)
            };
            let variant = if n == 0 {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            };
            row = row.child(
                ButtonBuilder::with_key(key.clone(), action.label.clone())
                    .variant(variant)
                    .on_click(move |_| act())
                    .build_component()
                    .id(&key),
            );
            any = true;
        }
        if any {
            root = root.child(row);
        }
        root
    }
}
