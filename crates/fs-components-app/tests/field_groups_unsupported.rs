//! A field that cannot be changed yet is its value wrapped by `Disabled::wrap`: `aria-disabled`, `data-state="unsupported"`, a tab stop,
//! the reason in a tooltip, and no sentence under it. A field locked for another reason keeps its sentence and takes no wrap.
//!
//! Tests: layout and input like a window (the harness of the menus); the fixture is `ask_common::not_yet`.

#[path = "ask_common/mod.rs"]
mod ask_common;

use ask_common::{not_yet, rig};
use fs_components_styles::StyleId;

const SIZE: (f32, f32) = (700.0, 500.0);

#[test]
fn an_unsupported_field_is_a_disabled_value_with_its_reason_in_a_tooltip() {
    let r = rig(not_yet(), StyleId::Admin, false, SIZE);
    let id = "ask-g0-f-theme-value";
    assert!(r.h.has(id), "the value is drawn");
    assert_eq!(r.h.attr(id, "aria-disabled").as_deref(), Some("true"));
    assert_eq!(r.h.attr(id, "data-state").as_deref(), Some("unsupported"));
    assert_eq!(
        r.h.attr(id, "tabindex").as_deref(),
        Some("0"),
        "a tab stop stays"
    );
    assert_eq!(
        r.h.attr(id, "aria-labelledby").as_deref(),
        Some("ask-g0-f-theme-label")
    );
    assert_eq!(
        r.h.attr(id, "aria-describedby").as_deref(),
        Some("ask-g0-f-theme-value-why-bubble")
    );
    assert!(
        !r.h.has("ask-g0-f-theme-problem"),
        "no sentence under the field"
    );
}

#[test]
fn a_press_opens_the_tooltip_and_changes_nothing() {
    let mut r = rig(not_yet(), StyleId::Admin, false, SIZE);
    r.h.press_at(r.h.centre("ask-g0-f-theme-value"));
    r.h.frame();
    assert_eq!(
        r.h.attr("ask-g0-f-theme-value-why-bubble", "role")
            .as_deref(),
        Some("tooltip")
    );
    r.h.click("ask-ok");
    assert!(r.submitted().iter().all(Vec::is_empty), "nothing is sent");
}

#[test]
fn a_field_locked_for_another_reason_keeps_its_sentence_and_takes_no_wrap() {
    let r = rig(not_yet(), StyleId::Admin, false, SIZE);
    assert!(
        r.h.has("ask-g0-f-account-problem"),
        "the reason is a sentence"
    );
    assert_eq!(r.h.attr("ask-g0-f-account-value", "aria-disabled"), None);
    assert!(!r.h.has("ask-g0-f-account-value-why-bubble"));
}
