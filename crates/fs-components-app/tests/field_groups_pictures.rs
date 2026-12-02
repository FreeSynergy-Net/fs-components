//! The block `field-groups` as pictures: the settings in four groups, none changeable yet, one locked by the module; and the same with
//! the reason of a value open after a press. Styles Admin and Simple (chosen through `use_style`, so the theme carries the style). Run
//! with `FS_RENDER_SCHEME=dark` for dark and `FS_COMP_SHOTS=<dir>` to keep the pictures (`fg-<scene>-<style>-<light|dark>.png`, one
//! name per scene, style and tone).
//!
//! Tests: Pixel tests - skipped (with a message) where there is no graphics adapter. Without `FS_COMP_SHOTS` the pictures are removed.
//! The pictures of the two styles differ, and the one with the reason open differs from the one without.

#[path = "field_groups_common/mod.rs"]
mod field_groups_common;

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use field_groups_common::menu_common::composed;
use field_groups_common::{Harness, window};
use fs_components_render::{Canvas, RenderError, draw_to_png, use_style};
use fs_components_styles::StyleId;
use image::RgbaImage;

const SIZE: (u32, u32) = (700, 640);
const STYLES: [StyleId; 2] = [StyleId::Admin, StyleId::Simple];

/// The style chosen with `use_style` is process-wide: one test of this file at a time.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn dark() -> bool {
    std::env::var("FS_RENDER_SCHEME").is_ok_and(|v| v == "dark")
}

/// The picture of the window, or `None` where there is no graphics adapter.
fn shoot(h: &Harness, scene: &str, style: StyleId) -> Option<RgbaImage> {
    let dir = std::env::var_os("FS_COMP_SHOTS").map_or_else(
        || std::env::temp_dir().join(format!("fs-app-fg-{}", std::process::id())),
        PathBuf::from,
    );
    std::fs::create_dir_all(&dir).unwrap();
    let tone = if dark() { "dark" } else { "light" };
    let path = dir.join(format!("fg-{scene}-{}-{tone}.png", style.name()));
    let canvas = Canvas::new(SIZE.0, SIZE.1, h.app.styles());
    match draw_to_png(&canvas, |w, h2| composed(&h.app, w, h2), || {}, &path) {
        Err(RenderError::NoGraphics(why)) => {
            eprintln!("skipped: {why}");
            None
        }
        other => {
            other.unwrap();
            let picture = image::open(&path).unwrap().to_rgba8();
            let colours: std::collections::HashSet<_> = picture.pixels().map(|p| p.0).collect();
            assert!(colours.len() > 40, "something was drawn");
            if std::env::var_os("FS_COMP_SHOTS").is_none() {
                std::fs::remove_file(&path).unwrap();
            }
            Some(picture)
        }
    }
}

#[allow(clippy::cast_precision_loss)]
fn size() -> (f32, f32) {
    (SIZE.0 as f32, SIZE.1 as f32)
}

#[test]
fn settings_in_four_groups_in_two_styles() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let mut taken = Vec::new();
    for style in STYLES {
        use_style(Some(style));
        taken.push(shoot(&window(style, dark(), size()), "settings", style));
    }
    use_style(None);
    if let [Some(a), Some(b)] = &taken[..] {
        assert_ne!(a.as_raw(), b.as_raw(), "the two styles look different");
    }
}

#[test]
fn the_reason_of_a_value_is_open_after_a_press() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    for style in STYLES {
        use_style(Some(style));
        let mut h = window(style, dark(), size());
        let closed = shoot(&h, "settings", style);
        h.click("ask-g1-f-look.theme-value");
        let open = shoot(&h, "tooltip", style);
        if let (Some(closed), Some(open)) = (closed, open) {
            assert_ne!(closed.as_raw(), open.as_raw(), "the reason is drawn");
        }
    }
    use_style(None);
}
