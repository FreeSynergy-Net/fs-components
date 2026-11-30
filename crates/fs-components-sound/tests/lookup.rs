//! Pattern: Chain of Responsibility (test) - the lookup over the real test sets (fs-sounds) and over mini sets in a tempdir (CI).
mod common;
use common::{FsSource, mini_sets, theme};
use fs_components_sound::{Lookup, NullPlayer, SoundEvents, SoundLookup};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

/// The real test sets: `FS_SOUNDS_DIR`, else `fs-sounds` next to the clone directory (`<clones>/fs-sounds`); `None` if absent (CI).
fn real_dir() -> Option<PathBuf> {
    let p = std::env::var_os("FS_SOUNDS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fs-sounds"));
    p.join("fs-arcade/index.theme").exists().then_some(p)
}

fn found(root: &Path, theme: &str, rel: &str) -> Lookup {
    Lookup::Found {
        theme: theme.into(),
        path: root.join(theme).join(rel),
    }
}

fn cases(root: &Path) {
    let src = FsSource::one(root);
    let l = SoundLookup::new(&src, "stereo");
    assert_eq!(
        l.find("dialog-error", "fs-arcade"),
        found(root, "fs-arcade", "stereo/dialog-error.oga")
    ); // (a) overrides
    assert_eq!(
        l.find("button-toggle-on", "fs-arcade"),
        found(root, "fs-minimal", "stereo/button-toggle-on.oga")
    ); // (b) Inherits
    assert_eq!(l.find("expander-toggle-off", "fs-arcade"), Lookup::Disabled); // (c) .disabled
    assert_eq!(
        l.find("x-freesynergy-done-foo", "fs-arcade"),
        found(root, "fs-minimal", "stereo/x-freesynergy-done.oga")
    ); // (d) cut at last -
    assert_eq!(l.find("nothing-here", "fs-arcade"), Lookup::NotFound); // (e)
    // spec order: inside one theme the cut name comes before the parent theme
    assert_eq!(
        l.find("dialog-error-foo", "fs-arcade"),
        found(root, "fs-arcade", "stereo/dialog-error.oga")
    );
}

fn facade(root: &Path) {
    let src = FsSource::one(root);
    let player = NullPlayer::default();
    let table: HashMap<String, String> = [
        ("error", "dialog-error"),
        ("change.toggle", "button-toggle-on"),
        ("done", "x-freesynergy-done"),
    ]
    .into_iter()
    .map(|(a, b)| (a.to_owned(), b.to_owned()))
    .collect();
    let mut ev = SoundEvents::new(table, &src, &player, "fs-arcade");
    assert!(ev.play("error")); // (f)
    assert_eq!(
        player.calls(),
        vec![(root.join("fs-arcade/stereo/dialog-error.oga"), 1.0)]
    );
    assert!(ev.play("change.toggle"));
    assert_eq!(
        player.calls()[1].0,
        root.join("fs-minimal/stereo/button-toggle-on.oga")
    );
    assert!(ev.play("done.saved")); // fine event name falls back to class `done`
    assert!(!ev.play("unknown"));
    ev.volume = 0.5;
    assert!(ev.play("error"));
    assert_eq!(player.calls().last().unwrap().1, 0.5);
    ev.enabled = false;
    assert!(!ev.play("error"));
    assert_eq!(player.calls().len(), 4);
}

#[test]
fn mini_sets_lookup() {
    let d = tempfile::tempdir().unwrap();
    mini_sets(d.path());
    cases(d.path());
}

#[test]
fn mini_sets_facade() {
    let d = tempfile::tempdir().unwrap();
    mini_sets(d.path());
    facade(d.path());
}

#[test]
fn real_sets_lookup() {
    let Some(d) = real_dir() else {
        return eprintln!("SKIP: no fs-sounds (set FS_SOUNDS_DIR); mini sets cover the same cases");
    };
    cases(&d);
}

#[test]
fn real_sets_facade() {
    let Some(d) = real_dir() else {
        return eprintln!("SKIP: no fs-sounds (set FS_SOUNDS_DIR); mini sets cover the same cases");
    };
    facade(&d);
}

const IDX: &str = "[Sound Theme]\nName=x\nDirectories=stereo\n[stereo]\nOutputProfile=stereo\n";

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
    let src = FsSource(vec![user.path().to_owned(), sys.path().to_owned()]);
    let l = SoundLookup::new(&src, "stereo");
    // user directory overrides the system directory
    assert_eq!(
        l.find("dialog-error", "fs-arcade"),
        found(user.path(), "fs-arcade", "stereo/dialog-error.oga")
    );
    assert_eq!(
        l.find("user-only", "fs-arcade"),
        found(user.path(), "fs-arcade", "stereo/user-only.oga")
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
fn unsafe_names_are_refused() {
    let d = tempfile::tempdir().unwrap();
    mini_sets(d.path());
    theme(
        d.path(),
        "evil",
        "[Sound Theme]\nName=e\nInherits=../fs-minimal\nDirectories=stereo\n[stereo]\nOutputProfile=stereo\n",
        &[],
    );
    let src = FsSource::one(d.path());
    let l = SoundLookup::new(&src, "stereo");
    for n in [
        "../fs-minimal/stereo/dialog-error",
        "a/b",
        "a\\b",
        "..",
        ".hidden",
        "",
    ] {
        assert_eq!(l.find(n, "fs-arcade"), Lookup::NotFound, "{n}");
    }
    assert_eq!(l.find("dialog-error", "../fs-arcade"), Lookup::NotFound);
    assert_eq!(l.find("dialog-error", "evil"), Lookup::NotFound); // unsafe parent is skipped
}

#[test]
fn volume_is_clamped() {
    let d = tempfile::tempdir().unwrap();
    mini_sets(d.path());
    let src = FsSource::one(d.path());
    let (p, table) = (
        NullPlayer::default(),
        HashMap::from([("e".to_owned(), "dialog-error".to_owned())]),
    );
    let mut ev = SoundEvents::new(table, &src, &p, "fs-arcade");
    ev.volume = 7.0;
    assert!(ev.play("e"));
    for v in [f32::NAN, -1.0, 0.0] {
        ev.volume = v;
        assert!(!ev.play("e"), "{v}");
    }
    assert_eq!(p.calls().iter().map(|c| c.1).collect::<Vec<_>>(), vec![1.0]);
}

#[test]
fn inherits_cycle_ends() {
    let d = tempfile::tempdir().unwrap();
    let ix = |inh: &str| {
        format!(
            "[Sound Theme]\nName=x\nInherits={inh}\nDirectories=stereo\n[stereo]\nOutputProfile=stereo\n"
        )
    };
    theme(d.path(), "a", &ix("b"), &[]);
    theme(d.path(), "b", &ix("a"), &["stereo/in-b.oga"]);
    let src = FsSource::one(d.path());
    let l = SoundLookup::new(&src, "stereo");
    assert_eq!(l.find("in-b", "a"), found(d.path(), "b", "stereo/in-b.oga"));
    assert_eq!(l.find("nowhere", "a"), Lookup::NotFound);
}

#[test]
fn profile_fallback() {
    let d = tempfile::tempdir().unwrap();
    theme(
        d.path(),
        "p",
        "[Sound Theme]\nName=p\nDirectories=plain,stereo,surround\n[plain]\n[stereo]\nOutputProfile=stereo\n[surround]\nOutputProfile=5.1\n",
        &[
            "surround/both.oga",
            "stereo/both.oga",
            "stereo/st.oga",
            "plain/st.oga",
            "plain/pl.oga",
        ],
    );
    let src = FsSource::one(d.path());
    let (l51, ls) = (
        SoundLookup::new(&src, "5.1"),
        SoundLookup::new(&src, "stereo"),
    );
    assert_eq!(
        l51.find("both", "p"),
        found(d.path(), "p", "surround/both.oga")
    ); // requested profile first
    assert_eq!(
        ls.find("both", "p"),
        found(d.path(), "p", "stereo/both.oga")
    );
    assert_eq!(l51.find("st", "p"), found(d.path(), "p", "stereo/st.oga")); // 5.1 -> stereo
    assert_eq!(l51.find("pl", "p"), found(d.path(), "p", "plain/pl.oga")); // -> directory without profile
}

#[test]
fn freedesktop_is_last() {
    let d = tempfile::tempdir().unwrap();
    theme(
        d.path(),
        "freedesktop",
        IDX,
        &["stereo/bell.oga", "stereo/only-fd.oga"],
    );
    theme(d.path(), "q", IDX, &["stereo/bell.oga"]);
    theme(
        d.path(),
        "p",
        &IDX.replace("Name=x", "Name=p\nInherits=freedesktop,q"),
        &[],
    );
    theme(d.path(), "lone", IDX, &[]);
    let src = FsSource::one(d.path());
    let l = SoundLookup::new(&src, "stereo");
    assert_eq!(l.find("bell", "p"), found(d.path(), "q", "stereo/bell.oga")); // parent q before freedesktop, though listed after it
    assert_eq!(
        l.find("only-fd", "p"),
        found(d.path(), "freedesktop", "stereo/only-fd.oga")
    );
    assert_eq!(
        l.find("only-fd", "lone"),
        found(d.path(), "freedesktop", "stereo/only-fd.oga")
    );
    assert_eq!(
        l.find("only-fd", "no-such-theme"),
        found(d.path(), "freedesktop", "stereo/only-fd.oga")
    ); // unknown theme falls back
}
