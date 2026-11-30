//! The bar above the grid: previous, today, next, the shown month, and the mode buttons.
//!
//! Pattern: View function — state and `Say` in, elements out; a click calls the handle.

use blinc_cn::cn;
use blinc_cn::components::button::{ButtonSize, ButtonVariant};
use blinc_layout::div::{Div, div};
use fs_components_words::Width;

use crate::handle::CalendarGrid;
use crate::model::{Mode, Nav};
use crate::names::month_title;
use crate::texts::view_key;

pub(super) fn button(
    label: &str,
    variant: ButtonVariant,
    id: &str,
    on: impl Fn() + Send + Sync + 'static,
) -> Box<dyn blinc_layout::prelude::ElementBuilder> {
    sized(label, variant, ButtonSize::Medium, id, on)
}

/// The small symbol button of the head of the small month.
pub(super) fn button_sized(
    label: &str,
    size: ButtonSize,
    id: &str,
    on: impl Fn() + Send + Sync + 'static,
) -> Box<dyn blinc_layout::prelude::ElementBuilder> {
    sized(label, ButtonVariant::Ghost, size, id, on)
}

fn sized(
    label: &str,
    variant: ButtonVariant,
    size: ButtonSize,
    id: &str,
    on: impl Fn() + Send + Sync + 'static,
) -> Box<dyn blinc_layout::prelude::ElementBuilder> {
    Box::new(
        cn::button(label.to_owned())
            .variant(variant)
            .size(size)
            .on_click(move |_| on())
            .build_component()
            .id(id),
    )
}

/// The toolbar for the state of `grid`.
pub fn toolbar(grid: &CalendarGrid) -> Div {
    let (s, pal) = (grid.look.style, grid.look.palette());
    let state = grid.snapshot();
    let say = |k: &str| grid.say.say(k);
    let nav = |n: Nav, key: &str, id: &str| {
        let g = grid.clone();
        button(&say(key), ButtonVariant::Secondary, id, move || {
            g.navigate(n);
        })
    };
    let title = month_title(&*grid.dates, state.anchor, Width::Long);
    let mut modes = div().flex_row().gap_px(s.spacing.xs);
    for m in Mode::ALL {
        let g = grid.clone();
        let variant = if m == state.mode {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        };
        modes = modes.child(button(
            &say(&view_key(m.name())),
            variant,
            &format!("cal-mode-{}", m.name()),
            move || g.set_mode(m),
        ));
    }
    // Three groups (paging, title, modes) that break as a whole when the place is narrow: no fixed height, the row height is the content's.
    let paging = div()
        .flex_row()
        .gap_px(s.spacing.s)
        .child(nav(Nav::Previous, "calendar-previous", "cal-prev"))
        .child(nav(Nav::Today, "calendar-today", "cal-today"))
        .child(nav(Nav::Next, "calendar-next", "cal-next"));
    div()
        .id("cal-toolbar")
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap_px(s.spacing.s)
        .w_full()
        .min_h(s.heights.control + s.spacing.s)
        .child(paging)
        .child(
            div()
                .flex_grow_value(1.0)
                .flex_row()
                .gap_px(s.spacing.xs)
                .child(grid.look.text(title, s.text.title, pal.text)),
        )
        .child(modes)
}

/// The height the toolbar takes in `width`, counted before it is built (the month below it gets the rest). The widths of the groups are
/// estimated from the letters of their words, a little on the wide side: a bar that wraps early leaves a little air, never an overlap.
pub fn height(grid: &CalendarGrid, width: f32) -> f32 {
    let (s, state) = (grid.look.style, grid.snapshot());
    let say = |k: &str| grid.say.say(k);
    let button_w = |word: &str| {
        word.chars().count() as f32 * s.text.body * 0.62 + s.spacing.m * 2.0 + s.spacing.xs
    };
    let paging: f32 = ["calendar-previous", "calendar-today", "calendar-next"]
        .iter()
        .map(|k| button_w(&say(k)) + s.spacing.s)
        .sum();
    let modes: f32 = Mode::ALL
        .iter()
        .map(|m| button_w(&say(&view_key(m.name()))) + s.spacing.xs)
        .sum();
    let title = month_title(&*grid.dates, state.anchor, Width::Long);
    let title_w = title.chars().count() as f32 * s.text.title * 0.62;
    let row = s.heights.control + s.spacing.s;
    let mut rows = 1.0;
    let mut used = 0.0;
    for w in [paging, title_w, modes] {
        if used > 0.0 && used + w + s.spacing.s > width {
            rows += 1.0;
            used = 0.0;
        }
        used += w + s.spacing.s;
    }
    rows * row
}
