//! Hit test and hover state on the drawn geometry, without a window: exact numbers from the scene.

use fs_components_charts::layout::{Fixed, Metrics};
use fs_components_charts::pointer::{Pointer, Ring};
use fs_components_charts::scene::{Item, Scene};
use fs_components_charts::{Chart, ChartIntent, Labels};

fn scene(json: &str) -> Scene {
    let c = Chart::from_json(json).unwrap_or_else(|e| panic!("{e}"));
    c.scene(
        480.0,
        320.0,
        &Labels::default(),
        &Fixed,
        &Metrics::default(),
    )
}

const BARS: &str = r#"{
  "data": {"values": [{"r": "North", "v": 28}, {"r": "South", "v": 55}, {"r": "West", "v": 43}]},
  "mark": "bar",
  "encoding": {"x": {"field": "r", "type": "nominal"}, "y": {"field": "v", "type": "quantitative"}}
}"#;

fn centre_of_bar(s: &Scene, n: usize) -> (f32, f32) {
    let bars: Vec<_> = s
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Rect { x, y, w, h, .. } => Some((x + w / 2.0, y + h / 2.0)),
            _ => None,
        })
        .collect();
    bars[n]
}

#[test]
fn a_bar_is_found_by_its_centre_and_carries_its_data_row() {
    let s = scene(BARS);
    let (x, y) = centre_of_bar(&s, 1);
    let hit = s.hit_at(x, y, 0.0).expect("the second bar");
    assert_eq!(hit.mark.row, 1);
    assert!(hit.mark.values.iter().any(|(_, v)| v == "South"));
    assert!(hit.mark.values.iter().any(|(_, v)| v == "55"));
    assert!(hit.text.contains("South"));
}

#[test]
fn empty_space_hits_nothing() {
    let s = scene(BARS);
    assert!(s.hit_at(1.0, 1.0, 2.0).is_none());
}

#[test]
fn hover_leave_and_pick_are_told_once_per_change() {
    let s = scene(BARS);
    let (x, y) = centre_of_bar(&s, 0);
    let mut p = Pointer::default();
    let Some(ChartIntent::Hover { mark_ref }) = p.moved(&s, x, y) else {
        panic!("arriving on a bar says Hover");
    };
    assert_eq!(mark_ref.row, 0);
    assert_eq!(p.moved(&s, x + 1.0, y), None, "same bar: nothing new");
    assert_eq!(p.hovered(), Some(0));
    assert_eq!(
        p.pressed(&s, x, y),
        Some(ChartIntent::Pick { mark_ref }),
        "a click on the bar picks it"
    );
    assert_eq!(p.moved(&s, 1.0, 1.0), Some(ChartIntent::Leave));
    assert_eq!(p.left(), None, "already left");
    assert_eq!(
        p.pressed(&s, 1.0, 1.0),
        None,
        "a click on nothing says nothing"
    );
    p.moved(&s, x, y);
    assert_eq!(p.left(), Some(ChartIntent::Leave));
}

#[test]
fn a_point_is_hit_inside_its_marker_only() {
    let s = scene(
        r#"{"data": {"values": [{"a": 1, "b": 1}, {"a": 5, "b": 9}]},
            "mark": "point",
            "encoding": {"x": {"field": "a", "type": "quantitative"}, "y": {"field": "b", "type": "quantitative"}}}"#,
    );
    let Some(Item::Marker { at, .. }) = s
        .items
        .iter()
        .rev()
        .find(|i| matches!(i, Item::Marker { .. }))
    else {
        panic!("a marker");
    };
    let h = s.hit_at(at[0], at[1], 2.0).expect("on the marker");
    assert_eq!(h.mark.row, 1);
    assert!(s.hit_at(at[0] + 20.0, at[1] + 20.0, 2.0).is_none());
}

#[test]
fn a_line_point_is_hit_at_its_dot() {
    let s = scene(
        r#"{"data": {"values": [{"t": 1, "v": 3}, {"t": 2, "v": 7}, {"t": 3, "v": 4}]},
            "mark": {"type": "line", "point": true},
            "encoding": {"x": {"field": "t", "type": "quantitative"}, "y": {"field": "v", "type": "quantitative"}}}"#,
    );
    assert_eq!(s.hits.len(), 3);
    let h = &s.hits[1];
    let (cx, cy) = (h.area[0] + h.area[2] / 2.0, h.area[1] + h.area[3] / 2.0);
    assert_eq!(s.hit_at(cx, cy, 0.0).map(|h| h.mark.row), Some(1));
}

const PIE: &str = r#"{
  "data": {"values": [{"k": "a", "v": 1}, {"k": "b", "v": 3}]},
  "mark": {"type": "arc", "innerRadius": 20},
  "encoding": {"theta": {"field": "v", "type": "quantitative"}, "color": {"field": "k", "type": "nominal"}}
}"#;

#[test]
fn a_pie_is_hit_on_the_sector_not_on_a_box() {
    let s = scene(PIE);
    let rings: Vec<Ring> = s.hits.iter().filter_map(|h| h.ring).collect();
    assert_eq!(rings.len(), 2);
    for (i, r) in rings.iter().enumerate() {
        let mid = f32::midpoint(r.start, r.end);
        let rad = f32::midpoint(r.inner, r.outer);
        let (x, y) = (r.centre[0] + rad * mid.sin(), r.centre[1] - rad * mid.cos());
        let hit = s.hit_at(x, y, 2.0).expect("on the sector");
        assert_eq!(hit.ring, Some(*r), "sector {i}");
        // a point inside the hole is no sector
        assert!(s.hit_at(r.centre[0], r.centre[1], 2.0).is_none());
    }
    // far from the middle of the box around the label point, but still on the sector
    let r = rings[1];
    let mid = f32::midpoint(r.start, r.end);
    let rad = r.outer - 1.0;
    let (x, y) = (r.centre[0] + rad * mid.sin(), r.centre[1] - rad * mid.cos());
    assert_eq!(s.hit_at(x, y, 2.0).map(|h| h.mark.series), Some(1));
}

#[test]
fn the_default_observer_routes_each_intent_and_an_empty_host_breaks_nothing() {
    use fs_components_charts::{ChartEvents, MarkRef};
    use std::sync::Mutex;
    #[derive(Default)]
    struct Log(Mutex<Vec<String>>);
    impl ChartEvents for Log {
        fn hover(&self, m: &MarkRef) {
            self.0.lock().unwrap().push(format!("hover {}", m.row));
        }
        fn pick(&self, m: &MarkRef) {
            self.0.lock().unwrap().push(format!("pick {}", m.row));
        }
    }
    struct Empty;
    impl ChartEvents for Empty {}
    let (log, mark) = (Log::default(), MarkRef::default());
    log.intent(&ChartIntent::Hover {
        mark_ref: mark.clone(),
    });
    log.intent(&ChartIntent::Leave); // not overridden: empty default
    log.intent(&ChartIntent::Pick {
        mark_ref: mark.clone(),
    });
    assert_eq!(*log.0.lock().unwrap(), ["hover 0", "pick 0"]);
    Empty.intent(&ChartIntent::Pick { mark_ref: mark });
}
