//! Pointer intents, the hit test on the drawn geometry, and the hover state: no window needed.
//!
//! Pattern: Observer + Command/Intent — the view reports what the reader meant as a [`ChartIntent`]
//! to a [`ChartEvents`] observer registered on the `ChartView` (as `GridEvents` does in
//! calendar-grid and `TreeEvents` in lists); the chart holds no business logic, the host decides.
//! [`Pointer`] is the small state machine behind it (which mark is hovered), pure data in, intent out.

use std::f32::consts::TAU;

use crate::scene::{Hit, Scene};

/// Pixels by which a mark's box is widened when the pointer looks for it.
pub const SLACK: f32 = 2.0;

/// Which data row a mark stands for, so the host knows what was meant (no business logic here).
#[non_exhaustive]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarkRef {
    /// Index of the (first) source row of the `data.values` of the spec.
    pub row: usize,
    /// Series (colour category) number in legend order; 0 without a colour channel.
    pub series: usize,
    /// `(heading, value)` per encoded channel (x, y, theta, colour), as text; the same words as
    /// the hover label and the text alternative.
    pub values: Vec<(String, String)>,
}

/// The round geometry of a ring sector, so a pie or donut is hit where it is drawn, not by a box.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    /// Centre `[x, y]`.
    pub centre: [f32; 2],
    /// Inner radius.
    pub inner: f32,
    /// Outer radius.
    pub outer: f32,
    /// Start angle in radians from 12 o'clock, clockwise.
    pub start: f32,
    /// End angle.
    pub end: f32,
}

impl Ring {
    /// The point lies in the sector.
    pub fn contains(&self, x: f32, y: f32) -> bool {
        let (dx, dy) = (x - self.centre[0], self.centre[1] - y);
        let r = dx.hypot(dy);
        if r < self.inner || r > self.outer {
            return false;
        }
        let a = dx.atan2(dy).rem_euclid(TAU);
        a >= self.start && a < self.end
    }
}

/// What the reader did to a mark.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum ChartIntent {
    /// The pointer is over a mark (sent once when it arrives or moves to another mark).
    Hover {
        /// The data row behind the mark.
        mark_ref: MarkRef,
    },
    /// The pointer left the mark it was over (to empty space or out of the chart).
    Leave,
    /// The reader clicked a mark.
    Pick {
        /// The data row behind the mark.
        mark_ref: MarkRef,
    },
}

/// The host's side. Every method has an empty default: adding one later breaks no host, and a host
/// that registers nothing still gets the hover value drawn.
pub trait ChartEvents: Send + Sync {
    /// Called for every intent; the default hands it to the one method that fits.
    fn intent(&self, intent: &ChartIntent) {
        match intent {
            ChartIntent::Hover { mark_ref } => self.hover(mark_ref),
            ChartIntent::Leave => self.leave(),
            ChartIntent::Pick { mark_ref } => self.pick(mark_ref),
        }
    }
    /// The pointer arrived on a mark.
    fn hover(&self, _mark: &MarkRef) {}
    /// The pointer left its mark.
    fn leave(&self) {}
    /// The reader clicked a mark (for example: open the row it stands for).
    fn pick(&self, _mark: &MarkRef) {}
}

/// Index of the mark under a point, nearest centre first when boxes overlap; `slack` widens boxes.
/// Ring sectors are tested on their real shape.
pub fn hit_index(hits: &[Hit], x: f32, y: f32, slack: f32) -> Option<usize> {
    let inside = |h: &Hit| match &h.ring {
        Some(r) => r.contains(x, y),
        None => {
            x >= h.area[0] - slack
                && x <= h.area[0] + h.area[2] + slack
                && y >= h.area[1] - slack
                && y <= h.area[1] + h.area[3] + slack
        }
    };
    let d = |h: &Hit| (x - h.area[0] - h.area[2] / 2.0).hypot(y - h.area[1] - h.area[3] / 2.0);
    hits.iter()
        .enumerate()
        .filter(|(_, h)| inside(h))
        .min_by(|a, b| d(a.1).total_cmp(&d(b.1)))
        .map(|(i, _)| i)
}

/// Which mark the pointer is on; the state behind `Hover`/`Leave`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pointer {
    hover: Option<usize>,
}

impl Pointer {
    /// A pointer already resting on the mark number `hover`.
    pub fn at(hover: Option<usize>) -> Self {
        Self { hover }
    }

    /// The index (into `Scene::hits`) of the hovered mark.
    pub fn hovered(&self) -> Option<usize> {
        self.hover
    }

    /// The pointer moved to `(x, y)`; an intent only when the mark under it changed.
    pub fn moved(&mut self, scene: &Scene, x: f32, y: f32) -> Option<ChartIntent> {
        let now = hit_index(&scene.hits, x, y, SLACK);
        if now == self.hover {
            return None;
        }
        self.hover = now;
        Some(now.map_or(ChartIntent::Leave, |i| ChartIntent::Hover {
            mark_ref: scene.hits[i].mark.clone(),
        }))
    }

    /// The pointer left the chart.
    pub fn left(&mut self) -> Option<ChartIntent> {
        self.hover.take().map(|_| ChartIntent::Leave)
    }

    /// The reader clicked at `(x, y)`; `Pick` only when a mark is there.
    pub fn pressed(&self, scene: &Scene, x: f32, y: f32) -> Option<ChartIntent> {
        hit_index(&scene.hits, x, y, SLACK).map(|i| ChartIntent::Pick {
            mark_ref: scene.hits[i].mark.clone(),
        })
    }
}
