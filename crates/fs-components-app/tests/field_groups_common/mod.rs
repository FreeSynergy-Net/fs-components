//! What the tests of the block `field-groups` share: the five settings of the starter (four groups, none can be changed yet, one is
//! locked by the module) as the records of `fields-in-groups@1.0.0`, and a window that shows them through the real view.
//!
//! Tests: Test fixture (data and a window).

#![allow(dead_code)]

#[path = "../menu_common/mod.rs"]
pub mod menu_common;

use std::sync::Arc;

use blinc_layout::div::div;
use fs_components_app::{AppWidget, Element, FieldGroupsView, Screen, Surface};
use fs_components_core::form_view::PlaceInfo;
use fs_components_core::form_view::prelude::*;
use fs_components_form::form_read::{FormInput, FormRow};
use fs_components_form::form_write::NoWrite;
use fs_components_form::load_state::Load;
use fs_components_styles::StyleId;
use fs_components_words::Locale;
pub use menu_common::Harness;

/// The words the settings are shown with (a key nobody knows is shown as it is).
fn say(key: &str) -> String {
    match key {
        "ai" => "AI",
        "look" => "Look",
        "open" => "Opening",
        "system" => "System",
        "mcp.enabled" => "Let programs ask the AI interface",
        "mcp.enabled.hint" => "Only a person may switch this on.",
        "look.theme" => "Theme",
        "look.zoom" => "Zoom in percent",
        "open.when-open" => "When a file is already open",
        "rpc.ask" => "Ask before a single call",
        "value.flag.true" => "Yes",
        "value.flag.false" => "No",
        "reason.human-only" => "Only a person may change this.",
        k => k,
    }
    .to_owned()
}

fn setting(key: &str, group: &str, basic: &str, value: &str, extra: &[(&str, &str)]) -> FormRow {
    let mut pairs = vec![
        ("label", key),
        ("group", group),
        ("basic", basic),
        ("value", value),
    ];
    pairs.extend_from_slice(extra);
    FormRow::of(key, &pairs)
}

/// The five records; the form has no `change` channel, so every field is not changeable yet.
pub fn settings() -> FormInput {
    let rows = vec![
        setting(
            "mcp.enabled",
            "ai",
            "flag",
            "false",
            &[
                ("hint", "mcp.enabled.hint"),
                ("locked", "true"),
                ("lock-reason", "human-only"),
            ],
        ),
        setting(
            "look.theme",
            "look",
            "choice",
            "dark",
            &[("default", "default")],
        )
        .with_values(
            "choices",
            &[("look.theme", "default"), ("look.theme", "dark")],
        ),
        setting(
            "look.zoom",
            "look",
            "integer",
            "100",
            &[("min", "50"), ("max", "300")],
        ),
        setting("open.when-open", "open", "choice", "ask", &[]).with_values(
            "choices",
            &[("open.when-open", "ask"), ("open.when-open", "tab")],
        ),
        setting("rpc.ask", "system", "flag", "true", &[]),
    ];
    FormInput {
        form: "fields-in-groups@1.0.0".to_owned(),
        rows,
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

/// A screen that is the mounted view and nothing else.
struct Page {
    sheet: String,
    mounted: Box<dyn BlincMounted>,
}

impl Surface for Page {
    fn build(&self, width: f32, height: f32) -> Box<dyn Element> {
        Box::new(
            div()
                .id("page")
                .w(width)
                .h(height)
                .child(self.mounted.build(width, height)),
        )
    }

    fn styles(&self) -> String {
        format!(
            "{}{}{}",
            fs_components_widgets::styles(),
            fs_components_fields::field_styles(),
            self.sheet
        )
    }
}

/// The settings in a window of `size`, drawn by the real view in `style`.
pub fn window(style: StyleId, dark: bool, size: (f32, f32)) -> Harness {
    let ctx = DrawCtx::new(
        PlaceInfo::default(),
        (style, dark),
        Arc::new(say),
        Locale::english(),
        Arc::new(NoWrite),
        Arc::new(settings),
    );
    let sheet =
        fs_components_styles::styles::block_tokens::sheet(fs_components_styles::style(style));
    let page = Page {
        sheet,
        mounted: FieldGroupsView.mount(settings(), ctx),
    };
    let app = AppWidget::new("Settings", vec![Screen::new("a", "A", Arc::new(page))]).unwrap();
    Harness::new(app, size.0, size.1)
}
