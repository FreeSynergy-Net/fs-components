//! The two words of a row against a host that behaves like the gate of `fs-forms-run` (`write_gate/fire.rs`): `menu` without an entry
//! is `gesture-ambiguous` when the place has two menu actions, an entry runs the action of that name, a locked record may fire nothing.
//!
//! Tests: the pure adapter (`FireRow`) and the real mount of `task-row` through the registry view. This is the host the real wiring
//! meets; the owners of the other row tests are doubles.
//!
//! Mutants (each must turn a test red):
//! - `FireRow::menu` fires `menu` without an entry -> `the_menu_reaches_the_opener_with_the_lines_and_fires_nothing`
//! - `allowed(menu)` counts `gesture-ambiguous` as a lock -> `the_menu_reaches_the_opener_with_the_lines_and_fires_nothing`
//! - `FireRow::refused` says nothing -> `a_locked_line_says_why_at_the_line_in_the_real_mount`

#![allow(clippy::pedantic)]

mod common;

use std::sync::{Arc, Mutex};

use common::{Input, layout_with, serial};
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::{DrawCtx, FormView};
use fs_components_core::form_write::{
    FormWrite, Gesture, WriteArg, WriteDone, WriteRefused, trigger,
};
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_widgets::plan::STYLES;
use fs_components_widgets::plan::form_view::View;
use fs_components_widgets::row_commands::{FireRow, Outcome, RowCommands};
use fs_components_words::Locale;

type Log = Arc<Mutex<Vec<String>>>;

/// Two menu actions (edit, delete), one activate action; the record `locked` may fire nothing.
struct Gate(Log);

impl FormWrite for Gate {
    fn can(&self, _c: &str, _r: Option<&str>) -> bool {
        true
    }
    fn send(&self, _c: &str, _r: Option<&str>, _a: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Ok(WriteDone::default())
    }
    fn may_fire(&self, g: Gesture<'_>, record: Option<&str>) -> Result<(), WriteRefused> {
        if record == Some("locked") {
            return Err(WriteRefused::new("locked"));
        }
        match (g.trigger, g.entry) {
            (trigger::MENU, None) => Err(WriteRefused::ambiguous(trigger::MENU)),
            _ => Ok(()),
        }
    }
    fn fire(
        &self,
        g: Gesture<'_>,
        record: Option<&str>,
        _a: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.may_fire(g, record)?;
        self.0.lock().unwrap().push(format!(
            "{} {} {}",
            g.trigger,
            g.entry.unwrap_or("-"),
            record.unwrap_or("-")
        ));
        Ok(WriteDone::default())
    }
    fn menu_entries(&self, _record: Option<&str>) -> Vec<String> {
        vec!["edit".to_owned(), "delete".to_owned()]
    }
}

fn say() -> Arc<dyn Fn(&str) -> String + Send + Sync> {
    Arc::new(|c: &str| format!("said {c}"))
}

#[test]
fn the_menu_reaches_the_opener_with_the_lines_and_fires_nothing() {
    let log = Log::default();
    let opened: Arc<Mutex<Vec<String>>> = Arc::default();
    let seen = Arc::clone(&opened);
    let fire = Arc::new(
        FireRow::new(Arc::new(Gate(Arc::clone(&log))), say()).with_menu(Arc::new(
            move |key, at, entries| {
                seen.lock()
                    .unwrap()
                    .push(format!("{key} {at:?} {entries:?}"))
            },
        )),
    );
    let row = RowCommands::new("r", "t1", fire.clone());
    assert_eq!(row.menu_at((3.0, 4.0)), Outcome::Menu);
    assert_eq!(
        *opened.lock().unwrap(),
        [r#"t1 (3.0, 4.0) ["edit", "delete"]"#]
    );
    assert!(
        log.lock().unwrap().is_empty(),
        "no menu without an entry reaches the gate"
    );
    // the chosen line runs the action of that name
    fire.choose("t1", "delete").unwrap();
    assert_eq!(*log.lock().unwrap(), ["menu delete t1"]);
}

#[test]
fn a_locked_record_says_why_and_a_single_activate_fires() {
    let log = Log::default();
    let said: Arc<Mutex<Vec<String>>> = Arc::default();
    let sink = Arc::clone(&said);
    let fire = Arc::new(
        FireRow::new(Arc::new(Gate(Arc::clone(&log))), say()).said_to(Arc::new(move |k, r| {
            sink.lock().unwrap().push(format!("{k}: {}", r.said()))
        })),
    );
    assert_eq!(
        RowCommands::new("r", "t1", fire.clone()).activate(),
        Outcome::Activated
    );
    assert!(matches!(
        RowCommands::new("r", "locked", fire).activate(),
        Outcome::Refused(_)
    ));
    assert_eq!(*log.lock().unwrap(), ["activate - t1"]);
    assert_eq!(*said.lock().unwrap(), ["locked: said locked"]);
}

fn input() -> FormInput {
    let r = |k: &str, l: &str| {
        FormRow::of(
            k,
            &[
                ("label", l),
                ("done", "false"),
                ("group", "g"),
                ("order", k),
            ],
        )
    };
    FormInput {
        form: "checklist@1.1.0".to_owned(),
        rows: vec![r("a", "Open one"), r("locked", "Locked one")],
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

#[test]
fn a_locked_line_says_why_at_the_line_in_the_real_mount() {
    let _g = serial();
    let log = Log::default();
    let ctx = DrawCtx::new(
        fs_components_core::form_view::PlaceInfo::default(),
        (StyleId::Admin, false),
        say(),
        Locale::english(),
        Arc::new(Gate(Arc::clone(&log))),
        Arc::new(input),
    );
    let mounted = View.mount(input(), ctx);
    let mut tree = layout_with(mounted.build(700.0, 400.0), 700.0, 400.0, STYLES);
    let mut pointer = Input::new();
    pointer.click(&mut tree, "tasks-locked");
    assert_eq!(
        *log.lock().unwrap(),
        Vec::<String>::new(),
        "a locked line fires nothing"
    );
    let tree = layout_with(mounted.build(700.0, 400.0), 700.0, 400.0, STYLES);
    assert!(
        tree.query_by_id("locked-reason").is_some(),
        "the reason is drawn at the locked line"
    );
    assert!(tree.query_by_id("a-reason").is_none());
}
