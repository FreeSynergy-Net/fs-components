//! Pattern: none (tests) — the date picker drawn offscreen: closed (field and trigger), open (the small month under it), light and
//! dark, English and German names. Needs a graphics adapter; the pictures go to `FS_COMP_SHOTS` (local only).
#![allow(clippy::pedantic)]

#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod ui;

use std::sync::Arc;

use blinc_layout::div::div;
use fs_components_calendar_grid::{DatePicker, Day};
use fs_components_fields::{KeysAsText, Look};
use fs_components_mf2::{DateDir, date_names};
use fs_components_styles::StyleId;
use fs_components_words::Locale;
use ui::{draw_tree, layout_with, serial};

const W: f32 = 600.0;
const H: f32 = 330.0;

fn picture(tag: &str, open: bool, dark: bool, stem: &str) {
    let dir = DateDir::new(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../fs-components-mf2/tests/data/packed"),
    );
    let locale = Locale::parse(tag).unwrap();
    ui::set_dark(dark);
    let day = Day::new(2026, 11, 10).unwrap();
    let p = DatePicker::new(
        "dp",
        Some(day),
        Day::new(2026, 11, 30),
        Look::new(StyleId::Admin, dark),
        Arc::new(KeysAsText),
        &locale,
        date_names(&dir, &locale),
        None,
    );
    if open {
        p.popover().open();
    }
    let look = Look::new(StyleId::Admin, dark);
    let sheet = fs_components_styles::styles::block_tokens::sheet(look.style);
    let ui = div()
        .w(W)
        .h(H)
        .bg(Look::color(look.palette().ground))
        .p(16.0)
        .child(p.build());
    let tree = layout_with(ui, W, H, &sheet);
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
        picture("en", false, dark, "datepicker_closed");
    }
}

#[test]
fn the_open_picker_shows_the_small_month_under_the_field() {
    let _g = serial();
    for dark in [false, true] {
        picture("en", true, dark, "datepicker_open_en");
    }
    picture("de", true, false, "datepicker_open_de");
}
