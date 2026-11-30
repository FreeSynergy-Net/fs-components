//! Pattern: Port/Adapter (test adapter) - ThemeSource over a directory of themes.
//! Platzhalter bis fs-components-core index_theme.rs landet; dann Adapter darauf umstellen, Test-Parser löschen.
#![allow(dead_code)]
use fs_components_sound::{ThemeIndex, ThemeSource};
use std::{collections::HashMap, path::PathBuf};

pub struct TestIndex(HashMap<String, HashMap<String, String>>);

impl TestIndex {
    fn parse(text: &str) -> Self {
        let (mut groups, mut cur) = (HashMap::new(), String::new());
        for l in text.lines().map(str::trim) {
            if let Some(g) = l.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
                cur = g.to_owned();
            } else if let Some((k, v)) = l.split_once('=') {
                groups.entry(cur.clone()).or_insert_with(HashMap::new).insert(k.trim().to_owned(), v.trim().to_owned());
            }
        }
        Self(groups)
    }
    fn list(&self, key: &str) -> Vec<String> {
        self.0.get("Sound Theme").and_then(|g| g.get(key)).map(|v| v.split(',').map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()).collect()).unwrap_or_default()
    }
}

impl ThemeIndex for TestIndex {
    fn inherits(&self) -> Vec<String> { self.list("Inherits") }
    fn directories(&self) -> Vec<String> { self.list("Directories") }
    fn dir_output_profile(&self, dir: &str) -> Option<String> { self.0.get(dir)?.get("OutputProfile").cloned() }
}

pub struct FsSource(pub PathBuf);

impl ThemeSource for FsSource {
    fn index(&self, theme: &str) -> Option<Box<dyn ThemeIndex>> {
        let t = std::fs::read_to_string(self.0.join(theme).join("index.theme")).ok()?;
        Some(Box::new(TestIndex::parse(&t)))
    }
    fn file_exists(&self, theme: &str, rel: &str) -> bool { self.0.join(theme).join(rel).is_file() }
}

/// Mini sets with empty files, same cases as fs-sounds (fs-minimal, fs-arcade on top).
pub fn mini_sets(root: &std::path::Path) {
    let mk = |theme: &str, idx: &str, files: &[&str]| {
        let d = root.join(theme);
        std::fs::create_dir_all(d.join("stereo")).unwrap();
        std::fs::write(d.join("index.theme"), idx).unwrap();
        for f in files { std::fs::write(d.join("stereo").join(f), "").unwrap(); }
    };
    mk("fs-minimal", "[Sound Theme]\nName=m\nDirectories=stereo\n[stereo]\nOutputProfile=stereo\n",
        &["dialog-error.oga", "button-toggle-on.oga", "expander-toggle-off.oga", "x-freesynergy-done.oga", "window-new.oga"]);
    mk("fs-arcade", "[Sound Theme]\nName=a\nInherits=fs-minimal\nDirectories=stereo\n[stereo]\nOutputProfile=stereo\n",
        &["dialog-error.oga", "expander-toggle-off.disabled"]);
}
