//! `RowCommands`: the two words of a record row (`activate`, `menu`) and what stops them.
//!
//! Tests: the pure table, no window. A fake owner records what it was told.
//!
//! Mutants (each must turn a test red):
//! - Enter sends nothing                         -> `a_click_and_enter_tell_the_owner_activate`
//! - the menu key or Shift+F10 sends nothing     -> `the_menu_keys_and_a_right_click_tell_the_owner_menu`
//! - a locked row still sends                    -> `a_locked_row_sends_nothing_and_says_why`
//! - `allowed` is not asked                      -> `an_owner_that_does_not_allow_it_gets_no_call_and_the_row_says_why`
//! - Ctrl+Enter counts as Enter                  -> `other_keys_are_not_the_rows`

use std::sync::{Arc, Mutex};

use fs_components_widgets::answer::Reason;
use fs_components_widgets::row_commands::{Outcome, RowCommands, RowEvents};
use fs_components_widgets::{Key, KeyEvent};

#[derive(Default)]
struct Owner {
    log: Mutex<Vec<String>>,
    deny: Mutex<Option<Reason>>,
}

impl RowEvents for Owner {
    fn allowed(&self, _trigger: &str, _key: &str) -> Result<(), Reason> {
        self.deny.lock().unwrap().clone().map_or(Ok(()), Err)
    }
    fn activate(&self, key: &str) -> Result<(), Reason> {
        self.log.lock().unwrap().push(format!("activate {key}"));
        Ok(())
    }
    fn menu(&self, key: &str, at: (f32, f32)) -> Result<(), Reason> {
        self.log.lock().unwrap().push(format!("menu {key} {at:?}"));
        Ok(())
    }
    fn refused(&self, key: &str, reason: &Reason) {
        self.log
            .lock()
            .unwrap()
            .push(format!("refused {key} {}", reason.code));
    }
}

fn row(owner: &Arc<Owner>) -> RowCommands {
    RowCommands::new("r1", "k1", owner.clone())
}

fn log(owner: &Owner) -> Vec<String> {
    owner.log.lock().unwrap().clone()
}

fn shift(key: Key) -> KeyEvent {
    let mut e = KeyEvent::new(key);
    e.shift = true;
    e
}

#[test]
fn a_click_and_enter_tell_the_owner_activate() {
    let owner = Arc::new(Owner::default());
    let r = row(&owner);
    assert_eq!(r.activate(), Outcome::Activated);
    assert_eq!(r.key_press(&KeyEvent::new(Key::Enter)), Outcome::Activated);
    assert_eq!(log(&owner), ["activate k1", "activate k1"]);
}

#[test]
fn the_menu_keys_and_a_right_click_tell_the_owner_menu() {
    let owner = Arc::new(Owner::default());
    let r = row(&owner);
    assert_eq!(r.menu_at((3.0, 4.0)), Outcome::Menu);
    assert_eq!(r.key_press(&shift(Key::Other(121))), Outcome::Menu);
    assert_eq!(r.key_press(&KeyEvent::new(Key::Other(93))), Outcome::Menu);
    // not laid out: the anchor is the origin, never a stale point
    assert_eq!(
        log(&owner),
        [
            "menu k1 (3.0, 4.0)",
            "menu k1 (0.0, 0.0)",
            "menu k1 (0.0, 0.0)"
        ]
    );
}

#[test]
fn a_locked_row_sends_nothing_and_says_why() {
    let owner = Arc::new(Owner::default());
    let r = row(&owner).locked(Some(Reason::new("row-locked", "Locked.")));
    let why = Outcome::Refused(Reason::new("row-locked", "Locked."));
    assert_eq!(r.activate(), why);
    assert_eq!(r.menu_at((1.0, 1.0)), why);
    assert_eq!(r.key_press(&KeyEvent::new(Key::Enter)), why);
    assert_eq!(log(&owner), ["refused k1 row-locked"; 3]);
}

#[test]
fn an_owner_that_does_not_allow_it_gets_no_call_and_the_row_says_why() {
    let owner = Arc::new(Owner::default());
    *owner.deny.lock().unwrap() = Some(Reason::new("no-right", "No right."));
    let r = row(&owner);
    assert!(matches!(r.activate(), Outcome::Refused(_)));
    assert_eq!(log(&owner), ["refused k1 no-right"]);
}

#[test]
fn other_keys_are_not_the_rows() {
    let owner = Arc::new(Owner::default());
    let r = row(&owner);
    for e in [
        KeyEvent::new(Key::Space),
        KeyEvent::new(Key::Down),
        KeyEvent::new(Key::Escape),
    ] {
        assert_eq!(r.key_press(&e), Outcome::Nothing);
    }
    let mut ctrl = KeyEvent::new(Key::Enter);
    ctrl.ctrl = true;
    assert_eq!(r.key_press(&ctrl), Outcome::Nothing);
    assert_eq!(log(&owner), Vec::<String>::new());
}

#[test]
fn a_menu_by_key_hangs_under_the_left_edge_of_the_row() {
    assert_eq!(
        fs_components_widgets::row_commands::below(10.0, 20.0, 30.0),
        (10.0, 50.0)
    );
}

// ---- the adapter on the write port --------------------------------------------------------------------------------------

use fs_components_core::form_write::{FormWrite, Gesture, WriteArg, WriteDone, WriteRefused};
use fs_components_widgets::row_commands::FireRow;

/// A host that records the gestures; the record `locked` may fire nothing.
#[derive(Default)]
struct Host(Mutex<Vec<String>>);

impl FormWrite for Host {
    fn can(&self, _c: &str, _r: Option<&str>) -> bool {
        true
    }
    fn send(&self, _c: &str, _r: Option<&str>, _a: &[WriteArg]) -> Result<WriteDone, WriteRefused> {
        Err(WriteRefused::new("unsupported"))
    }
    fn may_fire(&self, _g: Gesture<'_>, record: Option<&str>) -> Result<(), WriteRefused> {
        if record == Some("locked") {
            Err(WriteRefused::new("no-right"))
        } else {
            Ok(())
        }
    }
    fn fire(
        &self,
        g: Gesture<'_>,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        assert!(
            args.is_empty(),
            "the slots activate and menu have no arguments"
        );
        self.0
            .lock()
            .unwrap()
            .push(format!("{} {}", g.trigger, record.unwrap_or("-")));
        Ok(WriteDone::default())
    }
}

#[test]
fn the_rows_activate_becomes_the_gesture_of_the_record() {
    let host = Arc::new(Host::default());
    let events = Arc::new(FireRow::new(
        host.clone(),
        Arc::new(|c: &str| format!("said {c}")),
    ));
    let r = RowCommands::new("r", "t-7", events.clone());
    assert_eq!(r.activate(), Outcome::Activated);
    assert_eq!(r.menu_at((1.0, 2.0)), Outcome::Menu);
    // `menu` fires nothing by itself (no entry): the lines and the opener are `row_gate.rs`
    assert_eq!(*host.0.lock().unwrap(), ["activate t-7"]);
    // a record the host does not let fire: nothing is fired, the reason is the host's code in the reader's words
    let locked = RowCommands::new("r", "locked", events);
    assert_eq!(
        locked.activate(),
        Outcome::Refused(Reason::new("no-right", "said no-right"))
    );
    assert_eq!(host.0.lock().unwrap().len(), 1);
}

#[test]
fn a_place_that_binds_no_action_is_no_refusal() {
    // `NoWrite` fires nothing and answers `gesture-unbound`: the row has nothing to do, it does not complain
    let events = Arc::new(FireRow::new(
        Arc::new(fs_components_core::form_write::NoWrite),
        Arc::new(|c: &str| c.to_owned()),
    ));
    let r = RowCommands::new("r", "k", events);
    assert_eq!(r.activate(), Outcome::Activated);
}
