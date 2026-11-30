//! K3 and K4: the admin theme read from its CSS files equals the one built in Rust; the reading demands and refuses what it should.
//!
//! Pattern: none (tests). Against the public API only.

use fs_components_styles::{
    CssThemeError, StyleId, ThemeKind, ThemeRegistry, builtin_registry, read_from, read_style,
    style, unknown_tokens,
};

const COMMON: &str = include_str!("../themes/admin.css");
const LIGHT: &str = include_str!("../themes/admin.light.css");
const DARK: &str = include_str!("../themes/admin.dark.css");

#[test]
fn admin_from_css_equals_admin_built_in_rust_but_two_ridge_values() {
    let mut css = read_from(&builtin_registry(), "admin", None).expect("admin reads");
    let rust = style(StyleId::Admin);
    // The two values Ridge sets differently from `admin.rs` (the source's own numbers, the Rust file had the computed or kept ones):
    // light `accent_text` #0064d9 (was darken(...) = #0064d8) and dark `field` #161c22 (was kept = panel).
    assert_eq!(css.light.accent_text.css(), "#0064d9");
    assert_eq!(css.dark.field.css(), "#161c22");
    css.light.accent_text = rust.light.accent_text;
    css.dark.field = rust.dark.field;
    assert_eq!(&css, rust);
}

#[test]
fn the_registry_lists_a_theme_once() {
    assert_eq!(builtin_registry().names(ThemeKind::Style), ["admin"]);
}

#[test]
fn a_must_missing_is_named() {
    let light = LIGHT.replace("--error:", "--not-error:");
    let r = read_style("x", None, COMMON, &light, DARK);
    assert_eq!(r.unwrap_err(), CssThemeError::Missing("--error".into()));
}

#[test]
fn a_base_fills_what_a_theme_leaves_out() {
    let r = read_style(
        "overlay",
        Some(style(StyleId::Admin)),
        ":root { --radius-default: 3px; }",
        "",
        "",
    )
    .unwrap();
    assert_eq!(r.radii.control, 3.0);
    assert_eq!(r.radii.card, style(StyleId::Admin).radii.card);
    assert_eq!(r.name, "overlay");
}

#[test]
fn a_value_of_the_wrong_kind_is_refused() {
    let common = COMMON.replace("--fs-icon-cap: butt", "--fs-icon-cap: pointy");
    assert!(matches!(
        read_style("x", None, &common, LIGHT, DARK),
        Err(CssThemeError::Invalid { .. })
    ));
}

#[test]
fn unknown_tokens_are_found_but_component_tokens_pass() {
    let css = format!("{COMMON}\n:root {{ --fs-sparkle: 1; --fs-timeline-bar: red; }}");
    assert_eq!(unknown_tokens(&css).unwrap(), ["--fs-sparkle"]);
    assert!(unknown_tokens(COMMON).unwrap().is_empty());
    assert!(unknown_tokens(LIGHT).unwrap().is_empty());
    assert!(unknown_tokens(DARK).unwrap().is_empty());
}

#[test]
fn the_theme_is_readable_in_both_appearances() {
    let s = read_from(&builtin_registry(), "admin", None).unwrap();
    for dark in [false, true] {
        for (what, fg, bg) in s.palette(dark).readable_pairs() {
            let need = if what == "text on accent" { 3.0 } else { 4.5 };
            assert!(
                fg.contrast(bg) >= need,
                "dark={dark}: {what} has {:.2}",
                fg.contrast(bg)
            );
        }
    }
}
