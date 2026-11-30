//! The small month (200 x 220 px) and the full grid in 320 px drawn offscreen, light and dark.
//!
//! Pattern: none (tests). Needs a graphics adapter (software Vulkan on the runner). The pictures go to `FS_COMP_SHOTS` (local only).
#![allow(clippy::pedantic)]

#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod ui;

use std::sync::Arc;

use fs_components_calendar_grid::Day;
use fs_components_calendar_grid::form_view::View;
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::{DrawCtx, PlaceInfo};
use fs_components_core::form_write::NoWrite;
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_words::Locale;
use ui::{draw_tree, layout, serial};

fn input() -> FormInput {
    let row = |key, label, start, end, all_day| {
        FormRow::of(
            key,
            &[
                ("label", label),
                ("start", start),
                ("end", end),
                ("all-day", all_day),
            ],
        )
    };
    FormInput {
        form: "bars-in-time@1.0.0".to_owned(),
        rows: vec![
            row("offsite", "Offsite", "2026-11-25", "2026-11-26", "true"),
            row(
                "call",
                "Call",
                "2026-11-27T10:00:00+00:00",
                "2026-11-27T11:00:00+00:00",
                "false",
            ),
            row(
                "plan",
                "Planning",
                "2026-11-30T14:00:00+00:00",
                "2026-11-30T15:00:00+00:00",
                "false",
            ),
        ],
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

fn ctx(place: PlaceInfo, dark: bool) -> DrawCtx {
    DrawCtx::new(
        place,
        (StyleId::Admin, dark),
        Arc::new(|k: &str| k.to_owned()),
        Locale::english(),
        Arc::new(NoWrite),
        Arc::new(input),
    )
}

fn picture(place: PlaceInfo, w: f32, h: f32, stem: &str) {
    for dark in [false, true] {
        ui::set_dark(dark);
        let day = Day::new(2026, 11, 30).unwrap();
        let mounted = View.mount_on(&input(), ctx(place.clone(), dark), day);
        let tree = layout(mounted.build(w, h), w, h);
        let name = format!("{stem}_{}.png", if dark { "dark" } else { "light" });
        let img = draw_tree(&tree, w as u32, h as u32, &name);
        assert!(
            ui::ink(&img, (0, 0, w as u32, h as u32), ui::background(&img)) > 300,
            "{name}: something is drawn"
        );
    }
    ui::set_dark(false);
}

#[test]
fn the_small_month_is_drawn_in_200_by_220() {
    let _g = serial();
    picture(
        PlaceInfo::default().with_variant("compact"),
        200.0,
        220.0,
        "calendar_mini_200x220",
    );
}

#[test]
fn the_small_month_with_week_numbers_is_drawn_in_200_by_220() {
    let _g = serial();
    let place = PlaceInfo::default()
        .with_variant("compact")
        .with_option("view.week-numbers", "true");
    picture(place, 200.0, 220.0, "calendar_mini_weeks_200x220");
}

#[test]
fn the_full_grid_is_drawn_in_320_px() {
    let _g = serial();
    picture(PlaceInfo::default(), 320.0, 520.0, "calendar_full_320");
}
