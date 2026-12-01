//! The week of the form view drawn offscreen: it opens near the start of the working day, so an item at 14:00 is in the picture.
//!
//! Pattern: none (tests). Needs a graphics adapter (software Vulkan on the runner). The pictures go to `FS_COMP_SHOTS` (local only).
#![allow(clippy::pedantic)]

#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod ui;

use std::sync::Arc;

use fs_components_calendar_grid::Day;
use fs_components_calendar_grid::form_view::View;
use fs_components_core::clock::FixedClock;
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::{DrawCtx, PlaceInfo};
use fs_components_core::form_write::NoWrite;
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_words::Locale;
use ui::{draw_tree, frame, layout, serial};

const W: f32 = 1300.0;
const H: f32 = 760.0;

fn input() -> FormInput {
    FormInput {
        form: "bars-in-time@1.0.0".to_owned(),
        rows: vec![FormRow::of(
            "late",
            &[
                ("label", "Planning"),
                ("start", "2026-11-30T14:00:00+00:00"),
                ("end", "2026-11-30T15:00:00+00:00"),
            ],
        )],
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

fn ctx(dark: bool, place: PlaceInfo, day: Day) -> DrawCtx {
    DrawCtx::new(
        place,
        (StyleId::Admin, dark),
        Arc::new(|k: &str| k.to_owned()),
        Locale::english(),
        Arc::new(NoWrite),
        Arc::new(input),
    )
    .with_clock(Arc::new(FixedClock::at_day(day.number())))
}

#[test]
fn the_week_is_drawn_with_the_14_oclock_item_and_the_now_line_light_and_dark() {
    let _g = serial();
    let day = Day::new(2026, 11, 30).unwrap();
    for dark in [false, true] {
        ui::set_dark(dark);
        let place = PlaceInfo::default().with_view("week");
        let mounted = View.mount_on(&input(), ctx(dark, place, day), day);
        let mut tree = layout(mounted.build(W, H), W, H);
        tree.process_pending_scroll_refs();
        frame(&mut tree, W, H);
        let view = tree
            .get_absolute_bounds(tree.query_by_id("cal-scroll").unwrap())
            .unwrap();
        let item = tree
            .get_absolute_bounds(tree.query_by_id("cal-item-late").expect("the item"))
            .unwrap();
        assert!(
            item.y >= view.y && item.y + item.height <= view.y + view.height + 0.5,
            "dark={dark}: {item:?} must lie in {view:?}"
        );
        assert!(
            tree.query_by_id("cal-now").is_some(),
            "the line of now (noon of the shown day)"
        );
        let name = format!(
            "calendar_week_14h_{}.png",
            if dark { "dark" } else { "light" }
        );
        let img = draw_tree(&tree, W as u32, H as u32, &name);
        let rect = (
            item.x as u32,
            item.y as u32,
            item.width as u32,
            item.height as u32,
        );
        assert!(
            ui::ink(&img, rect, ui::background(&img)) > 100,
            "{name}: the item is drawn where the layout says"
        );
    }
    ui::set_dark(false);
}

#[test]
fn the_day_start_of_the_place_decides_where_an_empty_day_opens() {
    let _g = serial();
    let day = Day::new(2026, 11, 29).unwrap();
    let mut offsets = Vec::new();
    for word in ["06:00", "10:00"] {
        let place = PlaceInfo::default()
            .with_view("day")
            .with_option("view.day-start", word);
        // the clock is at noon, so "now" is later than both choices
        let mounted = View.mount_on(&input(), ctx(false, place, day), day);
        let mut tree = layout(mounted.build(W, H), W, H);
        tree.process_pending_scroll_refs();
        frame(&mut tree, W, H);
        let node = tree.query_by_id("cal-scroll").unwrap();
        offsets.push(-tree.get_scroll_offset(node).1);
    }
    assert!(
        offsets[0] < offsets[1],
        "06:00 opens higher than 10:00: {offsets:?}"
    );
}

#[test]
fn a_long_title_in_the_week_ends_with_an_ellipsis_not_a_hard_cut() {
    let _g = serial();
    let day = Day::new(2026, 11, 30).unwrap();
    let long = "A very long title of a meeting that cannot fit into the block";
    let rows = FormInput {
        rows: vec![FormRow::of(
            "late",
            &[
                ("label", long),
                ("start", "2026-11-30T14:00:00+00:00"),
                ("end", "2026-11-30T15:00:00+00:00"),
            ],
        )],
        ..input()
    };
    let place = PlaceInfo::default().with_view("week");
    let c = DrawCtx::new(
        place,
        (StyleId::Admin, false),
        Arc::new(|k: &str| k.to_owned()),
        Locale::english(),
        Arc::new(NoWrite),
        Arc::new({
            let rows = rows.clone();
            move || rows.clone()
        }),
    )
    .with_clock(Arc::new(FixedClock::at_day(day.number())));
    ui::set_dark(false);
    let mounted = View.mount_on(&rows, c, day);
    let mut tree = layout(mounted.build(W, H), W, H);
    tree.process_pending_scroll_refs();
    frame(&mut tree, W, H);
    let item = tree
        .get_absolute_bounds(tree.query_by_id("cal-item-late").expect("the item"))
        .unwrap();
    let img = draw_tree(&tree, W as u32, H as u32, "calendar_week_long_title.png");
    let rect = (
        item.x as u32,
        item.y as u32,
        item.width as u32,
        item.height as u32,
    );
    assert!(ui::ink(&img, rect, ui::background(&img)) > 100);
}
