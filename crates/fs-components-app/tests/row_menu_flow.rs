//! The way of a menu line of a record row through the real window: right click -> menu of the host's lines -> the chosen line asks
//! first (a dialog with the values of the record, or a confirmation) -> the gesture runs `answered` with the values. A refusal keeps the
//! dialog open; a command the host can take back runs at once and a toast offers "Undo"; a locked line never runs. The host is a fake
//! `FormWrite` (menu_lines, ask_of, fire); no real host is involved.
//!
//! Pattern: Integration tests over Blinc's tree, router and overlay stack as the window drives them (see `menu_common`).
//!
//! Mutants (each makes a test here red): the dialog is skipped (`edit_asks_first_with_the_values_of_the_record_and_fires_answered`);
//! the refusal closes the dialog (`a_refusal_keeps_the_dialog_open`); a delete without revert runs without the question
//! (`delete_without_revert_asks_for_a_confirmation`); the toast is not pushed (`delete_with_revert_runs_at_once_and_a_toast_says_undo`);
//! a locked line runs (`a_locked_line_never_runs`).

#![allow(clippy::assert_is_empty, clippy::doc_markdown)]

#[path = "row_common/mod.rs"]
mod row_common;

use row_common::rig;

#[test]
fn edit_asks_first_with_the_values_of_the_record_and_fires_answered() {
    let mut r = rig("t1");
    r.open_menu();
    assert!(
        r.h.has("fs-app-menu-entry-task.edit"),
        "the host's lines are the menu"
    );
    r.h.click("fs-app-menu-entry-task.edit");
    r.h.settle();
    assert!(r.h.has("ask-ok"), "the dialog opens");
    assert!(
        r.logged().is_empty(),
        "nothing runs before the reader answers"
    );
    r.type_into("ask-f-title-0", "!"); // only a changed field is sent
    r.h.click("ask-ok");
    r.h.settle();
    let log = r.logged();
    assert_eq!(log.len(), 1, "{log:?}");
    assert!(log[0].starts_with("task.edit t1 answered=true"), "{log:?}");
    assert!(
        log[0].contains("\"title\""),
        "the prefilled value is sent: {log:?}"
    );
    assert!(!r.h.has("ask-ok"), "the dialog is done");
}

#[test]
fn a_refusal_keeps_the_dialog_open() {
    let mut r = rig("t1");
    r.open_menu();
    r.h.click("fs-app-menu-entry-task.edit");
    r.h.settle();
    r.type_into("ask-f-title-0", "!");
    *r.host.refuse.lock().unwrap() = true;
    r.h.click("ask-ok");
    r.h.settle();
    assert!(r.h.has("ask-ok"), "the dialog stays");
    // `WriteRefused::at_field`: the reason stands at the field the host named (M8: `refused_at` ignores the parameter `field` -> red)
    assert!(
        r.h.has("ask-f-title-problem"),
        "the reason is at the title field"
    );
    assert!(r.logged().is_empty());
    *r.host.refuse.lock().unwrap() = false;
    r.h.click("ask-ok");
    r.h.settle();
    assert_eq!(r.logged().len(), 1, "the second try runs");
}

#[test]
fn delete_without_revert_asks_for_a_confirmation() {
    let mut r = rig("t1");
    r.open_menu();
    r.h.click("fs-app-menu-entry-task.delete");
    r.h.settle();
    assert!(r.logged().is_empty(), "the question comes first");
    assert!(r.h.has("ask-ok"));
    r.h.click("ask-ok");
    r.h.settle();
    assert_eq!(r.logged(), ["task.delete t1 answered=true []"]);
}

#[test]
fn delete_with_revert_runs_at_once_and_a_toast_says_undo() {
    let mut r = rig("t2");
    r.open_menu();
    r.h.click("fs-app-menu-entry-task.delete");
    r.h.frame();
    assert_eq!(r.logged(), ["task.delete t2 answered=false []"]);
    assert!(!r.h.has("ask-ok"), "no question when it can be taken back");
    r.h.frame();
    r.h.frame();
    assert!(r.h.has("toasts"), "the toast is there");
    r.h.click("toasts-1-action");
    assert_eq!(*r.undone.lock().unwrap(), 1, "Undo runs the host's undo");
}

#[test]
fn a_locked_line_never_runs() {
    let mut r = rig("t3");
    r.open_menu();
    r.h.click("fs-app-menu-entry-task.delete");
    r.h.settle();
    assert!(r.logged().is_empty());
    assert!(!r.h.has("ask-ok"));
    assert_eq!(
        r.h.attr("fs-app-menu-entry-task.delete", "aria-disabled")
            .as_deref(),
        Some("true")
    );
}

#[test]
fn the_focus_goes_back_to_the_row() {
    let mut r = rig("t1");
    r.open_menu();
    r.h.click("fs-app-menu-entry-task.edit");
    r.h.settle();
    r.h.click("ask-ok");
    r.h.settle();
    // the menu gives it back when it closes, the dialog when it is done: the row, twice, nothing else
    assert_eq!(*r.focused.lock().unwrap(), ["row-t1", "row-t1"]);
}
