//! The select as pictures: empty (offer to create), one option (chosen), several options (a dropdown, one chosen), several
//! choices (check boxes), `filter` unsupported (the tooltip; nothing extra is drawn); German and English, light and dark. Pictures are kept when
//! `FS_COMP_SHOTS` names a directory (every picture has its own name).
//!
//! Tests: pixel tests; the pictures must differ from each other.

mod common;

use std::sync::Arc;

use common::{background, draw, ink, serial, set_dark};
use fs_components_core::page_scope::MemoryScope;
use fs_components_widgets::select::{Entry, Labels, Props, Select};
use fs_components_words::Locale;
use image::RgbaImage;

const W: u32 = 420;
const H: u32 = 190;

fn labels(lang: &str) -> Labels {
    Labels::named(
        &Locale::parse(lang).unwrap(),
        if lang == "de" { "Board" } else { "board" },
    )
}

fn three() -> Vec<Entry> {
    vec![
        Entry::new("urn:b:1", "Home"),
        Entry::new("urn:b:2", "Work"),
        Entry::new("urn:b:3", "Club"),
    ]
}

fn shot(s: &Select, name: &str) -> RgbaImage {
    let img = draw(s.build(), W, H, name);
    assert!(
        ink(&img, (0, 0, W, H), background(&img)) > 600,
        "{name}: something is drawn"
    );
    img
}

fn five(lang: &str, scheme: &str) -> Vec<RgbaImage> {
    let l = labels(lang);
    let empty = Select::new("boards", &l, vec![], Props::default())
        .id("e")
        .on_create(|| {});
    let one = Select::new(
        "boards",
        &l,
        vec![Entry::new("urn:b:1", "Home")],
        Props::default(),
    )
    .id("o")
    .scope(Arc::new(MemoryScope::default()));
    let many = Select::new("boards", &l, three(), Props::default()).id("m");
    many.choose("urn:b:2");
    let boxes = Select::new("boards", &l, three(), Props::default().multiple(true))
        .id("x")
        .on_create(|| {});
    boxes.choose("urn:b:1");
    boxes.choose("urn:b:3");
    let filter = Select::new("boards", &l, three(), Props::default().filter(true)).id("f");
    filter.choose("urn:b:3");
    vec![
        shot(&empty, &format!("select-empty-{scheme}-{lang}.png")),
        shot(&one, &format!("select-one-{scheme}-{lang}.png")),
        shot(&many, &format!("select-several-{scheme}-{lang}.png")),
        shot(&boxes, &format!("select-multiple-{scheme}-{lang}.png")),
        shot(
            &filter,
            &format!("select-filter-unsupported-{scheme}-{lang}.png"),
        ),
    ]
}

#[test]
fn the_five_states_in_both_languages_and_schemes_differ_from_each_other() {
    let _g = serial();
    for dark in [false, true] {
        set_dark(dark);
        for lang in ["en", "de"] {
            let scheme = if dark { "dark" } else { "light" };
            let all = five(lang, scheme);
            for (i, a) in all.iter().enumerate() {
                for b in &all[i + 1..] {
                    assert_ne!(a, b, "{lang} {scheme}: two states look the same");
                }
            }
        }
    }
    set_dark(false);
}
