//! The menu of a card: when the host has lines for the record, a right click on the card asks the host's menu (`BoardBench::host_menu`)
//! with the key of the card and the id of its element, and the board's own menu stays closed; a card the host has no lines for keeps
//! the board's own menu.
//!
//! Mutants (each makes a test here fail): the card tells the board's menu first (`a_right_click_asks_the_host_menu_first`); the hook's
//! answer `true` is ignored (`the_board_menu_stays_closed_when_the_host_opened_its_own`).
#![allow(clippy::pedantic)]

mod board_common;

use std::sync::{Arc, Mutex};

use board_common::{Rig, sample};
use fs_components_kanban::{BoardBench, Labels};

type Log = Arc<Mutex<Vec<String>>>;

fn bench(opened: bool, log: &Log, own: &Log) -> BoardBench {
    let b = sample();
    let (host, mine) = (Arc::clone(log), Arc::clone(own));
    BoardBench::new(Arc::new(b.clone()), Labels::default())
        .events(Arc::new(b))
        .id("B")
        .host_menu(Arc::new(move |key, origin, _at| {
            host.lock().unwrap().push(format!("{key} {origin}"));
            opened
        }))
        .on_context(Arc::new(move |_target, _at, _ids| {
            mine.lock().unwrap().push("own".to_owned());
        }))
}

#[test]
fn a_right_click_asks_the_host_menu_first() {
    let (log, own) = (Log::default(), Log::default());
    let mut rig = Rig::new(bench(true, &log, &own), 1100.0, 640.0);
    rig.right_click("B-card-a");
    assert_eq!(*log.lock().unwrap(), ["a B-card-a".to_owned()]);
}

#[test]
fn the_board_menu_stays_closed_when_the_host_opened_its_own() {
    let (log, own) = (Log::default(), Log::default());
    let mut rig = Rig::new(bench(true, &log, &own), 1100.0, 640.0);
    rig.right_click("B-card-a");
    assert!(own.lock().unwrap().is_empty(), "{:?}", own.lock().unwrap());
}

#[test]
fn a_card_the_host_has_no_lines_for_keeps_the_board_menu() {
    let (log, own) = (Log::default(), Log::default());
    let mut rig = Rig::new(bench(false, &log, &own), 1100.0, 640.0);
    rig.right_click("B-card-a");
    assert_eq!(log.lock().unwrap().len(), 1, "the host was asked");
}
