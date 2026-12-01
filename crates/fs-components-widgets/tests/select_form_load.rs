//! `select` as a form view while the source is read: Loading and Failed offer nothing to create and leave the choice of the page
//! alone; a listener of the scope may read the source again without a deadlock.
//!
//! Pattern: Test double (the recording host of `select_form_rig`) over a mounted select.

#![allow(clippy::pedantic)]

mod common;
mod select_form_rig;

use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use common::{Input, attr, layout_with, serial};
use fs_components_core::form_view::BlincMounted;
use fs_components_core::page_scope::PageScope;
use fs_components_core::states::Load;
use fs_components_widgets::select::STYLES;
use select_form_rig::{input, places, rig};

fn with_load(rows: &[(&str, &str)], load: Load) -> fs_components_core::form_read::FormInput {
    let mut i = input(rows);
    i.load = load;
    i
}

#[test]
fn while_loading_or_failed_nothing_is_offered_to_create() {
    let _g = serial();
    let p = &places()[0];
    for (load, state) in [
        (Load::Loading, "busy"),
        (Load::Failed("no connection".to_owned()), "failed"),
    ] {
        let r = rig(p, true, &[]);
        r.mounted.refresh(with_load(&[], load));
        let mut tree = layout_with(r.mounted.build(500.0, 300.0), 500.0, 300.0, STYLES);
        assert_eq!(
            attr(&tree, "select", "data-select-mode").as_deref(),
            Some("waiting")
        );
        assert_eq!(
            attr(&tree, "select-trigger", "data-wait").as_deref(),
            Some(state)
        );
        Input::new().click(&mut tree, "select-trigger");
        assert!(
            r.asked.lock().unwrap().is_empty(),
            "no create while {state}"
        );
    }
}

#[test]
fn the_choice_of_the_page_survives_a_load_and_a_failure() {
    let _g = serial();
    let p = &places()[0];
    let r = rig(p, true, &[("urn:b:1", "Home"), ("urn:b:2", "Work")]);
    r.scope.choose(&p.scope, Some("urn:b:2"));
    r.mounted.refresh(with_load(&[], Load::Loading));
    assert_eq!(r.scope.chosen(&p.scope).as_deref(), Some("urn:b:2"));
    r.mounted
        .refresh(with_load(&[], Load::Failed("down".to_owned())));
    assert_eq!(r.scope.chosen(&p.scope).as_deref(), Some("urn:b:2"));
    r.mounted
        .refresh(input(&[("urn:b:1", "Home"), ("urn:b:2", "Work")]));
    assert_eq!(r.scope.chosen(&p.scope).as_deref(), Some("urn:b:2"));
    let tree = layout_with(r.mounted.build(500.0, 300.0), 500.0, 300.0, STYLES);
    assert_eq!(
        attr(&tree, "select", "data-select-mode").as_deref(),
        Some("single")
    );
}

#[test]
fn a_listener_may_read_the_source_again_inside_the_call() {
    let _g = serial();
    let (done, wait) = mpsc::channel();
    std::thread::spawn(move || {
        let p = &places()[0];
        let r = rig(p, true, &[]);
        let mounted: Arc<dyn BlincMounted> = Arc::from(r.mounted);
        let again = Arc::clone(&mounted);
        let _hear = r.scope.listen(Arc::new(move |_, _| {
            again.refresh(input(&[("urn:b:1", "Home")]));
        }));
        // one row = the choice; reporting it tells the listener, which refreshes while the first refresh is still running
        mounted.refresh(input(&[("urn:b:1", "Home")]));
        let _ = done.send(r.scope.chosen(&p.scope));
    });
    let chosen = wait
        .recv_timeout(Duration::from_secs(10))
        .expect("refresh inside a listener must not deadlock");
    assert_eq!(chosen.as_deref(), Some("urn:b:1"));
}
