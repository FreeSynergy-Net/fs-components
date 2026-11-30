//! Pattern: Adapter (test use) - the production `FolderSource` over a directory of themes in a tempdir.
#![allow(dead_code)]
use fs_components_sound::{Base, FolderSource, Origin};

/// One base directory (system).
pub fn one(root: &std::path::Path) -> FolderSource {
    FolderSource::new(vec![Base {
        dir: root.to_owned(),
        origin: Origin::System,
    }])
}

/// User directory before system directory.
pub fn two(user: &std::path::Path, sys: &std::path::Path) -> FolderSource {
    FolderSource::new(vec![
        Base {
            dir: user.to_owned(),
            origin: Origin::User,
        },
        Base {
            dir: sys.to_owned(),
            origin: Origin::System,
        },
    ])
}

/// One theme with `index` and the given files (relative to the theme directory, empty content).
pub fn theme(root: &std::path::Path, name: &str, index: &str, files: &[&str]) {
    let d = root.join(name);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("index.theme"), index).unwrap();
    for f in files {
        std::fs::create_dir_all(d.join(f).parent().unwrap()).unwrap();
        std::fs::write(d.join(f), "").unwrap();
    }
}

/// Mini sets with empty files, same cases as fs-sounds (fs-minimal, fs-arcade on top).
pub fn mini_sets(root: &std::path::Path) {
    let mk = |theme: &str, idx: &str, files: &[&str]| {
        let d = root.join(theme);
        std::fs::create_dir_all(d.join("stereo")).unwrap();
        std::fs::write(d.join("index.theme"), idx).unwrap();
        for f in files {
            std::fs::write(d.join("stereo").join(f), "").unwrap();
        }
    };
    mk(
        "fs-minimal",
        "[Sound Theme]\nName=m\nDirectories=stereo\n[stereo]\nOutputProfile=stereo\n",
        &[
            "dialog-error.oga",
            "button-toggle-on.oga",
            "expander-toggle-off.oga",
            "x-freesynergy-done.oga",
            "window-new.oga",
        ],
    );
    mk(
        "fs-arcade",
        "[Sound Theme]\nName=a\nInherits=fs-minimal\nDirectories=stereo\n[stereo]\nOutputProfile=stereo\n",
        &["dialog-error.oga", "expander-toggle-off.disabled"],
    );
}
