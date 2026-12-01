//! The preview rectangle of a drag in progress: a layer of its own over the columns or the cells.
//!
//! Pattern: Observer (a live region of its own, `drag_live`) - while the pointer moves only this layer is built again, never the columns
//! or cells that hold the pressed element (a rebuild under the pointer would end the drag). The measures of the last build of the
//! grid ([`PreviewGeo`]) are kept in the handle, so a layer drawn later still uses the sizes the reader sees.

use blinc_layout::div::{Div, div};
use fs_components_fields::Look;

use super::parts::at;
use crate::Day;
use crate::axis::y_of;
use crate::drag::{Piece, Span, month_rows};
use crate::handle::CalendarGrid;
use crate::layout::Rect;

/// The measures of what was built last, as far as the preview needs them.
#[derive(Clone, Debug)]
pub(crate) enum PreviewGeo {
    /// The week or day grid.
    Timed {
        /// The shown days.
        days: Vec<Day>,
        /// Width of the hour labels.
        label_w: f32,
        /// Width of a day column.
        col: f32,
        /// Pixels per hour.
        hour: f32,
        /// Width of the whole axis.
        width: f32,
        /// Height of the whole axis (24 hours).
        high: f32,
        /// Height of the all-day row.
        allday: f32,
    },
    /// The month grid.
    Month {
        /// The 42 shown days.
        days: Vec<Day>,
        /// Width of a cell.
        cw: f32,
        /// Height of a week row.
        ch: f32,
        /// Height of the head row.
        head: f32,
        /// Width of the cells.
        width: f32,
        /// Height of the cells with the head.
        high: f32,
    },
}

/// `HH:MM` of a minute.
fn clock(m: u16) -> String {
    format!("{:02}:{:02}", (m / 60) % 24, m % 60)
}

/// One rectangle of the preview: the ground of a chosen slot and the edge of the accent.
fn block(grid: &CalendarGrid, r: Rect, id: String, label: Option<String>) -> Div {
    let (look, s, pal) = (grid.look, grid.look.style, grid.look.palette());
    let mut d = at(r)
        .id(id)
        .bg(Look::color(pal.selected))
        .border(2.0, Look::color(pal.accent_text))
        .rounded(s.radii.control.min(4.0))
        .pointer_events_none();
    if let Some(label) = label {
        d = d
            .padding_x_px(s.spacing.xs)
            .child(look.text(label, s.text.caption, pal.accent_text));
    }
    d
}

/// The span being dragged, when there is one to draw.
fn span_of(grid: &CalendarGrid) -> Option<Span> {
    let snap = grid.lock().slot_minutes;
    grid.drag_lock().span(snap)
}

/// The layer over the time axis (timed spans only), in a live region of its own.
pub(crate) fn timed_layer(grid: &CalendarGrid) -> Div {
    let me = grid.clone();
    div().child(grid.drag_live.region("drag-axis", move || {
        let Some(PreviewGeo::Timed {
            days,
            label_w,
            col,
            hour,
            width,
            high,
            ..
        }) = me.preview_geo()
        else {
            return div();
        };
        let mut layer = at(Rect {
            x: 0.0,
            y: 0.0,
            w: width,
            h: high,
        })
        .id("cal-drag-layer")
        .pointer_events_none();
        let Some(span) = span_of(&me).filter(|s| !s.all_day) else {
            return layer;
        };
        for (n, p) in span.pieces().into_iter().enumerate() {
            let Some(i) = days.iter().position(|d| *d == p.day) else {
                continue;
            };
            let r = Rect {
                x: label_w + i as f32 * col,
                y: y_of(p.from, hour),
                w: col,
                h: y_of(p.to - p.from, hour),
            };
            layer = layer.child(block(
                &me,
                r,
                format!("cal-drag-{n}"),
                Some(piece_label(&p)),
            ));
        }
        layer
    }))
}

/// The time the piece shows: the clock of the start and of the end of the span on that day.
fn piece_label(p: &Piece) -> String {
    format!("{} - {}", clock(p.from), clock(p.to % 1440))
}

/// The layer in the all-day row of the week (all-day spans only).
pub(crate) fn allday_layer(grid: &CalendarGrid) -> Div {
    let me = grid.clone();
    div().child(grid.drag_live.region("drag-allday", move || {
        let Some(PreviewGeo::Timed {
            days,
            label_w,
            col,
            width,
            allday,
            ..
        }) = me.preview_geo()
        else {
            return div();
        };
        let mut layer = at(Rect {
            x: 0.0,
            y: 0.0,
            w: width,
            h: allday,
        })
        .id("cal-drag-allday-layer")
        .pointer_events_none();
        let Some(span) = span_of(&me).filter(|s| s.all_day) else {
            return layer;
        };
        let shown: Vec<usize> = days
            .iter()
            .enumerate()
            .filter(|(_, d)| **d >= span.start.day && **d <= span.end.day)
            .map(|(i, _)| i)
            .collect();
        if let (Some(first), Some(last)) = (shown.first(), shown.last()) {
            layer = layer.child(block(
                &me,
                Rect {
                    x: label_w + *first as f32 * col,
                    y: 0.0,
                    w: (last - first + 1) as f32 * col,
                    h: allday,
                },
                "cal-drag-0".to_owned(),
                None,
            ));
        }
        layer
    }))
}

/// The layer over the cells of the month (always whole days).
pub(crate) fn month_layer(grid: &CalendarGrid) -> Div {
    let me = grid.clone();
    div().child(grid.drag_live.region("drag-month", move || {
        let Some(PreviewGeo::Month {
            days,
            cw,
            ch,
            head,
            width,
            high,
        }) = me.preview_geo()
        else {
            return div();
        };
        let mut layer = at(Rect {
            x: 0.0,
            y: 0.0,
            w: width,
            h: high,
        })
        .id("cal-drag-month-layer")
        .pointer_events_none();
        let Some(span) = span_of(&me) else {
            return layer;
        };
        for (n, (row, first, last)) in month_rows(&span, &days, 7).into_iter().enumerate() {
            layer = layer.child(block(
                &me,
                Rect {
                    x: first as f32 * cw,
                    y: head + row as f32 * ch,
                    w: (last - first + 1) as f32 * cw,
                    h: ch,
                },
                format!("cal-drag-{n}"),
                None,
            ));
        }
        layer
    }))
}
