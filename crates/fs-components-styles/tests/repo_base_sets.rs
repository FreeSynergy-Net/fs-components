//! The real theme repository `FreeSynergy-Net/fs-theme-base` read through the folder registry (9-P6 of the resolver draft).
//!
//! Pattern: none (tests). Against the public API only. The test needs the checkout of the repository: `FS_THEMES_DIR` names it.
//! It is `#[ignore]`d in the quick/release levels (no checkout there) and run on purpose with `-- --ignored`: then a missing
//! `FS_THEMES_DIR` is a failure, never a silent pass. The CI job `theme-base` checks the repository out at a fixed commit and sets it.
//! (The file name has no `theme`: nextest would move a file with it into the picture level.)

use std::path::{Path, PathBuf};

use fs_components_styles::{
    CssThemeError, FolderRegistry, Layered, Origin, StackNote, ThemeKind, ThemeRegistry,
    ThemeStack, builtin_registry, read_stack,
};

/// Sets the reader refuses today: `pane` writes `--shadow-sm: 0 0 2px rgba(..), 0 2px 4px rgba(..)`, the layers have no spread (CSS allows it), `theme_values::shadow` wants four numbers.
/// Not a fault of the repository; the reader is to be fixed (P7/P12 of the stack draft), then this line goes.
const KNOWN_REFUSED: [(&str, &str); 1] = [("pane", "--shadow-sm")];

/// The eight sets of the repository at its pinned commit.
const SETS: [&str; 8] = [
    "bar", "flat", "frost", "gauge", "glass", "pane", "ridge", "soft",
];

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().map(Result::unwrap) {
        let name = e.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue; // .git and other hidden files are no set
        }
        let (src, dst) = (e.path(), to.join(&name));
        if src.is_dir() {
            copy_dir(&src, &dst);
        } else {
            std::fs::copy(&src, &dst).unwrap();
        }
    }
}

/// The repository folder mounted as `styles/` of a system folder (the repository holds the sets in its root).
fn mounted() -> FolderRegistry {
    let repo = PathBuf::from(std::env::var("FS_THEMES_DIR").expect(
        "FS_THEMES_DIR is not set: check out FreeSynergy-Net/fs-theme-base and set it to the folder",
    ));
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("repo-base-sets");
    let _ = std::fs::remove_dir_all(&root);
    copy_dir(&repo, &root.join("styles"));
    FolderRegistry::new(root, Origin::System)
}

#[test]
#[ignore = "needs FS_THEMES_DIR (the checkout of FreeSynergy-Net/fs-theme-base)"]
fn the_real_repository_is_eight_sets_that_read_over_admin() {
    let folder = mounted();
    assert_eq!(folder.names(ThemeKind::Style), SETS);

    let reg = Layered {
        system: builtin_registry(),
        user: &folder,
    };
    for name in SETS {
        // the index: id is the folder name, base is admin (the reader of theme.toml is a later package: here the text)
        let index = folder.index(ThemeKind::Style, name).unwrap().text;
        assert!(
            index
                .lines()
                .any(|l| l.trim() == format!("id = \"{name}\"")),
            "{name}: id"
        );
        assert!(
            index
                .lines()
                .any(|l| l.trim().starts_with("base = \"admin\"")),
            "{name}: base"
        );
        // read over admin: no set is skipped, refused, misnamed or split over folders; unknown tokens are shown, not forbidden
        let stacked = read_stack(&reg, &ThemeStack::new(["admin", name]));
        for note in &stacked.notes {
            println!("{name}: {note:?}");
        }
        if let Some(token) = KNOWN_REFUSED
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, t)| t)
        {
            // A finding, pinned so that the fix is noticed: the set is refused as a whole, the stack is admin alone.
            assert_eq!(stacked.layers, ["admin"], "{name}");
            assert!(
                matches!(&stacked.notes[0], StackNote::Refused { theme, error: CssThemeError::Invalid { token: t, .. } } if theme == name && t == token),
                "{name}: {:?}",
                stacked.notes
            );
            continue;
        }
        assert_eq!(
            stacked.layers,
            ["admin", name],
            "{name}: {:?}",
            stacked.notes
        );
        for note in &stacked.notes {
            assert!(
                matches!(note, StackNote::UnknownTokens { .. }),
                "{name}: {note:?}"
            );
        }
        assert!(
            !stacked.light[1].is_empty() && !stacked.dark[1].is_empty(),
            "{name}: both appearances"
        );
    }
}

#[test]
#[ignore = "needs FS_THEMES_DIR (the checkout of FreeSynergy-Net/fs-theme-base)"]
fn the_flat_root_of_the_repository_is_not_read_as_a_system_folder() {
    // the repository folder itself is no `styles/` below a root: the sets are found only where the layout says
    let repo = PathBuf::from(std::env::var("FS_THEMES_DIR").expect("FS_THEMES_DIR is not set"));
    let wrong = FolderRegistry::new(repo, Origin::System);
    assert_eq!(wrong.names(ThemeKind::Style), Vec::<String>::new());
}
