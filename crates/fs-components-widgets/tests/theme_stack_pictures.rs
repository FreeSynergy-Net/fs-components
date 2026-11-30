//! A picture of a theme stack: admin alone and admin + soft (a part over a full theme), light and dark, same title in both.
//!
//! Tests: the ground of each picture is the ground of the stacked style; the stack looks different from admin alone in the cells
//! (compared on areas, not on the title text); a stack with a missing name still draws. Kept when `FS_COMP_SHOTS` names a directory
//! (`stack-<layers>-<light|dark>.png`). Bundle: `style_bundle_of` (the stack bundle is a later package).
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
use fs_components_styles::{Layered, ThemeStack, builtin_registry, read_stack, registry_of};

const W: u32 = 520;
const H: u32 = 260;

fn picture(stack: &[&str], dark: bool) -> (fs_components_styles::Stacked, image::RgbaImage) {
    common::init_runtime();
    blinc_layout::init_text_measurer();
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../fs-components-styles/tests/themes");
    let reg = Layered {
        system: builtin_registry(),
        user: registry_of(&fixtures, std::env::temp_dir().join("fs-no-user-themes")),
    };
    let stacked = read_stack(&reg, &ThemeStack::new(stack.iter().copied()));
    let s = &stacked.style;
    let bundle = style_bundle_of(s, "");
    let sources = bundle.css_sources.clone();
    let scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    ThemeState::init(bundle, scheme);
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
                    text("theme stack".to_owned())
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
    let img = draw_tree(
        &tree,
        W,
        H,
        &format!(
            "stack-{}-{}.png",
            stacked.layers.join("+"),
            if dark { "dark" } else { "light" }
        ),
    );
    (stacked, img)
}

/// The lower part of the picture: the cells and the field, without the title line.
fn below_title(img: &image::RgbaImage) -> Vec<u8> {
    (80..H)
        .flat_map(|y| (0..W).flat_map(move |x| img.get_pixel(x, y).0))
        .collect()
}

#[test]
fn admin_alone_and_admin_with_soft_are_drawn_as_stacks() {
    let _g = serial();
    for dark in [false, true] {
        let (a, ai) = picture(&["admin"], dark);
        let (s, si) = picture(&["admin", "soft"], dark);
        assert!(
            a.notes.is_empty() && s.notes.is_empty(),
            "{:?} {:?}",
            a.notes,
            s.notes
        );
        for (img, st) in [(&ai, &a), (&si, &s)] {
            let p = img.get_pixel(W - 3, H - 3).0;
            let g = st.style.palette(dark).ground;
            assert!(
                (0..3).all(|i| p[i].abs_diff([g.r, g.g, g.b][i]) <= 2),
                "{} dark={dark}: ground {p:?} against {g:?}",
                st.style.name
            );
        }
        assert_ne!(
            below_title(&ai),
            below_title(&si),
            "dark={dark}: the stack looks like admin alone"
        );
    }
}

#[test]
fn a_stack_with_a_missing_name_still_draws_like_the_stack_without_it() {
    let _g = serial();
    let (s, img) = picture(&["admin", "nope", "soft"], false);
    assert_eq!(s.notes.len(), 1);
    let (_, plain) = picture(&["admin", "soft"], false);
    assert_eq!(below_title(&img), below_title(&plain));
}
