//! The settings button at the end of the window's head is a second view of the menu line `app.settings`: no line, no button; a free
//! line is a button that asks the program once; a locked line is the state "coming": the button is locked with the reason, and a press
//! runs nothing.
//!
//! Pattern: Integration tests of the real shell (see `head_common`) with fixed expected texts.
//!
//! Mutants (the tests turn red): the button is drawn without a line (`no_line_no_button`); the button reads `disabled` of the line
//! never (`a_locked_line_is_a_locked_button`); a press does not take `choose` (`a_press_on_the_locked_button_runs_nothing`,
//! `a_press_on_the_free_button_asks_the_program_once`).

#[path = "head_common/mod.rs"]
mod head_common;

use head_common::{BUTTON, Line, window};

const SIZE: (f32, f32) = (800.0, 400.0);

fn log(l: &head_common::Log) -> Vec<String> {
    l.lock().unwrap().clone()
}

#[test]
fn no_line_no_button() {
    let (h, _) = window(Line::Missing, SIZE);
    assert!(!h.has(BUTTON));
}

#[test]
fn a_free_line_is_a_button_with_a_name() {
    let (h, _) = window(Line::Free, SIZE);
    assert!(h.has(BUTTON));
    assert_eq!(h.attr(BUTTON, "role").as_deref(), Some("button"));
    assert_eq!(h.attr(BUTTON, "aria-label").as_deref(), Some("Settings"));
    assert_eq!(h.attr(BUTTON, "tabindex").as_deref(), Some("0"));
    assert_ne!(h.attr(BUTTON, "aria-disabled").as_deref(), Some("true"));
}

#[test]
fn a_press_on_the_free_button_asks_the_program_once() {
    let (mut h, seen) = window(Line::Free, SIZE);
    h.click(BUTTON);
    assert_eq!(log(&seen), ["app.settings"]);
}

#[test]
fn a_locked_line_is_a_locked_button() {
    let (h, _) = window(Line::Coming, SIZE);
    assert!(h.has(BUTTON));
    assert_eq!(h.attr(BUTTON, "aria-disabled").as_deref(), Some("true"));
    assert_eq!(h.attr(BUTTON, "aria-label").as_deref(), Some("Settings"));
    let said = h.attr(BUTTON, "aria-describedby").unwrap();
    assert!(said.starts_with(&format!("{BUTTON}-why")), "{said}");
}

#[test]
fn a_press_on_the_locked_button_runs_nothing_and_says_why() {
    let (mut h, seen) = window(Line::Coming, SIZE);
    h.click(BUTTON);
    h.settle();
    assert_eq!(log(&seen), Vec::<String>::new());
    assert!(
        h.has(&format!("{BUTTON}-why")),
        "the reason opens as a tooltip"
    );
}
