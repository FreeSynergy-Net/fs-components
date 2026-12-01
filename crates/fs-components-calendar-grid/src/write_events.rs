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

use fs_components_core::answer::{Answer, Reason};
use fs_components_core::form_write::trigger::{DROP, QUICK_ADD};
use fs_components_core::form_write::{FormWrite, GESTURE_UNBOUND, Gesture};
use fs_components_core::overlays::Overlays;

use crate::GridEvents;
use crate::drag::{
    CreateIntent, DragIntent, DragKind, MoveIntent, ResizeIntent, local_date_time, unsupported,
};
use crate::model::Slot;
use crate::view::parts::item_id;

/// The minutes a new timed item lasts until the reader says otherwise.
const NEW_MINUTES: u16 = 60;

/// What the grid tells the write port of the window.
pub struct WriteEvents {
    fire: Arc<FireRow>,
    write: Arc<dyn FormWrite>,
    say: Arc<dyn Fn(&str) -> String + Send + Sync>,
    overlays: Arc<dyn Overlays>,
}

impl WriteEvents {
    /// Events that fire through the write port, the words and the overlays of `ctx`.
    pub fn new(ctx: &DrawCtx) -> Self {
        Self {
            fire: Arc::new(FireRow::in_window(ctx)),
            write: ctx.write.clone(),
            say: ctx.say.clone(),
            overlays: ctx.overlays.clone(),
        }
    }

    fn commands(&self, key: &str) -> RowCommands {
        RowCommands::new(item_id(key, 0), key, self.fire.clone())
    }
}

/// An RFC 8984 `LocalDateTime` (JSCalendar §5.1: `start` is always one; a whole day is `T00:00:00` with `all-day`): `day` at minute `m`.
fn local(day: crate::Day, m: u16) -> String {
    local_date_time(crate::Moment { day, minute: m })
}

/// The arguments of the slot `drop` for a moved item: the new `start` and `end` (the same values as the item is read with: a timed end is
/// exclusive, an all-day end is the last day).
pub fn drop_args(m: &MoveIntent) -> Vec<WriteArg> {
    let arg = |name: &str, value: String| WriteArg {
        name: name.to_owned(),
        value: WriteValue::Time(value),
    };
    vec![
        arg("start", m.new_start_local()),
        arg("end", m.new_end_local()),
    ]
}

/// The arguments of the slot `drop` for an item that ends elsewhere: `start` (unchanged) and the new `end`.
pub fn resize_args(r: &ResizeIntent) -> Vec<WriteArg> {
    let arg = |name: &str, value: String| WriteArg {
        name: name.to_owned(),
        value: WriteValue::Time(value),
    };
    vec![arg("start", r.start_local()), arg("end", r.new_end_local())]
}

/// A refusal of the port as a reason in the reader's words; a gesture no action binds is `unsupported`.
fn refused(
    say: &dyn Fn(&str) -> String,
    r: &fs_components_core::form_write::WriteRefused,
) -> Reason {
    if r.code == GESTURE_UNBOUND {
        unsupported()
    } else {
        Reason::new(r.code.clone(), say(&r.code))
    }
}

/// The arguments of `quick-add` for a drag over a range: the same three names as a click, so the host and its dialog need nothing new
/// (`end` is the last day for a whole-day range, exclusive for a timed one; `time-zone` only when the host told the grid one).
pub fn preset_of(create: &CreateIntent) -> Vec<WriteArg> {
    let arg = |name: &str, value: WriteValue| WriteArg {
        name: name.to_owned(),
        value,
    };
    let mut args = vec![
        arg("start", WriteValue::Time(create.start_local())),
        arg("end", WriteValue::Time(create.end_local())),
        arg("all-day", WriteValue::Flag(create.all_day)),
    ];
    if let Some(zone) = &create.time_zone {
        args.push(arg("time-zone", WriteValue::Text(zone.clone())));
    }
    args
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
            arg("start", WriteValue::Time(local(slot.day, 0))),
            arg("end", WriteValue::Time(local(slot.day, 0))),
            arg("all-day", WriteValue::Flag(true)),
        ],
        Some(from) => {
            let to = from + NEW_MINUTES;
            let (end_day, end) = if to >= 1440 {
                (slot.day.add_days(1), to - 1440)
            } else {
                (slot.day, to)
            };
            vec![
                arg("start", WriteValue::Time(local(slot.day, from))),
                arg("end", WriteValue::Time(local(end_day, end))),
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

    fn item_menu_key(&self, key: &str) {
        let commands = self.commands(key);
        let _ = commands.menu_at(commands.anchor());
    }

    fn quick_add(&self, slot: Slot) {
        self.fire.quick_add("cal-root", &preset(slot));
    }

    /// `create` goes over the trigger `quick-add` (the host's action for a new item), `move` over `drop` (the slot of the block: `start`,
    /// `end`) for the item; `may_fire` is asked first. A place that does not bind the trigger says `unsupported`, as does every gesture that
    /// is not built yet.
    fn may_drag(&self, kind: DragKind, key: Option<&str>) -> Result<(), Reason> {
        let gesture = match kind {
            DragKind::Create => Gesture::new(QUICK_ADD),
            DragKind::Move | DragKind::Resize => Gesture::new(DROP),
        };
        let record = if kind == DragKind::Create { None } else { key };
        self.write
            .may_fire(gesture, record)
            .map_err(|r| refused(&*self.say, &r))
    }

    fn drag(&self, intent: &DragIntent) -> Answer {
        match intent {
            DragIntent::Create(create) => {
                // With the overlays of the window the host's dialog opens, starting with the range; the host may still refuse there.
                self.fire.quick_add("cal-root", &preset_of(create));
                Answer::Accepted
            }
            DragIntent::Move(m) => {
                match self
                    .write
                    .fire(Gesture::new(DROP), Some(&m.key), &drop_args(m))
                {
                    Ok(_) => Answer::Accepted,
                    Err(r) => Answer::Refused(refused(&*self.say, &r)),
                }
            }
            DragIntent::Resize(r) => {
                match self
                    .write
                    .fire(Gesture::new(DROP), Some(&r.key), &resize_args(r))
                {
                    Ok(_) => Answer::Accepted,
                    Err(e) => Answer::Refused(refused(&*self.say, &e)),
                }
            }
        }
    }

    fn drag_refused(&self, reason: &Reason) {
        self.overlays.toast(reason.said(), false);
    }
}
