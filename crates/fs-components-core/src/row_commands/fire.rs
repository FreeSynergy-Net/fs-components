//! `FireRow`: the row's two words as gestures of the write port, so the host finds the `[[action]]` of the place.
//!
//! Pattern: Adapter (the owner side of [`RowEvents`] on `FormWrite::fire`/`may_fire`, as the board does for `drop`). The record is the
//! key of the row, there are no arguments (the slots `activate` and `menu` of the contract have none). A gesture the place binds to no
//! action (`gesture-unbound`) is no refusal here: the row simply has nothing to do there.
//!
//! `menu` never fires without an entry: the host answers that with `gesture-ambiguous` (several lines) or runs the one action at once
//! (no menu). The row asks the port for the lines ([`FormWrite::menu_entries`]) and hands them, with the position, to the menu opener of
//! the owner ([`FireRow::with_menu`]); the chosen line comes back through [`FireRow::choose`] as `Gesture::menu_entry`. Without
//! lines or without an opener nothing happens (the component's own menu, if any, stays). A reason the row says is handed to
//! [`FireRow::said_to`] (the owner draws it).

use std::sync::Arc;

use crate::form_write::trigger::{ACTIVATE, MENU, QUICK_ADD};
use crate::form_write::{
    FormWrite, GESTURE_AMBIGUOUS, GESTURE_UNBOUND, Gesture, WriteArg, WriteRefused,
};

use super::RowEvents;
use super::flow::Flow;
use crate::answer::Reason;
use crate::form_view::DrawCtx;
use crate::overlays::Overlays;

type Say = Arc<dyn Fn(&str) -> String + Send + Sync>;
/// Opens the menu of a row: the key, the position (window coordinates) and the lines to offer.
pub type OpenMenu = Arc<dyn Fn(&str, (f32, f32), &[String]) + Send + Sync>;
/// Shows why a row did nothing: the key and the reason.
pub type SaidTo = Arc<dyn Fn(&str, &Reason) + Send + Sync>;

/// Row events that fire gestures of `write`; `say` words a refusal (a code in, the sentence out).
pub struct FireRow {
    write: Arc<dyn FormWrite>,
    say: Say,
    open_menu: Option<OpenMenu>,
    said: Option<SaidTo>,
    overlays: Option<Arc<dyn Overlays>>,
}

impl FireRow {
    /// Events that fire through `write`.
    pub fn new(write: Arc<dyn FormWrite>, say: Say) -> Self {
        Self {
            write,
            say,
            open_menu: None,
            said: None,
            overlays: None,
        }
    }

    /// Events that fire through the write port, the words and the overlays of the window `ctx` (what a record row of a form needs).
    pub fn in_window(ctx: &DrawCtx) -> Self {
        Self::new(ctx.write.clone(), ctx.say.clone()).with_overlays(ctx.overlays.clone())
    }

    /// Who opens the menu of a row (with the lines the host offers).
    #[must_use]
    pub fn with_menu(mut self, open: OpenMenu) -> Self {
        self.open_menu = Some(open);
        self
    }

    /// The window's overlays: the menu of the host's lines opens there, and what a line asks and says goes through them (see
    /// `flow.rs`). Without them the row falls back to [`FireRow::with_menu`].
    #[must_use]
    pub fn with_overlays(mut self, overlays: Arc<dyn Overlays>) -> Self {
        self.overlays = Some(overlays);
        self
    }

    /// Who shows the reason when a row does nothing.
    #[must_use]
    pub fn said_to(mut self, said: SaidTo) -> Self {
        self.said = Some(said);
        self
    }

    /// The line `entry` of the menu of `key` was chosen: every action of that name runs.
    ///
    /// # Errors
    /// The host or the module refused: the reason in the reader's words.
    pub fn choose(&self, key: &str, entry: &str) -> Result<(), Reason> {
        self.result(
            self.write
                .fire(Gesture::menu_entry(entry), Some(key), &[])
                .map(drop),
        )
    }

    fn flow(&self) -> Option<Flow> {
        self.overlays.as_ref().map(|overlays| Flow {
            write: Arc::clone(&self.write),
            say: Arc::clone(&self.say),
            overlays: Arc::clone(overlays),
            said: self.said.clone(),
        })
    }

    fn reason(&self, refused: &WriteRefused) -> Reason {
        Reason::new(refused.code.clone(), (self.say)(&refused.code))
    }

    fn result(&self, r: Result<(), WriteRefused>) -> Result<(), Reason> {
        match r {
            Err(r) if r.code != GESTURE_UNBOUND => Err(self.reason(&r)),
            _ => Ok(()),
        }
    }
}

impl RowEvents for FireRow {
    fn allowed(&self, trigger: &str, key: &str) -> Result<(), Reason> {
        match self.write.may_fire(Gesture::new(trigger), Some(key)) {
            // several lines at the menu are the host's business (the entry decides), not a lock
            Err(r) if trigger == MENU && r.code == GESTURE_AMBIGUOUS => Ok(()),
            r => self.result(r),
        }
    }

    fn activate(&self, key: &str) -> Result<(), Reason> {
        self.activate_from(key, "")
    }

    fn activate_from(&self, key: &str, origin: &str) -> Result<(), Reason> {
        if let Some(flow) = self.flow() {
            flow.run(key, origin, None, false);
            return Ok(());
        }
        self.result(
            self.write
                .fire(Gesture::new(ACTIVATE), Some(key), &[])
                .map(drop),
        )
    }

    fn menu_from(&self, key: &str, origin: &str, at: (f32, f32)) -> Result<(), Reason> {
        let lines = self.write.menu_lines(Some(key));
        if let (false, Some(flow)) = (lines.is_empty(), self.flow()) {
            flow.open_menu(lines, key, origin, at);
            return Ok(());
        }
        self.menu(key, at)
    }

    fn menu(&self, key: &str, at: (f32, f32)) -> Result<(), Reason> {
        let entries = self.write.menu_entries(Some(key));
        if let (false, Some(open)) = (entries.is_empty(), &self.open_menu) {
            open(key, at, &entries);
        }
        Ok(())
    }

    fn refused(&self, key: &str, reason: &Reason) {
        if let Some(said) = &self.said {
            said(key, reason);
        }
    }
}

impl FireRow {
    /// The trigger `quick-add` (the slot of the same name, no record): ask what the host asks, with the fields named like the
    /// arguments of `preset` (`start`, `end`, `all-day`) starting at their value; `origin` is the element the focus goes back to.
    /// Without overlays the host gets the preset at once.
    pub fn quick_add(&self, origin: &str, preset: &[WriteArg]) {
        if let Some(flow) = self.flow() {
            flow.add(origin, preset);
        } else {
            let _ = self.write.fire(Gesture::new(QUICK_ADD), None, preset);
        }
    }
}
