//! The view of the block `field-groups` over the five settings of the starter: four titled groups, every field not yet changeable
//! (a tab stop with the tooltip), the one the module locked says why in a sentence, nothing is sent.
//!
//! Tests: layout and input like a window (the harness of the menus); the records are `field_groups_common::settings`.

#[path = "field_groups_common/mod.rs"]
mod field_groups_common;

use field_groups_common::menu_common::TAB;
use field_groups_common::window;
use fs_components_styles::StyleId;

const SIZE: (f32, f32) = (700.0, 700.0);

#[test]
fn the_widget_is_the_one_of_the_contract() {
    assert_eq!(fs_components_app::FIELD_GROUPS_WIDGET, "FieldGroups");
}

#[test]
fn four_groups_with_their_titles_and_the_five_fields() {
    let h = window(StyleId::Admin, false, SIZE);
    for g in 0..4 {
        let id = format!("ask-g{g}");
        assert!(h.has(&id) && h.has(&format!("{id}-title")), "group {g}");
        assert_eq!(h.attr(&id, "role").as_deref(), Some("group"));
    }
    assert!(!h.has("ask-g4"), "no fifth group");
    for key in [
        "mcp.enabled",
        "look.theme",
        "look.zoom",
        "open.when-open",
        "rpc.ask",
    ] {
        assert!(
            (0..4).any(|g| h.has(&format!("ask-g{g}-f-{key}-label"))),
            "{key}"
        );
    }
}

#[test]
fn an_unchangeable_field_is_a_tab_stop_with_the_tooltip_and_the_locked_one_has_its_sentence() {
    let h = window(StyleId::Admin, false, SIZE);
    let value = "ask-g1-f-look.theme-value";
    assert_eq!(h.attr(value, "aria-disabled").as_deref(), Some("true"));
    assert_eq!(h.attr(value, "data-state").as_deref(), Some("unsupported"));
    assert!(
        !h.has("ask-g1-f-look.theme-problem"),
        "no sentence under it"
    );
    assert!(
        h.has("ask-g0-f-mcp.enabled-problem"),
        "the lock of the module says why"
    );
    assert_eq!(h.attr("ask-g0-f-mcp.enabled-value", "aria-disabled"), None);
}

#[test]
fn the_keyboard_reaches_the_first_value_and_its_focus_opens_the_reason() {
    let mut h = window(StyleId::Admin, false, SIZE);
    h.key(TAB);
    h.send_focus_event();
    h.frame();
    let focused = (0..4)
        .flat_map(|g| {
            ["look.theme", "look.zoom", "open.when-open", "rpc.ask"]
                .map(|k| format!("ask-g{g}-f-{k}-value"))
        })
        .find(|id| h.has(id) && h.focused(id));
    let id = focused.expect("a not yet changeable value has the keyboard");
    assert_eq!(
        h.attr(&format!("{id}-why-bubble"), "role").as_deref(),
        Some("tooltip"),
        "the focus opens the reason"
    );
}
