//! The command dialog as pictures: create a person with several fields, a refusal at a field, the deletion (danger); styles Admin and
//! Simple. Run with `FS_RENDER_SCHEME=dark` for dark and `FS_COMP_SHOTS=<dir>` to keep the pictures.
//!
//! Tests: Pixel tests - skipped (with a message) where there is no graphics adapter. Without `FS_COMP_SHOTS` the pictures are removed.

#[path = "ask_common/mod.rs"]
mod ask_common;

use std::path::PathBuf;

use ask_common::menu_common::composed;
use ask_common::{Rig, create_person_filled, delete_person, rig};
use fs_components_form::ask::AskRefused;
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;

const SIZE: (u32, u32) = (700, 1100);

fn dark() -> bool {
    std::env::var("FS_RENDER_SCHEME").is_ok_and(|v| v == "dark")
}

fn shoot(r: &Rig, scene: &str, style: StyleId) {
    let dir = std::env::var_os("FS_COMP_SHOTS").map_or_else(
        || std::env::temp_dir().join(format!("fs-app-a3-{}", std::process::id())),
        PathBuf::from,
    );
    std::fs::create_dir_all(&dir).unwrap();
    let tone = if dark() { "dark" } else { "light" };
    let path = dir.join(format!("ask-{scene}-{}-{tone}.png", style.name()));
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
    (700.0, 1100.0)
}

#[test]
fn create_with_several_fields() {
    for style in [StyleId::Admin, StyleId::Simple] {
        let r = rig(create_person_filled(), style, dark(), size());
        shoot(&r, "create", style);
    }
}

#[test]
fn a_refusal_at_a_field_keeps_the_dialog_open() {
    for style in [StyleId::Admin, StyleId::Simple] {
        let mut r = rig(create_person_filled(), style, dark(), size());
        *r.host.refuse.lock().unwrap() = Some(AskRefused {
            field: Some("name".to_owned()),
            reason: "name-taken".to_owned(),
        });
        r.type_into("ask-f-name-0", "!"); // a refusal needs something to send: an edit nobody changed sends nothing
        r.h.click("ask-ok");
        assert!(r.h.has("ask-f-name-problem"));
        shoot(&r, "refused", style);
    }
}

#[test]
fn the_deletion_asks_as_danger() {
    for style in [StyleId::Admin, StyleId::Simple] {
        let r = rig(delete_person(), style, dark(), size());
        shoot(&r, "delete", style);
    }
}
