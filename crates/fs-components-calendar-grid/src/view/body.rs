//! The scrolling time axis: hour lines and labels, one column per day, items, the chosen slot, now.
//!
//! Pattern: View function — minutes to pixels by `axis`; a click works out its minute from the pointer.

use blinc_layout::div::{Div, div};
use fs_components_fields::Look;

use super::item_drag;
use super::parts::{Pieces, at, bar_text, chip, item_look};
use super::preview::{self, PreviewGeo};
use super::timed::{Geo, LABEL_W};
use crate::Day;
use crate::axis::{day_segments, lanes, minute_at, y_of};
use crate::drag::timed_slot;
use crate::handle::CalendarGrid;
use crate::layout::Rect;
use crate::model::{GridItem, Slot};
use crate::state::GridState;

/// The whole axis, 24 hours high.
pub fn body(
    grid: &CalendarGrid,
    state: &GridState,
    days: &[Day],
    items: &[GridItem],
    geo: &Geo,
) -> Div {
    let pal = grid.look.palette();
    let high = 24.0 * geo.hour;
    remember(grid, days, geo, high);
    let mut root = div().relative().w(geo.width).h(high);
    root = hours(grid, root, geo);
    let mut pieces = Pieces::default();
    for (i, day) in days.iter().enumerate() {
        let x = LABEL_W + i as f32 * geo.col;
        let (g, d, snap, hour) = (grid.clone(), *day, state.slot_minutes, geo.hour);
        root = root.child(
            drag_events(
                at(Rect {
                    x,
                    y: 0.0,
                    w: geo.col,
                    h: high,
                })
                .id(format!("cal-col-{i}"))
                .border(1.0, Look::color(pal.border)),
                grid,
                (days, i),
                (geo.col, geo.hour, state.slot_minutes),
            )
            .on_click(move |ctx| {
                if ctx.mouse_button != 0 {
                    return;
                }
                g.select_slot(Slot {
                    day: d,
                    minute: Some(minute_at(ctx.local_y, hour, snap)),
                });
            }),
        );
        if let Some(Slot {
            day: sd,
            minute: Some(m),
        }) = state.slot
            && sd == *day
        {
            let r = Rect {
                x,
                y: y_of(m, geo.hour),
                w: geo.col,
                h: y_of(state.slot_minutes, geo.hour),
            };
            root = root.child(
                at(r)
                    .bg(Look::color(pal.selected))
                    .pointer_events_none()
                    .id("cal-slot"),
            );
        }
        root = day_items(grid, state, (days, i), items, geo, &mut pieces, root);
        if let Some(now) = state.now
            && now.day == *day
        {
            root = root.child(
                at(Rect {
                    x,
                    y: y_of(now.minute, geo.hour),
                    w: geo.col,
                    h: 2.0,
                })
                .bg(Look::color(pal.error))
                .pointer_events_none()
                .id("cal-now"),
            );
        }
    }
    root.child(preview::timed_layer(grid))
}

/// The blocks of the timed items of column `i`, side by side where they overlap; each one is a drag handle and a click target.
fn day_items(
    grid: &CalendarGrid,
    state: &GridState,
    (days, i): (&[Day], usize),
    items: &[GridItem],
    geo: &Geo,
    pieces: &mut Pieces,
    mut root: Div,
) -> Div {
    let look = grid.look;
    let (day, x) = (days[i], LABEL_W + i as f32 * geo.col);
    for p in lanes(&day_segments(items, day), 30) {
        let it = &items[p.segment.index];
        let w = geo.col / p.lanes as f32;
        let r = Rect {
            x: x + p.lane as f32 * w + 1.0,
            y: y_of(p.segment.start, geo.hour),
            w: w - 2.0,
            h: y_of(p.segment.end - p.segment.start, geo.hour).max(geo.bar),
        };
        let (g, key) = (grid.clone(), it.key.clone());
        let selected = state.item.as_deref() == Some(it.key.as_str());
        let id = pieces.next(&it.key);
        let block = chip(
            &look,
            r,
            &item_look(&look, it),
            &bar_text(day, it),
            selected,
        )
        .id(id.clone());
        let measures = (geo.col, geo.hour, state.slot_minutes);
        let strip = item_drag::grip(true, r, format!("{id}-grip"), grid, &it.key);
        root = root.child(
            item_drag::timed(
                block,
                grid,
                &it.key,
                days,
                (r.x - LABEL_W, r.y),
                (geo.col, geo.hour, state.slot_minutes),
            )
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
            let base = (r.x - LABEL_W, r.y);
            root = root.child(item_drag::timed_grip(
                strip, grid, &it.key, days, base, r.h, measures,
            ));
        }
    }
    root
}

/// Keep the measures of this build for the preview layer.
fn remember(grid: &CalendarGrid, days: &[Day], geo: &Geo, high: f32) {
    grid.set_preview_geo(PreviewGeo::Timed {
        days: days.to_vec(),
        label_w: LABEL_W,
        col: geo.col,
        hour: geo.hour,
        width: geo.width,
        high,
        allday: geo.allday,
    });
}

/// The three pointer events of a create-drag on column `i` of `days`; `(col_w, hour_px, snap)` are the measures. The press remembers where
/// in the column it went down, the moves are measured from there.
fn drag_events(
    col: Div,
    grid: &CalendarGrid,
    (days, i): (&[Day], usize),
    (col_w, hour, snap): (f32, f32, u16),
) -> Div {
    let (down, moved, end) = (grid.clone(), grid.clone(), grid.clone());
    let (shown_down, shown_move) = (days.to_vec(), days.to_vec());
    let origin = std::sync::Arc::new(std::sync::Mutex::new((0.0_f32, 0.0_f32)));
    let origin_down = std::sync::Arc::clone(&origin);
    col.on_mouse_down(move |ctx| {
        if ctx.mouse_button != 0 {
            return;
        }
        let local = (ctx.local_x, ctx.local_y);
        *origin_down
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = local;
        down.drag_begin(timed_slot(
            &shown_down,
            i,
            local,
            (0.0, 0.0),
            col_w,
            hour,
            snap,
        ));
    })
    .on_drag(move |ctx| {
        let local = *origin
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let delta = (ctx.drag_delta_x, ctx.drag_delta_y);
        moved.drag_point(timed_slot(&shown_move, i, local, delta, col_w, hour, snap));
    })
    .on_drag_end(move |_| end.drag_end())
}

/// The hour lines and their labels.
fn hours(grid: &CalendarGrid, mut root: Div, geo: &Geo) -> Div {
    let (look, s, pal) = (grid.look, grid.look.style, grid.look.palette());
    for h in 0..24u16 {
        let y = f32::from(h) * geo.hour;
        root = root
            .child(
                at(Rect {
                    x: LABEL_W,
                    y,
                    w: geo.width - LABEL_W,
                    h: 1.0,
                })
                .bg(Look::color(pal.border))
                .pointer_events_none(),
            )
            .child(
                at(Rect {
                    x: 0.0,
                    y,
                    w: LABEL_W,
                    h: geo.hour,
                })
                .padding_x_px(s.spacing.xs)
                .pointer_events_none()
                .child(look.text(
                    format!("{h:02}:00"),
                    s.text.caption,
                    pal.text_weak,
                )),
            );
    }
    root
}
