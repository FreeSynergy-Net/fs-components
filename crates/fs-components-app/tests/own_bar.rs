//! A surface may bring its own bar (it gets the menus) and do without the status line: the window then has one top line and a
//! body that is as high as the room left.

#[path = "head_common/mod.rs"]
mod head_common;

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_components_app::{AppWidget, Element, Screen, Surface};

struct Own;

impl Surface for Own {
    fn build(&self, width: f32, height: f32) -> Box<dyn Element> {
        Box::new(div().w(width).h(height))
    }
    fn bar(&self, menus: Option<Div>, _width: f32) -> Option<(Div, f32)> {
        let mut bar = div().h(47.0);
        if let Some(menus) = menus {
            bar = bar.child(menus);
        }
        Some((bar, 47.0))
    }
    fn status_line(&self) -> bool {
        false
    }
}

#[test]
fn a_surface_with_its_own_bar_and_no_status_line_draws() {
    let app = AppWidget::new("Own", vec![Screen::new("own", "Own", Arc::new(Own))]).unwrap();
    let dir = std::env::temp_dir().join(format!("fs-own-bar-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("own.png");
    app.picture(400, 300, &file).unwrap();
    assert!(std::fs::metadata(&file).unwrap().len() > 100);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The shell adds its head buttons at the end of the bar of a surface (the button is in every frontend): the settings button
/// of the line `app.settings` is in the own bar, after the menus, and runs the line.
#[test]
fn the_shell_adds_the_settings_button_at_the_end_of_an_own_bar() {
    use head_common::{BUTTON, Line, window_with};
    let (mut h, seen) = window_with(
        AppWidget::new("Own", vec![Screen::new("own", "Own", Arc::new(Own))]).unwrap(),
        Line::Free,
        (800.0, 300.0),
    );
    assert!(h.has(BUTTON));
    let (x, _, w, _) = h.bounds(BUTTON);
    assert!(
        x > 60.0 && x + w <= 800.0,
        "after the menus, in the window: {x} {w}"
    );
    h.click(BUTTON);
    assert_eq!(*seen.lock().unwrap(), ["app.settings"]);
}
