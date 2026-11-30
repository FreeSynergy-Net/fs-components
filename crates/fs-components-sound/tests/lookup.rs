//! Pattern: Chain of Responsibility (test) - the lookup over the real test sets (fs-sounds) and over mini sets in a tempdir (CI).
mod common;
use common::{FsSource, mini_sets};
use fs_components_sound::{Lookup, NullPlayer, SoundEvents, SoundLookup};
use std::{collections::HashMap, path::{Path, PathBuf}};

const REAL: &str = "/srv/FreeSynergy/.scratch/sonnet/c5/fs-sounds";

fn found(theme: &str, rel: &str) -> Lookup { Lookup::Found { theme: theme.into(), rel: rel.into() } }

fn cases(root: &Path) {
    let src = FsSource(root.to_owned());
    let l = SoundLookup::new(&src, "stereo");
    assert_eq!(l.find("dialog-error", "fs-arcade"), found("fs-arcade", "stereo/dialog-error.oga")); // (a) overrides
    assert_eq!(l.find("button-toggle-on", "fs-arcade"), found("fs-minimal", "stereo/button-toggle-on.oga")); // (b) Inherits
    assert_eq!(l.find("expander-toggle-off", "fs-arcade"), Lookup::Disabled); // (c) .disabled
    assert_eq!(l.find("x-freesynergy-done-foo", "fs-arcade"), found("fs-minimal", "stereo/x-freesynergy-done.oga")); // (d) cut at last -
    assert_eq!(l.find("nothing-here", "fs-arcade"), Lookup::NotFound); // (e)
    // spec order: inside one theme the cut name comes before the parent theme
    assert_eq!(l.find("dialog-error-foo", "fs-arcade"), found("fs-arcade", "stereo/dialog-error.oga"));
}

fn facade(root: &Path) {
    let src = FsSource(root.to_owned());
    let player = NullPlayer::default();
    let table: HashMap<String, String> = [("error", "dialog-error"), ("change.toggle", "button-toggle-on"), ("done", "x-freesynergy-done")]
        .into_iter().map(|(a, b)| (a.to_owned(), b.to_owned())).collect();
    let mut ev = SoundEvents::new(table, &src, &player, root.to_owned(), "fs-arcade");
    assert!(ev.play("error")); // (f)
    assert_eq!(player.calls(), vec![(root.join("fs-arcade/stereo/dialog-error.oga"), 1.0)]);
    assert!(ev.play("change.toggle"));
    assert_eq!(player.calls()[1].0, root.join("fs-minimal/stereo/button-toggle-on.oga"));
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
fn mini_sets_lookup() { let d = tempfile::tempdir().unwrap(); mini_sets(d.path()); cases(d.path()); }

#[test]
fn mini_sets_facade() { let d = tempfile::tempdir().unwrap(); mini_sets(d.path()); facade(d.path()); }

#[test]
fn real_sets_lookup() {
    if !PathBuf::from(REAL).join("fs-arcade/index.theme").exists() { eprintln!("SKIP: {REAL} missing (CI); mini sets cover the same cases"); return; }
    cases(Path::new(REAL));
}

#[test]
fn real_sets_facade() {
    if !PathBuf::from(REAL).join("fs-arcade/index.theme").exists() { eprintln!("SKIP: {REAL} missing (CI); mini sets cover the same cases"); return; }
    facade(Path::new(REAL));
}
