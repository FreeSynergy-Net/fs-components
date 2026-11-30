//! The folders: a theme is found by name in the system folder and the user's folder, the user's wins; an overlay theme (Soft) is
//! read over a base.
//!
//! Pattern: none (tests). Against the public API only; the system folder is the fixture `tests/themes/`.

use std::path::{Path, PathBuf};

use fs_components_styles::{
    Origin, StyleId, ThemeKind, ThemeRegistry, read_from, registry_of, style, unknown_tokens,
};

fn system() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/themes")
}

/// A fresh user folder under the target directory.
fn user(case: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("themes-{case}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn soft_is_found_by_name_and_read_over_the_admin_base() {
    let reg = registry_of(&system(), user("soft"));
    assert_eq!(reg.names(ThemeKind::Style), ["soft"]);
    let soft = read_from(&reg, "soft", Some(style(StyleId::Admin))).unwrap();
    assert_eq!(soft.name, "soft");
    assert_eq!(
        (soft.radii.control, soft.radii.card, soft.radii.overlay),
        (9.0, 12.0, 15.0)
    );
    assert_eq!(soft.heights.row, 50.0);
    assert_eq!(soft.light.error.css(), "#e01b24");
    // what Soft does not say is the base's
    assert_eq!(soft.light.accent, style(StyleId::Admin).light.accent);
    // a theme has no font and no icons: they are the base's
    assert_eq!(
        (soft.fonts, soft.icons),
        (style(StyleId::Admin).fonts, style(StyleId::Admin).icons)
    );
}

#[test]
fn soft_alone_is_refused_because_musts_are_missing() {
    let reg = registry_of(&system(), user("alone"));
    assert!(read_from(&reg, "soft", None).is_err());
}

#[test]
fn the_user_folder_wins_and_adds_names() {
    let dir = user("wins");
    std::fs::write(dir.join("soft.css"), ":root { --radius-default: 1px; }").unwrap();
    std::fs::write(dir.join("mine.css"), ":root { --radius-default: 2px; }").unwrap();
    std::fs::write(dir.join("mine.light.css"), "").unwrap();
    std::fs::write(dir.join("mine.dark.css"), "").unwrap();
    let reg = registry_of(&system(), &dir);
    assert_eq!(reg.names(ThemeKind::Style), ["mine", "soft"]);
    assert_eq!(
        reg.load(ThemeKind::Style, "soft").unwrap().origin,
        Origin::User
    );
    assert_eq!(
        reg.load(ThemeKind::Style, "soft.light").unwrap().origin,
        Origin::System
    );
    let admin = Some(style(StyleId::Admin));
    assert_eq!(read_from(&reg, "mine", admin).unwrap().radii.control, 2.0);
}

#[test]
fn a_name_cannot_leave_its_folder() {
    let reg = registry_of(&system(), user("path"));
    assert!(reg.load(ThemeKind::Style, "../soft").is_err());
    assert!(reg.load(ThemeKind::Style, ".hidden").is_err());
}

#[test]
fn the_files_of_soft_use_no_unknown_token() {
    for part in ["soft.css", "soft.light.css", "soft.dark.css"] {
        let text = std::fs::read_to_string(system().join(part)).unwrap();
        assert!(unknown_tokens(&text).unwrap().is_empty(), "{part}");
    }
}
