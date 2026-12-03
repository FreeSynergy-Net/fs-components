//! Support of the `select_removal_*` tests: options, a mounted select with the attribute `after-removal`.
//!
//! Pattern: Test double (no write side, a memory scope).
#![allow(dead_code, clippy::pedantic)]

use std::sync::Arc;

use fs_components_core::form_read::{FormInput, FormRow};
use fs_components_core::form_view::prelude::*;
use fs_components_core::form_write::NoWrite;
use fs_components_core::page_scope::{MemoryScope, PageScope};
use fs_components_core::states::Load;
use fs_components_styles::StyleId;
use fs_components_widgets::select::form_view::View;
use fs_components_widgets::select::{Entry, Labels, Props, Select};
use fs_components_words::Locale;

pub const SCOPE: &str = "boards";

pub fn entries(keys: &[&str]) -> Vec<Entry> {
    keys.iter().map(|k| Entry::new(*k, *k)).collect()
}

pub fn input(keys: &[&str]) -> FormInput {
    FormInput {
        form: "rows@1.0.0".to_owned(),
        rows: keys
            .iter()
            .map(|k| FormRow::of(k, &[("label", *k)]))
            .collect(),
        channels: Vec::new(),
        may: Vec::new(),
        load: Load::Ready,
        heads: None,
    }
}

/// A select over `keys` on a memory scope that holds `held` (not yet chosen when `None`).
pub fn select(keys: &[&str], held: Option<&str>) -> (Select, MemoryScope) {
    let scope = MemoryScope::default();
    scope.choose(SCOPE, held);
    let select = Select::new(SCOPE, &Labels::default(), entries(keys), Props::default())
        .scope(Arc::new(scope.clone()));
    (select, scope)
}

/// A select mounted as the block does, with the attribute `after-removal` set to `way` (`None`: not set).
pub fn mounted(way: Option<&str>, keys: &[&str], scope: &MemoryScope) -> Box<dyn BlincMounted> {
    let mut place = fs_components_core::form_view::PlaceInfo::default().with_option("scope", SCOPE);
    if let Some(way) = way {
        place = place.with_option("after-removal", way);
    }
    let ctx = DrawCtx::new(
        place,
        (StyleId::Admin, false),
        Arc::new(|k| k.to_owned()),
        Locale::english(),
        Arc::new(NoWrite),
        Arc::new(|| input(&[])),
    );
    View::with_scope(Arc::new(scope.clone())).mount(input(keys), ctx)
}
