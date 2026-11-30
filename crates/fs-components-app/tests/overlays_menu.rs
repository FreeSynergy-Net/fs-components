//! `BlincOverlays::open_menu`: the lines of a `MenuRequest` in the real shell, a chosen line reports its entry, a locked line shows
//! its reason and never runs, Escape and a press outside close without a report, the focus goes back to the opener, a second menu
//! replaces the first. The real view, no pixels.
//!
//! Pattern: Integration tests over Blinc's tree, router and overlay stack as the window drives them (see `menu_common`).
//!
//! Mutants (each makes a test here red; the words are in the unit tests of `src/overlays.rs`: no "..." at a line with fields, the reason
//! as the code and not the said sentence): a locked line runs (`a_locked_line_shows_its_reason_and_never_runs`); the reader is told
//! before the menu is closed (`a_chosen_line_closes_the_menu_and_reports_the_entry`); the focus is not given back
//! (`the_focus_goes_back_to_the_opener_on_every_way_out`); `at` is ignored (`it_opens_at_the_point_of_the_request`); the old menu
//! stays (`a_second_menu_replaces_the_first`).

#[path = "context_common/mod.rs"]
mod context_common;
#[path = "menu_common/mod.rs"]
mod menu_common;

use std::sync::{Arc, Mutex};

use context_common::rig;
use fs_components_app::{BlincOverlays, OVERLAY_MENU_PANEL_ID as PANEL};
use fs_components_form::form_write::WriteRefused;
use fs_components_form::menu::{Asks, MenuLine};
use fs_components_form::overlays::{MenuRequest, Overlays};
use menu_common::{DOWN, ENTER, ESCAPE, TAB};

const ORIGIN: &str = "fs-app-menus";

fn overlays() -> BlincOverlays {
    BlincOverlays::new(Arc::new(|key: &str| match key {
        "menu.refused.not-yours" => "Only the owner may delete".to_owned(),
        other => other.to_owned(),
    }))
}

fn lines() -> Vec<MenuLine> {
    let line = |entry: &str, label: &str| {
        let mut l = MenuLine::plain(entry.to_owned());
        label.clone_into(&mut l.label);
        l
    };
    vec![
        line("task.edit", "Edit").asking(Asks::Fields),
        line("task.done", "Mark done"),
        line("task.delete", "Delete")
            .locked(WriteRefused::new("not-yours"))
            .asking(Asks::Confirm { danger: true }),
    ]
}

fn request(at: (f32, f32), chosen: &Arc<Mutex<Vec<String>>>) -> MenuRequest {
    let seen = Arc::clone(chosen);
    MenuRequest {
        origin: ORIGIN.to_owned(),
        at,
        lines: lines(),
        on_choose: Arc::new(move |entry| seen.lock().unwrap().push(entry.to_owned())),
    }
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.5
}

#[test]
fn it_opens_at_the_point_of_the_request() {
    let mut r = rig(800.0, 500.0);
    let (ov, chosen) = (overlays(), Arc::new(Mutex::new(Vec::new())));
    ov.open_menu(request((300.0, 200.0), &chosen));
    r.h.frame();
    let (left, top, wide, high) = r.h.bounds(PANEL);
    assert!(
        near(left, 300.0) && near(top, 200.0),
        "panel at {left},{top}"
    );
    assert!(left + wide <= 800.0 && top + high <= 500.0);
    assert!(ov.is_open());
    // Both lines are there (the words, with and without the closing "...", are checked in the unit tests of `overlays.rs`).
    assert!(r.h.has("fs-app-menu-entry-task.edit") && r.h.has("fs-app-menu-entry-task.done"));
}

#[test]
fn near_the_edge_it_stays_inside_the_window() {
    let mut r = rig(800.0, 500.0);
    let (ov, chosen) = (overlays(), Arc::new(Mutex::new(Vec::new())));
    ov.open_menu(request((790.0, 490.0), &chosen));
    r.h.frame();
    let (left, top, wide, high) = r.h.bounds(PANEL);
    assert!(
        left >= 0.0 && top >= 0.0 && left + wide <= 801.5 && top + high <= 501.5,
        "{left},{top},{wide},{high}"
    );
}

#[test]
fn a_chosen_line_closes_the_menu_and_reports_the_entry() {
    let mut r = rig(800.0, 500.0);
    let (ov, chosen) = (overlays(), Arc::new(Mutex::new(Vec::new())));
    ov.open_menu(request((200.0, 100.0), &chosen));
    r.h.frame();
    r.h.click("fs-app-menu-entry-task.done");
    assert_eq!(*chosen.lock().unwrap(), ["task.done"]);
    assert!(!ov.is_open());
    r.h.settle();
    assert!(!r.h.has(PANEL));
}

#[test]
fn a_locked_line_shows_its_reason_and_never_runs() {
    let mut r = rig(800.0, 500.0);
    let (ov, chosen) = (overlays(), Arc::new(Mutex::new(Vec::new())));
    ov.open_menu(request((200.0, 100.0), &chosen));
    r.h.frame();
    r.h.click("fs-app-menu-entry-task.delete");
    assert!(chosen.lock().unwrap().is_empty());
    assert!(ov.is_open(), "the menu stays");
    assert_eq!(
        r.h.attr("fs-app-menu-entry-task.delete", "aria-disabled")
            .as_deref(),
        Some("true")
    );
    // the reason is the tooltip of the line, reachable by the keyboard too (`aria-describedby` names the bubble)
    assert!(
        r.h.has("fs-app-menu-entry-task.delete-why-bubble"),
        "the reason is there"
    );
}

#[test]
fn keys_walk_the_lines_and_enter_chooses() {
    let mut r = rig(800.0, 500.0);
    let (ov, chosen) = (overlays(), Arc::new(Mutex::new(Vec::new())));
    ov.open_menu(request((200.0, 100.0), &chosen));
    r.h.frame();
    r.h.key(TAB);
    r.h.key(DOWN);
    r.h.key(ENTER);
    r.h.settle();
    assert_eq!(
        chosen.lock().unwrap().len(),
        1,
        "one line was chosen by the keys"
    );
}

#[test]
fn escape_and_a_press_outside_close_without_a_report() {
    for way in ["escape", "outside"] {
        let mut r = rig(800.0, 500.0);
        let (ov, chosen) = (overlays(), Arc::new(Mutex::new(Vec::new())));
        ov.open_menu(request((200.0, 100.0), &chosen));
        r.h.frame();
        if way == "escape" {
            r.h.key(ESCAPE);
        } else {
            r.h.press_at((700.0, 450.0));
        }
        r.h.settle();
        assert!(!ov.is_open(), "{way}");
        assert!(!r.h.has(PANEL), "{way}");
        assert!(chosen.lock().unwrap().is_empty(), "{way}");
    }
}

#[test]
fn the_focus_goes_back_to_the_opener_on_every_way_out() {
    for way in ["line", "escape", "outside"] {
        let mut r = rig(800.0, 500.0);
        let given = Arc::new(Mutex::new(Vec::<String>::new()));
        let record = Arc::clone(&given);
        let ov = overlays().with_focus(Arc::new(move |id| {
            record.lock().unwrap().push(id.to_owned());
        }));
        let chosen = Arc::new(Mutex::new(Vec::new()));
        ov.open_menu(request((200.0, 100.0), &chosen));
        r.h.frame();
        match way {
            "line" => r.h.click("fs-app-menu-entry-task.done"),
            "escape" => r.h.key(ESCAPE),
            _ => r.h.press_at((700.0, 450.0)),
        }
        r.h.settle();
        assert_eq!(
            *given.lock().unwrap(),
            [ORIGIN],
            "{way}: the opener gets the focus once"
        );
    }
}

#[test]
fn a_second_menu_replaces_the_first() {
    let mut r = rig(800.0, 500.0);
    let (ov, chosen) = (overlays(), Arc::new(Mutex::new(Vec::new())));
    ov.open_menu(request((200.0, 100.0), &chosen));
    r.h.frame();
    ov.open_menu(request((400.0, 120.0), &chosen));
    r.h.settle();
    let (x, y, ..) = r.h.bounds(PANEL);
    assert!(
        near(x, 400.0) && near(y, 120.0),
        "the new one stands at {x},{y}"
    );
}
