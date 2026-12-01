//! The mouse drags of the calendar grid (create over time slots, move, resize at the grip, Escape), played as a described input
//! (W3C Perform Actions) through `HeadlessDriver` on an offscreen UI: down, move, up reach `on_mouse_down` / `on_drag` /
//! `on_drag_end` of the pressed node, and the host hears the intent. Not a real OS window: the claim is "replay, headless".
//!
//! Pattern: none (tests). Needs a graphics adapter and the feature `headless`; without an adapter the tests say so and return.
//! The pictures (mid-drag) go to `FS_REPLAY_SHOTS` when set, else to a temporary directory of the process (not kept).
#![cfg(feature = "headless")]
#![allow(clippy::pedantic)]

#[path = "../../fs-components-calendar-grid/tests/support/mod.rs"]
mod support;

use std::path::PathBuf;
use std::sync::Arc;

use blinc_recorder::Headless;
use blinc_theme::ColorScheme;
use fs_components_calendar_grid::CalendarGrid;
use fs_components_replay::{Driver, HeadlessDriver, parse, perform};
use support::drag_host::{Host, week};

const W: f32 = 1000.0;
const H: f32 = 800.0;

/// Blinc keeps theme and reactive state in process-wide singletons: one surface at a time.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Where the pictures go: `FS_REPLAY_SHOTS` when set (to keep them), else a directory of this process under the system temp dir (the
/// tests still draw and still check, the pictures are only not kept). Never a path of one machine.
fn shots() -> PathBuf {
    let dir = std::env::var_os("FS_REPLAY_SHOTS").map_or_else(
        || std::env::temp_dir().join(format!("fs-replay-grid-drag-{}", std::process::id())),
        PathBuf::from,
    );
    std::fs::create_dir_all(&dir).expect("picture directory");
    dir
}

fn surface(g: &CalendarGrid) -> Option<Headless> {
    if !Headless::available() {
        eprintln!("no GPU adapter: skipped");
        return None;
    }
    fs_components_widgets::live::set_min_gap_ms(0);
    let mut ui = Headless::new(W as u32, H as u32).ok()?;
    ui.theme(blinc_cn::cn_bundle(), ColorScheme::Light);
    let shown = g.clone();
    ui.mount(move |_| shown.build(W, H));
    ui.settle();
    Some(ui)
}

/// Absolute bounds `(x, y, w, h)` of an element.
fn bounds(ui: &Headless, id: &str) -> (f32, f32, f32, f32) {
    let node = ui
        .find(&format!("#{id}"))
        .unwrap_or_else(|| panic!("no #{id}"));
    let b = ui.tree().get_absolute_bounds(node).expect("bounds");
    (b.x, b.y, b.width, b.height)
}

/// The point at `minute` of the day in column `col`, `dx` pixels right of its left edge.
fn point(ui: &Headless, col: usize, minute: f32, dx: f32) -> (i64, i64) {
    let (x, y, _, h) = bounds(ui, &format!("cal-col-{col}"));
    ((x + dx) as i64, (y + h * minute / 1440.0) as i64)
}

fn actions(source: &str, items: &str) -> String {
    let params = if source == "pointer" {
        r#","parameters":{"pointerType":"mouse"}"#
    } else {
        ""
    };
    format!(r#"{{"actions":[{{"type":"{source}","id":"s"{params},"actions":[{items}]}}]}}"#)
}

fn to(p: (i64, i64), ms: u32) -> String {
    format!(
        r#"{{"type":"pointerMove","origin":"viewport","x":{},"y":{},"duration":{ms}}}"#,
        p.0, p.1
    )
}

fn play(driver: &mut HeadlessDriver<'_>, source: &str, items: &str) {
    perform(&parse(&actions(source, items)).expect("valid"), driver).expect("played");
}

const DOWN: &str = r#"{"type":"pointerDown","button":0}"#;
const UP: &str = r#"{"type":"pointerUp","button":0}"#;

fn host() -> (Arc<Host>, CalendarGrid) {
    let h = Arc::new(Host {
        allow: true,
        ..Host::default()
    });
    let g = week(h.clone());
    (h, g)
}

fn centre(ui: &Headless, id: &str) -> (i64, i64) {
    let (x, y, w, h) = bounds(ui, id);
    ((x + w / 2.0) as i64, (y + h / 2.0) as i64)
}

fn shot(driver: &mut HeadlessDriver<'_>, name: &str) {
    driver.snapshot(&shots().join(name)).expect("picture");
}

fn preview_there(ui: &Headless) -> bool {
    ui.find("#cal-drag-0").is_some()
}

#[test]
fn a_press_and_a_move_over_time_slots_create_one_item() {
    let _one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (h, g) = host();
    let Some(mut ui) = surface(&g) else { return };
    let a = point(&ui, 2, 14.0 * 60.0 + 5.0, 30.0);
    let b = point(&ui, 2, 16.0 * 60.0 + 5.0, 30.0);
    let mut driver = HeadlessDriver::new(&mut ui);
    play(
        &mut driver,
        "pointer",
        &format!(
            "{},{DOWN},{},{}",
            to(a, 0),
            to((a.0, a.1 + 20), 100),
            to(b, 200)
        ),
    );
    shot(&mut driver, "replay_create_mid.png");
    drop(driver);
    ui.settle();
    assert!(preview_there(&ui), "the preview is drawn mid-drag");
    let mut driver = HeadlessDriver::new(&mut ui);
    play(
        &mut driver,
        "pointer",
        &format!("{UP},{}", r#"{"type":"pause","duration":50}"#),
    );
    assert_eq!(
        h.heard(),
        [
            "create 2026-12-02T14:00:00 -> 2026-12-02T16:30:00 all-day=false zone=Some(\"Europe/Berlin\")"
        ],
        "exactly one create intent, the slots 14:00 to 16:00 and the slot of 30 minutes at the end"
    );
    ui.settle();
    assert!(!preview_there(&ui), "the preview goes with the release");
}

/// Press at `from`, glide to `via` and on to `to`, then give the picture of the middle; returns with the button still down.
fn drag_half(ui: &mut Headless, from: (i64, i64), to_: (i64, i64), name: &str) {
    let mut driver = HeadlessDriver::new(ui);
    let near = (from.0, from.1 + 12);
    play(
        &mut driver,
        "pointer",
        &format!("{},{DOWN},{},{}", to(from, 0), to(near, 100), to(to_, 200)),
    );
    shot(&mut driver, name);
}

fn release(ui: &mut Headless) {
    let mut driver = HeadlessDriver::new(ui);
    play(
        &mut driver,
        "pointer",
        &format!("{UP},{}", r#"{"type":"pause","duration":50}"#),
    );
}

#[test]
fn a_press_on_an_item_and_a_move_carry_it_to_another_day_and_time() {
    let _one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (h, g) = host();
    let Some(mut ui) = surface(&g) else { return };
    let from = centre(&ui, "cal-item-sync");
    // one column to the right (Wed 2 Dec) and 90 minutes down
    let (colw, hour) = (
        bounds(&ui, "cal-col-1").2,
        bounds(&ui, "cal-col-1").3 / 24.0,
    );
    let to_ = (from.0 + colw as i64, from.1 + (hour * 1.5) as i64);
    drag_half(&mut ui, from, to_, "replay_move_mid.png");
    ui.settle();
    assert!(
        preview_there(&ui),
        "the preview of the moved item is drawn mid-drag"
    );
    release(&mut ui);
    assert_eq!(
        h.heard(),
        ["move sync 2026-12-02T11:45:00 -> 2026-12-02T13:15:00 all-day=false"],
        "one move intent: a day later, 90 minutes later"
    );
}

#[test]
fn a_press_on_the_grip_and_a_move_change_the_end() {
    let _one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (h, g) = host();
    let Some(mut ui) = surface(&g) else { return };
    let from = centre(&ui, "cal-item-sync-grip");
    let hour = bounds(&ui, "cal-col-1").3 / 24.0;
    let to_ = (from.0, from.1 + hour as i64);
    drag_half(&mut ui, from, to_, "replay_resize_mid.png");
    ui.settle();
    assert!(
        preview_there(&ui),
        "the preview of the new size is drawn mid-drag"
    );
    release(&mut ui);
    assert_eq!(
        h.heard(),
        ["resize sync 2026-12-01T10:15:00 -> 2026-12-01T13:00:00 all-day=false"],
        "one resize intent: the start stays, the pointer is in the slot 12:30 so the end is its end, 13:00"
    );
}

#[test]
fn escape_in_the_middle_of_a_drag_gives_it_up_and_the_release_tells_nothing() {
    let _one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (h, g) = host();
    let Some(mut ui) = surface(&g) else { return };
    let a = point(&ui, 2, 14.0 * 60.0 + 5.0, 30.0);
    let b = point(&ui, 2, 16.0 * 60.0 + 5.0, 30.0);
    drag_half(&mut ui, a, b, "replay_escape_before.png");
    ui.settle();
    assert!(preview_there(&ui), "the drag is on");
    let mut driver = HeadlessDriver::new(&mut ui);
    play(&mut driver, "key", r#"{"type":"keyDown","value":"\uE00C"}"#);
    shot(&mut driver, "replay_escape_after.png");
    drop(driver);
    ui.settle();
    assert!(!preview_there(&ui), "Escape took the preview away");
    release(&mut ui);
    assert!(h.heard().is_empty(), "nothing is told: {:?}", h.heard());
}
