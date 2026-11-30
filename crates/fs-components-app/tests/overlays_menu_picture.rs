//! The menu of a `MenuRequest` as a picture: a record menu with a line that asks for fields ("..."), a plain line, a danger line
//! locked with its reason, in the styles Admin and Simple. Light or dark by `FS_RENDER_SCHEME=dark`; `FS_COMP_SHOTS=<dir>` keeps the
//! pictures (scene `overlay-menu-<style>-<scheme>`); without it they are removed.
//!
//! Tests: Pixel tests - skipped (with a message) where there is no graphics adapter.

#[path = "context_common/mod.rs"]
mod context_common;
#[path = "menu_common/mod.rs"]
mod menu_common;

use std::path::PathBuf;
use std::sync::Arc;

use context_common::rig;
use fs_components_app::BlincOverlays;
use fs_components_form::form_write::WriteRefused;
use fs_components_form::menu::{Asks, MenuLine};
use fs_components_form::overlays::{MenuRequest, Overlays};
use fs_components_render::{Canvas, RenderError, draw_to_png};
use fs_components_styles::StyleId;
use menu_common::composed;

const SIZE: (u32, u32) = (800, 500);

fn scheme() -> &'static str {
    if std::env::var("FS_RENDER_SCHEME").is_ok_and(|v| v == "dark") {
        "dark"
    } else {
        "light"
    }
}

fn line(entry: &str, label: &str) -> MenuLine {
    let mut l = MenuLine::plain(entry.to_owned());
    label.clone_into(&mut l.label);
    l
}

#[test]
fn a_record_menu_with_a_locked_line_and_its_reason() {
    for style in [StyleId::Admin, StyleId::Simple] {
        fs_components_render::use_style(Some(style));
        let mut r = rig(800.0, 500.0);
        let overlays = BlincOverlays::new(Arc::new(|key: &str| match key {
            "menu.refused.not-yours" => "Only the owner may delete".to_owned(),
            other => other.to_owned(),
        }));
        overlays.open_menu(MenuRequest {
            origin: "fs-app-menus".to_owned(),
            at: (300.0, 160.0),
            lines: vec![
                line("task.edit", "Edit task").asking(Asks::Fields),
                line("task.done", "Mark done"),
                line("task.delete", "Delete task")
                    .locked(WriteRefused::new("not-yours"))
                    .asking(Asks::Confirm { danger: true }),
            ],
            on_choose: Arc::new(|_| {}),
        });
        r.h.frame();
        // A press on the locked line opens the tooltip that says why (the reason is not a line of its own).
        r.h.click("fs-app-menu-entry-task.delete");
        r.h.frame();
        r.h.frame();
        let dir = std::env::var_os("FS_COMP_SHOTS").map_or_else(
            || std::env::temp_dir().join(format!("fs-overlay-menu-{}", std::process::id())),
            PathBuf::from,
        );
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("overlay-menu-{style:?}-{}.png", scheme()).to_lowercase());
        let canvas = Canvas::new(SIZE.0, SIZE.1, r.h.app.styles());
        match draw_to_png(&canvas, |w, h| composed(&r.h.app, w, h), || {}, &path) {
            Err(RenderError::NoGraphics(why)) => eprintln!("skipped: {why}"),
            other => {
                other.unwrap();
                let picture = image::open(&path).unwrap().to_rgba8();
                let colours: std::collections::HashSet<_> = picture.pixels().map(|p| p.0).collect();
                assert!(colours.len() > 20, "something was drawn");
                if std::env::var_os("FS_COMP_SHOTS").is_none() {
                    std::fs::remove_file(&path).unwrap();
                }
            }
        }
    }
}
