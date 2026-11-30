//! Pattern: Chain of Responsibility (test) - several base directories: the origin of a hit, what it overrides, and refused theme names.
mod common;
use common::{mini_sets, theme, two};
use fs_components_sound::{Lookup, NullPlayer, Origin, SoundEvents, SoundLookup};
const IDX: &str = "[Sound Theme]\nName=x\nDirectories=stereo\n[stereo]\nOutputProfile=stereo\n";

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

/// A hit in a single (system) base directory that overrides nothing.
fn found(root: &Path, theme: &str, rel: &str) -> Lookup {
    found_in(root, theme, rel, Origin::System, vec![])
}

fn found_in(root: &Path, theme: &str, rel: &str, origin: Origin, shadowed: Vec<PathBuf>) -> Lookup {
    Lookup::Found {
        theme: theme.into(),
        path: root.join(theme).join(rel),
        origin,
        shadowed,
    }
}

#[test]
fn two_base_directories() {
    let (user, sys) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    mini_sets(sys.path()); // system: fs-minimal + fs-arcade
    theme(
        user.path(),
        "fs-arcade",
        "[Sound Theme]\nName=u\nInherits=fs-minimal\nDirectories=stereo\n[stereo]\nOutputProfile=stereo\n",
        &["stereo/dialog-error.oga", "stereo/user-only.oga"],
    );
    let src = two(user.path(), sys.path());
    let l = SoundLookup::new(&src, "stereo");
    // user directory overrides the system directory, and the hit says so (never silently)
    assert_eq!(
        l.find("dialog-error", "fs-arcade"),
        found_in(
            user.path(),
            "fs-arcade",
            "stereo/dialog-error.oga",
            Origin::User,
            vec![sys.path().join("fs-arcade/stereo/dialog-error.oga")]
        )
    );
    assert_eq!(
        l.find("user-only", "fs-arcade"),
        found_in(
            user.path(),
            "fs-arcade",
            "stereo/user-only.oga",
            Origin::User,
            vec![]
        )
    );
    // the parent theme only exists in the other base directory
    assert_eq!(
        l.find("button-toggle-on", "fs-arcade"),
        found(sys.path(), "fs-minimal", "stereo/button-toggle-on.oga")
    );
    // the facade plays the path of the right base
    let (p, table) = (
        NullPlayer::default(),
        HashMap::from([("t".to_owned(), "button-toggle-on".to_owned())]),
    );
    assert!(SoundEvents::new(table, &src, &p, "fs-arcade").play("t"));
    assert_eq!(
        p.calls()[0].0,
        sys.path().join("fs-minimal/stereo/button-toggle-on.oga")
    );
}

#[test]
fn user_disabled_over_system_is_reported() {
    let (user, sys) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    mini_sets(sys.path());
    theme(
        user.path(),
        "fs-minimal",
        IDX,
        &["stereo/dialog-error.disabled"],
    );
    let src = two(user.path(), sys.path());
    let l = SoundLookup::new(&src, "stereo");
    // the user switches the sound off: the result is silence, and it says that the user did it
    assert_eq!(
        l.find("dialog-error", "fs-minimal"),
        Lookup::Disabled {
            origin: Origin::User,
            shadowed: vec![]
        }
    );
}

/// A source that records which themes were asked for.
struct Spy(std::cell::RefCell<Vec<String>>);

impl fs_components_sound::ThemeSource for Spy {
    fn index(&self, theme: &str) -> Option<Box<dyn fs_components_sound::ThemeIndex>> {
        self.0.borrow_mut().push(theme.to_owned());
        None
    }
    fn locate(&self, _: &str, _: &str) -> Option<fs_components_sound::Located> {
        None
    }
}

#[test]
fn unsafe_theme_is_never_read() {
    let spy = Spy(std::cell::RefCell::default());
    let l = SoundLookup::new(&spy, "stereo");
    assert_eq!(l.find("bell", "../x"), Lookup::NotFound);
    assert_eq!(l.find("bell", "a/b"), Lookup::NotFound);
    // only the final fallback is read, never the unsafe names
    assert_eq!(*spy.0.borrow(), vec!["freedesktop".to_owned(); 2]);
}
