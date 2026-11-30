//! The people workbench as a [`FormView`] of the form `rows`: the channel `label` names the person, the values of `columns` are the
//! fields of the sheet (named by the fields of the module that fill the channel). Read only: the source can do nothing else (no edit,
//! no create), so the workbench shows those controls locked, never working.
//!
//! The widget holds the state (selection, search, "more"), so the handle keeps it over a rebuild of the page and makes the widget
//! anew only when the rows change.
//!
//! Pattern: Abstract Factory (`View`) + Adapter (`PeopleSource` over the rows of a form).

use std::sync::{Arc, Mutex, PoisonError};

use crate::SourceError;
use blinc_layout::div::{Div, div};
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::prelude::*;

use fs_components_widgets::detail_page::form_view::{Head, heads, section};
use fs_components_widgets::row_commands::FireRow;

use super::{
    PeopleCapabilities, PeopleLabels, PeopleSource, PeopleWidget, PersonField, PersonRow,
    PersonSection, PersonSheet,
};

/// The widget this view is (`widget` of the block `contact-row`).
pub const WIDGET: &str = "PeopleWidget";

/// The least height of the workbench, in pixels.
const MIN_H: f32 = 380.0;

/// The view of the block `contact-row`.
#[derive(Clone, Copy, Debug, Default)]
pub struct View;

impl FormView for View {
    fn widget(&self) -> &'static str {
        WIDGET
    }
}

impl BlincFormView for View {
    fn mount(&self, input: FormInput, ctx: DrawCtx) -> Box<dyn BlincMounted> {
        let widget = widget_of(&input, &ctx);
        Box::new(MountedPeople(Mutex::new((input, widget)), ctx))
    }
}

fn widget_of(input: &FormInput, ctx: &DrawCtx) -> PeopleWidget {
    PeopleWidget::compact(
        Arc::new(RowPeople::of(input, &*ctx.say)),
        PeopleLabels::default(),
    )
    // the slots `activate` and `menu` of the block `contact-row`: gestures of the write port, the host finds the `[[action]]`
    .on_rows(Arc::new(
        FireRow::new(ctx.write.clone(), ctx.say.clone()).with_overlays(ctx.overlays.clone()),
    ))
}

struct MountedPeople(Mutex<(FormInput, PeopleWidget)>, DrawCtx);

impl BlincMounted for MountedPeople {
    fn build(&self, width: f32, height: f32) -> Div {
        let widget = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .1
            .clone();
        let height = height.max(MIN_H);
        div().w(width).h(height).child(widget.build(width, height))
    }
}

impl Mounted for MountedPeople {
    fn refresh(&self, input: FormInput) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if held.0.rows != input.rows || held.0.channels != input.channels {
            let widget = widget_of(&input, &self.1);
            *held = (input, widget);
        }
    }
}

/// The people the rows of a form give, for the contact list.
struct RowPeople {
    rows: Vec<FormRow>,
    /// The fields behind the channel `columns`, in order: the labels and kinds of the sheet.
    heads: Vec<Head>,
    /// The label shown of the field behind the channel `state`: the last field of the sheet.
    state: Option<String>,
}

impl RowPeople {
    fn of(input: &FormInput, say: &dyn Fn(&str) -> String) -> Self {
        Self {
            rows: input.rows.clone(),
            heads: heads(input, "columns", say),
            state: input
                .channel("state")
                .and_then(|c| c.fields.first().map(|f| f.shown(say))),
        }
    }
}

impl PeopleSource for RowPeople {
    fn capabilities(&self) -> PeopleCapabilities {
        PeopleCapabilities::default()
    }

    fn rows(&self, term: &str, offset: usize, limit: usize) -> Result<Vec<PersonRow>, SourceError> {
        let term = term.to_lowercase();
        Ok(self
            .rows
            .iter()
            .filter(|r| {
                r.get("label")
                    .unwrap_or(&r.key)
                    .to_lowercase()
                    .contains(&term)
            })
            .skip(offset)
            .take(limit)
            .map(|r| PersonRow::new(&r.key, vec![r.get("label").unwrap_or(&r.key).to_owned()]))
            .collect())
    }

    fn read(&self, key: &str) -> Result<PersonSheet, SourceError> {
        let row = self.rows.iter().find(|r| r.key == key);
        // the same reading of a record as the page of one record (values by path; several = several cards under one label)
        let mut fields = row.map_or_else(Vec::new, |r| section(r, "columns", &self.heads).fields);
        if let Some((name, value)) = self
            .state
            .as_deref()
            .zip(row.and_then(|r| r.get("state")).filter(|v| !v.is_empty()))
        {
            fields.push(PersonField::new(name, value));
        }
        Ok(PersonSheet::new(
            row.and_then(|r| r.get("label")).unwrap_or(key),
            vec![PersonSection::new("", fields)],
        ))
    }
}

#[cfg(test)]
mod tests {
    use fs_components_core::form_read::{ChannelInfo, FieldInfo};
    use fs_components_core::states::Load;

    use super::*;

    fn input() -> FormInput {
        // `organizations` has no value: the two e-mails must stay under `emails`, not slide into its place
        let row = FormRow::of("m1", &[("label", "Mara Weidner")])
            .with_values(
                "columns",
                &[
                    ("role", "Moderator"),
                    ("emails", "a@x.org"),
                    ("emails", "b@x.org"),
                ],
            )
            .with_values("state", &[("level", "Owner")]);
        let field = |n: &str| FieldInfo {
            name: n.into(),
            block: "field-text".into(),
            label: String::new(),
        };
        FormInput {
            form: "rows@1.0.0".into(),
            rows: vec![row, FormRow::of("m2", &[("label", "Jonas Brink")])],
            channels: vec![
                ChannelInfo {
                    name: "columns".into(),
                    fields: vec![field("role"), field("organizations"), field("emails")],
                    choices: Vec::new(),
                },
                ChannelInfo {
                    name: "state".into(),
                    fields: vec![field("level")],
                    choices: Vec::new(),
                },
            ],
            may: Vec::new(),
            load: Load::Ready,
            heads: None,
        }
    }

    #[test]
    fn the_list_is_the_label_and_the_sheet_the_columns_without_the_empty_ones() {
        let people = RowPeople::of(&input(), &|k: &str| k.to_owned());
        let rows = people.rows("mara", 0, 10).expect("rows");
        assert_eq!(rows.len(), 1, "the search finds by the label");
        let sheet = people.read("m1").expect("sheet");
        let text = format!("{sheet:?}");
        assert!(text.contains("Moderator") && text.contains("role"));
        assert!(
            text.contains("a@x.org") && text.contains("b@x.org"),
            "every value of a repeated field: {text}"
        );
        assert!(
            !text.contains("organizations"),
            "a field without a value shows nothing: {text}"
        );
        assert_eq!(
            text.matches("emails").count(),
            1,
            "ONE label emails with both values: {text}"
        );
        assert!(
            text.contains("Owner") && text.contains("level"),
            "the channel state is the last field"
        );
        let empty = format!("{:?}", people.read("m2").expect("sheet"));
        assert!(!empty.contains("level"), "an empty value is not shown");
    }
}
