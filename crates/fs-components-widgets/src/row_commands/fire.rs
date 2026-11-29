//! `FireRow`: the row's two words as gestures of the write port, so the host finds the `[[action]]` of the place.
//!
//! Pattern: Adapter (the owner side of [`RowEvents`] on `FormWrite::fire`/`may_fire`, as the board does for `drop`). The record is the
//! key of the row, there are no arguments (the slots `activate` and `menu` of the contract have none). A gesture the place binds to no
//! action (`gesture-unbound`) is no refusal here: the row simply has nothing to do there.

use std::sync::Arc;

use fs_components_core::form_write::trigger::{ACTIVATE, MENU};
use fs_components_core::form_write::{FormWrite, GESTURE_UNBOUND, Gesture, WriteRefused};

use super::RowEvents;
use crate::answer::Reason;

type Say = Arc<dyn Fn(&str) -> String + Send + Sync>;

/// Row events that fire gestures of `write`; `say` words a refusal (a code in, the sentence out).
pub struct FireRow {
    write: Arc<dyn FormWrite>,
    say: Say,
}

impl FireRow {
    /// Events that fire through `write`.
    pub fn new(write: Arc<dyn FormWrite>, say: Say) -> Self {
        Self { write, say }
    }

    fn reason(&self, refused: &WriteRefused) -> Reason {
        Reason::new(refused.code.clone(), (self.say)(&refused.code))
    }

    fn fire(&self, trigger: &str, key: &str) -> Result<(), Reason> {
        match self.write.fire(Gesture::new(trigger), Some(key), &[]) {
            Ok(_) => Ok(()),
            Err(r) if r.code == GESTURE_UNBOUND => Ok(()),
            Err(r) => Err(self.reason(&r)),
        }
    }
}

impl RowEvents for FireRow {
    fn allowed(&self, trigger: &str, key: &str) -> Result<(), Reason> {
        match self.write.may_fire(Gesture::new(trigger), Some(key)) {
            Err(r) if r.code != GESTURE_UNBOUND => Err(self.reason(&r)),
            _ => Ok(()),
        }
    }

    fn activate(&self, key: &str) -> Result<(), Reason> {
        self.fire(ACTIVATE, key)
    }

    fn menu(&self, key: &str, _at: (f32, f32)) -> Result<(), Reason> {
        self.fire(MENU, key)
    }
}
