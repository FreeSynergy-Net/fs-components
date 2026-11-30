//! The Blinc side of the port `Overlays` of `fs-components-form`: the menus (and later the dialogs and toasts) of one window.
//!
//! Pattern: Mediator (at most one overlay of this window is open: a new menu closes the old one first; the mediator is the one place
//! that knows which) + Adapter (a [`MenuLine`] to a [`MenuEntry`], the panel of `menu_view` is the same as the context menu's).
//! A locked line is drawn with its reason and never runs. The focus goes back to the element that opened the menu, on every way out
//! (a line, Escape, a press outside), before the chosen line is reported, so a dialog the line opens keeps the focus it takes.
//! Keys inside the panel (arrows, Enter, Escape) are Blinc's own, by the roles of the lines. Dialogs and toasts follow (A3).

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use blinc_layout::click_outside;
use blinc_layout::overlay_state::overlay_stack;
use blinc_layout::selector::query;
use blinc_layout::widgets::overlay_stack::{OverlayBuilder, OverlayHandle};
use fs_components_form::form_view::said_or;
use fs_components_form::menu::{Asks, MenuLine};
use fs_components_form::overlays::{AskRequest, MenuRequest, Overlays};
use fs_components_widgets::dropdown::place_at_point;

use crate::context_size::{estimate_height, panel_width};
use crate::menu::MenuEntry;
use crate::menu_view::{Callbacks, Look, one_panel};

/// The element id of the panel of a menu opened through the port.
pub const PANEL_ID: &str = "fs-app-overlay-menu-panel";
/// The key of the registration for a press outside.
const OUTSIDE_KEY: &str = "fs-app-overlay-menu-outside";
/// The menu the lines report (none of the title bar's menus).
const INDEX: usize = usize::MAX;

/// What the window keeps of the open overlay.
#[derive(Default)]
struct Open {
    raw: Option<u64>,
    origin: String,
}

/// The overlays of one window. Clones share the one open overlay.
#[derive(Clone)]
pub struct BlincOverlays {
    open: Arc<Mutex<Open>>,
    say: Arc<dyn Fn(&str) -> String + Send + Sync>,
    focus: Arc<dyn Fn(&str) + Send + Sync>,
}

fn held(open: &Mutex<Open>) -> MutexGuard<'_, Open> {
    open.lock().unwrap_or_else(PoisonError::into_inner)
}

impl BlincOverlays {
    /// Overlays that say their words through `say` (a translation key in, the sentence out; a missing key comes back as itself).
    /// The reason of a locked line is the key `menu.refused.<code>`, else the code.
    pub fn new(say: Arc<dyn Fn(&str) -> String + Send + Sync>) -> Self {
        Self {
            open: Arc::default(),
            say,
            focus: Arc::new(focus),
        }
    }

    /// The same overlays that give the focus back through `focus` (the id of the opener in, Dependency Injection: a test records it).
    #[must_use]
    pub fn with_focus(mut self, focus: Arc<dyn Fn(&str) + Send + Sync>) -> Self {
        self.focus = focus;
        self
    }

    /// Is a menu of this window open?
    pub fn is_open(&self) -> bool {
        held(&self.open).raw.is_some()
    }

    /// Close the open overlay, if any, and give the focus back to the element that opened it.
    pub fn close(&self) {
        let (raw, origin) = {
            let mut open = held(&self.open);
            (open.raw.take(), std::mem::take(&mut open.origin))
        };
        click_outside::unregister_click_outside(OUTSIDE_KEY);
        if let Some(raw) = raw {
            OverlayHandle::from_raw(raw).close();
            (self.focus)(&origin);
        }
    }

    /// The line as a menu entry: "..." after the word where the line asks for fields, locked with the said reason.
    fn entry(&self, line: &MenuLine) -> MenuEntry {
        let label = if line.asks == Asks::Fields {
            format!("{}\u{2026}", line.label)
        } else {
            line.label.clone()
        };
        let entry = MenuEntry::new(line.entry.as_str(), label);
        match &line.locked {
            Some(refused) => {
                let key = format!("menu.refused.{}", refused.code);
                entry.disabled_because(said_or((self.say)(&key), &key, &refused.code))
            }
            None => entry,
        }
    }
}

fn focus(origin: &str) {
    if let Some(handle) = query(origin) {
        handle.focus();
    }
}

impl Overlays for BlincOverlays {
    fn open_menu(&self, req: MenuRequest) {
        self.close();
        let entries: Vec<MenuEntry> = req.lines.iter().map(|l| self.entry(l)).collect();
        if entries.is_empty() {
            return;
        }
        let (window_w, window_h) = overlay_stack().lock().map_or((0.0, 0.0), |s| s.viewport());
        let width = panel_width(&entries, window_w);
        let placed = place_at_point(
            req.at,
            (width, estimate_height(&entries)),
            (window_w, window_h),
        );
        let raw = overlay_stack()
            .lock()
            .map_or(0, |stack| stack.peek_next_handle_id());
        let (choose_from, close_from) = (self.clone(), self.clone());
        let locked: Vec<String> = entries
            .iter()
            .filter(|e| e.disabled)
            .map(|e| e.id.clone())
            .collect();
        let on_choose = Arc::clone(&req.on_choose);
        let calls = Callbacks {
            choose: Arc::new(move |_, id| {
                if locked.iter().any(|l| l == id) {
                    return; // drawn with its reason, never runs; the menu stays
                }
                choose_from.close();
                on_choose(id);
            }),
            sub: Arc::new(|_, _, _| {}),
        };
        let look = Look {
            width,
            ..Look::default()
        };
        let handle = OverlayBuilder::dropdown()
            .at(placed.rect.x, placed.rect.y)
            .dismissable_by_escape(true)
            .on_close(move |_reason| {
                // Escape comes this way. A menu opened since then is not this one.
                if held(&close_from.open).raw == Some(raw) {
                    close_from.close();
                }
            })
            .content(move || one_panel(PANEL_ID, INDEX, &entries, (look, &[]), &calls))
            .show();
        {
            let mut open = held(&self.open);
            open.raw = Some(handle.raw());
            open.origin = req.origin;
        }
        let this = self.clone();
        click_outside::register_click_outside_multi(
            OUTSIDE_KEY,
            &[PANEL_ID.to_owned()],
            move || {
                this.close();
            },
        );
    }

    fn ask(&self, _req: AskRequest) {
        // The dialog is built in A3 (`CommandDialog`); until then nothing opens.
    }

    fn toast(&self, _text: &str, _undo: bool) {}
}

#[cfg(test)]
mod tests {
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
}
