//! Shared fixtures of the stack tests: soft, frost, bar and a registry made of texts.
//!
//! Pattern: none (tests).
#![allow(dead_code)]

use fs_components_styles::{
    MemoryRegistry, Stacked, ThemeKind, ThemeRegistry, ThemeStack, builtin_registry, read_stack,
};

pub const SOFT: [&str; 3] = [
    include_str!("../themes/styles/soft/soft.css"),
    include_str!("../themes/styles/soft/soft.light.css"),
    include_str!("../themes/styles/soft/soft.dark.css"),
];
pub const FROST: [&str; 3] = [
    include_str!("../themes_stack/frost.css"),
    include_str!("../themes_stack/frost.light.css"),
    include_str!("../themes_stack/frost.dark.css"),
];
pub const BAR: [&str; 3] = [
    include_str!("../themes_stack/bar.css"),
    include_str!("../themes_stack/bar.light.css"),
    include_str!("../themes_stack/bar.dark.css"),
];

/// admin (built in) plus the named themes of three texts each.
pub fn registry(extra: &[(&str, [&str; 3])]) -> MemoryRegistry {
    let mut r = builtin_registry();
    for (name, [c, l, d]) in extra {
        r = r
            .with(ThemeKind::Style, name, c)
            .with(ThemeKind::Style, &format!("{name}.light"), l)
            .with(ThemeKind::Style, &format!("{name}.dark"), d);
    }
    r
}

pub fn full() -> MemoryRegistry {
    registry(&[("soft", SOFT), ("frost", FROST), ("bar", BAR)])
}

pub fn read(reg: &dyn ThemeRegistry, names: &[&str]) -> Stacked {
    read_stack(reg, &ThemeStack::new(names.iter().copied()))
}
