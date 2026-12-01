//! The bars of an item: ONE `cal-item-<key>` however many pieces (weeks, days) it is drawn in, the further pieces `-1`, `-2`; a bar says
//! the start time before the title; the menu of the chosen item opens from the keyboard too (Menu key, Shift+F10).
//!
//! Pattern: none (tests). Mutants: the month suffixes the id with its row again -> `an_item_over_the_week_border_has_one_id`; `key`
//! ignores the Menu key -> `the_menu_key_and_shift_f10_open_the_menu_of_the_chosen_item`.
#![allow(clippy::pedantic)]

#[path = "support/mod.rs"]
mod host;
#[path = "../../fs-components-widgets/tests/common/mod.rs"]
mod ui;

use std::sync::Arc;

use fs_components_calendar_grid::{CalendarGrid, GridItem, GridState, Mode, VecSource};
use fs_components_fields::{KeysAsText, Look};
use fs_components_styles::StyleId;
use fs_components_widgets::Key;
use host::{H, Log, W, at, d, last, texts_under};
use ui::{Input, frame, layout, serial};

fn grid(mode: Mode) -> (CalendarGrid, Arc<Log>) {
    let items = vec![
        GridItem::all_day("camp", "Camp", d(2026, 11, 12), d(2026, 11, 18)),
        GridItem::timed(
            "poster",
            "Plakat abholen",
            at(d(2026, 11, 10), 600),
            at(d(2026, 11, 10), 660),
        ),
        GridItem::timed(
            "night",
            "Night",
            at(d(2026, 11, 10), 1380),
            at(d(2026, 11, 11), 120),
        ),
    ];
    let mut st = GridState::new(mode, d(2026, 11, 10));
    st.today = Some(d(2026, 11, 10));
    let log = Arc::new(Log::default());
    let g = CalendarGrid::new(
        st,
        Arc::new(VecSource(items)),
        Arc::new(KeysAsText),
        Look::new(StyleId::Admin, false),
    )
    .events(log.clone());
    (g, log)
}

#[test]
fn an_item_over_the_week_border_has_one_id() {
    let _g = serial();
    let (g, _) = grid(Mode::Month);
    let tree = layout(g.build(W, H), W, H);
    assert!(
        tree.query_by_id("cal-item-camp").is_some(),
        "the first piece"
    );
    assert!(
        tree.query_by_id("cal-item-camp-1").is_some(),
        "the second piece"
    );
    assert!(tree.query_by_id("cal-item-camp-0").is_none(), "no -0");
    assert!(tree.query_by_id("cal-item-poster").is_some());
    assert!(
        tree.query_by_id("cal-item-poster-1").is_none(),
        "one piece, one id"
    );
}

#[test]
fn a_timed_bar_says_the_time_before_the_title_on_its_first_day_only() {
    let _g = serial();
    let (g, _) = grid(Mode::Month);
    let tree = layout(g.build(W, H), W, H);
    let poster = texts_under(&tree, "cal-item-poster");
    assert_eq!(poster.len(), 1);
    // the month cell is narrow: the title may end with an ellipsis, the time stays first
    assert!(poster[0].starts_with("10:00 Plakat"), "{poster:?}");
    assert_eq!(
        ui::attr(&tree, "cal-item-poster", "aria-label").as_deref(),
        Some("10:00 Plakat abholen"),
        "the screen reader gets the whole title, whatever is shown"
    );
    assert_eq!(
        texts_under(&tree, "cal-item-camp"),
        ["Camp"],
        "all-day: the title"
    );
    let (g, _) = grid(Mode::Week);
    let tree = layout(g.build(W, H), W, H);
    assert_eq!(texts_under(&tree, "cal-item-night"), ["23:00 Night"]);
    assert!(
        tree.query_by_id("cal-item-night-1").is_none(),
        "a long item is one bar in the all-day row"
    );
}

#[test]
fn the_menu_key_and_shift_f10_open_the_menu_of_the_chosen_item() {
    let _g = serial();
    let (g, log) = grid(Mode::Month);
    assert!(
        !g.key(Key::Other(93)),
        "nothing chosen: the key is not used"
    );
    let mut tree = layout(g.build(W, H), W, H);
    Input::new().click(&mut tree, "cal-item-poster");
    frame(&mut tree, W, H);
    assert!(g.key(Key::Other(93)));
    assert_eq!(last(&log), "menu-key poster");
    assert!(
        g.key(Key::Other(121)),
        "121 reaches the grid only with Shift (see plain_f10 in calendar_k1)"
    );
    assert_eq!(last(&log), "menu-key poster");
}
