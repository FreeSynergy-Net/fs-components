//! What the dialog keeps for the tree of items: one node per group, one entry per field with its inputs and its refusal.
//!
//! Pattern: Composite (a node is a group of nodes or one field), the state side of the view in `groups.rs`. No toolkit element is
//! made here except the inputs themselves; reading (`values`, `problems`) and the refusal of the host live here, drawing does not.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use fs_components_form::ask::{AskField, AskItem, AskKind, AskRefused};
use fs_components_form::form_write::{WriteArg, WriteValue};

use super::input::{Ctx, ValueInput, text_of};
use super::shown::Reasons;
use super::sourced::Loaded;

/// One field: its description and the inputs of its values (one, or several when it repeats).
pub(super) struct Entry {
    pub field: AskField,
    pub inputs: Mutex<Vec<ValueInput>>,
    /// The sentence of the host's refusal at this field, until the next submit.
    pub refusal: Mutex<Option<String>>,
    pub id: String,
    /// The number the next input gets in its id (never reused, so a removed value leaves no clash).
    pub next: AtomicUsize,
    /// The tooltips of the values of an unsupported field.
    pub reasons: Reasons,
    /// What the source of the field was asked and what is shown for it.
    pub loaded: Mutex<Loaded>,
}

/// A node of the tree.
pub(super) enum Node {
    Field(Arc<Entry>),
    Group {
        title: String,
        hint: Option<String>,
        id: String,
        nodes: Vec<Node>,
    },
}

/// Is this node a field that is not drawn (state `hidden`)?
pub(super) fn is_hidden(node: &Node) -> bool {
    matches!(node, Node::Field(e) if e.field.hidden)
}

pub(super) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The label of a field as its input shows it: required ones end in a star.
pub(super) fn marked(field: &AskField) -> String {
    if field.required && field.locked.is_none() {
        format!("{} *", field.label)
    } else {
        field.label.clone()
    }
}

impl Entry {
    /// Is the field locked as "not changeable yet" (the module has no `change` for it)?
    pub fn unsupported(&self) -> bool {
        self.field
            .locked
            .as_ref()
            .is_some_and(|l| l.code == fs_components_form::form_write::UNSUPPORTED)
    }

    /// A fresh input for one more value, empty.
    pub fn blank(&self, ctx: &Ctx) -> ValueInput {
        let id = format!("{}-{}", self.id, self.next.fetch_add(1, Ordering::Relaxed));
        ValueInput::new(
            &self.field.kind,
            (self.field.min, self.field.max),
            &marked(&self.field),
            &id,
            None,
            ctx,
        )
    }

    /// The inputs the field starts with: one per value, at least one.
    fn start(field: AskField, id: String, ctx: &Ctx) -> Self {
        let values = if field.values.is_empty() {
            &field.default
        } else {
            &field.values
        };
        let mut inputs: Vec<ValueInput> = values
            .iter()
            .enumerate()
            .map(|(n, v)| {
                ValueInput::new(
                    &field.kind,
                    (field.min, field.max),
                    &marked(&field),
                    &format!("{id}-{n}"),
                    Some(v),
                    ctx,
                )
            })
            .collect();
        if inputs.is_empty() {
            inputs.push(ValueInput::new(
                &field.kind,
                (field.min, field.max),
                &marked(&field),
                &format!("{id}-0"),
                None,
                ctx,
            ));
        }
        if !field.repeats {
            inputs.truncate(1);
        }
        Self {
            next: AtomicUsize::new(inputs.len()),
            field,
            inputs: Mutex::new(inputs),
            refusal: Mutex::new(None),
            reasons: Reasons::default(),
            loaded: Mutex::default(),
            id,
        }
    }

    /// The arguments of this field: one per value that is given. A locked field is not written. A field that came with values (an edit)
    /// is written only when it was changed (the contract of an update: only changed fields go); a prefilled field the reader emptied is
    /// sent as `WriteValue::Clear` (for every kind: one way, see `WriteValue`). A field without values at the start (a new record) sends what is given.
    pub fn args(&self) -> Vec<WriteArg> {
        if self.field.locked.is_some() {
            return Vec::new();
        }
        let now: Vec<WriteValue> = lock(&self.inputs)
            .iter()
            .filter_map(ValueInput::value)
            .collect();
        if self.field.hidden {
            // a hidden (context-bound) field is not an edit of the reader: its value always goes with the submit
            return now
                .into_iter()
                .map(|value| WriteArg {
                    name: self.field.name.clone(),
                    value,
                })
                .collect();
        }
        let forms = |values: &[WriteValue]| values.iter().map(text_of).collect::<Vec<_>>();
        let started = &self.field.values;
        if !started.is_empty() && forms(started) == forms(&now) {
            return Vec::new();
        }
        let values = if now.is_empty() && !started.is_empty() {
            vec![WriteValue::Clear]
        } else {
            now
        };
        values
            .into_iter()
            .map(|value| WriteArg {
                name: self.field.name.clone(),
                value,
            })
            .collect()
    }

    /// Did the field come with values (the dialog edits a record)?
    pub fn prefilled(&self) -> bool {
        !self.field.values.is_empty()
    }

    /// The sentence that stops a submit, if any: required and empty, or a value the input cannot take.
    pub fn problem(&self, ctx: &Ctx) -> Option<String> {
        if self.field.locked.is_some() || self.field.hidden {
            return None;
        }
        let inputs = lock(&self.inputs);
        if self.field.required && inputs.iter().all(ValueInput::is_blank) {
            return Some(ctx.words.required.clone());
        }
        inputs.iter().find_map(|i| i.problem(ctx))
    }

    /// Is this a choice or a switch whose input draws the label as its caption? A locked field has no input, so the groups draw its label.
    pub fn captioned(&self) -> bool {
        self.field.locked.is_none()
            && (matches!(self.field.kind, AskKind::Choice { .. } | AskKind::Flag)
                || lock(&self.loaded).is_choice())
    }
}

/// Make the nodes of `items`; `id` is the prefix of the element ids.
pub(super) fn nodes(items: &[AskItem], id: &str, ctx: &Ctx) -> Vec<Node> {
    items
        .iter()
        .enumerate()
        .map(|(n, item)| match item {
            AskItem::Field(field) => Node::Field(Arc::new(Entry::start(
                field.clone(),
                format!("{id}-f-{}", field.name),
                ctx,
            ))),
            AskItem::Group(group) => {
                let gid = format!("{id}-g{n}");
                Node::Group {
                    title: group.title.clone(),
                    hint: group.hint.clone(),
                    nodes: nodes(&group.items, &gid, ctx),
                    id: gid,
                }
            }
        })
        .collect()
}

/// Every field of the tree, in drawing order.
pub(super) fn entries(nodes: &[Node]) -> Vec<Arc<Entry>> {
    nodes
        .iter()
        .flat_map(|n| match n {
            Node::Field(e) => vec![Arc::clone(e)],
            Node::Group { nodes, .. } => entries(nodes),
        })
        .collect()
}

/// The words of a code the host gave: `reason.<code>` through the `Say`, the code itself when nobody knows it.
pub(crate) fn reason(ctx: &Ctx, code: &str) -> String {
    let key = format!("reason.{code}");
    let said = ctx.say.say(&key);
    if said == key { code.to_owned() } else { said }
}

/// Put the refusal at its field; false when it names no field of the tree (the dialog says it for the whole).
pub(super) fn refuse(entries: &[Arc<Entry>], r: &AskRefused, ctx: &Ctx) -> bool {
    let Some(entry) = r
        .field
        .as_ref()
        .and_then(|name| entries.iter().find(|e| &e.field.name == name))
    else {
        return false;
    };
    *lock(&entry.refusal) = Some(reason(ctx, &r.reason));
    true
}

/// How wide a field of this kind is when fields share a row (pixels), `None`: it wants a row of its own (Strategy by kind).
fn share(kind: &AskKind) -> Option<f32> {
    match kind {
        AskKind::DateTime => Some(240.0),
        AskKind::Date => Some(200.0),
        AskKind::Flag => Some(110.0),
        _ => None,
    }
}

/// The width of each node when `nodes` are two or more short fields (a start, an end, an all-day switch): they stand in ONE row.
pub(super) fn row_widths<'a>(nodes: impl IntoIterator<Item = &'a Node>) -> Option<Vec<f32>> {
    let widths: Option<Vec<f32>> = nodes
        .into_iter()
        .filter(|n| !is_hidden(n))
        .map(|n| match n {
            Node::Field(e) => share(&e.field.kind),
            Node::Group { .. } => None,
        })
        .collect();
    widths.filter(|w| w.len() > 1)
}

/// About how high the tree is drawn, in pixels, for a control of `control` pixels (the style's height): the dialog scrolls its body when
/// this is more than the window gives. A guess on the safe side; the values added later by "Add another" are counted when it is asked again.
pub(super) fn estimate(nodes: &[Node], control: f32) -> f32 {
    nodes
        .iter()
        .map(|n| match n {
            Node::Field(e) => {
                if e.field.hidden {
                    return 0.0;
                }
                let values = count(lock(&e.inputs).len());
                let tall = match e.field.kind {
                    AskKind::Multiline => 4.0 * control,
                    AskKind::Person => 2.0 * control,
                    _ => control,
                };
                let add = if e.field.repeats { control } else { 0.0 };
                30.0 + values * (tall + 18.0) + add + 16.0
            }
            Node::Group { nodes, .. } if row_widths(nodes.iter()).is_some() => {
                // one row: as high as the highest field
                70.0 + nodes
                    .iter()
                    .map(|n| estimate(std::slice::from_ref(n), control))
                    .fold(0.0, f32::max)
            }
            Node::Group { nodes, .. } => 70.0 + estimate(nodes, control),
        })
        .sum::<f32>()
        + 12.0 * count(nodes.len())
}

/// A small count as a number of pixels' worth (a dialog has a few dozen fields at most).
fn count(n: usize) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(u16::MAX))
}
