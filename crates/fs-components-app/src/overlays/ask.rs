//! The way out of `ask` when the window has no dialogs.
//!
//! Pattern: Guard Clause (the wiring error of the host is answered at once, in one place, and never as a silent nothing).

use fs_components_form::form_view::said_or;
use fs_components_form::overlays::AskRequest;
use fs_components_widgets::states::Severity;

use super::BlincOverlays;

impl BlincOverlays {
    /// No dialog environment (`with_dialogs` was never called): said in an error toast and given back through the port's own way out,
    /// `on_cancel` (the asker sees "not answered").
    pub(super) fn ask_unavailable(&self, req: &AskRequest) {
        let key = "dialog.unavailable";
        let text = said_or(
            (self.say)(key),
            key,
            "This question cannot be shown: the window has no dialogs.",
        );
        self.show_toast(Severity::Error, &text, false);
        (req.on_cancel)();
    }
}
