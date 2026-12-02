//! The records of `fields-in-groups@1.0.0` as the tree the groups draw.
//!
//! Pattern: Adapter (function) – form records in, Composite `AskItem` out; the rule of the three states of a field (locked,
//! unsupported, editable) stands only here. One record is one field; nothing is drawn here.

use fs_components_form::ask::{AskField, AskGroup, AskItem, AskKind};
use fs_components_form::form_read::{FormInput, FormRow};
use fs_components_form::form_write::{FormWrite, UNSUPPORTED, WriteRefused, WriteValue};

use super::kinds::ask_kind;

/// The channel that writes a value; a form whose module does not fill it cannot change anything yet.
const CHANGE: &str = "change";

/// The groups and fields of `input`: fields without a group first (no title), then the groups in the order of their first field;
/// inside a group by `order` (a field without one keeps the order of the module).
pub(super) fn items(
    input: &FormInput,
    say: &dyn Fn(&str) -> String,
    write: &dyn FormWrite,
) -> Vec<AskItem> {
    let can_change = input.channel(CHANGE).is_some();
    let mut loose: Vec<(f64, AskField)> = Vec::new();
    let mut groups: Vec<(String, Vec<(f64, AskField)>)> = Vec::new();
    for row in &input.rows {
        let field = (order(row), field(row, say, can_change, write));
        match row.get("group") {
            None => loose.push(field),
            Some(group) => {
                if let Some((_, fields)) = groups.iter_mut().find(|(g, _)| g == group) {
                    fields.push(field);
                } else {
                    groups.push((group.to_owned(), vec![field]));
                }
            }
        }
    }
    let mut out: Vec<AskItem> = sorted(loose).into_iter().map(AskItem::Field).collect();
    out.extend(groups.into_iter().map(|(title, fields)| {
        AskItem::Group(AskGroup {
            title: say(&title),
            hint: None,
            items: sorted(fields).into_iter().map(AskItem::Field).collect(),
        })
    }));
    out
}

/// The fields by their `order` (stable: equal or missing order keeps the order of the module).
fn sorted(mut fields: Vec<(f64, AskField)>) -> Vec<AskField> {
    fields.sort_by(|a, b| a.0.total_cmp(&b.0));
    fields.into_iter().map(|(_, f)| f).collect()
}

fn order(row: &FormRow) -> f64 {
    row.get("order")
        .and_then(|o| o.trim().parse().ok())
        .unwrap_or(f64::MAX)
}

fn number(row: &FormRow, channel: &str) -> Option<f64> {
    row.get(channel).and_then(|v| v.trim().parse().ok())
}

/// A value as the kind of its field takes it: a flag as a flag, a whole number as a number, the rest as text.
fn value(kind: &AskKind, text: &str) -> WriteValue {
    match kind {
        AskKind::Flag => WriteValue::Flag(text.trim() == "true"),
        AskKind::Integer | AskKind::Number => text
            .trim()
            .parse()
            .map_or_else(|_| WriteValue::Text(text.to_owned()), WriteValue::Number),
        _ => WriteValue::Text(text.to_owned()),
    }
}

/// One record as one field. The words come through `say` (a key nobody knows comes back as itself).
fn field(
    row: &FormRow,
    say: &dyn Fn(&str) -> String,
    can_change: bool,
    write: &dyn FormWrite,
) -> AskField {
    let options = row
        .all("choices")
        .into_iter()
        .map(|o| (o.to_owned(), say(o)))
        .collect();
    let kind = ask_kind(row.get("basic").unwrap_or_default(), options);
    let label = row.get("label").unwrap_or(&row.key);
    let mut field = AskField::new(&row.key, kind, &say(label));
    field.hint = row.get("hint").map(say);
    field.values = row
        .get("value")
        .iter()
        .map(|v| value(&field.kind, v))
        .collect();
    field.default = row
        .get("default")
        .iter()
        .map(|v| value(&field.kind, v))
        .collect();
    field.min = number(row, "min");
    field.max = number(row, "max");
    field.locked = lock(row, can_change, write);
    field
}

/// Why the field cannot be written, if it cannot: the module locked it (its own reason), or it has no `change` yet (`unsupported`),
/// or the reader may not (`locked`).
fn lock(row: &FormRow, can_change: bool, write: &dyn FormWrite) -> Option<WriteRefused> {
    if row.get("locked") == Some("true") {
        return Some(WriteRefused::new(
            row.get("lock-reason").unwrap_or("locked"),
        ));
    }
    if !can_change {
        return Some(WriteRefused::new(UNSUPPORTED));
    }
    (!write.can(CHANGE, Some(&row.key))).then(|| WriteRefused::new("locked"))
}
