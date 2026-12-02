//! What the tests of the settings button in the head share: a window with the menu of a program whose line `app.settings` is free,
//! locked with a reason, or not there at all, and a log of what the program was asked.
//!
//! Tests: Test fixture (menus, a window and a log).

#![allow(dead_code)]

#[path = "../menu_common/mod.rs"]
pub mod menu_common;

use std::sync::{Arc, Mutex};

use fs_components_app::{AppWidget, Menu, MenuEntry};
pub use menu_common::Harness;

/// The id of the button (a second view of the line, so another id than `fs-app-menu-entry-app.settings`).
pub const BUTTON: &str = "fs-app-head-settings";
/// The reason the locked line gives.
pub const WHY: &str = "Coming in a later version.";

/// How the line `app.settings` of the program is.
#[derive(Clone, Copy)]
pub enum Line {
    /// There is no such line.
    Missing,
    /// The line is free.
    Free,
    /// The line is locked, with a reason (the state "coming").
    Coming,
}

/// The ids the program was asked for.
pub type Log = Arc<Mutex<Vec<String>>>;

/// The menus of a program: the menu "Program" with a line to quit and the line `app.settings` as `line` says.
pub fn menus(line: Line) -> Vec<Menu> {
    let settings = MenuEntry::new("app.settings", "Settings");
    let mut entries = match line {
        Line::Missing => vec![],
        Line::Free => vec![settings],
        Line::Coming => vec![settings.disabled_because(WHY)],
    };
    entries.push(MenuEntry::new("app.quit", "Quit"));
    vec![Menu::new("Program", entries)]
}

/// A window of `size` with these menus, and the log of what the program is asked.
pub fn window(line: Line, size: (f32, f32)) -> (Harness, Log) {
    window_with(AppWidget::new("Head", vec![]).unwrap(), line, size)
}

/// The same for an app that is made already (with screens).
pub fn window_with(app: AppWidget, line: Line, size: (f32, f32)) -> (Harness, Log) {
    let log = Log::default();
    let sink = Arc::clone(&log);
    app.set_menus(menus(line), move |id| {
        sink.lock().unwrap().push(id.to_owned());
    })
    .unwrap();
    (Harness::new(app, size.0, size.1), log)
}
