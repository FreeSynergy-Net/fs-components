//! The menus of an [`AppWidget`]: what a program calls, and what the menu elements call back.
//!
//! Pattern: Facade over [`Shell`] and the overlay of the open menu. The handler runs with no lock
//! held, so it may use its `AppWidget`.

use std::sync::Arc;

use blinc_core::BlincContextState;

use crate::error::AppError;
use crate::menu::Menu;
use crate::menu_overlay;
use crate::menu_view::{Callbacks, OnChoose, OnSub, OnTrigger};
use crate::shell::{Shell, Status};
use crate::texts::shell_texts;
use crate::widget::{AppWidget, locked};
use fs_components_words::Locale;

impl AppWidget {
    /// Put these menus into the title bar; the one handler receives the id of a chosen entry, with no
    /// lock held, so it may use this `AppWidget`. Call again to change them, for example to disable an
    /// entry; an open menu closes. A handler holding a clone of this `AppWidget` keeps the shell alive
    /// as long as the shell holds the handler, which is what a program wants. Call it on the interface
    /// thread.
    ///
    /// # Errors
    /// [`AppError::DuplicateMenuEntry`] if two entries have the same id; then nothing changes.
    pub fn set_menus(
        &self,
        menus: Vec<Menu>,
        handler: impl Fn(&str) + Send + Sync + 'static,
    ) -> Result<(), AppError> {
        locked(&self.shell).set_menus(menus, handler)?;
        menu_overlay::close(&self.shell);
        if BlincContextState::is_initialized() {
            BlincContextState::get().request_rebuild();
        }
        Ok(())
    }

    /// Choose this menu entry, as a press on its line does: an open menu closes and the handler runs,
    /// with no lock held. Returns `false` and does nothing if the entry is unknown or disabled.
    pub fn choose(&self, id: &str) -> bool {
        let Some(handler) = locked(&self.shell).handler_for(id) else {
            return false;
        };
        // First close: what the handler opens must not go down with the menu.
        menu_overlay::close(&self.shell);
        if !self.builtin(id) {
            handler(id);
        }
        true
    }

    /// What a press on the settings button of the head does: the same as a press on the line `app.settings` (the shell refuses a
    /// locked line, so a locked button runs nothing).
    pub(crate) fn on_settings(&self) -> crate::head::Press {
        let this = self.clone();
        Arc::new(move || {
            let id = fs_components_commands::standard::SETTINGS;
            if this.choose(id) {
                return;
            }
            // Refused: the reason's bubble of a locked button does not fit into the bar, so the status line says it too.
            let reason = locked(&this.shell)
                .menus()
                .iter()
                .flat_map(Menu::all_entries)
                .find(|e| !e.separator && e.id == id)
                .and_then(|e| e.reason.clone());
            if let Some(reason) = reason {
                this.set_status(Some(Status::Info(reason)));
            }
        })
    }

    /// The name of the group of head buttons, in the language of the program (English where it has none set).
    pub(crate) fn head_words(&self) -> String {
        let locale = self
            .with_standard(|s| s.locale.clone())
            .unwrap_or_else(Locale::english);
        crate::standard::say(&shell_texts(&locale), "shell-head")
    }

    /// Reads the menu at the press, so a handler kept by an old element still opens what is current.
    pub(crate) fn on_trigger(&self) -> OnTrigger {
        let this = self.clone();
        Arc::new(move |index, x, y| {
            menu_overlay::toggle(&this.shell, index, (x, y), &this.callbacks());
        })
    }

    fn callbacks(&self) -> Callbacks {
        Callbacks {
            choose: self.on_choose(),
            sub: self.on_sub(),
        }
    }

    /// A line with a next level opens it, only while its menu is open (as `on_choose`).
    fn on_sub(&self) -> OnSub {
        let this = self.clone();
        Arc::new(move |index, position, anchor| {
            if this.with_shell(Shell::open_menu) == Some(index) {
                menu_overlay::toggle_sub(&this.shell, position, anchor, &this.callbacks());
            }
        })
    }

    /// A line counts only while its menu is open: a closing panel is still drawn for a moment, and a
    /// second press of a double-click lands on it.
    fn on_choose(&self) -> OnChoose {
        let this = self.clone();
        Arc::new(move |index, id| {
            if this.with_shell(Shell::open_menu) == Some(index) {
                this.choose(id);
            }
        })
    }
}
