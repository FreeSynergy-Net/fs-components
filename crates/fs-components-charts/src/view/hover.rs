//! The hover value: a label next to the mark under the pointer, drawn as part of the chart.
//!
//! Pattern: Decorator — the scene of the chart stays as it is; the hovered mark adds a few more
//! scene items (an outline and a small label box with the datum's words) that the same `draw`
//! paints on top. Pure data out, so the position and the words are tested without a window.
//! Nothing new is invented: the label uses the scene's own `Item`s and the datum text of the `Hit`
//! (the same words as the text alternative).

use super::look::Look;
use crate::layout::Measure;
use crate::scene::{Anchor, Baseline, Hit, Item, Paint, Scene, TextSize};

/// Padding inside the label box and gap between mark and box.
const PAD: f32 = 4.0;
const GAP: f32 = 6.0;

/// The items to paint over the chart for the mark `hit`: an outline round it, then the label.
pub fn items(scene: &Scene, hit: &Hit, look: &Look, m: &dyn Measure) -> Vec<Item> {
    let mut out = outline(hit);
    let size = TextSize::Label;
    let (px, line) = (look.px(size), look.metrics.line(size));
    let lines: Vec<&str> = hit.text.lines().collect();
    if lines.is_empty() {
        return out;
    }
    let widest = lines
        .iter()
        .map(|l| m.width(l, px, false))
        .fold(0.0_f32, f32::max);
    let (w, h) = (widest + 2.0 * PAD, line * lines.len() as f32 + 2.0 * PAD);
    let a = hit.area;
    // right of the mark, else left of it; below the top edge, above the bottom edge of the chart
    let x = if a[0] + a[2] + GAP + w <= scene.width {
        a[0] + a[2] + GAP
    } else {
        (a[0] - GAP - w).max(0.0)
    };
    let y = (a[1] + a[3] / 2.0 - h / 2.0).clamp(0.0, (scene.height - h).max(0.0));
    out.push(Item::Rect {
        x,
        y,
        w,
        h,
        paint: Paint::Background,
        opacity: 1.0,
    });
    out.extend(frame([x, y, w, h], Paint::Axis, 1.0));
    for (n, l) in lines.iter().enumerate() {
        out.push(Item::Text {
            at: [x + PAD, y + PAD + line * n as f32],
            text: (*l).to_string(),
            size,
            bold: false,
            paint: Paint::Text,
            anchor: Anchor::Start,
            baseline: Baseline::Top,
            angle: 0.0,
        });
    }
    out
}

/// The mark itself picked out: a ring sector gets its outline, anything else a frame round its box.
fn outline(hit: &Hit) -> Vec<Item> {
    if let Some(r) = &hit.ring {
        return vec![Item::Sector {
            centre: r.centre,
            inner: r.outer,
            outer: r.outer + 3.0,
            start: r.start,
            end: r.end,
            paint: Paint::Text,
        }];
    }
    let a = hit.area;
    frame(
        [a[0] - 1.0, a[1] - 1.0, a[2] + 2.0, a[3] + 2.0],
        Paint::Text,
        2.0,
    )
}

fn frame(r: [f32; 4], paint: Paint, width: f32) -> Vec<Item> {
    let (x1, y1) = (r[0] + r[2], r[1] + r[3]);
    let line = |from, to| Item::Line {
        from,
        to,
        paint,
        width,
    };
    vec![
        line([r[0], r[1]], [x1, r[1]]),
        line([x1, r[1]], [x1, y1]),
        line([x1, y1], [r[0], y1]),
        line([r[0], y1], [r[0], r[1]]),
    ]
}
