//! The folders: a set is a folder `styles/<name>/` with its files; it is found by name in the system folder and the user's folder (both stay visible); an overlay theme (Soft) is
//! read over a base.
//!
//! Pattern: none (tests). Against the public API only; the system folder is the fixture `tests/themes/` (`styles/soft/`).

use std::path::{Path, PathBuf};

use fs_components_styles::{
    Origin, StyleId, ThemeError, ThemeKind, ThemeRef, ThemeRegistry, read_from, registry_of, style,
    unknown_tokens,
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

/// A set in a folder: `<root>/styles/<name>/<name>.css`.
fn put(root: &Path, name: &str, part: &str, text: &str) {
    let dir = root.join("styles").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(part), text).unwrap();
}

#[test]
fn the_user_folder_adds_names_and_never_replaces_a_system_set_in_silence() {
    let dir = user("wins");
    put(&dir, "soft", "soft.css", ":root { --radius-default: 1px; }");
    put(&dir, "mine", "mine.css", ":root { --radius-default: 2px; }");
    put(&dir, "mine", "mine.light.css", "");
    put(&dir, "mine", "mine.dark.css", "");
    let reg = registry_of(&system(), &dir);
    assert_eq!(reg.names(ThemeKind::Style), ["mine", "soft"]);
    // both softs stay visible, told apart by their origin
    let soft: Vec<_> = reg
        .entries(ThemeKind::Style)
        .into_iter()
        .filter(|e| e.name == "soft")
        .collect();
    assert_eq!(
        soft,
        [
            ThemeRef::of("soft", Origin::System),
            ThemeRef::of("soft", Origin::User)
        ]
    );
    // without a source the system's answers; the user's is named
    assert_eq!(
        reg.load(ThemeKind::Style, "soft").unwrap().origin,
        Origin::System
    );
    let mine = ThemeRef::of("soft", Origin::User);
    let user_soft = reg.load_from(ThemeKind::Style, &mine).unwrap();
    assert_eq!(user_soft.origin, Origin::User);
    assert!(user_soft.text.contains("1px"));
    let admin = Some(style(StyleId::Admin));
    assert_eq!(read_from(&reg, "mine", admin).unwrap().radii.control, 2.0);
}

#[test]
fn a_flat_css_file_is_not_a_set() {
    let dir = user("flat");
    std::fs::create_dir_all(dir.join("styles")).unwrap();
    std::fs::write(
        dir.join("styles/flat.css"),
        ":root { --radius-default: 1px; }",
    )
    .unwrap();
    std::fs::write(dir.join("flat.css"), ":root { --radius-default: 1px; }").unwrap();
    let reg = registry_of(&system(), &dir);
    assert_eq!(reg.names(ThemeKind::Style), ["soft"]);
    assert!(reg.load(ThemeKind::Style, "flat").is_err());
    // a folder without its main file is no set either
    std::fs::create_dir_all(dir.join("styles/empty")).unwrap();
    assert_eq!(reg.names(ThemeKind::Style), ["soft"]);
}

#[test]
fn the_index_of_a_set_is_its_theme_toml_and_only_from_its_own_folder() {
    let dir = user("index");
    put(&dir, "mine", "mine.css", ":root {}");
    let reg = registry_of(&system(), &dir);
    let soft = reg.index(ThemeKind::Style, "soft").unwrap();
    assert_eq!(soft.origin, Origin::System);
    assert!(soft.text.contains("base = \"admin\""));
    // `mine` has no theme.toml: no parents and no note, only "not found"
    assert_eq!(
        reg.index(ThemeKind::Style, "mine"),
        Err(ThemeError::NotFound("mine".into()))
    );
    // the part of a set is not an index
    assert!(reg.index(ThemeKind::Style, "soft.light").is_err());
}

#[test]
fn a_name_cannot_leave_its_folder() {
    let reg = registry_of(&system(), user("path"));
    assert!(reg.load(ThemeKind::Style, "../soft").is_err());
    assert!(reg.load(ThemeKind::Style, ".hidden").is_err());
    assert!(reg.index(ThemeKind::Style, "../soft").is_err());
    assert!(reg.load(ThemeKind::Style, "soft@user").is_err());
}

#[test]
fn the_files_of_soft_use_no_unknown_token() {
    for part in ["soft.css", "soft.light.css", "soft.dark.css"] {
        let text = std::fs::read_to_string(system().join("styles/soft").join(part)).unwrap();
        assert!(unknown_tokens(&text).unwrap().is_empty(), "{part}");
    }
}
