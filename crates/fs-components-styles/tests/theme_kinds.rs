//! One registry interface for every kind of resource: style and icon set are built, font, motion and sound are known and empty.
//!
//! Pattern: none (tests). Against the public API only.

use std::path::{Path, PathBuf};

use fs_components_styles::{
    Layered, MemoryRegistry, Origin, ThemeError, ThemeKind, ThemeRegistry, registry_of,
};

const OPEN: [ThemeKind; 3] = [ThemeKind::Font, ThemeKind::Motion, ThemeKind::Sound];

fn fresh(case: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("kinds-{case}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn empty(reg: &dyn ThemeRegistry) {
    for kind in OPEN {
        assert!(reg.names(kind).is_empty(), "{kind:?}");
        assert_eq!(
            reg.load(kind, "x"),
            Err(ThemeError::NotFound("x".into())),
            "{kind:?}"
        );
    }
}

#[test]
fn the_kinds_have_one_folder_each() {
    let folders: Vec<&str> = ThemeKind::ALL.iter().map(|k| k.folder()).collect();
    assert_eq!(folders, ["", "icons", "fonts", "motion", "sound"]);
}

#[test]
fn font_motion_and_sound_are_empty_in_every_adapter() {
    empty(&MemoryRegistry::new(Origin::System));
    empty(&Layered {
        system: MemoryRegistry::new(Origin::System),
        user: MemoryRegistry::new(Origin::User),
    });
    // folders that do not exist, and folders that are empty
    empty(&registry_of(
        &fresh("missing").join("none"),
        fresh("missing-user").join("none"),
    ));
    let (sys, user) = (fresh("empty-sys"), fresh("empty-user"));
    for kind in OPEN {
        std::fs::create_dir_all(sys.join(kind.folder())).unwrap();
    }
    empty(&registry_of(&sys, &user));
}

#[test]
fn a_resource_folder_with_an_index_is_listed_for_any_kind() {
    let (sys, user) = (fresh("listed-sys"), fresh("listed-user"));
    for (dir, name) in [(&sys, "inter"), (&user, "mine")] {
        let d = dir.join("fonts").join(name);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("index.theme"), "x").unwrap();
    }
    std::fs::create_dir_all(sys.join("fonts/no-index")).unwrap();
    let reg = registry_of(&sys, &user);
    assert_eq!(reg.names(ThemeKind::Font), ["inter", "mine"]);
    assert_eq!(
        reg.load(ThemeKind::Font, "mine").unwrap().origin,
        Origin::User
    );
    assert_eq!(reg.names(ThemeKind::Motion), Vec::<String>::new());
    assert_eq!(reg.names(ThemeKind::Style), Vec::<String>::new());
}
