//! The variant `compact`: the small month of a side bar, with marks instead of bars, and its week-number column.
//!
//! Pattern: Table test — which variant a place asks for, then what the mounted month holds with and without it (ids and texts of the
//! laid-out tree), then the small month drawn light and dark. The drawing needs a graphics adapter (software Vulkan on the runner).
#![allow(clippy::pedantic)]

#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod ui;

#[path = "support/mini.rs"]
mod mini;
mod support;

use fs_components_calendar_grid::Variant;
use fs_components_calendar_grid::form_view::View;
use fs_components_calendar_grid::place::variant_of;
use fs_components_core::form_view::PlaceInfo;
use mini::{ctx, day, indexes, input, mini, tree_of};
use support::texts_under;
use ui::{draw_tree, layout, serial};

#[test]
fn only_the_word_compact_makes_the_small_month() {
    let table = [
        (None, Variant::Full),
        (Some("compact"), Variant::Compact),
        (Some("color-2"), Variant::Full),
        (Some("Compact"), Variant::Full),
        (Some(""), Variant::Full),
    ];
    for (word, want) in table {
        let place = PlaceInfo {
            variant: word.map(str::to_owned),
            ..PlaceInfo::default()
        };
        assert_eq!(variant_of(&place), want, "{word:?}");
    }
}

#[test]
fn the_small_month_marks_the_days_with_items_and_has_a_small_head_no_bars_and_no_toolbar() {
    let _g = serial();
    let tree = tree_of(mini(false), 300.0, 300.0);
    // Monday 2026-10-26 is cell 0: Nov 9..=11 are 14..=16, Nov 20 is 25.
    assert_eq!(indexes(&tree, "cal-mark"), vec![14, 15, 16, 25]);
    assert_eq!(indexes(&tree, "cal-cell").len(), 42);
    assert!(tree.query_by_id("cal-item-offsite-2").is_none());
    assert!(
        tree.query_by_id("cal-toolbar").is_none(),
        "no bar of seven buttons"
    );
    assert!(
        tree.query_by_id("cal-mini-title").is_some(),
        "but a head: the month and two symbol buttons"
    );
    assert!(tree.query_by_id("cal-prev").is_some() && tree.query_by_id("cal-next").is_some());
    assert!(tree.query_by_id("cal-today").is_none());
}

#[test]
fn the_full_month_has_bars_and_a_toolbar_and_no_marks() {
    let _g = serial();
    let tree = tree_of(PlaceInfo::default(), 900.0, 640.0);
    assert!(indexes(&tree, "cal-mark").is_empty());
    assert!(tree.query_by_id("cal-toolbar").is_some());
    assert!(tree.query_by_id("cal-item-offsite-2").is_some());
}

#[test]
fn compact_has_no_small_form_of_the_week_so_it_draws_as_usual() {
    let _g = serial();
    let tree = tree_of(mini(false).with_view("week"), 900.0, 640.0);
    assert!(tree.query_by_id("cal-toolbar").is_some());
    assert!(indexes(&tree, "cal-mark").is_empty());
}

#[test]
fn the_week_numbers_of_the_small_month_are_narrower_and_have_no_head() {
    let _g = serial();
    let full = tree_of(
        PlaceInfo::default().with_option("view.week-numbers", "true"),
        900.0,
        640.0,
    );
    let small = tree_of(mini(true), 300.0, 300.0);
    assert_eq!(texts_under(&small, "cal-week-0"), ["44"]);
    assert_eq!(texts_under(&small, "cal-week-5"), ["49"]);
    let heads = texts_under(&small, "cal-week-numbers");
    assert_eq!(heads, ["44", "45", "46", "47", "48", "49"], "no head text");
    assert!(texts_under(&full, "cal-week-numbers").contains(&"Wk".to_owned()));
    let (small_w, _) = ui::size_of(&small, "cal-week-numbers");
    let (full_w, _) = ui::size_of(&full, "cal-week-numbers");
    assert!(small_w < full_w, "{small_w} < {full_w}");
}

#[test]
fn the_small_month_is_drawn_with_its_marks_light_and_dark() {
    let _g = serial();
    let (w, h) = (300.0_f32, 300.0_f32);
    for dark in [false, true] {
        ui::set_dark(dark);
        let name = format!(
            "calendar_compact_{}.png",
            if dark { "dark" } else { "light" }
        );
        let mounted = View.mount_on(&input(), ctx(mini(true), dark), day(2026, 11, 10));
        let tree = layout(mounted.build(w, h), w, h);
        let node = tree.query_by_id("cal-mark-15").expect("a mark");
        let b = tree.get_absolute_bounds(node).expect("bounds");
        let img = draw_tree(&tree, w as u32, h as u32, &name);
        let rect = (
            b.x as u32,
            b.y as u32,
            b.width as u32 + 1,
            b.height as u32 + 1,
        );
        assert!(
            ui::ink(&img, rect, ui::background(&img)) > 0,
            "{name}: the mark is drawn"
        );
    }
    ui::set_dark(false);
}
