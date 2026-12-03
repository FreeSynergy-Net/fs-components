//! `select`, the pure state: one option is chosen at once, `multiple` ticks, `filter` is unsupported, a typed name chooses,
//! new options keep a choice that is still there. The words exist in German and English.
//!
//! Tests: no drawing.

use fs_components_mf2::check_pairs;
use fs_components_widgets::select::{Entry, Labels, Mode, Props, State, TEXTS};
use fs_components_words::Locale;

fn three() -> Vec<Entry> {
    vec![
        Entry::new("urn:b:1", "Home"),
        Entry::new("urn:b:2", "Work"),
        Entry::new("urn:b:3", "Club"),
    ]
}

#[test]
fn every_word_is_in_german_and_english() {
    assert_eq!(check_pairs(TEXTS), Vec::<String>::new());
    let de = Labels::named(&Locale::parse("de").unwrap(), "Board");
    assert_eq!(de.empty, "Noch kein Board - anlegen");
    assert_eq!(de.create, "Neu ...");
    let en = Labels::named(&Locale::english(), "Board");
    assert_eq!(en.empty, "No Board yet - create one");
    assert_eq!(Labels::default().none, "Nothing chosen");
}

#[test]
fn no_option_is_the_state_empty_one_option_is_chosen() {
    let none = State::new(vec![], Props::default());
    assert_eq!(none.mode(), Mode::Empty);
    assert_eq!(none.chosen(), Vec::<String>::new());
    let one = State::new(vec![Entry::new("urn:b:1", "Home")], Props::default());
    assert_eq!(one.mode(), Mode::Single);
    assert_eq!(one.chosen(), vec!["urn:b:1"]);
}

#[test]
fn a_single_choice_replaces_the_one_before_and_says_when_nothing_changed() {
    let mut s = State::new(three(), Props::default());
    assert_eq!(s.chosen(), Vec::<String>::new());
    assert!(s.choose("urn:b:2"));
    assert!(s.choose("urn:b:3"));
    assert_eq!(s.chosen(), vec!["urn:b:3"]);
    assert!(!s.choose("urn:b:3"), "the same again changes nothing");
    assert!(!s.choose("urn:b:9"), "no such option");
    assert_eq!(s.chosen_one().as_deref(), Some("urn:b:3"));
}

#[test]
fn several_choices_are_ticked_and_unticked_in_the_order_of_the_options() {
    let mut s = State::new(three(), Props::default().multiple(true));
    assert_eq!(s.mode(), Mode::Multiple);
    assert!(s.toggle("urn:b:3"));
    assert!(s.choose("urn:b:1"), "choose ticks with multiple");
    assert_eq!(s.chosen(), vec!["urn:b:1", "urn:b:3"]);
    assert!(s.toggle("urn:b:3"));
    assert_eq!(s.chosen(), vec!["urn:b:1"]);
    assert!(!s.toggle("urn:b:9"));
}

#[test]
fn filter_is_unsupported_only_when_there_is_something_to_filter() {
    let props = Props::default().filter(true);
    assert!(State::new(three(), props).unsupported());
    assert!(!State::new(vec![], props).unsupported());
    assert!(!State::new(three(), Props::default()).unsupported());
}

#[test]
fn a_typed_name_chooses_the_option_with_exactly_that_label() {
    let mut s = State::new(three(), Props::default().suggest(true));
    assert_eq!(s.mode(), Mode::Suggest);
    assert_eq!(s.type_text("Wor"), None);
    assert_eq!(s.type_text(" work ").as_deref(), Some("urn:b:2"));
    assert_eq!(s.type_text("work"), None, "already chosen");
    assert_eq!(s.type_text(""), None);
    assert_eq!(s.typed(), "");
}

#[test]
fn new_options_keep_a_choice_that_is_still_there() {
    let mut s = State::new(three(), Props::default());
    s.choose("urn:b:2");
    s.set_entries(vec![
        Entry::new("urn:b:2", "Work"),
        Entry::new("urn:b:4", "New"),
    ]);
    assert_eq!(s.chosen(), vec!["urn:b:2"]);
    s.set_entries(vec![
        Entry::new("urn:b:4", "New"),
        Entry::new("urn:b:5", "More"),
    ]);
    assert_eq!(
        s.chosen(),
        vec!["urn:b:4"],
        "a choice that went is replaced by the first one left (after-removal = first, select-scope)"
    );
    s.set_entries(vec![Entry::new("urn:b:5", "More")]);
    assert_eq!(s.chosen(), vec!["urn:b:5"], "the only one is chosen");
    assert!(!s.clear(), "the only one stays chosen");
}
