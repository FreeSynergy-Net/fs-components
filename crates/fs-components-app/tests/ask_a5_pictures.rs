//! The command dialog, A5, as a picture: an edit with a chosen person and its button "Remove". Run with `FS_RENDER_SCHEME=dark` for dark
//! and `FS_COMP_SHOTS=<dir>` to keep the picture (scene `ask-person-chosen`).
//!
//! Tests: Pixel test - skipped (with a message) where there is no graphics adapter. Without `FS_COMP_SHOTS` the picture is removed.

#[path = "ask_common/mod.rs"]
mod ask_common;

use std::path::PathBuf;
use std::sync::Arc;

use ask_common::menu_common::composed;
use ask_common::rig_with;
use fs_components_form::ask::{AskField, AskItem, AskKind, CommandAsk};
use fs_components_form::form_write::WriteValue;
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;
use fs_components_widgets::person_picker::{Candidate, FakeSource, PersonRef};

fn dark() -> bool {
    std::env::var("FS_RENDER_SCHEME").is_ok_and(|v| v == "dark")
}

#[test]
fn a_chosen_person_with_its_remove_button() {
    for style in [StyleId::Admin, StyleId::Simple] {
        let source = FakeSource::new(vec![
            Candidate::new(PersonRef::new("p1")).named("Grace Hopper"),
        ]);
        let ask = CommandAsk {
            title: "Edit task".to_owned(),
            items: vec![AskItem::Field({
                let mut f = AskField::new("who", AskKind::Person, "Assignee");
                f.values = vec![WriteValue::Text("p1".to_owned())];
                f
            })],
            confirm: None,
        };
        let r = rig_with(ask, style, dark(), (700.0, 500.0), Some(Arc::new(source)));
        let dir = std::env::var_os("FS_COMP_SHOTS").map_or_else(
            || std::env::temp_dir().join(format!("fs-app-a5-{}", std::process::id())),
            PathBuf::from,
        );
        std::fs::create_dir_all(&dir).unwrap();
        let tone = if dark() { "dark" } else { "light" };
        let path = dir.join(format!("ask-person-chosen-{}-{tone}.png", style.name()));
        let canvas = Canvas::new(700, 500, r.h.app.styles());
        match draw_to_png(&canvas, |w, h| composed(&r.h.app, w, h), || {}, &path) {
            Err(RenderError::NoGraphics(why)) => eprintln!("skipped: {why}"),
            other => {
                other.unwrap();
                if std::env::var_os("FS_COMP_SHOTS").is_none() {
                    std::fs::remove_file(&path).unwrap();
                }
            }
        }
    }
}
