//! The colour field of the command dialog as pictures: nothing chosen, a chip chosen, the palette of the module; styles Admin and
//! Simple. `FS_RENDER_SCHEME=dark` for dark, `FS_COMP_SHOTS=<dir>` keeps the pictures.
//!
//! Tests: Pixel tests - skipped (with a message) where there is no graphics adapter. Without `FS_COMP_SHOTS` the pictures are removed.

#[path = "ask_common/mod.rs"]
mod ask_common;

use std::path::PathBuf;

use ask_common::menu_common::composed;
use ask_common::{Rig, rig};
use fs_components_form::ask::{AskField, AskItem, AskKind, CommandAsk};
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;

const SIZE: (u32, u32) = (700, 420);

fn dark() -> bool {
    std::env::var("FS_RENDER_SCHEME").is_ok_and(|v| v == "dark")
}

fn ask(palette: Vec<(String, String)>) -> CommandAsk {
    let mut title = AskField::new("title", AskKind::Text, "Title");
    title.required = true;
    title.hint = Some("The name of the calendar.".to_owned());
    let mut color = AskField::new("color", AskKind::Color { palette }, "Colour");
    color.hint = Some("Appointments of the calendar are drawn in it.".to_owned());
    CommandAsk {
        title: "New calendar".to_owned(),
        items: vec![AskItem::Field(title), AskItem::Field(color)],
        confirm: None,
    }
}

fn shoot(r: &Rig, scene: &str, style: StyleId) {
    let dir = std::env::var_os("FS_COMP_SHOTS").map_or_else(
        || std::env::temp_dir().join(format!("fs-app-color-{}", std::process::id())),
        PathBuf::from,
    );
    std::fs::create_dir_all(&dir).unwrap();
    let tone = if dark() { "dark" } else { "light" };
    let path = dir.join(format!("ask-color-{scene}-{}-{tone}.png", style.name()));
    let canvas = Canvas::new(SIZE.0, SIZE.1, r.h.app.styles());
    match draw_to_png(&canvas, |w, h| composed(&r.h.app, w, h), || {}, &path) {
        Err(RenderError::NoGraphics(why)) => eprintln!("skipped: {why}"),
        other => {
            other.unwrap();
            let picture = image::open(&path).unwrap().to_rgba8();
            let colours: std::collections::HashSet<_> = picture.pixels().map(|p| p.0).collect();
            assert!(colours.len() > 40, "something was drawn");
            if std::env::var_os("FS_COMP_SHOTS").is_none() {
                std::fs::remove_file(&path).unwrap();
            }
        }
    }
}

fn size() -> (f32, f32) {
    (700.0, 420.0)
}

#[test]
fn the_default_palette_with_nothing_chosen() {
    for style in [StyleId::Admin, StyleId::Simple] {
        let r = rig(ask(Vec::new()), style, dark(), size());
        shoot(&r, "none", style);
    }
}

#[test]
fn one_chip_chosen() {
    for style in [StyleId::Admin, StyleId::Simple] {
        let mut r = rig(ask(Vec::new()), style, dark(), size());
        r.h.click("ask-f-color-0-#188038");
        shoot(&r, "chosen", style);
    }
}

#[test]
fn the_palette_a_module_declares() {
    let palette: Vec<(String, String)> = (0..7)
        .map(|n| (format!("color-{n}"), format!("Colour {n}")))
        .collect();
    for style in [StyleId::Admin, StyleId::Simple] {
        let mut r = rig(ask(palette.clone()), style, dark(), size());
        r.h.click("ask-f-color-0-color-4");
        shoot(&r, "declared", style);
    }
}
