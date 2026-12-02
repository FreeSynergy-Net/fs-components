//! The settings button at the end of the window's head as pictures: light and dark, "ready" (the line is free) and "coming" (the line is
//! locked; a press opens the reason as a tooltip and says it in the status line). Style of the shell chosen through `use_style` (the
//! theme carries it). The tone is set by the test itself (`FS_RENDER_SCHEME`, one test of this file at a time); `FS_COMP_SHOTS=<dir>`
//! keeps the pictures (`head-settings-<light|dark>-<ready|coming>.png`, one name per test).
//!
//! Tests: Pixel tests - skipped (with a message) where there is no graphics adapter. Without `FS_COMP_SHOTS` the pictures are removed.
//! The button is in the picture (its box holds more than one colour); a coming button differs from a ready one, and the status line
//! of a coming window says the reason (more colours than the empty line of a ready one).
//!
//! Finding (tooltip): the bubble of a locked button sits in the flow of its host, in the bar of 44 pixels with `overflow: hidden`, so it
//! is cut off there (and it is wider than the room to the right edge); the reason is therefore also said in the status line.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

#[path = "head_common/mod.rs"]
mod head_common;

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use fs_components_render::{Canvas, RenderError, draw_to_png, use_style};
use fs_components_styles::StyleId;
use head_common::menu_common::{Harness, composed};
use head_common::{BUTTON, Line, window};
use image::RgbaImage;

const SIZE: (u32, u32) = (800, 200);

/// The tone and the style are process-wide: one test of this file at a time.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// A picture, and how many colours the box of the status line and of the button hold.
struct Shot {
    picture: RgbaImage,
    status: usize,
}

fn colours(picture: &RgbaImage, (x, y, w, h): (f32, f32, f32, f32)) -> usize {
    let part =
        image::imageops::crop_imm(picture, x as u32, y as u32, w as u32, h as u32).to_image();
    part.pixels().map(|p| p.0).collect::<HashSet<_>>().len()
}

/// The picture of a window with the line as `line` says, drawn to `name` (kept with `FS_COMP_SHOTS`, else removed); `None` where there
/// is no graphics adapter. A coming button is pressed first. The scheme is set under the lock; it is read when the picture is drawn.
fn shoot(tone: &str, line: Line, name: &str) -> Option<Shot> {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    // SAFETY: every test of this binary holds the lock above while it sets and reads the variable.
    unsafe { std::env::set_var("FS_RENDER_SCHEME", tone) };
    use_style(Some(StyleId::Admin));
    let (mut h, _) = window(line, (SIZE.0 as f32, SIZE.1 as f32));
    if matches!(line, Line::Coming) {
        h.click(BUTTON);
        h.settle();
    }
    let drawn = draw(&h, name);
    use_style(None);
    match drawn {
        Err(RenderError::NoGraphics(why)) => {
            eprintln!("skipped: {why}");
            None
        }
        other => {
            let picture = other.unwrap();
            let own = colours(&picture, h.bounds(BUTTON));
            assert!(own > 3, "the button is drawn: {own} colours in its box");
            let status = colours(&picture, h.bounds("fs-app-status"));
            Some(Shot { picture, status })
        }
    }
}

fn draw(h: &Harness, name: &str) -> Result<RgbaImage, RenderError> {
    let kept = std::env::var_os("FS_COMP_SHOTS").map(PathBuf::from);
    let dir = kept.clone().unwrap_or_else(|| {
        std::env::temp_dir().join(format!("fs-app-head-{}", std::process::id()))
    });
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    let canvas = Canvas::new(SIZE.0, SIZE.1, h.app.styles());
    draw_to_png(&canvas, |w, hh| composed(&h.app, w, hh), || {}, &path)?;
    let picture = image::open(&path).unwrap().to_rgba8();
    if kept.is_none() || name.ends_with("-ref.png") {
        std::fs::remove_file(&path).unwrap();
    }
    Ok(picture)
}

/// The coming picture of `tone` is not the ready one, and its status line is not empty.
fn coming(tone: &str) {
    let Some(ready) = shoot(tone, Line::Free, &format!("head-settings-{tone}-ref.png")) else {
        return;
    };
    let name = format!("head-settings-{tone}-coming.png");
    let shot = shoot(tone, Line::Coming, &name).unwrap();
    assert_ne!(
        ready.picture.as_raw(),
        shot.picture.as_raw(),
        "{tone}: coming is not ready"
    );
    assert!(
        shot.status > ready.status,
        "{tone}: the status line says the reason ({} > {})",
        shot.status,
        ready.status
    );
}

#[test]
fn light_ready() {
    shoot("light", Line::Free, "head-settings-light-ready.png");
}

#[test]
fn dark_ready() {
    shoot("dark", Line::Free, "head-settings-dark-ready.png");
}

#[test]
fn light_coming() {
    coming("light");
}

#[test]
fn dark_coming() {
    coming("dark");
}
