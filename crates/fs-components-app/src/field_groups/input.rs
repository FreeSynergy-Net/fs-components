//! One input of one value of a field: the component of `fs-components-fields` for the kind, the colour chips, a plain line where the registry has
//! none (text, number, time), the choice, or the person picker.
//!
//! Pattern: Adapter (one `ValueInput` over the several input types) + Strategy by `AskKind` (the mapping to `fields::Kind` stands
//! here ONCE, as the neutral `AskKind` promised). The input keeps its text itself, outside anything that is drawn again, so a redraw
//! of the dialog never takes the keyboard from the line being typed in.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_components_fields::controls::{SWATCH_PALETTE, Segmented, swatch_grid};
use fs_components_fields::{ChoiceInput, FieldInput, Kind, Look, Say};
use fs_components_form::ask::AskKind;
use fs_components_form::choice_source::ChoiceSource;
use fs_components_form::form_write::WriteValue;
use fs_components_primitives::{FieldSize, SearchField};
use fs_components_widgets::disabled::Labels;
use fs_components_widgets::live::Live;
use fs_components_widgets::person_picker::CandidateSource;

use super::person::PersonInput;
use super::sourced::Changed;
use super::words::Words;

/// What every input of one dialog shares.
#[derive(Clone)]
pub(crate) struct Ctx {
    pub look: Look,
    pub say: Arc<dyn Say>,
    pub words: Words,
    /// The words of a field that cannot be changed yet (the tooltip over its value).
    pub labels: Labels,
    pub people: Option<Arc<dyn CandidateSource>>,
    /// Where the options of a field with a source come from.
    pub choices: Arc<dyn ChoiceSource>,
    /// Told when the reader changed a value (the options that depend on it are asked again).
    pub changed: Changed,
    /// The dialog's area; an input that changes what is drawn (the person choice) draws it again.
    pub live: Live,
}

/// What an input calls after each change of its text.
type Hook = Arc<dyn Fn(&str) + Send + Sync>;

/// How the text of the input becomes the value of the argument.
#[derive(Clone, Copy)]
enum Parse {
    Text,
    Time,
    Number,
    Whole,
    Flag,
}

#[derive(Clone)]
enum Body {
    Field(FieldInput),
    Choice(ChoiceInput),
    Swatch(Segmented),
    Plain(SearchField),
    Person(Box<PersonInput>),
}

/// The input of one value.
#[derive(Clone)]
pub(super) struct ValueInput {
    body: Body,
    parse: Parse,
    /// The least and the greatest value (a number, a whole number) or length (text), from the field.
    bounds: (Option<f64>, Option<f64>),
    id: String,
}

/// The length of `text` in characters, as a number (the bounds of a text are lengths).
#[allow(clippy::cast_precision_loss)] // a text is far shorter than 2^52 characters
fn count(text: &str) -> f64 {
    text.chars().count() as f64
}

/// The text of a value as an input takes it.
pub(super) fn text_of(value: &WriteValue) -> String {
    match value {
        WriteValue::Text(t) | WriteValue::Time(t) => t.clone(),
        WriteValue::Flag(f) => f.to_string(),
        WriteValue::Number(n) if n.fract() == 0.0 && n.abs() < 1e15 => format!("{n:.0}"),
        WriteValue::Number(n) => n.to_string(),
        // `Clear` (and any value a later version adds) shows as an empty input
        _ => String::new(),
    }
}

impl ValueInput {
    /// An input for `kind` with the id prefix `id`, starting with `initial`.
    pub fn new(
        kind: &AskKind,
        bounds: (Option<f64>, Option<f64>),
        label: &str,
        id: &str,
        initial: Option<&WriteValue>,
        ctx: &Ctx,
    ) -> Self {
        let text = initial.map(text_of).unwrap_or_default();
        let hook: Hook = {
            let (changed, ctx) = (ctx.changed.clone(), ctx.clone());
            Arc::new(move |_: &str| changed.notify(&ctx))
        };
        let field = |kind: Kind, parse: Parse| {
            let input = FieldInput::new(kind, ctx.look, quiet(&ctx.say, label, &ctx.words))
                .value(&text)
                .name(id)
                .on_change({
                    let hook = Arc::clone(&hook);
                    move |t| hook(t)
                });
            (Body::Field(input), parse)
        };
        let plain = |parse: Parse| {
            let line = SearchField::new("").size(FieldSize::Body);
            line.set_text(&text);
            (Body::Plain(line.on_change(Arc::clone(&hook))), parse)
        };
        let (body, parse) = match kind {
            AskKind::Text => plain(Parse::Text),
            AskKind::Time => plain(Parse::Time),
            AskKind::Number => plain(Parse::Number),
            AskKind::Multiline => field(Kind::Multiline, Parse::Text),
            AskKind::Integer => field(Kind::Integer, Parse::Whole),
            AskKind::Flag => field(Kind::Flag, Parse::Flag),
            AskKind::Date => field(Kind::Date, Parse::Time),
            AskKind::DateTime => field(Kind::DateTime, Parse::Time),
            AskKind::Duration => field(Kind::Duration, Parse::Text),
            AskKind::Email => field(Kind::Email, Parse::Text),
            AskKind::Phone => field(Kind::Phone, Parse::Text),
            AskKind::Address => field(Kind::Address, Parse::Text),
            AskKind::Link => field(Kind::Link, Parse::Text),
            AskKind::Keywords => field(Kind::Keywords, Parse::Text),
            AskKind::Color { palette } => (
                Body::Swatch(swatch_grid(&palette_of(palette, &ctx.words), &text).id(id)),
                Parse::Text,
            ),
            AskKind::Choice { options } => (
                Body::Choice(choice(options, label, id, &text, ctx, hook)),
                Parse::Text,
            ),
            AskKind::Person => match &ctx.people {
                Some(source) => (
                    Body::Person(Box::new(PersonInput::new(
                        Arc::clone(source),
                        id,
                        &text,
                        ctx,
                    ))),
                    Parse::Text,
                ),
                None => field(Kind::Reference, Parse::Text),
            },
            _ => field(Kind::Reference, Parse::Text),
        };
        Self {
            body,
            parse,
            bounds,
            id: id.to_owned(),
        }
    }

    /// The text typed or chosen now (the stored form of the kind).
    pub fn text(&self) -> String {
        match &self.body {
            Body::Field(f) => f.text(),
            Body::Choice(c) => c.text(),
            Body::Swatch(s) => s.chosen().unwrap_or_default(),
            Body::Plain(p) => p.text(),
            Body::Person(p) => p.text(),
        }
    }

    /// Nothing is given. A flag is always answered (off is an answer).
    pub fn is_blank(&self) -> bool {
        !matches!(self.parse, Parse::Flag) && self.text().trim().is_empty()
    }

    /// What is wrong with the text now, as a sentence of the reader's words.
    pub fn problem(&self, ctx: &Ctx) -> Option<String> {
        let say = |p: fs_components_fields::Problem| ctx.say.say(p.key());
        let bound = |n: f64| {
            self.out_of_range(n)
                .then(|| say(fs_components_fields::Problem::OutOfRange))
        };
        match (&self.body, self.parse) {
            // a whole number and a text have their bounds too: the value, or the length of the text
            (Body::Field(f), Parse::Whole) => f
                .problem()
                .map(say)
                .or_else(|| self.text().trim().parse::<f64>().ok().and_then(bound)),
            (Body::Field(f), Parse::Text) => f.problem().map(say).or_else(|| {
                (!self.is_blank())
                    .then(|| bound(count(self.text().trim())))
                    .flatten()
            }),
            (Body::Field(f), _) => f.problem().map(say),
            (Body::Choice(c), _) => c.problem().map(say),
            (Body::Plain(_), Parse::Number) if !self.is_blank() => {
                match self.text().trim().parse::<f64>() {
                    Err(_) => Some(ctx.words.not_number.clone()),
                    Ok(n) => self
                        .out_of_range(n)
                        .then(|| say(fs_components_fields::Problem::OutOfRange)),
                }
            }
            (Body::Plain(_), Parse::Text) if !self.is_blank() => bound(count(self.text().trim())),
            _ => None,
        }
    }

    fn out_of_range(&self, n: f64) -> bool {
        self.bounds.0.is_some_and(|m| n < m) || self.bounds.1.is_some_and(|m| n > m)
    }

    /// The value for the argument; `None` when blank or not readable.
    pub fn value(&self) -> Option<WriteValue> {
        if self.is_blank() {
            return None;
        }
        let text = self.text();
        let text = text.trim();
        Some(match self.parse {
            Parse::Text => WriteValue::Text(text.to_owned()),
            Parse::Time => WriteValue::Time(text.to_owned()),
            Parse::Flag => WriteValue::Flag(text == "true"),
            Parse::Number | Parse::Whole => WriteValue::Number(text.parse().ok()?),
        })
    }

    /// The element; the id of the part is `id` (a plain line: the wrapper).
    pub fn build(&self) -> Div {
        match &self.body {
            Body::Field(f) => div().w_full().child(f.build()),
            Body::Choice(c) => div().w_full().child(c.build()),
            Body::Swatch(s) => div().w_full().child(s.build()),
            Body::Plain(p) => div().id(&self.id).w_full().child(p.build()),
            Body::Person(p) => div().w_full().child(p.build()),
        }
    }
}

/// The options of a colour field: the ones the module declared, or the default palette (the CSS colour, the word of the colour).
fn palette_of(palette: &[(String, String)], words: &Words) -> Vec<(String, String)> {
    if !palette.is_empty() {
        return palette.to_vec();
    }
    SWATCH_PALETTE
        .iter()
        .zip(&words.colors)
        .map(|((_, css), word)| ((*css).to_owned(), word.clone()))
        .collect()
}

/// The `Say` of a field input: the caption `field.<type>` is left empty, the dialog draws the word of the field itself (once, also when
/// the field repeats).
fn quiet(base: &Arc<dyn Say>, label: &str, words: &Words) -> Arc<dyn Say> {
    let (base, label, words) = (Arc::clone(base), label.to_owned(), words.clone());
    Arc::new(move |key: &str| {
        if key.starts_with("field.") {
            String::new()
        } else if key == "label.flag.flag" {
            // the switch of a yes/no field says the word of the field (the host has no sentence for the key of the kind)
            label.clone()
        } else if let Some(hint) = part_hint(key, &words) {
            // the host has no sentence for the parts of a date-time (it says the key back): the dialog's own words
            let said = base.say(key);
            if said == key { hint } else { said }
        } else {
            base.say(key)
        }
    })
}

/// The dialog's own hint for a part of a date-time input.
fn part_hint(key: &str, words: &Words) -> Option<String> {
    match key {
        "hint.dateTime.date" => Some(words.date_hint.clone()),
        "hint.dateTime.time" => Some(words.time_hint.clone()),
        _ => None,
    }
}

/// The choice: the entries are `(value, word)`; the `Say` of the input answers `<label>.<value>` with the word, and the caption.
fn choice(
    options: &[(String, String)],
    label: &str,
    id: &str,
    text: &str,
    ctx: &Ctx,
    hook: Hook,
) -> ChoiceInput {
    let words: Vec<(String, String)> = options.to_vec();
    let (base, caption) = (Arc::clone(&ctx.say), label.to_owned());
    let say: Arc<dyn Say> = Arc::new(move |key: &str| {
        if key == "field.choice" {
            return caption.clone();
        }
        key.strip_prefix("choice.")
            .and_then(|k| words.iter().find(|(v, _)| v == k))
            .map_or_else(|| base.say(key), |(_, word)| word.clone())
    });
    let keys = options.iter().map(|(v, _)| v.clone()).collect();
    ChoiceInput::new(ctx.look, say, "choice", keys)
        .name(id)
        .value(text)
        .on_change(move |k| hook(k))
}
