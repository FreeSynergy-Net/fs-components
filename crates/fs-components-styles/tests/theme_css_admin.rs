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

/// K4: the equality of the CSS reading with `admin::build()` was green at ca0290b2 (all but two Ridge values: light `accent_text`
/// #0064d9, was #0064d8, and dark `field` #161c22, was the panel); `admin.rs` is gone, the style is the file. This pins the
/// numbers of the Fiori sheet (sizes, type, corners, focus) and those two values, so a change of the file is seen.
#[test]
fn admin_is_the_css_file_with_the_numbers_of_the_sheet() {
    let css = read_from(&builtin_registry(), "admin", None).expect("admin reads");
    assert_eq!(&css, style(StyleId::Admin));
    assert_eq!((css.id, css.name.as_ref()), (StyleId::Admin, "admin"));
    assert_eq!(css.fonts, ["Inter", "Noto Sans", "DejaVu Sans"]);
    assert_eq!(
        (
            css.spacing.xs,
            css.spacing.s,
            css.spacing.m,
            css.spacing.l,
            css.spacing.xl
        ),
        (4.0, 8.0, 16.0, 32.0, 48.0)
    );
    assert_eq!(
        (
            css.heights.control,
            css.heights.control_dense,
            css.heights.row,
            css.heights.row_dense
        ),
        (36.0, 26.0, 44.0, 32.0)
    );
    assert_eq!(
        (
            css.text.caption,
            css.text.body,
            css.text.title,
            css.text.headline
        ),
        (12.0, 14.0, 16.0, 24.0)
    );
    assert_eq!(
        (css.radii.control, css.radii.card, css.radii.overlay),
        (8.0, 12.0, 12.0)
    );
    assert_eq!(
        (css.effects.focus.width, css.effects.focus.offset),
        (2.0, 2.0)
    );
    assert_eq!(css.light.focus.css(), "#0032a5");
    assert_eq!(css.light.cursor, css.light.focus);
    assert_eq!(css.light.accent_text.css(), "#0064d9");
    assert_eq!(css.dark.field.css(), "#161c22");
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
    let common = COMMON.replace("--fs-provenance: partial", "--fs-provenance: odd");
    assert!(matches!(
        read_style("x", None, &common, LIGHT, DARK),
        Err(CssThemeError::Invalid { .. })
    ));
}

#[test]
fn unknown_tokens_are_found_but_component_tokens_pass() {
    let css = format!("{COMMON}\n:root {{ --fs-sparkle: 1; --fs-timeline-bar: red; }}");
    assert_eq!(unknown_tokens(&css).unwrap(), ["--fs-sparkle"]);
    assert_eq!(unknown_tokens(COMMON).unwrap(), Vec::<String>::new());
    assert_eq!(unknown_tokens(LIGHT).unwrap(), Vec::<String>::new());
    assert_eq!(unknown_tokens(DARK).unwrap(), Vec::<String>::new());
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

#[test]
fn a_theme_carries_no_font_and_no_icons() {
    for token in [
        "--fs-font-family",
        "--fs-icon-stroke",
        "--fs-icon-cap",
        "--fs-icon-join",
        "--fs-icon-size",
    ] {
        assert!(!COMMON.contains(token), "{token} is in admin.css");
        let css = format!(":root {{ {token}: 1; }}");
        assert_eq!(
            unknown_tokens(&css).unwrap(),
            [token],
            "{token} must be unknown"
        );
    }
    // a style read over another has the base's; without a base the default (Inter first)
    let alone = read_style("x", None, COMMON, LIGHT, DARK).unwrap();
    assert_eq!((alone.fonts[0], alone.icons.stroke), ("Inter", 1.2));
    let over = read_style("y", Some(style(StyleId::Windows)), "", "", "").unwrap();
    assert_eq!(
        (over.fonts, over.icons),
        (style(StyleId::Windows).fonts, style(StyleId::Windows).icons)
    );
}
