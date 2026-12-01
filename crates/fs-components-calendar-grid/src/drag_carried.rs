//! The item a move or a resize drag holds, and where it lies after the pointer let go.
//!
//! Pattern: Value object (`Carried`) with the two pure rules `moved` and `resized`.

use crate::model::Slot;
use crate::{Day, MINUTES_PER_DAY, Moment};

/// The item a move-drag carries: its key and where it lies now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Carried {
    /// The item (its key in the source).
    pub key: String,
    /// Where it starts now.
    pub start: Moment,
    /// Where it ends now (timed: exclusive; all-day: the last day).
    pub end: Moment,
    /// A whole-day item.
    pub all_day: bool,
}

impl Carried {
    /// The item as it lies after the pointer went from `anchor` to `head`: the same length, moved by the days (and, over time slots,
    /// the minutes) between the two slots. An all-day item moves by days only.
    pub fn moved(&self, anchor: Slot, head: Slot) -> (Moment, Moment) {
        let days = head.day.number() - anchor.day.number();
        let minutes = match (anchor.minute, head.minute) {
            (Some(a), Some(h)) if !self.all_day => i64::from(h) - i64::from(a),
            _ => 0,
        };
        let by = days * i64::from(MINUTES_PER_DAY) + minutes;
        let shift = |m: Moment| {
            let n = m.day.number() * i64::from(MINUTES_PER_DAY) + i64::from(m.minute) + by;
            Moment {
                day: Day::from_number(n.div_euclid(i64::from(MINUTES_PER_DAY))),
                minute: u16::try_from(n.rem_euclid(i64::from(MINUTES_PER_DAY))).unwrap_or(0),
            }
        };
        (shift(self.start), shift(self.end))
    }
}

impl Carried {
    /// The end of the item after the pointer let go over `head`. Over a time slot the end is the end of that slot; over a day cell (the
    /// month, the all-day row) the item ends on that day (a timed item keeps its time of day, an all-day item ends on that day). Never
    /// before one raster slot (`snap`) after the start; an all-day item never before its first day.
    pub fn resized(&self, head: Slot, snap: u16) -> Moment {
        let snap = snap.clamp(1, MINUTES_PER_DAY);
        let end = match (self.all_day, head.minute) {
            (true, _) => Moment {
                day: head.day,
                minute: 0,
            },
            (false, Some(m)) => {
                let to = m + snap;
                if to >= MINUTES_PER_DAY {
                    Moment {
                        day: head.day.add_days(1),
                        minute: to - MINUTES_PER_DAY,
                    }
                } else {
                    Moment {
                        day: head.day,
                        minute: to,
                    }
                }
            }
            (false, None) => {
                // the last day shown is `head.day`; a timed item that ended at midnight ends at midnight after it
                let minute = self.end.minute;
                let day = if minute == 0 && self.end.day > self.start.day {
                    head.day.add_days(1)
                } else {
                    head.day
                };
                Moment { day, minute }
            }
        };
        let least = if self.all_day {
            Moment {
                day: self.start.day,
                minute: 0,
            }
        } else {
            let n = self.start.day.number() * i64::from(MINUTES_PER_DAY)
                + i64::from(self.start.minute)
                + i64::from(snap);
            Moment {
                day: Day::from_number(n.div_euclid(i64::from(MINUTES_PER_DAY))),
                minute: u16::try_from(n.rem_euclid(i64::from(MINUTES_PER_DAY))).unwrap_or(0),
            }
        };
        end.max(least)
    }
}
