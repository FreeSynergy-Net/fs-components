//! Tests of `BlincOverlays` (a child module: it sees the private parts it checks).
//!
//! Pattern: Facade (one named call over the test setup of `BlincOverlays`, a child module so it sees the private parts it checks).

use fs_components_form::form_write::WriteRefused;

use super::*;

fn overlays() -> BlincOverlays {
    BlincOverlays::new(Arc::new(|key: &str| match key {
        "menu.refused.not-yours" => "Only the owner may delete".to_owned(),
        other => other.to_owned(),
    }))
}

#[test]
fn a_line_that_asks_for_fields_ends_in_an_ellipsis_and_a_plain_one_does_not() {
    let mut edit = MenuLine::plain("task.edit".to_owned());
    edit.label = "Edit".to_owned();
    let edit = edit.asking(Asks::Fields);
    let mut done = MenuLine::plain("task.done".to_owned());
    done.label = "Mark done".to_owned();
    assert_eq!(overlays().entry(&edit).label, "Edit\u{2026}");
    assert_eq!(overlays().entry(&done).label, "Mark done");
}

#[test]
fn the_reason_of_a_locked_line_is_the_said_sentence_not_the_code() {
    let line = MenuLine::plain("task.delete".to_owned()).locked(WriteRefused::new("not-yours"));
    let entry = overlays().entry(&line);
    assert!(entry.disabled);
    assert_eq!(entry.reason.as_deref(), Some("Only the owner may delete"));
    // a code the host's words do not know is said as the code (never empty)
    let unknown = MenuLine::plain("x".to_owned()).locked(WriteRefused::new("odd"));
    assert_eq!(overlays().entry(&unknown).reason.as_deref(), Some("odd"));
}

#[test]
fn ask_without_dialogs_is_said_and_answered_not_silent() {
    let cancelled = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = cancelled.clone();
    let req = AskRequest {
        origin: "row-1".to_owned(),
        ask: fs_components_form::ask::CommandAsk {
            title: "Edit".to_owned(),
            items: Vec::new(),
            confirm: None,
        },
        on_submit: Arc::new(|_| Ok(())),
        on_cancel: Arc::new(move || flag.store(true, std::sync::atomic::Ordering::SeqCst)),
    };
    let o = overlays();
    assert_eq!(o.toast_count(), 0);
    o.ask(req);
    assert_eq!(o.toast_count(), 1, "an error toast is shown");
    assert!(
        cancelled.load(std::sync::atomic::Ordering::SeqCst),
        "the asker is answered"
    );
}
