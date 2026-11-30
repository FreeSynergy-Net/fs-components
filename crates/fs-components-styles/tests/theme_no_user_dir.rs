//! Where the system has no data folder there is no user layer: a file of the working directory never becomes a theme.
//!
//! Pattern: none (tests). One test in its own file: it changes the working directory of the process.

use std::path::{Path, PathBuf};

use fs_components_styles::{Origin, ThemeKind, ThemeRegistry, registry_from};

#[test]
fn without_a_user_folder_the_working_directory_is_not_a_layer() {
    let system = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/themes");
    let cwd = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("no-user-cwd");
    std::fs::create_dir_all(&cwd).unwrap();
    std::fs::write(
        cwd.join("soft.css"),
        "/* the file of the working directory */",
    )
    .unwrap();
    std::fs::write(cwd.join("mine.css"), ":root { --radius-default: 1px; }").unwrap();
    std::env::set_current_dir(&cwd).unwrap();

    let reg = registry_from(&system, None);
    let soft = reg.load(ThemeKind::Style, "soft").unwrap();
    assert_eq!(soft.origin, Origin::System);
    assert!(!soft.text.contains("working directory"));
    assert_eq!(reg.names(ThemeKind::Style), ["soft"]);
    assert!(reg.load(ThemeKind::Style, "mine").is_err());
}
