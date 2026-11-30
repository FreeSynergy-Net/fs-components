//! The text of the page behind a dialog lies under the scrim: it is dimmed with the ground, it does not shine through.
//!
//! Tests: Pixel test - the strongest text pixel of a row of the page (furthest from the ground of the row) is read from a picture
//! without a dialog and from one with the dialog open; with the scrim over the text the second is clearly weaker. Skipped (with a
//! message) where there is no graphics adapter. `FS_COMP_SHOTS=<dir>` keeps the pictures (`overlay-text-<page>-closed.png`,
//! `overlay-text-<page>-open.png`).
//!
//! Mutant (the test turns red): the dialog is opened without the scrim over the text (the fix of `command_dialog/open.rs` removed).

#![allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]

#[path = "row_common/mod.rs"]
mod row_common;

use std::path::PathBuf;
use std::sync::Arc;

use blinc_core::Color;
use blinc_layout::div::div;
use blinc_layout::stack::stack;
use blinc_layout::text::text;
use blinc_layout::widgets::scroll::scroll;
use fs_components_app::{AppWidget, AskEnv, AskWords, BlincOverlays, Element, Screen, Surface};
use fs_components_fields::Look;
use fs_components_form::overlays::{AskRequest, Overlays};
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;
use row_common::ask_common::menu_common::{Harness, composed};
use row_common::ask_common::{say, sheet};
use row_common::task_ask;

/// A dark page with bright text: dimmed by the scrim, the text must get darker; a text that is not dimmed stays bright.
#[derive(Clone, Copy)]
enum Shape {
    Plain,
    Stacked,
    Scrolled,
}

struct BrightPage(Shape);

impl Surface for BrightPage {
    fn build(&self, width: f32, height: f32) -> Box<dyn Element> {
        let white = Color::rgb(1.0, 1.0, 1.0);
        let row = || {
            div()
                .id("row-t1")
                .h(32.0)
                .child(text("Buy milk").color(white))
        };
        let ground = Color::rgb(0.1, 0.1, 0.1);
        let page = div().id("page").w(width).h(height).p(24.0).bg(ground);
        Box::new(match self.0 {
            Shape::Plain => page.child(row()),
            // the text in the second layer of a Blinc stack (depth 2)
            Shape::Stacked => page.child(
                stack()
                    .w_full()
                    .h_full()
                    .child(div().w_full().h_full())
                    .child(div().w_full().h_full().child(row())),
            ),
            Shape::Scrolled => page.child(scroll().w_full().h(400.0).content(row())),
        })
    }
    fn styles(&self) -> String {
        format!(
            "{}{}",
            fs_components_widgets::styles(),
            sheet(StyleId::Admin)
        )
    }
}

fn lum(p: [u8; 4]) -> i32 {
    (i32::from(p[0]) + i32::from(p[1]) + i32::from(p[2])) / 3
}

/// How far the strongest text pixel of the row `t1` lies from the ground of the row, or `None` without a graphics adapter.
fn text_strength(h: &Harness, name: &str) -> Option<i32> {
    let dir = std::env::var_os("FS_COMP_SHOTS").map_or_else(
        || std::env::temp_dir().join(format!("fs-app-overlay-text-{}", std::process::id())),
        PathBuf::from,
    );
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    let canvas = Canvas::new(700, 1100, h.app.styles());
    match draw_to_png(&canvas, |w, hh| composed(&h.app, w, hh), || {}, &path) {
        Err(RenderError::NoGraphics(why)) => {
            eprintln!("skipped: {why}");
            return None;
        }
        other => other.unwrap(),
    }
    let (x, y, _, hh) = h.bounds("row-t1");
    let picture = image::open(&path).unwrap().to_rgba8();
    // the ground: a pixel of the row right of the text
    let ground = lum(picture.get_pixel(x as u32 + 400, (y + hh / 2.0) as u32).0);
    let mut best = 0;
    for py in y as u32..(y + hh) as u32 {
        for px in x as u32..x as u32 + 300 {
            best = best.max((lum(picture.get_pixel(px, py).0) - ground).abs());
        }
    }
    eprintln!("{name}: ground {ground}, strongest text pixel {best} from it");
    if std::env::var_os("FS_COMP_SHOTS").is_none() {
        std::fs::remove_file(&path).unwrap();
    }
    Some(best)
}

fn check(shape: Shape, tag: &str) {
    let app = AppWidget::new(
        "Text",
        vec![Screen::new("a", "A", Arc::new(BrightPage(shape)))],
    )
    .unwrap();
    let mut h = Harness::new(app, 700.0, 1100.0);
    let overlays = BlincOverlays::new(Arc::new(|k: &str| k.to_owned())).with_dialogs(
        AskEnv::new(Look::new(StyleId::Admin, false))
            .say(say())
            .words(AskWords::default()),
    );
    let Some(closed) = text_strength(&h, &format!("overlay-text-{tag}-closed.png")) else {
        return;
    };
    overlays.ask(AskRequest {
        origin: "x".to_owned(),
        ask: task_ask("New task", false),
        on_submit: Arc::new(|_| Ok(())),
        on_cancel: Arc::new(|| {}),
    });
    h.rebuild();
    h.settle();
    let open = text_strength(&h, &format!("overlay-text-{tag}-open.png")).unwrap();
    overlays.close();
    assert!(
        open * 10 < closed * 7,
        "the text of the page lies under the scrim: strongest text pixel {closed} (no dialog) -> {open} (dialog open) on the {tag} page; it must fall below 70 %"
    );
}

#[test]
fn the_text_of_a_plain_page_is_dimmed_under_the_dialog() {
    check(Shape::Plain, "plain");
}

#[test]
fn the_text_in_a_second_stack_layer_is_dimmed_under_the_dialog() {
    check(Shape::Stacked, "stacked");
}

#[test]
fn the_text_in_a_scroll_area_is_dimmed_under_the_dialog() {
    check(Shape::Scrolled, "scrolled");
}
