//! The style of a dialog is asked at EACH opening (`BlincOverlays::with_style`), not fixed at the start: a window whose theme is known
//! only after the overlays were made (light first, dark later) gets its second dialog in dark.
//!
//! Tests: Pixel test - the ground of a text field is read from the picture (the field takes its colours from the `Look`); skipped (with a
//! message) where there is no graphics adapter. `FS_COMP_SHOTS=<dir>` keeps the pictures (`dark-style-first-light.png`,
//! `dark-style-second-dark.png`).
//!
//! Mutant (the test turns red): the style is read once, when the overlays are made (`self.style` is called at `with_style`, not in `ask`).

#![allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]

#[path = "row_common/mod.rs"]
mod row_common;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fs_components_app::{AppWidget, AskEnv, AskWords, BlincOverlays, OverlayStyle, Screen};
use fs_components_fields::Look;
use fs_components_form::overlays::{AskRequest, Overlays};
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;
use row_common::ask_common::menu_common::{Harness, composed};
use row_common::ask_common::{say, sheet};
use row_common::{Page, task_ask};

/// The luminance of the ground of the date field in a picture of the window now, or `None` without a graphics adapter.
fn ground(h: &Harness, name: &str) -> Option<u32> {
    let dir = std::env::var_os("FS_COMP_SHOTS").map_or_else(
        || std::env::temp_dir().join(format!("fs-app-dark-{}", std::process::id())),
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
    let (x, y, _, hh) = h.bounds("ask-g1-f-start-0-year");
    let picture = image::open(&path).unwrap().to_rgba8();
    let p = picture.get_pixel(x as u32 + 5, (y + hh / 2.0) as u32).0;
    if std::env::var_os("FS_COMP_SHOTS").is_none() {
        std::fs::remove_file(&path).unwrap();
    }
    Some((u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2])) / 3)
}

fn open(overlays: &BlincOverlays, h: &mut Harness) {
    overlays.ask(AskRequest {
        origin: "x".to_owned(),
        ask: task_ask("New task", false),
        on_submit: Arc::new(|_| Ok(())),
        on_cancel: Arc::new(|| {}),
    });
    h.rebuild();
    h.settle();
}

#[test]
fn the_second_dialog_takes_the_style_of_its_opening() {
    let app = AppWidget::new(
        "Dark",
        vec![Screen::new(
            "a",
            "A",
            Arc::new(Page(sheet(StyleId::Admin), false)),
        )],
    )
    .unwrap();
    let mut h = Harness::new(app, 700.0, 1100.0);
    let dark = Arc::new(AtomicBool::new(false));
    let now = Arc::clone(&dark);
    let overlays = BlincOverlays::new(Arc::new(|k: &str| k.to_owned()))
        .with_dialogs(
            AskEnv::new(Look::new(StyleId::Admin, false))
                .say(say())
                .words(AskWords::default()),
        )
        .with_style(Arc::new(move || -> OverlayStyle {
            Look::new(StyleId::Admin, now.load(Ordering::Relaxed))
        }));
    open(&overlays, &mut h);
    let Some(first) = ground(&h, "dark-style-first-light.png") else {
        return;
    };
    overlays.close();
    // the window learns its theme: from now on dark
    dark.store(true, Ordering::Relaxed);
    open(&overlays, &mut h);
    let second = ground(&h, "dark-style-second-dark.png").unwrap();
    assert!(
        second + 60 < first,
        "the second dialog is dark: date field ground {first} (first, light) -> {second} (second)"
    );
    overlays.close();
}
