//! The state of one drag: press, move, release, Escape. Pure, no Blinc.
//!
//! Pattern: State (the one machine behind create, move and resize; the gesture is the `What` it was started with).

use crate::Moment;
use crate::drag::DragKind;
use crate::drag_carried::Carried;
use crate::drag_span::Span;
use crate::model::Slot;

/// What a drag in progress is for.
#[derive(Clone, Debug)]
enum What {
    Create,
    Move(Carried),
    Resize(Carried),
}

#[derive(Clone, Debug)]
struct Active {
    anchor: Slot,
    head: Slot,
    moved: bool,
    what: What,
}

/// What a finished drag meant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A new item over a range.
    Create(Span),
    /// An item that ends elsewhere (the start stays).
    Resize {
        /// The item.
        key: String,
        /// Its start, unchanged.
        start: Moment,
        /// New end.
        end: Moment,
        /// A whole-day item.
        all_day: bool,
    },
    /// An item to another place (the item moved by at least one slot).
    Move {
        /// The item.
        key: String,
        /// New start.
        start: Moment,
        /// New end.
        end: Moment,
        /// A whole-day item.
        all_day: bool,
    },
}

/// A drag in progress: where it started, where the pointer is now, and whether it makes an item or carries one.
///
/// A press without a move is a click: [`Drag::release`] then gives nothing and the click goes its usual way (an item: activate). A drag
/// that moved (and ended, or was given up with Escape) swallows the click that follows it ([`Drag::take_click_suppression`]). "Moved" means
/// the pointer is over another slot than the one it went down on (after Blinc's own drag threshold).
#[derive(Clone, Debug, Default)]
pub struct Drag {
    active: Option<Active>,
    suppress: bool,
}

impl Drag {
    /// The pointer went down on `at`: an item may be made from here.
    pub fn begin(&mut self, at: Slot) {
        self.start(at, What::Create);
    }

    /// The pointer went down on the item `item` at `at`: it may be carried to another place.
    pub fn begin_move(&mut self, item: Carried, at: Slot) {
        self.start(at, What::Move(item));
    }

    /// The pointer went down on the grip at the end of the item `item` at `at`: its end may be dragged.
    pub fn begin_resize(&mut self, item: Carried, at: Slot) {
        self.start(at, What::Resize(item));
    }

    fn start(&mut self, at: Slot, what: What) {
        self.suppress = false;
        self.active = Some(Active {
            anchor: at,
            head: at,
            moved: false,
            what,
        });
    }

    /// The pointer is over `at` now. `Moved::First` the first time it left the slot it went down on (the host is asked then),
    /// `Moved::Changed` when the range changed, `Moved::Same` when nothing did (or nothing is dragged).
    pub fn point(&mut self, at: Slot) -> Moved {
        let Some(a) = &mut self.active else {
            return Moved::Same;
        };
        if a.head == at {
            return Moved::Same;
        }
        a.head = at;
        if a.moved {
            return Moved::Changed;
        }
        a.moved = true;
        Moved::First
    }

    /// Which gesture is going on, and for a move the key of the item.
    pub fn gesture(&self) -> Option<(DragKind, Option<&str>)> {
        self.active.as_ref().map(|a| match &a.what {
            What::Create => (DragKind::Create, None),
            What::Move(c) => (DragKind::Move, Some(c.key.as_str())),
            What::Resize(c) => (DragKind::Resize, Some(c.key.as_str())),
        })
    }

    /// The pointer went up: what it meant, when the pointer moved at all (a carried item that ended where it began means nothing).
    pub fn release(&mut self, snap: u16) -> Option<Outcome> {
        let a = self.active.take()?;
        if !a.moved {
            return None;
        }
        self.suppress = true;
        match &a.what {
            What::Create => Some(Outcome::Create(Span::between(a.anchor, a.head, snap))),
            What::Move(c) => {
                let (start, end) = c.moved(a.anchor, a.head);
                (start != c.start).then(|| Outcome::Move {
                    key: c.key.clone(),
                    start,
                    end,
                    all_day: c.all_day,
                })
            }
            What::Resize(c) => {
                let end = c.resized(a.head, snap);
                (end != c.end).then(|| Outcome::Resize {
                    key: c.key.clone(),
                    start: c.start,
                    end,
                    all_day: c.all_day,
                })
            }
        }
    }

    /// Escape (or a refusal): give the drag up. True when something was given up.
    pub fn cancel(&mut self) -> bool {
        let Some(a) = self.active.take() else {
            return false;
        };
        self.suppress |= a.moved;
        true
    }

    /// The range to draw now (only after the pointer left its first slot): the range being made, or the carried item where it would lie.
    pub fn span(&self, snap: u16) -> Option<Span> {
        let a = self.active.as_ref().filter(|a| a.moved)?;
        Some(match &a.what {
            What::Create => Span::between(a.anchor, a.head, snap),
            What::Move(c) => {
                let (start, end) = c.moved(a.anchor, a.head);
                Span {
                    start,
                    end,
                    all_day: c.all_day,
                    by_day: c.all_day || a.anchor.minute.is_none() || a.head.minute.is_none(),
                }
            }
            What::Resize(c) => Span {
                start: c.start,
                end: c.resized(a.head, snap),
                all_day: c.all_day,
                by_day: c.all_day || a.head.minute.is_none(),
            },
        })
    }

    /// Is a drag in progress (pressed, moved or not)?
    pub fn is_active(&self) -> bool {
        self.active.is_some()
    }

    /// True once after a drag that moved: the click that follows it must not start a quick add or activate an item.
    pub fn take_click_suppression(&mut self) -> bool {
        std::mem::take(&mut self.suppress)
    }
}

/// What a pointer move did to the drag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moved {
    /// Nothing changed (or no drag).
    Same,
    /// The pointer left the slot it went down on for the first time.
    First,
    /// The range changed.
    Changed,
}
