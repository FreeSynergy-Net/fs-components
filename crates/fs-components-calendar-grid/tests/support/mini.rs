//! Test support of the small month: the rows, the context, the place and the laid-out tree.
//!
//! Pattern: none (tests).
#![allow(clippy::pedantic, dead_code)]

use std::sync::Arc;

use fs_components_calendar_grid::Day;
use fs_components_calendar_grid::form_view::View;
use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::{DrawCtx, PlaceInfo};
use fs_components_core::form_write::NoWrite;
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_words::Locale;

pub fn day(y: i32, m: u8, d: u8) -> Day {
    Day::new(y, m, d).unwrap()
}

pub fn input() -> FormInput {
    FormInput {
        form: "bars-in-time@1.0.0".to_owned(),
        rows: vec![
            FormRow::of(
                "offsite",
                &[
                    ("label", "Offsite"),
                    ("start", "2026-11-09"),
                    ("end", "2026-11-11"),
                    ("all-day", "true"),
                ],
            ),
            FormRow::of(
                "call",
                &[
                    ("label", "Call"),
                    ("start", "2026-11-20T10:00:00+00:00"),
                    ("end", "2026-11-20T11:00:00+00:00"),
                ],
            ),
        ],
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

pub fn ctx(place: PlaceInfo, dark: bool) -> DrawCtx {
    DrawCtx::new(
        place,
        (StyleId::Admin, dark),
        Arc::new(|k| k.to_owned()),
        Locale::english(),
        Arc::new(NoWrite),
        Arc::new(input),
    )
}

pub fn mini(numbers: bool) -> PlaceInfo {
    let place = PlaceInfo::default().with_variant("compact");
    place.with_option("view.week-numbers", if numbers { "true" } else { "false" })
}

pub fn tree_of(place: PlaceInfo, w: f32, h: f32) -> blinc_layout::prelude::RenderTree {
    let mounted = View.mount_on(&input(), ctx(place, false), day(2026, 11, 10));
    crate::ui::layout(mounted.build(w, h), w, h)
}

/// Indexes (of the 42 cells) that carry an element with the id prefix.
pub fn indexes(tree: &blinc_layout::prelude::RenderTree, prefix: &str) -> Vec<usize> {
    (0..42)
        .filter(|i| tree.query_by_id(&format!("{prefix}-{i}")).is_some())
        .collect()
}
