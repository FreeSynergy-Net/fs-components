//! `select` as a form view over a description (`tests/data/select_forms.json`: planning with the scope `boards`, event with the scope
//! `calendars`): the rows are the options, an empty source says "create" and the trigger `create` opens the command dialog of the host
//! with its `context-bound` fields filled from the page scope; the record it made is chosen and written to the scope.
//!
//! Pattern: Test double (a recording host and window, `select_form_rig`) over a mounted select.

#![allow(clippy::pedantic)]

mod common;
mod select_form_rig;

use std::sync::Arc;

use common::{Input, attr, layout_with, serial};
use fs_components_core::form_view::prelude::*;
use fs_components_core::form_write::{WriteArg, WriteValue};
use fs_components_core::page_scope::PageScope;
use fs_components_widgets::select::STYLES;
use fs_components_widgets::select::form_view::{View, WIDGET};
use select_form_rig::{input, places, rig};

#[test]
fn the_view_is_the_widget_of_the_block() {
    assert_eq!(View::default().widget(), WIDGET);
    assert_eq!(WIDGET, "Select");
    assert_eq!(places().len(), 2);
}

#[test]
fn rows_are_the_options_and_the_choice_goes_to_the_scope_of_the_place() {
    let _g = serial();
    for p in places() {
        let r = rig(&p, true, &[("urn:x:1", "One"), ("urn:x:2", "Two")]);
        let tree = layout_with(r.mounted.build(500.0, 300.0), 500.0, 300.0, STYLES);
        assert_eq!(
            attr(&tree, "select", "data-select-mode").as_deref(),
            Some("single"),
            "{}",
            p.scope
        );
        assert_eq!(
            r.scope.chosen(&p.scope),
            None,
            "nothing is chosen for the person"
        );
    }
    // one row: it is the choice, and the page knows it
    let p = &places()[0];
    let r = rig(p, true, &[("urn:x:1", "One")]);
    assert_eq!(r.scope.chosen(&p.scope).as_deref(), Some("urn:x:1"));
}

#[test]
fn an_empty_source_offers_to_create_and_the_dialog_gets_the_scope() {
    let _g = serial();
    for p in places() {
        let r = rig(&p, true, &[]);
        r.scope.choose(&p.scope, Some("urn:page:1"));
        let mut tree = layout_with(r.mounted.build(500.0, 300.0), 500.0, 300.0, STYLES);
        assert_eq!(
            attr(&tree, "select", "data-select-mode").as_deref(),
            Some("empty")
        );
        assert!(r.asked.lock().unwrap().is_empty());
        Input::new().click(&mut tree, "select-trigger");
        let asked = r.asked.lock().unwrap();
        assert_eq!(
            asked.len(),
            1,
            "{}: the trigger create opens the dialog",
            p.scope
        );
        let fields = asked[0].ask.fields();
        let owner = fields.iter().find(|f| f.name == "scope-of").unwrap();
        assert!(owner.hidden, "the context-bound field is not drawn");
        assert_eq!(
            owner.values,
            vec![WriteValue::Text("urn:page:1".to_owned())]
        );
        assert!(!fields.iter().find(|f| f.name == "name").unwrap().hidden);
    }
}

#[test]
fn the_record_made_is_chosen_and_written_to_the_scope() {
    let _g = serial();
    for p in places() {
        let r = rig(&p, true, &[]);
        let mut tree = layout_with(r.mounted.build(500.0, 300.0), 500.0, 300.0, STYLES);
        Input::new().click(&mut tree, "select-trigger");
        let submit = Arc::clone(&r.asked.lock().unwrap()[0].on_submit);
        // a refusal keeps the dialog open at its field and makes nothing
        let refused = submit(vec![WriteArg::text("name", "")]).unwrap_err();
        assert_eq!(refused.field.as_deref(), Some("name"));
        assert!(r.sent.lock().unwrap().is_empty());
        submit(vec![WriteArg::text("name", "Home")]).unwrap();
        assert_eq!(*r.sent.lock().unwrap(), [format!("{} Home", p.create)]);
        assert_eq!(r.scope.chosen(&p.scope).as_deref(), Some(p.record.as_str()));
    }
}

#[test]
fn without_a_way_to_create_an_empty_select_says_why_and_never_asks() {
    let _g = serial();
    let p = &places()[1];
    let r = rig(p, false, &[]);
    let mut tree = layout_with(r.mounted.build(500.0, 300.0), 500.0, 300.0, STYLES);
    assert_eq!(
        attr(&tree, "select-trigger", "aria-disabled").as_deref(),
        Some("true")
    );
    Input::new().click(&mut tree, "select-trigger");
    assert!(r.asked.lock().unwrap().is_empty());
}

#[test]
fn new_rows_after_refresh_change_the_options() {
    let _g = serial();
    let p = &places()[0];
    let r = rig(p, true, &[]);
    r.mounted
        .refresh(input(&[("urn:b:1", "Home"), ("urn:b:2", "Work")]));
    let tree = layout_with(r.mounted.build(500.0, 300.0), 500.0, 300.0, STYLES);
    assert_eq!(
        attr(&tree, "select", "data-select-mode").as_deref(),
        Some("single")
    );
}
