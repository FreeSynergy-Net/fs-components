//! The cells of the small calendar: the number of the day and a mark under it when something is on that day.
//!
//! Pattern: Strategy (concrete) — the [`CellPainter`] of the variant `compact`; no bars and no titles, so the cells can be narrow.
//! Part `mark` of the contract block `calendar-grid`.

use blinc_cn::components::button::ButtonSize;
use blinc_layout::div::{Div, div};
use fs_components_fields::Look;
use fs_components_words::Width;

use super::painter::{CellPainter, Frame};
use super::parts::{at, day_number, item_look};
use super::toolbar::button_sized;
use crate::handle::CalendarGrid;
use crate::layout::Rect;
use crate::model::Nav;
use crate::names::month_title;
use crate::state::GridState;

/// Most dots under a day (one per item, in the colour of the item).
const MAX_DOTS: usize = 3;

/// The circle of the day number (today is filled), smaller than in the full grid.
fn circle(look: &Look) -> f32 {
    look.style.text.caption * 1.4
}

/// The size of a dot under a day.
fn dot(look: &Look) -> f32 {
    (look.style.text.caption * 0.45).ceil()
}

/// Number, and a mark under it for a day with items.
pub struct Marks;

impl CellPainter for Marks {
    fn title_height(&self, look: &Look) -> f32 {
        (look.style.text.caption * 2.2).ceil()
    }

    fn head_height(&self, look: &Look) -> f32 {
        (look.style.text.caption * 1.5).ceil()
    }

    /// What a day of the small month needs: the circle of the number (that of today is the tallest), the gap, a dot and the padding.
    fn min_row(&self, look: &Look) -> f32 {
        let xs = look.style.spacing.xs;
        (circle(look) + dot(look) + xs * 1.5).ceil()
    }

    /// The month name between two symbol buttons that page back and forward (the ids and the handle calls are those of the toolbar).
    fn title(&self, grid: &CalendarGrid, state: &GridState, width: f32) -> Option<Div> {
        let (look, s, pal) = (grid.look, grid.look.style, grid.look.palette());
        let page = |n: Nav, symbol: &str, id: &str| {
            let g = grid.clone();
            button_sized(symbol, ButtonSize::Small, id, move || g.navigate(n))
        };
        let name = month_title(&*grid.dates, state.anchor, Width::Medium);
        Some(
            div()
                .id("cal-mini-title")
                .flex_row()
                .items_center()
                .w(width)
                .h(self.title_height(&look))
                .child(page(Nav::Previous, "\u{2039}", "cal-prev"))
                .child(
                    div()
                        .flex_grow_value(1.0)
                        .flex_row()
                        .justify_center()
                        .child(look.text(name, s.text.body, pal.text)),
                )
                .child(page(Nav::Next, "\u{203a}", "cal-next")),
        )
    }

    fn head(&self, f: &Frame, r: Rect, name: String) -> Div {
        // Two letters at most: a cell of the small month is about 28 px wide.
        let name: String = name.chars().take(2).collect();
        let (look, s, pal) = (f.grid.look, f.grid.look.style, f.grid.look.palette());
        at(r)
            .flex_row()
            .justify_center()
            .child(look.text(name, s.text.caption, pal.text_weak))
    }

    fn cell(&self, f: &Frame, i: usize) -> Div {
        let (look, s, pal) = (f.grid.look, f.grid.look.style, f.grid.look.palette());
        let day = f.days[i];
        let mut cell = f
            .base_cell(i)
            .flex_col()
            .items_center()
            .gap_px(s.spacing.xs / 2.0)
            .padding_y_px(s.spacing.xs / 2.0)
            .rounded(s.radii.control);
        if f.state.slot == Some(f.slot(i)) {
            cell = cell.bg(Look::color(pal.selected));
        }
        cell = cell.child(day_number(
            &look,
            day.day(),
            f.state.today == Some(day),
            day.month() != f.state.anchor.month(),
            circle(&look),
        ));
        let of_day: Vec<_> = f.items_of(i).take(MAX_DOTS).collect();
        if !of_day.is_empty() {
            let size = dot(&look);
            let mut dots = div()
                .id(format!("cal-mark-{i}"))
                .flex_row()
                .gap_px(s.spacing.xs / 2.0);
            for it in of_day {
                let c = item_look(&look, it);
                let mut dot = div()
                    .w(size)
                    .h(size)
                    .rounded(size / 2.0)
                    .bg(Look::color(c.mark));
                if let Some(o) = c.outline {
                    dot = dot.border(1.0, Look::color(o));
                }
                dots = dots.child(dot);
            }
            cell = cell.child(dots);
        }
        cell
    }

    fn over(&self, _f: &Frame, root: Div) -> Div {
        root
    }
}
