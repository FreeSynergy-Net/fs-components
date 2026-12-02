//! The slot at the right end of the window's head: the symbol button "Settings".
//!
//! Pattern: Adapter – a `MenuEntry` of the shell's menus becomes a symbol button; the button holds no state of its own, it is a
//! second view of the line `app.settings`: locked or free, the reason, the words and the way a press goes (`choose`) all come
//! from that line. No line, no button.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_components_commands::standard::{SETTINGS, standard_commands};
use fs_components_widgets::disabled::Why;
use fs_components_widgets::tooltip::Tooltip;
use fs_components_widgets::{Tone, icon_named_stroked};

use crate::menu::{Menu, MenuEntry};
use crate::menu_line::lock;

/// The element id of the button.
pub(crate) const BUTTON_ID: &str = "fs-app-head-settings";
/// The element id of the tooltip of a free button (a locked one says its reason as `{BUTTON_ID}-why`).
const TIP_ID: &str = "fs-app-head-settings-tip";
/// Pixels of the symbol in the button (the size of `head_face`).
const SYMBOL: f32 = 18.0;
/// The thinnest stroke of the symbol, as in `head_face`.
const STROKE: f32 = 1.8;

/// What a press on the button does.
pub(crate) type Press = Arc<dyn Fn() + Send + Sync>;

/// Pattern: Value object – what the button shows (name, symbol, reason), read once under the shell's lock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Head {
    /// The name of the line: the `aria-label` and the tooltip of a free button.
    pub(crate) name: String,
    /// The freedesktop name of the symbol.
    pub(crate) icon: Option<String>,
    /// The line is locked.
    pub(crate) locked: bool,
    /// Why the line is locked, in the words of the line; `None` for a locked line that says nothing.
    pub(crate) reason: Option<String>,
}

/// The button for the line `app.settings` of these menus; `None` when there is no such line (a program without settings has no
/// button). The symbol is the line's, else the one of the command in the catalog of the shell's commands.
pub(crate) fn settings_head(menus: &[Menu]) -> Option<Head> {
    let entry = menus
        .iter()
        .flat_map(Menu::all_entries)
        .find(|e| !e.separator && e.id == SETTINGS)?;
    Some(head_of(entry))
}

fn head_of(entry: &MenuEntry) -> Head {
    Head {
        name: entry.label.clone(),
        icon: entry.icon.clone().or_else(catalog_icon),
        locked: entry.disabled,
        reason: entry.reason.clone(),
    }
}

fn catalog_icon() -> Option<String> {
    standard_commands()
        .get(&SETTINGS.into())
        .and_then(|c| c.icon.clone())
}

/// The slot: a group (`aria-label` = `group`) at the end of the head, with the button in it. A free button runs `press`; a locked one
/// runs it too (the shell refuses a locked line and says why) and opens its reason as a tooltip.
pub(crate) fn head_slot(head: &Head, group: &str, press: &Press) -> Div {
    div()
        .class("fs-app-bar-end")
        .attr("role", "group")
        .attr("aria-label", group)
        .flex_row()
        .items_center()
        .flex_shrink_0()
        .child(button(head, press))
}

fn button(head: &Head, press: &Press) -> Div {
    let face = face(head);
    let press = Arc::clone(press);
    if head.locked {
        let why = head
            .reason
            .as_ref()
            .map_or(Why::Unsupported, |r| Why::Now(r.clone()));
        return lock(face, BUTTON_ID, false, Some(why), move || press());
    }
    Tooltip::new(&head.name).id(TIP_ID).attach(
        face.attr("tabindex", "0")
            .cursor_pointer()
            .on_click(move |_| press()),
    )
}

/// The look: the round symbol button of the head bar (class `fs-head-button`), the symbol drawn by name.
fn face(head: &Head) -> Div {
    let mut face = div()
        .id(BUTTON_ID)
        .class("fs-head-button")
        .flex_row()
        .attr("role", "button")
        .attr("aria-label", head.name.as_str());
    if let Some(name) = head.icon.as_deref() {
        face = face.child(icon_named_stroked(name, SYMBOL, Tone::Normal, Some(STROKE)));
    }
    face
}
