//! Pattern: Dependency Injection (test) — the graph drawn offscreen in all four styles, light and dark, and the choice of a step.
//! They need a graphics adapter. The pictures go to `FS_COMP_SHOTS` (local only).
#![allow(clippy::pedantic)]
mod support;
#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod ui;

use std::sync::{Arc, Mutex};

use fs_components_fields::Look;
use fs_components_steps_graph::*;
use fs_components_styles::StyleId;
use ui::{draw_tree, layout, serial};

const W: f32 = 1800.0;
const H: f32 = 340.0;

fn shot(style: StyleId, dark: bool) -> Option<image::RgbaImage> {
    let _g = serial();
    ui::set_dark(dark);
    ui::init_runtime();
    let mut g = StepsGraph::new(
        &format!("steps-{style:?}-{dark}"),
        Arc::new(support::source()),
        Look::new(style, dark),
    );
    let tree = layout(g.element(W, H).w(W).h(H), W, H);
    let img = ui::has_fonts().then(|| {
        let name = format!(
            "steps-graph-{style:?}-{}.png",
            if dark { "dark" } else { "light" }
        );
        draw_tree(&tree, W as u32, H as u32, &name)
    });
    ui::set_dark(false);
    img
}

#[test]
fn the_flow_is_drawn_in_every_style_light_and_dark() {
    for style in [
        StyleId::Admin,
        StyleId::Simple,
        StyleId::Apple,
        StyleId::Windows,
    ] {
        for dark in [false, true] {
            if let Some(img) = shot(style, dark) {
                let bg = ui::background(&img);
                assert!(
                    ui::ink(&img, (0, 0, W as u32, H as u32), bg) > 3000,
                    "{style:?} dark={dark}"
                );
            }
        }
    }
}

#[derive(Default)]
struct Log(Mutex<Vec<String>>);
impl StepsEvents for Log {
    fn select_step(&self, id: &str) {
        self.0.lock().unwrap().push(id.into());
    }
}

#[test]
fn the_host_hears_nothing_until_the_reader_chooses() {
    let _g = serial();
    let log = Arc::new(Log::default());
    let g = StepsGraph::new(
        "steps-events",
        Arc::new(support::source()),
        Look::new(StyleId::Admin, false),
    )
    .events(log.clone());
    g.pump();
    assert!(log.0.lock().unwrap().is_empty());
}
