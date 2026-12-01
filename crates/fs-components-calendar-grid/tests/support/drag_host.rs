//! Test support for the drag tests: a host that records what it was told and answers as the test says, and a week over two items.
//!
//! Pattern: Fake (a recording host). No graphics adapter needed.
#![allow(clippy::pedantic, dead_code, unused_imports)]

use std::sync::{Arc, Mutex};

use super::{at, d};
use fs_components_calendar_grid::drag::{
    Carried, DRAG_UNSUPPORTED, Drag, Moved, Outcome, Piece, Span, day_slot, local_date_time,
    month_cell, month_rows, timed_slot,
};
use fs_components_calendar_grid::{
    CalendarGrid, Day, DragIntent, DragKind, GridEvents, GridItem, GridState, Mode, NoEvents, Slot,
    VecSource,
};
use fs_components_core::answer::{Answer, Reason};
use fs_components_fields::{KeysAsText, Look};
use fs_components_styles::StyleId;
use fs_components_widgets::Key;

pub fn timed(day: Day, minute: u16) -> Slot {
    Slot {
        day,
        minute: Some(minute),
    }
}

pub fn whole(day: Day) -> Slot {
    Slot { day, minute: None }
}

#[derive(Default)]
pub struct Host {
    pub heard: Mutex<Vec<String>>,
    pub allow: bool,
    pub answer: Option<Answer>,
}

impl Host {
    pub fn say(&self, line: String) {
        self.heard.lock().unwrap().push(line);
    }
    pub fn heard(&self) -> Vec<String> {
        self.heard.lock().unwrap().clone()
    }
}

impl GridEvents for Host {
    fn select_slot(&self, s: Slot) {
        self.say(format!("slot {:?}", s.minute));
    }
    fn may_drag(&self, _kind: DragKind, _key: Option<&str>) -> Result<(), Reason> {
        if self.allow {
            Ok(())
        } else {
            Err(Reason::new("no-right", "You may not add here."))
        }
    }
    fn drag(&self, intent: &DragIntent) -> Answer {
        if let DragIntent::Create(c) = intent {
            self.say(format!(
                "create {} -> {} all-day={} zone={:?}",
                c.start_local(),
                c.end_local(),
                c.all_day,
                c.time_zone
            ));
        }
        if let DragIntent::Resize(r) = intent {
            self.say(format!(
                "resize {} {} -> {} all-day={}",
                r.key,
                r.start_local(),
                r.new_end_local(),
                r.all_day
            ));
        }
        if let DragIntent::Move(m) = intent {
            self.say(format!(
                "move {} {} -> {} all-day={}",
                m.key,
                m.new_start_local(),
                m.new_end_local(),
                m.all_day
            ));
        }
        self.answer.clone().unwrap_or(Answer::Accepted)
    }
    fn drag_refused(&self, reason: &Reason) {
        self.say(format!("refused {} / {}", reason.code, reason.text));
    }
}

pub fn items() -> Vec<GridItem> {
    vec![
        GridItem::timed(
            "sync",
            "Sync",
            at(d(2026, 12, 1), 615),
            at(d(2026, 12, 1), 705),
        ),
        GridItem::all_day("trip", "Trip", d(2026, 12, 2), d(2026, 12, 3)),
    ]
}

pub fn week(events: Arc<dyn GridEvents>) -> CalendarGrid {
    CalendarGrid::new(
        GridState::new(Mode::Week, d(2026, 12, 1)),
        Arc::new(VecSource(items())),
        Arc::new(KeysAsText),
        Look::new(StyleId::Admin, false),
    )
    .with_time_zone("Europe/Berlin")
    .events(events)
}
pub fn sync() -> Carried {
    Carried {
        key: "sync".into(),
        start: at(d(2026, 12, 1), 615),
        end: at(d(2026, 12, 1), 705),
        all_day: false,
    }
}
