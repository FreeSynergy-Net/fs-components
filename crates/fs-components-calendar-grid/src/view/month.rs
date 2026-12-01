//! The month grid: a head row, six rows of seven day cells, what the cells hold is the painter's.
//!
//! Pattern: View function — pixel positions come from `layout`; the look of the cells (bars with titles, or marks) is the
//! [`CellPainter`] of the variant. A click on a cell selects its day. With week numbers on, their column stands in front.

use blinc_layout::div::{Div, div};

use super::painter::{Frame, painter_for};
use super::preview::{self, PreviewGeo};
use super::week_numbers;
use crate::handle::CalendarGrid;
use crate::layout::{Rect, month_row_height};
use crate::model::GridItem;
use crate::names::weekday_short;
use crate::state::GridState;

/// The month grid filling `width` x `height`; with week numbers on, their column stands in front and the cells share the rest.
pub fn month(grid: &CalendarGrid, items: &[GridItem], width: f32, height: f32) -> Div {
    let state = grid.snapshot();
    let painter = painter_for(&state);
    match painter.title(grid, &state, width) {
        Some(title) => {
            let rest = (height - painter.title_height(&grid.look)).max(0.0);
            div()
                .flex_col()
                .w(width)
                .h(height)
                .child(title)
                .child(weeks(grid, &state, items, width, rest))
        }
        None => weeks(grid, &state, items, width, height),
    }
}

/// The head row, the six week rows and, when asked, the column of week numbers.
fn weeks(
    grid: &CalendarGrid,
    state: &GridState,
    items: &[GridItem],
    width: f32,
    height: f32,
) -> Div {
    if !state.week_numbers {
        return cells(grid, state, items, width, height);
    }
    let painter = painter_for(state);
    let head = painter.head_height(&grid.look);
    let row_h = month_row_height(height, head, painter.min_row(&grid.look));
    let col_w = week_numbers::column_width(grid, state);
    let numbers = week_numbers::column(grid, state, col_w, head, row_h);
    div().flex_row().w(width).child(numbers).child(cells(
        grid,
        state,
        items,
        (width - col_w).max(0.0),
        height,
    ))
}

fn cells(
    grid: &CalendarGrid,
    state: &GridState,
    items: &[GridItem],
    width: f32,
    height: f32,
) -> Div {
    let days = state.days();
    let painter = painter_for(state);
    let head = painter.head_height(&grid.look);
    let ch = month_row_height(height, head, painter.min_row(&grid.look));
    let f = Frame {
        grid,
        state,
        items,
        days: &days,
        cw: width / 7.0,
        ch,
        head,
    };
    let mut root = div().relative().w(width).h(ch * 6.0 + head).id("cal-month");
    for col in 0..7 {
        let name = weekday_short(
            &*grid.dates,
            ((usize::from(state.week_start) + col) % 7) as u8,
        );
        let r = Rect {
            x: col as f32 * f.cw,
            y: 0.0,
            w: f.cw,
            h: head,
        };
        root = root.child(painter.head(&f, r, name));
    }
    for i in 0..days.len() {
        root = root.child(painter.cell(&f, i));
    }
    grid.set_preview_geo(PreviewGeo::Month {
        days: days.clone(),
        cw: f.cw,
        ch,
        head,
        width,
        high: ch * 6.0 + head,
    });
    painter.over(&f, root).child(preview::month_layer(grid))
}
