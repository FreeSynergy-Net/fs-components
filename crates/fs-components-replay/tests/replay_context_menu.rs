//! The secondary button and F10 of a described input (W3C Perform Actions): a right click on the centre of an element reaches its
//! `on_right_click`, so the menu of a row can be photographed through `--steps`; F10 (with Shift held) is a key of the table.
//!
//! Pattern: none (tests). The right click needs a graphics adapter and the feature `headless`; without an adapter the test says so
//! and returns. Mutant: `HeadlessDriver::button` refuses the right button again -> `a_right_click_reaches_the_row` is red.
#![allow(clippy::pedantic)]

use fs_components_replay::{Button, Key, Named, Step, parse};

const ELEMENT: &str = "element-6066-11e4-a52e-4f735466cecf";

fn body(source: &str, actions: &str) -> String {
    format!(
        r#"{{"actions":[{{"type":"{source}","id":"s","parameters":{{"pointerType":"mouse"}},"actions":[{actions}]}}]}}"#
    )
}

#[test]
fn f10_is_a_key_of_the_table() {
    let plan = parse(&body(
        "key",
        r#"{"type":"keyDown","value":""},{"type":"keyDown","value":""}"#,
    ))
    .expect("valid");
    let keys: Vec<_> = plan
        .ticks
        .iter()
        .flat_map(|t| t.steps.iter())
        .filter_map(|s| match s {
            Step::Key { key, down: true } => Some(key.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        keys,
        [Key::Named(Named::Shift), Key::Named(Named::F10)],
        "Shift+F10 opens the context menu"
    );
}

#[test]
fn the_right_button_is_a_button_of_the_plan() {
    let plan = parse(&body(
        "pointer",
        &format!(
            r#"{{"type":"pointerMove","origin":{{"{ELEMENT}":"row"}},"x":0,"y":0}},{{"type":"pointerDown","button":2}},{{"type":"pointerUp","button":2}}"#
        ),
    ))
    .expect("valid");
    let buttons: Vec<_> = plan
        .ticks
        .iter()
        .flat_map(|t| t.steps.iter())
        .filter_map(|s| match s {
            Step::Button { button, down } => Some((*button, *down)),
            _ => None,
        })
        .collect();
    assert_eq!(buttons, [(Button::Right, true), (Button::Right, false)]);
}

#[cfg(feature = "headless")]
mod headless {
    use std::sync::{Arc, Mutex};

    use blinc_layout::div::div;
    use blinc_recorder::Headless;
    use blinc_theme::ColorScheme;
    use fs_components_replay::{HeadlessDriver, parse, perform};

    use super::{ELEMENT, body};

    #[test]
    fn a_right_click_reaches_the_row() {
        if !Headless::available() {
            eprintln!("no GPU adapter: skipped");
            return;
        }
        let mut ui = Headless::new(400, 200).expect("a surface");
        ui.theme(blinc_cn::cn_bundle(), ColorScheme::Light);
        let seen: Arc<Mutex<Vec<(f32, f32)>>> = Arc::default();
        let log = Arc::clone(&seen);
        ui.mount(move |_| {
            let log = Arc::clone(&log);
            div().w(400.0).h(200.0).child(
                div().id("row").w(300.0).h(40.0).on_right_click(move |ctx| {
                    log.lock().unwrap().push((ctx.mouse_x, ctx.mouse_y))
                }),
            )
        });
        ui.settle();
        let click = format!(
            r#"{{"type":"pointerMove","origin":{{"{ELEMENT}":"row"}},"x":0,"y":0}},{{"type":"pointerDown","button":2}},{{"type":"pointerUp","button":2}},{{"type":"pause","duration":50}}"#
        );
        let plan = parse(&body("pointer", &click)).expect("valid");
        let mut driver = HeadlessDriver::new(&mut ui);
        perform(&plan, &mut driver).expect("played");
        assert_eq!(seen.lock().unwrap().len(), 1, "one right click on the row");
    }
}
