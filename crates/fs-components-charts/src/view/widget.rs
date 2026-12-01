//! The chart as a widget: a Blinc canvas that draws the scene.
//!
//! Pattern: Adapter + Facade — `ChartView` holds the chart and the caller's labels, and returns a
//! Blinc element (behind `impl Element`) of the size the caller asks for. The layout is made when
//! the canvas first draws at a size and kept until the size changes.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use blinc_layout::canvas::canvas;
use blinc_layout::div::Div;
use blinc_layout::prelude::{div, text};

use super::draw::draw;
use super::hover;
use super::look::Look;
use super::measure::BlincMeasure;
use super::rotated;
use crate::Element;
use crate::alt::TextAlternative;
use crate::chart::Chart;
use crate::labels::Labels;
use crate::pointer::{ChartEvents, ChartIntent, Pointer};
use crate::scene::{Paint, Scene, TextSize};

/// How many rows the table of the text alternative lists by default.
pub const ALT_ROWS: usize = 200;

/// A chart ready to be placed in a layout.
#[derive(Clone)]
pub struct ChartView {
    chart: Arc<Chart>,
    labels: Labels,
    events: Option<Arc<dyn ChartEvents>>,
}

impl ChartView {
    /// A view of `chart` with the caller's words.
    pub fn new(chart: Chart, labels: Labels) -> Self {
        Self {
            chart: Arc::new(chart),
            labels,
            events: None,
        }
    }

    /// Register the host's observer: it hears `Hover`, `Leave` and `Pick` intents (mouse only).
    /// Without it the chart still shows the hover value; it tells nobody.
    #[must_use]
    pub fn on_events(mut self, events: Arc<dyn ChartEvents>) -> Self {
        self.events = Some(events);
        self
    }

    /// The chart.
    pub fn chart(&self) -> &Chart {
        &self.chart
    }

    /// The text alternative (summary and data table), for a screen reader or a "show data" view.
    pub fn text_alternative(&self) -> TextAlternative {
        self.chart.text_alternative(&self.labels, ALT_ROWS)
    }

    /// The size the spec asks for, with the theme's text sizes.
    pub fn natural_size(&self) -> (f32, f32) {
        let look = Look::current();
        self.chart
            .natural_size(&self.labels, &BlincMeasure, &look.metrics)
    }

    /// The layout at a size, with the theme's text sizes (for tests and hit testing).
    pub fn scene(&self, width: f32, height: f32) -> Scene {
        let look = Look::current();
        self.chart
            .scene(width, height, &self.labels, &BlincMeasure, &look.metrics)
    }

    /// The element of `width` x `height` pixels: a canvas, and the rotated labels over it.
    ///
    /// The layout is made now, with the theme's text sizes and the text measurer Blinc has
    /// installed; build again when the theme or the size changes.
    pub fn build(&self, width: f32, height: f32) -> impl Element + use<> {
        self.build_hovering(width, height, None)
    }

    /// As [`ChartView::build`], with the mark number `hover` (index into `scene().hits`) already
    /// hovered: for a picture of the hover value and for a host that rebuilds while the pointer rests.
    pub fn build_hovering(
        &self,
        width: f32,
        height: f32,
        hover: Option<usize>,
    ) -> impl Element + use<> {
        let look = Look::current();
        let mut root = div().relative().w(width).h(height);
        let wanted = self.chart.series_names(&self.labels).len();
        if wanted > look.series.len() {
            let reason = format!(
                "{wanted} colour categories, but the theme offers {} colours that can be told apart",
                look.series.len()
            );
            let words = Labels::fill(&self.labels.cannot_draw, &[("reason", &reason)]);
            return root.child(
                text(words)
                    .size(look.px(TextSize::Label))
                    .color(look.colour(Paint::Muted)),
            );
        }
        let scene = Rc::new(self.scene(width, height));
        let drawn = Rc::clone(&scene);
        let pointer = Rc::new(Cell::new(Pointer::at(hover)));
        let (shown, wants) = (Rc::clone(&pointer), Rc::clone(&pointer));
        root = root.child(
            canvas(move |ctx, _| {
                let look = Look::current();
                draw(ctx, &drawn, &look, &BlincMeasure);
                if let Some(hit) = shown.get().hovered().and_then(|i| drawn.hits.get(i)) {
                    let top = Scene {
                        items: hover::items(&drawn, hit, &look, &BlincMeasure),
                        ..Scene::default()
                    };
                    draw(ctx, &top, &look, &BlincMeasure);
                }
            })
            .redraw_while(move || wants.get().hovered().is_some())
            .w(width)
            .h(height),
        );
        root = self.pointer_events(root, &scene, &pointer);
        for e in rotated::elements(&scene, &look, &BlincMeasure) {
            root = root.child(e);
        }
        root
    }

    /// Mouse handlers on the chart's root: move and leave drive the hover, a click picks.
    fn pointer_events(&self, root: Div, scene: &Rc<Scene>, pointer: &Rc<Cell<Pointer>>) -> Div {
        let tell = |events: &Option<Arc<dyn ChartEvents>>, i: Option<ChartIntent>| {
            if let (Some(e), Some(i)) = (events, i) {
                e.intent(&i);
            }
        };
        let (ev_move, ev_leave, ev_pick) = (
            self.events.clone(),
            self.events.clone(),
            self.events.clone(),
        );
        let (s_move, s_pick) = (Rc::clone(scene), Rc::clone(scene));
        let (p_move, p_leave) = (Rc::clone(pointer), Rc::clone(pointer));
        root.on_mouse_move(move |c| {
            let mut p = p_move.get();
            let i = p.moved(&s_move, c.local_x, c.local_y);
            p_move.set(p);
            tell(&ev_move, i);
        })
        .on_hover_leave(move |_| {
            let mut p = p_leave.get();
            let i = p.left();
            p_leave.set(p);
            tell(&ev_leave, i);
        })
        .on_click(move |c| {
            tell(
                &ev_pick,
                Pointer::default().pressed(&s_pick, c.local_x, c.local_y),
            );
        })
    }
}

/// The element shown in place of a chart that cannot be drawn: the reason, in the caller's words.
pub fn notice(
    labels: &Labels,
    reason: &str,
    width: f32,
    height: f32,
    look: &Look,
) -> impl Element + use<> {
    let words = Labels::fill(&labels.cannot_draw, &[("reason", reason)]);
    div().w(width).h(height).child(
        text(words)
            .size(look.px(TextSize::Label))
            .color(look.colour(Paint::Muted)),
    )
}
