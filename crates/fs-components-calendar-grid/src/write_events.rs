//! The calendar grid as a record owner: the gestures of the grid go to the write port of the window, as a task row's and a board's do.
//!
//! Pattern: Adapter ([`GridEvents`] on `RowCommands` and `FireRow` of `fs-components-core`: no second way). The three slots of the block
//! `calendar-grid`: `activate` (a click on an item opens it for editing), `menu` (a right click on an item: the lines the host offers,
//! edit and delete among them) and `quick-add` (a click on a free day or time starts a new item there; the dialog of the host
//! starts with the day or the time clicked: the arguments `start`, `end` and `all-day` of the slot).

use std::sync::Arc;

use fs_components_core::form_view::DrawCtx;
use fs_components_core::form_write::{WriteArg, WriteValue};
use fs_components_core::row_commands::{FireRow, RowCommands};

use crate::GridEvents;
use crate::model::Slot;

/// The minutes a new timed item lasts until the reader says otherwise.
const NEW_MINUTES: u16 = 60;

/// What the grid tells the write port of the window.
pub struct WriteEvents {
    fire: Arc<FireRow>,
}

impl WriteEvents {
    /// Events that fire through the write port, the words and the overlays of `ctx`.
    pub fn new(ctx: &DrawCtx) -> Self {
        Self {
            fire: Arc::new(FireRow::in_window(ctx)),
        }
    }

    fn commands(&self, key: &str) -> RowCommands {
        RowCommands::new(format!("cal-item-{key}"), key, self.fire.clone())
    }
}

/// The arguments of `quick-add` for a free `slot`: a day cell or the all-day row is one whole day; `end` is that same day, the LAST day
/// (inclusive), as the reader of `bars-in-time` takes a date `end` (`calendar_core::bars`: it adds the day itself), so what is written reads
/// back as the day clicked. A time slot is an hour from the minute clicked.
pub fn preset(slot: Slot) -> Vec<WriteArg> {
    let arg = |name: &str, value: WriteValue| WriteArg {
        name: name.to_owned(),
        value,
    };
    match slot.minute {
        None => vec![
            arg("start", WriteValue::Time(slot.day.to_string())),
            arg("end", WriteValue::Time(slot.day.to_string())),
            arg("all-day", WriteValue::Flag(true)),
        ],
        Some(from) => {
            let to = from + NEW_MINUTES;
            let (end_day, end) = if to >= 1440 {
                (slot.day.add_days(1), to - 1440)
            } else {
                (slot.day, to)
            };
            let at = |day: crate::Day, m: u16| format!("{day}T{:02}:{:02}:00", m / 60, m % 60);
            vec![
                arg("start", WriteValue::Time(at(slot.day, from))),
                arg("end", WriteValue::Time(at(end_day, end))),
                arg("all-day", WriteValue::Flag(false)),
            ]
        }
    }
}

impl GridEvents for WriteEvents {
    fn activate_item(&self, key: &str) {
        // a refusal is said to the owner by the commands
        let _ = self.commands(key).activate();
    }

    fn item_menu(&self, key: &str, at: (f32, f32)) {
        let _ = self.commands(key).menu_at(at);
    }

    fn quick_add(&self, slot: Slot) {
        self.fire.quick_add("cal-root", &preset(slot));
    }
}
