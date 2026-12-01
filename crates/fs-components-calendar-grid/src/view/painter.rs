//! What the cells of the month hold: the one place where the full grid and the small calendar differ.
//!
//! Pattern: Strategy (Zellmaler) — [`CellPainter`] draws a weekday head, a day cell and what lies over the cells; the month view
//! asks [`painter_for`] once and has no branch on the variant after that. Bars with titles are `Bars`, a mark under the day is `Marks`.

use blinc_layout::div::Div;
use fs_components_fields::Look;

use super::parts::at;
use crate::Day;
use crate::drag::month_cell;
use crate::handle::CalendarGrid;
use crate::layout::{Rect, cell_rect};
use crate::model::{GridItem, Slot};
use crate::state::GridState;

/// The measures and data of the month a painter draws.
pub struct Frame<'a> {
    /// The grid (look, words, click targets).
    pub grid: &'a CalendarGrid,
    /// The state now.
    pub state: &'a GridState,
    /// The items of the shown range.
    pub items: &'a [GridItem],
    /// The 42 days shown.
    pub days: &'a [Day],
    /// Width of a cell.
    pub cw: f32,
    /// Height of a week row.
    pub ch: f32,
    /// Height of the head row of weekday names.
    pub head: f32,
}

impl Frame<'_> {
    /// The rectangle of cell `i`.
    pub fn rect(&self, i: usize) -> Rect {
        cell_rect(i, 7, self.cw, self.ch, self.head)
    }

    /// The slot a click on cell `i` selects.
    pub fn slot(&self, i: usize) -> Slot {
        Slot {
            day: self.days[i],
            minute: None,
        }
    }

    /// The bare cell `i`: place, id and the click that selects its day (the painter adds its own look).
    pub fn base_cell(&self, i: usize) -> Div {
        let (g, slot) = (self.grid.clone(), self.slot(i));
        let (g_down, g_move, g_end) = (self.grid.clone(), self.grid.clone(), self.grid.clone());
        let (days, days_move, cell) = (self.days.to_vec(), self.days.to_vec(), (self.cw, self.ch));
        let origin = std::sync::Arc::new(std::sync::Mutex::new((0.0_f32, 0.0_f32)));
        let origin_down = std::sync::Arc::clone(&origin);
        at(self.rect(i))
            .id(format!("cal-cell-{i}"))
            .on_mouse_down(move |ctx| {
                if ctx.mouse_button == 0 {
                    let local = (ctx.local_x, ctx.local_y);
                    *origin_down
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = local;
                    if let Some(at) = day_of(&days, i, local, (0.0, 0.0), cell) {
                        g_down.drag_begin(at);
                    }
                }
            })
            .on_drag(move |ctx| {
                let local = *origin
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                let delta = (ctx.drag_delta_x, ctx.drag_delta_y);
                if let Some(at) = day_of(&days_move, i, local, delta, cell) {
                    g_move.drag_point(at);
                }
            })
            .on_drag_end(move |_| g_end.drag_end())
            .on_click(move |ctx| {
                if ctx.mouse_button == 0 {
                    g.select_slot(slot);
                }
            })
    }

    /// The items that touch cell `i`'s day.
    pub fn items_of(&self, i: usize) -> impl Iterator<Item = &GridItem> {
        let day = self.days[i];
        self.items
            .iter()
            .filter(move |it| it.start.day <= day && day <= it.last_day())
    }
}

/// The day cell a month drag is over (the cells are 7 wide and 6 high, as the grid lays them out).
pub(super) fn day_of(
    days: &[Day],
    i: usize,
    local: (f32, f32),
    delta: (f32, f32),
    cell: (f32, f32),
) -> Option<Slot> {
    days.get(month_cell(i, 7, 6, local, delta, cell))
        .map(|day| Slot {
            day: *day,
            minute: None,
        })
}

/// The look of the cells of a month.
pub trait CellPainter {
    /// The height of the row of weekday names.
    fn head_height(&self, look: &Look) -> f32 {
        look.style.heights.row_dense
    }
    /// The least height of a week row.
    fn min_row(&self, look: &Look) -> f32 {
        look.style.heights.row
    }
    /// The height of the title above the weekday heads: the month name and the buttons of the small month; none for the full grid
    /// (its toolbar stands above the month).
    fn title_height(&self, _look: &Look) -> f32 {
        0.0
    }
    /// The title of `state` in a box `width` wide and `title_height` high.
    fn title(&self, _grid: &CalendarGrid, _state: &GridState, _width: f32) -> Option<Div> {
        None
    }
    /// The head of weekday column `col`, showing `name`, in the box `r`.
    fn head(&self, f: &Frame, r: Rect, name: String) -> Div;
    /// Cell `i` with its day number (and what the painter shows inside the cell).
    fn cell(&self, f: &Frame, i: usize) -> Div;
    /// What lies over the cells (bars), added to `root`.
    fn over(&self, f: &Frame, root: Div) -> Div;
}

/// The painter of the variant of the state.
pub fn painter_for(state: &GridState) -> &'static dyn CellPainter {
    if state.is_mini() {
        &super::marks::Marks
    } else {
        &super::bars::Bars
    }
}
