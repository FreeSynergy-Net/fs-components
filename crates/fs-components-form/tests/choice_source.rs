//! The model of a field with a source: `AskSource`, the port `ChoiceSource` and its null object.
//!
//! Tests: plain values, no toolkit.

use fs_components_form::ask::{AskField, AskKind, AskSource};
use fs_components_form::choice_source::{ChoiceSource, MAX_CHOICES, NoChoices};

#[test]
fn a_field_has_no_source_unless_it_is_given_one() {
    let mut field = AskField::new("column", AskKind::Text, "Column");
    assert_eq!(field.source, None);
    field.source = Some(AskSource::new(
        "rows@1.0.0",
        "lanes:column:{board}",
        &["board"],
    ));
    let source = field.source.as_ref().unwrap();
    assert_eq!(
        (
            source.form.as_str(),
            source.scope.as_str(),
            source.needs.clone()
        ),
        (
            "rows@1.0.0",
            "lanes:column:{board}",
            vec!["board".to_owned()]
        )
    );
}

#[test]
fn the_null_source_refuses_so_the_field_stays_as_declared() {
    let source = AskSource::new("rows@1.0.0", "lanes:column:{board}", &["board"]);
    let answer = NoChoices.choices(&source, &[("board".to_owned(), "b1".to_owned())]);
    assert_eq!(answer.unwrap_err().code, "unknown-source");
    assert_eq!(MAX_CHOICES, 200);
}
