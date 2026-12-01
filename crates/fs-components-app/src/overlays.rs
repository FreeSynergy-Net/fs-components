//! The Blinc side of the port `Overlays` of `fs-components-form`: the menus, dialogs and toasts of one window.
//!
//! Pattern: Mediator (at most one overlay of this window is open: a new menu closes the old one first; the mediator is the one place
//! that knows which) + Adapter (a [`MenuLine`] to a [`MenuEntry`], the panel of `menu_view` is the same as the context menu's).
//! A locked line is drawn with its reason and never runs. The focus goes back to the element that opened the menu, on every way out
//! (a line, Escape, a press outside), before the chosen line is reported, so a dialog the line opens keeps the focus it takes.
//! A dialog (`ask`) needs `with_dialogs`; without it `ask` says so in an error toast (key `dialog.unavailable`) and answers `on_cancel`, never nothing.
//! Keys inside the panel (arrows, Enter, Escape) are Blinc's own, by the roles of the lines.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use blinc_layout::click_outside;
use blinc_layout::div::div;
use blinc_layout::overlay_state::overlay_stack;
use blinc_layout::selector::query;
use blinc_layout::widgets::overlay::Corner;
use blinc_layout::widgets::overlay_stack::{OverlayBuilder, OverlayHandle};
use fs_components_form::form_view::said_or;
use fs_components_form::menu::{Asks, MenuLine};
use fs_components_form::overlays::{AskRequest, MenuRequest, Overlays};
use fs_components_widgets::dropdown::place_at_point;
use fs_components_widgets::states::Severity;
use fs_components_widgets::toast::{Labels as ToastLabels, Toast, Toasts};

use crate::command_dialog::{AskSlot, Env, open_ask};

use crate::context_size::{estimate_height, panel_width};
use crate::menu::MenuEntry;
use crate::menu_view::{Callbacks, Look, one_panel};

/// The element id of the panel of a menu opened through the port.
pub const PANEL_ID: &str = "fs-app-overlay-menu-panel";
/// How long a toast stays, in milliseconds.
const TOAST_MS: u64 = 6000;
/// How long the overlay of the toasts stays at most (Blinc would take it away after a few seconds, before the toast went by itself).
const TOAST_HOLD_MS: u64 = 60_000;
/// The key of the registration for a press outside.
const OUTSIDE_KEY: &str = "fs-app-overlay-menu-outside";
/// The menu the lines report (none of the title bar's menus).
const INDEX: usize = usize::MAX;

/// The style of a dialog: the `Look` of `fs-components-fields` (style, light or dark), the one every component takes.
pub type OverlayStyle = fs_components_fields::Look;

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
    env: Option<Env>,
    undo: Option<Arc<dyn Fn() + Send + Sync>>,
    toasts: Toasts,
    toast_raw: Arc<Mutex<Option<u64>>>,
    style: Option<Arc<dyn Fn() -> OverlayStyle + Send + Sync>>,
    /// The question of this window (one per window, not per process).
    asked: AskSlot,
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
            env: None,
            undo: None,
            toasts: Toasts::new(&ToastLabels::default()),
            toast_raw: Arc::default(),
            style: None,
            asked: AskSlot::default(),
        }
    }

    /// The same overlays that give the focus back through `focus` (the id of the opener in, Dependency Injection: a test records it).
    #[must_use]
    pub fn with_focus(mut self, focus: Arc<dyn Fn(&str) + Send + Sync>) -> Self {
        self.focus = focus;
        self
    }

    /// The dialogs: how they look and speak (`env`). Without it `ask` opens no dialog: it says an error toast and calls `on_cancel`.
    #[must_use]
    pub fn with_dialogs(mut self, env: Env) -> Self {
        self.env = Some(env);
        self
    }

    /// The style of the dialogs, asked at EACH opening (a theme known only later, or changed, is the style of that moment).
    #[must_use]
    pub fn with_style(mut self, style: Arc<dyn Fn() -> OverlayStyle + Send + Sync>) -> Self {
        self.style = Some(style);
        self
    }

    /// What the line "Undo" of a toast runs (the host runs its standard command `app.undo`).
    #[must_use]
    pub fn with_undo(mut self, undo: Arc<dyn Fn() + Send + Sync>) -> Self {
        self.undo = Some(undo);
        self
    }

    /// Time passes for the toasts (the host calls it with each frame): a toast that has stayed its time goes.
    pub fn tick(&self) {
        self.toasts.tick_now();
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

    fn ask(&self, req: AskRequest) {
        let Some(env) = &self.env else {
            // Guard Clause: no dialog environment (`with_dialogs` was never called) is a wiring error of the host, never a silent nothing.
            // It is said in an error toast and given back through the port's own way out, `on_cancel` (the asker sees "not answered").
            let key = "dialog.unavailable";
            let text = said_or(
                (self.say)(key),
                key,
                "This question cannot be shown: the window has no dialogs.",
            );
            self.show_toast(Severity::Error, &text, false);
            (req.on_cancel)();
            return;
        };
        self.close();
        let env = self
            .style
            .as_ref()
            .map_or_else(|| env.clone(), |style| env.clone().look(style()));
        open_ask(&req, &env, &self.focus, &self.asked);
    }

    fn toast(&self, text: &str, undo: bool) {
        self.show_toast(Severity::Ok, text, undo);
    }
}

impl BlincOverlays {
    /// The toast stack of this window, for a test to look at.
    #[cfg(test)]
    fn toast_count(&self) -> usize {
        self.toasts.count()
    }

    fn show_toast(&self, severity: Severity, text: &str, undo: bool) {
        let mut toast = Toast::new(severity, text).lasts(TOAST_MS);
        if let (true, Some(run)) = (undo, self.undo.clone()) {
            let key = "toast.undo";
            toast = toast.action(&said_or((self.say)(key), key, "Undo"), move || run());
        }
        self.toasts.push(toast);
        let mut raw = self
            .toast_raw
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if raw.is_none_or(|r| {
            !overlay_stack()
                .lock()
                .is_ok_and(|s| s.contains(OverlayHandle::from_raw(r)))
        }) {
            let toasts = self.toasts.clone();
            *raw = Some(
                OverlayBuilder::toast()
                    .corner(Corner::BottomRight)
                    .auto_dismiss_after_ms(TOAST_HOLD_MS)
                    .content(move || div().child(toasts.build()))
                    .show()
                    .raw(),
            );
        }
    }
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
        assert!(cancelled.load(std::sync::atomic::Ordering::SeqCst), "the asker is answered");
    }
}
