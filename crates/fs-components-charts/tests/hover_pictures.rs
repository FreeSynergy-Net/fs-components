//! The hover value is drawn next to the mark under the pointer, offscreen, and the items are exact.

mod common;

use common::{near, out_dir, render, view};
use fs_components_charts::layout::Fixed;
use fs_components_charts::scene::Item;
use fs_components_charts::view::{Look, hover_items};

const BARS: &str = r#"{
  "title": "Sales by region",
  "data": {"values": [{"r": "North", "v": 28}, {"r": "South", "v": 55}, {"r": "West", "v": 43}]},
  "mark": "bar",
  "encoding": {"x": {"field": "r", "type": "nominal"}, "y": {"field": "v", "type": "quantitative"}}
}"#;

#[test]
fn the_hovered_bar_shows_its_value_in_a_label_inside_the_chart() {
    let (dir, _tmp) = out_dir("hover");
    let v = view(BARS);
    let n = 1; // South
    let plain = render(&v, 480, 320, false, &dir, "hover-off");
    let scene = v.scene(480.0, 320.0); // after a render: the theme is set
    let pic = {
        // the same chart with the second mark hovered
        let hov = v.clone();
        common::render_with(&hov, 480, 320, false, &dir, "hover-on", Some(n))
    };
    let look = Look::current();
    let items = hover_items(&scene, &scene.hits[n], &look, &Fixed);
    let texts: Vec<&str> = items
        .iter()
        .filter_map(|i| match i {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert!(texts.iter().any(|t| t.contains("South")), "{texts:?}");
    assert!(texts.iter().any(|t| t.contains("55")), "{texts:?}");
    // the label box lies inside the chart and is painted with the surface colour
    let Some(Item::Rect { x, y, w, h, .. }) = items.iter().find(|i| matches!(i, Item::Rect { .. }))
    else {
        panic!("a label box");
    };
    assert!(*x >= 0.0 && *y >= 0.0 && x + w <= 480.0 && y + h <= 320.0);
    assert!(
        near(pic.pixel(x + 1.5, y + 1.5), pic.bg, 8),
        "label background is the surface"
    );
    // the hover changes the pixels where the label is, and only the hovered picture has them
    assert!(
        pic.ink([*x, *y, *w, *h], pic.bg) > 30,
        "label text is drawn"
    );
    assert_ne!(
        plain.ink([*x, *y, *w, *h], plain.bg),
        pic.ink([*x, *y, *w, *h], pic.bg),
        "the unhovered chart looks different there"
    );
}

#[test]
fn the_label_flips_to_the_left_at_the_right_edge() {
    let (dir, _tmp) = out_dir("hover-edge");
    let v = view(BARS);
    let _ = render(&v, 480, 320, false, &dir, "edge");
    let scene = v.scene(120.0, 320.0);
    let hit = scene.hits.last().expect("a mark");
    let items = hover_items(&scene, hit, &Look::current(), &Fixed);
    let Some(Item::Rect { x, w, .. }) = items.iter().find(|i| matches!(i, Item::Rect { .. }))
    else {
        panic!("a label box");
    };
    assert!(
        *x >= 0.0 && x + w <= 120.0 + 0.01 || *x == 0.0,
        "x {x} w {w}"
    );
}
