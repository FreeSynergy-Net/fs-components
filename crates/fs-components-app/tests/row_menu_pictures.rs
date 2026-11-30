//! The way of a menu line as pictures: a task row with its menu open (one line locked with its reason), the "Edit" dialog with the values of
//! the record, and "New task" over the empty state; styles Admin and Simple. Run with `FS_RENDER_SCHEME=dark` for dark and
//! `FS_COMP_SHOTS=<dir>` to keep the pictures (scenes `row-menu`, `row-edit`, `row-new`).
//!
//! Tests: Pixel tests - skipped (with a message) where there is no graphics adapter. Without `FS_COMP_SHOTS` the pictures are removed.

#![allow(clippy::assert_is_empty, clippy::doc_markdown)]

#[path = "row_common/mod.rs"]
mod row_common;

use std::path::PathBuf;
use std::sync::Arc;

use fs_components_form::overlays::{AskRequest, Overlays};
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;
use row_common::ask_common::menu_common::composed;
use row_common::{Rig, rig_with, task_ask};

const SIZE: (u32, u32) = (700, 1100);

fn dark() -> bool {
    std::env::var("FS_RENDER_SCHEME").is_ok_and(|v| v == "dark")
}

fn shoot(r: &Rig, scene: &str, style: StyleId) {
    let dir = std::env::var_os("FS_COMP_SHOTS").map_or_else(
        || std::env::temp_dir().join(format!("fs-app-a4-{}", std::process::id())),
        PathBuf::from,
    );
    std::fs::create_dir_all(&dir).unwrap();
    let tone = if dark() { "dark" } else { "light" };
    let path = dir.join(format!("{scene}-{}-{tone}.png", style.name()));
    let canvas = Canvas::new(SIZE.0, SIZE.1, r.h.app.styles());
    match draw_to_png(&canvas, |w, h| composed(&r.h.app, w, h), || {}, &path) {
        Err(RenderError::NoGraphics(why)) => eprintln!("skipped: {why}"),
        other => {
            other.unwrap();
            let picture = image::open(&path).unwrap().to_rgba8();
            let colours: std::collections::HashSet<_> = picture.pixels().map(|p| p.0).collect();
            assert!(colours.len() > 30, "something was drawn");
            if std::env::var_os("FS_COMP_SHOTS").is_none() {
                std::fs::remove_file(&path).unwrap();
            }
        }
    }
}

#[test]
fn a_task_row_with_its_menu_open_and_a_locked_line() {
    for style in [StyleId::Admin, StyleId::Simple] {
        let mut r = rig_with("t3", style, dark(), false);
        r.open_menu();
        r.h.click("fs-app-menu-entry-task.delete");
        r.h.frame();
        shoot(&r, "row-menu", style);
    }
}

#[test]
fn the_edit_dialog_has_the_values_of_the_record() {
    for style in [StyleId::Admin, StyleId::Simple] {
        let mut r = rig_with("t1", style, dark(), false);
        r.open_menu();
        r.h.click("fs-app-menu-entry-task.edit");
        r.h.settle();
        shoot(&r, "row-edit", style);
    }
}

#[test]
fn new_task_over_the_empty_state() {
    for style in [StyleId::Admin, StyleId::Simple] {
        let mut r = rig_with("t1", style, dark(), true);
        r.overlays.ask(AskRequest {
            origin: "new-task".to_owned(),
            ask: task_ask("New task", false),
            on_submit: Arc::new(|_| Ok(())),
            on_cancel: Arc::new(|| {}),
        });
        r.h.rebuild();
        r.h.settle();
        shoot(&r, "row-new", style);
    }
}
