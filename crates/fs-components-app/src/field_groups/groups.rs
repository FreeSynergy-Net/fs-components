//! `field-groups`: draws a tree of titled groups and fields (`AskItem`) over the field components, and reads the values back.
//!
//! Pattern: Composite view (a group holds fields and groups, like FHIR `item` of type `group`, HTML `fieldset`, ARIA `group`) +
//! Adapter (the `Kind` registry of `fs-components-fields` behind one `AskKind`). A group is drawn with a title and a hint, a field
//! with its word (a star when required), its hint, its input, and below it the sentence that belongs to it: a problem the check found,
//! the refusal of the host, or the reason a locked field is not writable. The values stay in the inputs; drawing again never loses them.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use blinc_cn::components::button::{ButtonBuilder, ButtonVariant};
use blinc_layout::div::{Div, div};
use blinc_layout::prelude::text;
use fs_components_form::ask::{AskItem, AskRefused};
use fs_components_form::form_write::WriteArg;

use super::env::Env;
use super::input::Ctx;
use super::layout::{estimate, row_widths};
use super::shown::shown;
use super::sourced::reload;
use super::state::{Entry, Node, entries, is_hidden, lock, nodes, reason, refuse};

/// The tree of groups and fields. Cheap to clone; clones share the inputs.
#[derive(Clone)]
pub struct FieldGroups {
    nodes: Arc<Vec<Node>>,
    ctx: Ctx,
    id: String,
    /// A submit was tried: problems show now, not before.
    checked: Arc<AtomicBool>,
    /// A refusal that belongs to no field.
    general: Arc<Mutex<Option<String>>>,
}

impl FieldGroups {
    /// The groups of `items` (the inputs start with the values or the defaults of the fields).
    pub fn new(items: &[AskItem], env: Env) -> Self {
        let nodes = Arc::new(nodes(items, &env.id, &env.ctx));
        // a change of a value asks again for the fields that depend on it (a weak hold: the nodes own the inputs that own the hook)
        let weak = Arc::downgrade(&nodes);
        env.ctx.changed.set(Arc::new(move |ctx: &Ctx| {
            if let Some(nodes) = weak.upgrade()
                && reload(&entries(&nodes), ctx)
            {
                ctx.live.refresh_now();
            }
        }));
        reload(&entries(&nodes), &env.ctx);
        Self {
            nodes,
            ctx: env.ctx,
            id: env.id,
            checked: Arc::new(AtomicBool::new(false)),
            general: Arc::new(Mutex::new(None)),
        }
    }

    /// Ask the sources again for the fields they could not answer yet (`Ok(None)`: "not there yet") and draw again when an answer came.
    /// Same as [`Env::refresh`]; the host calls it when the answer is ready.
    pub fn refresh(&self) {
        self.ctx.changed.notify(&self.ctx);
    }

    /// One `WriteArg` per value given, named as the host named the field; locked fields are left out.
    pub fn values(&self) -> Vec<WriteArg> {
        entries(&self.nodes).iter().flat_map(|e| e.args()).collect()
    }

    /// Does any field come with values (the dialog edits a record)?
    pub fn prefilled(&self) -> bool {
        entries(&self.nodes).iter().any(|e| e.prefilled())
    }

    /// What stops a submit: `(name of the field, sentence)`; the problems are drawn from now on.
    pub fn problems(&self) -> Vec<(String, String)> {
        self.checked.store(true, Ordering::Relaxed);
        self.ctx.live.refresh_now();
        entries(&self.nodes)
            .iter()
            .filter_map(|e| e.problem(&self.ctx).map(|p| (e.field.name.clone(), p)))
            .collect()
    }

    /// Forget the refusal of an earlier submit.
    pub fn clear_refusals(&self) {
        for e in entries(&self.nodes) {
            *lock(&e.refusal) = None;
        }
        *lock(&self.general) = None;
    }

    /// Put the refusal of the host at its field, the input kept as it is; one that names no field is said for the whole dialog.
    pub fn refuse(&self, r: &AskRefused) {
        if !refuse(&entries(&self.nodes), r, &self.ctx) {
            *lock(&self.general) = Some(reason(&self.ctx, &r.reason));
        }
        self.ctx.live.refresh_now();
    }

    /// About how high the groups are drawn, in pixels.
    pub fn estimated_height(&self) -> f32 {
        estimate(&self.nodes, self.ctx.look.style.heights.control)
    }

    /// The sentence at a field, if any (a problem after a submit, else the refusal).
    pub fn said_at(&self, name: &str) -> Option<String> {
        entries(&self.nodes)
            .iter()
            .find(|e| e.field.name == name)
            .and_then(|e| self.sentence(e))
    }

    /// The sentence for the whole dialog.
    pub fn said_general(&self) -> Option<String> {
        lock(&self.general).clone()
    }

    fn sentence(&self, e: &Entry) -> Option<String> {
        if let Some(locked) = e.field.locked.as_ref().filter(|_| !e.unsupported()) {
            return Some(format!(
                "{}: {}",
                self.ctx.words.locked,
                reason(&self.ctx, &locked.code)
            ));
        }
        lock(&e.refusal).clone().or_else(|| {
            self.checked
                .load(Ordering::Relaxed)
                .then(|| e.problem(&self.ctx))
                .flatten()
        })
    }

    /// The element: the tree in an area that draws again when a value is added or taken away, a refusal is set or a person is chosen.
    pub fn build(&self) -> Div {
        let this = self.clone();
        div()
            .id(format!("{}-groups", self.id))
            .w_full()
            .child(self.ctx.live.view("groups", move || this.render()))
    }

    fn render(&self) -> Div {
        // a source that was still loading at the last draw answers now
        reload(&entries(&self.nodes), &self.ctx);
        let mut column = div().w_full().flex_col().gap_px(12.0);
        if let Some(word) = self.said_general() {
            column = column.child(
                text(word)
                    .class("fs-ask-problem")
                    .id(format!("{}-general", self.id)),
            );
        }
        for node in self.nodes.iter().filter(|n| !is_hidden(n)) {
            column = column.child(self.node(node));
        }
        column
    }

    fn node(&self, node: &Node) -> Div {
        match node {
            Node::Field(entry) => self.field(entry),
            Node::Group {
                title,
                hint,
                id,
                nodes,
            } => {
                let mut group = div()
                    .id(id)
                    .class("fs-ask-group")
                    .attr("role", "group")
                    .attr("aria-labelledby", format!("{id}-title"))
                    .child(
                        text(title.clone())
                            .class("fs-ask-group-title")
                            .id(format!("{id}-title")),
                    );
                if let Some(hint) = hint {
                    group = group.child(text(hint.clone()).class("fs-ask-hint"));
                }
                let nodes: Vec<&Node> = nodes.iter().filter(|n| !is_hidden(n)).collect();
                let widths = row_widths(nodes.iter().copied());
                let mut body = div().class(if widths.is_some() {
                    "fs-ask-row-body"
                } else {
                    "fs-ask-group-body"
                });
                match widths {
                    // short fields side by side, wrapping when the window is narrow (Composite: the group stays a group)
                    Some(widths) => {
                        for (n, w) in nodes.iter().zip(widths) {
                            body =
                                body.child(div().min_w(w).flex_grow_value(1.0).child(self.node(n)));
                        }
                    }
                    None => {
                        for n in nodes {
                            body = body.child(self.node(n));
                        }
                    }
                }
                group.child(body)
            }
        }
    }

    fn field(&self, entry: &Arc<Entry>) -> Div {
        let field = &entry.field;
        let sentence = self.sentence(entry);
        let mut root = div().id(&entry.id).class("fs-ask-field");
        if field.locked.is_some() {
            root = root.class("fs-ask-locked");
        } else if sentence.is_some() {
            root = root.class("fs-ask-invalid");
        }
        if !entry.captioned() {
            let mark = if field.required && field.locked.is_none() {
                " *"
            } else {
                ""
            };
            root = root.child(
                text(format!("{}{mark}", field.label))
                    .class("fs-ask-label")
                    .id(format!("{}-label", entry.id)),
            );
        }
        if let Some(hint) = &field.hint {
            root = root.child(text(hint.clone()).class("fs-ask-hint"));
        }
        let inputs = lock(&entry.inputs).clone();
        for n in 0..inputs.len() {
            let mut row = div().class("fs-ask-value").child(
                div()
                    .flex_grow_value(1.0)
                    .min_w(0.0)
                    .child(shown(entry, n, &self.ctx)),
            );
            if field.repeats && field.locked.is_none() && inputs.len() > 1 {
                row = row.child(self.button(entry, "remove", &self.ctx.words.remove, Some(n)));
            }
            root = root.child(row);
        }
        if field.repeats && field.locked.is_none() {
            root = root.child(self.button(entry, "add", &self.ctx.words.add, None));
        }
        match sentence {
            Some(word) => root.child(
                text(word)
                    .class("fs-ask-problem")
                    .id(format!("{}-problem", entry.id)),
            ),
            None => root,
        }
    }

    fn button(
        &self,
        entry: &Arc<Entry>,
        tag: &str,
        word: &str,
        at: Option<usize>,
    ) -> impl blinc_layout::prelude::ElementBuilder + use<> {
        let id = format!(
            "{}-{tag}{}",
            entry.id,
            at.map_or_else(String::new, |n| format!("-{n}"))
        );
        let (entry, ctx) = (Arc::clone(entry), self.ctx.clone());
        ButtonBuilder::with_key(id.clone(), word.to_owned())
            .variant(ButtonVariant::Ghost)
            .on_click(move |_| {
                {
                    let mut inputs = lock(&entry.inputs);
                    match at {
                        Some(n) if n < inputs.len() => {
                            inputs.remove(n);
                        }
                        Some(_) => {}
                        None => {
                            inputs.push(entry.blank(&ctx));
                        }
                    }
                }
                ctx.live.refresh_now();
            })
            .build_component()
            .id(&id)
    }
}
