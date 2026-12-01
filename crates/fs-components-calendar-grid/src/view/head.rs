//! The day names row and the all-day row of the timed grid.
//!
//! Pattern: View function — measures from [`Geo`], state in, elements out.

use blinc_layout::div::{Div, div};
use fs_components_fields::Look;
use fs_components_words::Width;

use super::item_drag;
use super::parts::{Pieces, at, bar_text, chip, item_look};
use super::preview;
use super::timed::{Geo, LABEL_W};
use crate::Day;
use crate::drag::day_slot;
use crate::handle::CalendarGrid;
use crate::layout::Rect;
use crate::model::{GridItem, Slot};
use crate::names::day_title;
use crate::state::GridState;

/// The title of each shown day: the weekday and the date (`Di., 10. Nov.`), in the day column the long form.
pub fn header(grid: &CalendarGrid, state: &GridState, days: &[Day], geo: &Geo) -> Div {
    let (look, s, pal) = (grid.look, grid.look.style, grid.look.palette());
    let mut row = div().relative().w(geo.width).h(geo.head);
    for (i, day) in days.iter().enumerate() {
        let today = state.today == Some(*day);
        let width = if days.len() == 1 {
            Width::Long
        } else {
            Width::Medium
        };
        let title = day_title(&*grid.dates, *day, width);
        let r = Rect {
            x: LABEL_W + i as f32 * geo.col,
            y: 0.0,
            w: geo.col,
            h: geo.head,
        };
        row = row.child(
            at(r)
                .flex_row()
                .items_center()
                .gap_px(s.spacing.xs)
                .padding_x_px(s.spacing.xs)
                .child(look.text(
                    title,
                    s.text.caption,
                    if today {
                        pal.accent_text
                    } else {
                        pal.text_weak
                    },
                )),
        );
    }
    row
}

/// The all-day row: one click target per day, the bars of all-day and multi-day items above.
pub fn allday(
    grid: &CalendarGrid,
    state: &GridState,
    days: &[Day],
    items: &[GridItem],
    geo: &Geo,
) -> Div {
    let (look, pal) = (grid.look, grid.look.palette());
    let mut row = div().relative().w(geo.width).h(geo.allday).id("cal-allday");
    let mut pieces = Pieces::default();
    for (i, day) in days.iter().enumerate() {
        let slot = Slot {
            day: *day,
            minute: None,
        };
        let g = grid.clone();
        let (g_down, g_move, g_end) = (grid.clone(), grid.clone(), grid.clone());
        let (shown_down, shown_move, col_w) = (days.to_vec(), days.to_vec(), geo.col);
        let origin = std::sync::Arc::new(std::sync::Mutex::new(0.0_f32));
        let origin_down = std::sync::Arc::clone(&origin);
        let r = Rect {
            x: LABEL_W + i as f32 * geo.col,
            y: 0.0,
            w: geo.col,
            h: geo.allday,
        };
        let mut cell = at(r)
            .id(format!("cal-allday-{i}"))
            .border(1.0, Look::color(pal.border))
            .on_mouse_down(move |ctx| {
                if ctx.mouse_button == 0 {
                    *origin_down
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = ctx.local_x;
                    if let Some(at) = day_slot(&shown_down, i, ctx.local_x, 0.0, col_w) {
                        g_down.drag_begin(at);
                    }
                }
            })
            .on_drag(move |ctx| {
                let x = *origin
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                if let Some(at) = day_slot(&shown_move, i, x, ctx.drag_delta_x, col_w) {
                    g_move.drag_point(at);
                }
            })
            .on_drag_end(move |_| g_end.drag_end())
            .on_click(move |ctx| {
                if ctx.mouse_button == 0 {
                    g.select_slot(slot);
                }
            });
        if state.slot == Some(slot) {
            cell = cell.bg(Look::color(pal.selected));
        }
        row = row.child(cell);
    }
    for b in &geo.bars {
        let it = &items[b.index];
        let r = Rect {
            x: LABEL_W + b.first as f32 * geo.col + 2.0,
            y: 2.0 + b.lane as f32 * (geo.bar + 2.0),
            w: (b.last - b.first + 1) as f32 * geo.col - 4.0,
            h: geo.bar,
        };
        let (g, key) = (grid.clone(), it.key.clone());
        let selected = state.item.as_deref() == Some(it.key.as_str());
        let id = pieces.next(&it.key);
        let bar = chip(
            &look,
            r,
            &item_look(&look, it),
            &bar_text(days[b.first], it),
            selected,
        )
        .id(id.clone());
        let strip = (!b.cut_right)
            .then(|| item_drag::grip(false, r, format!("{id}-grip"), grid, &it.key))
            .flatten();
        row = row.child(
            item_drag::all_day(bar, grid, &it.key, days, r.x - LABEL_W, geo.col)
                .on_right_click({
                    let (g, key) = (g.clone(), key.clone());
                    move |ctx| g.item_menu(&key, (ctx.mouse_x, ctx.mouse_y))
                })
                .on_click(move |ctx| {
                    if ctx.mouse_button == 0 {
                        g.select_item(&key);
                    }
                }),
        );
        if let Some(strip) = strip {
            let base_x = r.x + r.w - item_drag::GRIP - LABEL_W;
            row = row.child(item_drag::all_day_grip(
                strip, grid, &it.key, days, base_x, geo.col,
            ));
        }
    }
    row.child(preview::allday_layer(grid))
}
