//! `task-row` (the plan `TaskLine`): the slots `activate` and `menu` through the real window input: click, Enter, right click,
//! Shift+F10 and the menu key; a locked line does nothing and says why.
//!
//! Mutants (each must turn a test red):
//! - the click does not tell `activate`          -> `a_click_tells_activate`
//! - Enter does not tell `activate`              -> `enter_tells_activate_and_still_opens`
//! - the right click is not bound                -> `a_right_click_tells_menu_with_the_pointer`
//! - Shift+F10 or the menu key is not bound      -> `shift_f10_and_the_menu_key_tell_menu`
//! - a locked line still sends or opens          -> `a_locked_line_does_nothing_and_says_why`

mod common;

use std::sync::{Arc, Mutex};

use blinc_core::events::event_types::KEY_DOWN;
use common::{Input, frame, layout_with, serial};
use fs_components_widgets::answer::Reason;
use fs_components_widgets::plan::{Events, STYLES, TaskLine};
use fs_components_widgets::row_commands::RowEvents;

type Log = Arc<Mutex<Vec<String>>>;

struct Owner(Log);

impl RowEvents for Owner {
    fn activate(&self, key: &str) -> Result<(), Reason> {
        self.0.lock().unwrap().push(format!("activate {key}"));
        Ok(())
    }
    fn menu(&self, key: &str, at: (f32, f32)) -> Result<(), Reason> {
        let moved = at != (0.0, 0.0);
        self.0.lock().unwrap().push(format!("menu {key} {moved}"));
        Ok(())
    }
    fn refused(&self, key: &str, reason: &Reason) {
        self.0
            .lock()
            .unwrap()
            .push(format!("refused {key} {}", reason.code));
    }
}

fn events(log: &Log) -> Events {
    let opened = Arc::clone(log);
    Events {
        row: Some(Arc::new(Owner(Arc::clone(log)))),
        open: Some(Arc::new(move |k: &str| {
            opened.lock().unwrap().push(format!("open {k}"));
        })),
        ..Events::default()
    }
}

fn show(line: &TaskLine, ev: &Events) -> blinc_layout::prelude::RenderTree {
    layout_with(line.build("L", ev), 600.0, 80.0, STYLES)
}

fn seen(log: &Log) -> Vec<String> {
    log.lock().unwrap().clone()
}

#[test]
fn a_click_tells_activate() {
    let _g = serial();
    let log = Log::default();
    let mut tree = show(&TaskLine::new("t1", "Letter"), &events(&log));
    Input::new().click(&mut tree, "L-t1");
    assert_eq!(seen(&log), ["activate t1", "open t1"]);
}

#[test]
fn enter_tells_activate_and_still_opens() {
    let _g = serial();
    let log = Log::default();
    let mut tree = show(&TaskLine::new("t1", "Letter"), &events(&log));
    let mut input = Input::new();
    assert!(input.tab_to(&mut tree, "L-t1-head"));
    input.key_event_to(&mut tree, "L-t1-head", KEY_DOWN, 13);
    frame(&mut tree, 600.0, 80.0);
    assert_eq!(seen(&log), ["activate t1", "open t1"]);
}

#[test]
fn a_right_click_tells_menu_with_the_pointer() {
    let _g = serial();
    let log = Log::default();
    let mut tree = show(&TaskLine::new("t1", "Letter"), &events(&log));
    Input::new().right_click(&mut tree, "L-t1");
    assert_eq!(seen(&log), ["menu t1 true"]);
}

#[test]
fn shift_f10_and_the_menu_key_tell_menu() {
    let _g = serial();
    let log = Log::default();
    let mut tree = show(&TaskLine::new("t1", "Letter"), &events(&log));
    let mut input = Input::new();
    assert!(input.tab_to(&mut tree, "L-t1-head"));
    input.press(&mut tree, 121, (true, false, false));
    input.press(&mut tree, 93, (false, false, false));
    frame(&mut tree, 600.0, 80.0);
    // the anchor comes from the window's selector (not there in this harness): the owner still hears `menu`; `below` is tested apart
    assert_eq!(seen(&log), ["menu t1 false", "menu t1 false"]);
}

#[test]
fn a_locked_line_does_nothing_and_says_why() {
    let _g = serial();
    let log = Log::default();
    let mut line = TaskLine::new("t1", "Letter");
    line.disabled = Some(Reason::new("task-locked", "Not now."));
    let mut tree = show(&line, &events(&log));
    let mut input = Input::new();
    assert!(input.tab_to(&mut tree, "L-t1-head"));
    input.key_event_to(&mut tree, "L-t1-head", KEY_DOWN, 13);
    input.click(&mut tree, "L-t1");
    input.right_click(&mut tree, "L-t1");
    frame(&mut tree, 600.0, 80.0);
    let log = seen(&log);
    assert!(
        log.iter().all(|l| l.starts_with("refused t1 task-locked")),
        "{log:?}"
    );
    assert_eq!(log.len(), 3, "{log:?}");
}

#[test]
fn space_does_not_tick_a_locked_line() {
    use fs_components_widgets::{Key, KeyEvent};
    let log = Log::default();
    let ticked = Arc::clone(&log);
    let ev = Events {
        tick: Some(Arc::new(move |k: &str| {
            ticked.lock().unwrap().push(format!("tick {k}"));
        })),
        ..Events::default()
    };
    let mut line = TaskLine::new("t1", "Letter");
    assert!(line.press(KeyEvent::new(Key::Space), &ev));
    assert_eq!(seen(&log), ["tick t1"]);
    line.disabled = Some(Reason::new("task-locked", "Not now."));
    assert!(line.press(KeyEvent::new(Key::Space), &ev));
    assert_eq!(
        seen(&log),
        ["tick t1"],
        "a locked line is not ticked by the keyboard either"
    );
}
