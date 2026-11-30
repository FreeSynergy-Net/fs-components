//! A picture of each theme read from CSS files: admin (the built-in file) and soft (an overlay over admin, `fs-components-styles/tests/themes`),
//! light and dark, side by side as cells of the palette with the corners and gaps of the theme.
//!
//! Tests: the picture of the Soft theme differs from the Admin one (its corners and heights are its own), the ground of each picture is
//! the ground of the theme read from the file (read back from the pixels). Kept when `FS_COMP_SHOTS` names a directory
//! (`css-<name>-<light|dark>.png`).
//!
//! Pattern: none (tests).
#![allow(clippy::pedantic)]

mod common;

use std::path::Path;

use blinc_layout::css_parser::Stylesheet;
use blinc_layout::div::div;
use blinc_layout::prelude::{RenderTree, text};
use blinc_theme::{ColorScheme, ColorToken, ThemeState};
use common::{draw_tree, serial};
use fs_components_render::style_bundle_of;
use fs_components_styles::{StyleId, builtin_registry, read_from, registry_of, style};

const W: u32 = 520;
const H: u32 = 260;

fn picture(s: &fs_components_styles::Style, dark: bool) -> image::RgbaImage {
    common::init_runtime();
    blinc_layout::init_text_measurer();
    let bundle = style_bundle_of(s, "");
    let sources = bundle.css_sources.clone();
    ThemeState::init(
        bundle,
        if dark {
            ColorScheme::Dark
        } else {
            ColorScheme::Light
        },
    );
    let theme = ThemeState::get();
    let cell = |label: &str, bg: ColorToken| {
        div()
            .w(150.0)
            .h(s.heights.row)
            .p_px(s.spacing.s)
            .rounded(s.radii.card)
            .bg(theme.color(bg))
            .border(1.0, theme.color(ColorToken::Border))
            .child(
                text(label.to_owned())
                    .color(theme.color(ColorToken::TextPrimary))
                    .size(s.text.body),
            )
    };
    let page = div()
        .w(W as f32)
        .h(H as f32)
        .bg(theme.color(ColorToken::Background))
        .child(
            div()
                .w(W as f32)
                .h(H as f32)
                .flex_col()
                .gap_px(s.spacing.m)
                .p_px(s.spacing.l)
                .child(
                    text(format!("theme: {}", s.name))
                        .color(theme.color(ColorToken::TextPrimary))
                        .size(s.text.title),
                )
                .child(
                    div()
                        .flex_row()
                        .gap_px(s.spacing.m)
                        .child(cell("surface", ColorToken::Surface))
                        .child(cell("accent", ColorToken::Primary))
                        .child(cell("error", ColorToken::Error)),
                )
                .child(
                    div()
                        .h(s.heights.control)
                        .w(200.0)
                        .rounded(s.radii.control)
                        .bg(theme.color(ColorToken::InputBg))
                        .border(1.0, theme.color(ColorToken::Border)),
                ),
        );
    let mut tree = RenderTree::from_element(&page);
    let vars = theme.to_css_variable_map();
    let sheet = sources.join("\n");
    tree.set_stylesheet(Stylesheet::parse_with_variables(&sheet, &vars).expect("stylesheet"));
    tree.apply_stylesheet_layout_overrides();
    tree.apply_stylesheet_base_styles();
    tree.compute_layout(W as f32, H as f32);
    draw_tree(
        &tree,
        W,
        H,
        &format!("css-{}-{}.png", s.name, if dark { "dark" } else { "light" }),
    )
}

#[test]
fn admin_and_soft_from_css_files_are_drawn() {
    let _g = serial();
    let admin = read_from(&builtin_registry(), "admin", None).unwrap();
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../fs-components-styles/tests/themes");
    let soft = read_from(
        &registry_of(&fixtures, std::env::temp_dir().join("fs-no-user-themes")),
        "soft",
        Some(style(StyleId::Admin)),
    )
    .unwrap();
    for dark in [false, true] {
        let a = picture(&admin, dark);
        let s = picture(&soft, dark);
        let ground = |s: &fs_components_styles::Style| s.palette(dark).ground;
        for (img, theme) in [(&a, &admin), (&s, &soft)] {
            let p = img.get_pixel(W - 3, H - 3).0;
            let g = ground(theme);
            assert!(
                (0..3).all(|i| p[i].abs_diff([g.r, g.g, g.b][i]) <= 2),
                "{} dark={dark}: ground {p:?} against {g:?}",
                theme.name
            );
        }
        assert_ne!(a.as_raw(), s.as_raw(), "dark={dark}: soft looks like admin");
    }
}
