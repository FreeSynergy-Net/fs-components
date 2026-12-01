//! Pattern: none (tests) — the time picker drawn offscreen: closed, open with the marked time, light and dark, German words.
//! Needs a graphics adapter; the pictures go to `FS_COMP_SHOTS` (local only).
#![allow(clippy::pedantic)]

#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod ui;

use std::sync::Arc;

use blinc_layout::div::div;
use fs_components_calendar_grid::TimePicker;
use fs_components_fields::{KeysAsText, Look};
use fs_components_styles::StyleId;
use fs_components_words::Locale;
use ui::{draw_tree, layout_with, serial};

const W: f32 = 460.0;
const H: f32 = 330.0;

fn picture(tag: &str, value: Option<u16>, open: bool, dark: bool, stem: &str) {
    let locale = Locale::parse(tag).unwrap();
    ui::set_dark(dark);
    let look = Look::new(StyleId::Admin, dark);
    let p = TimePicker::new("tp", value, look, Arc::new(KeysAsText), &locale, None);
    if open {
        p.popover().open();
    }
    let sheet = fs_components_styles::styles::block_tokens::sheet(look.style);
    let ui = div()
        .w(W)
        .h(H)
        .bg(Look::color(look.palette().ground))
        .p(16.0)
        .child(p.build());
    let mut tree = layout_with(ui, W, H, &sheet);
    tree.process_pending_scroll_refs();
    ui::frame(&mut tree, W, H); // the list scrolls to the marked time on the first frame
    let name = format!("{stem}_{}.png", if dark { "dark" } else { "light" });
    let img = draw_tree(&tree, W as u32, H as u32, &name);
    let ink = ui::ink(&img, (0, 0, W as u32, H as u32), ui::background(&img));
    assert!(ink > if open { 1500 } else { 300 }, "{name}: ink {ink}");
    ui::set_dark(false);
}

#[test]
fn the_closed_picker_shows_the_field_and_the_trigger() {
    let _g = serial();
    for dark in [false, true] {
        picture("en", Some(14 * 60 + 30), false, dark, "timepicker_closed");
    }
}

#[test]
fn the_open_picker_shows_the_list_with_the_time_marked_in_the_middle() {
    let _g = serial();
    for dark in [false, true] {
        picture("en", Some(14 * 60 + 30), true, dark, "timepicker_open_en");
    }
    picture(
        "de",
        Some(23 * 60 + 45),
        true,
        false,
        "timepicker_open_de_end",
    );
}
