//! Pattern: Chain of Responsibility - theme, its parents, `freedesktop`; inside each theme profile, directory, name, extension. First hit stops.

use crate::port::{Origin, ThemeSource};
use std::path::PathBuf;

/// Result of a lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lookup {
    /// A sound file: `theme` is the theme it came from, `path` the full path as located by the [`ThemeSource`], `origin` the kind of base directory
    /// it lies in, `shadowed` the same file in later base directories that it overrides (a user directory never overrides silently).
    Found {
        theme: String,
        path: PathBuf,
        origin: Origin,
        shadowed: Vec<PathBuf>,
    },
    /// A `.disabled` file was hit first: the sound is switched off on purpose (silence), the search ends. `origin` and `shadowed` as in `Found`.
    Disabled {
        origin: Origin,
        shadowed: Vec<PathBuf>,
    },
    /// Nothing matched.
    NotFound,
}

/// Pattern: Chain of Responsibility - the freedesktop sound lookup over a [`ThemeSource`].
pub struct SoundLookup<'a> {
    source: &'a dyn ThemeSource,
    profile: String,
}

const EXTENSIONS: [&str; 4] = ["disabled", "oga", "ogg", "wav"];

impl<'a> SoundLookup<'a> {
    /// A lookup over `source` for the output profile `profile` (e.g. `stereo`).
    pub fn new(source: &'a dyn ThemeSource, profile: &str) -> Self {
        Self {
            source,
            profile: profile.to_owned(),
        }
    }

    /// The theme chain: `theme`, then its parents recursively (depth first, each once), then `freedesktop` last.
    fn chain(&self, theme: &str) -> Vec<String> {
        fn walk(src: &dyn ThemeSource, t: &str, out: &mut Vec<String>) {
            // An unsafe theme name is neither read nor followed: its parents are not searched either.
            if !safe(t) || out.iter().any(|x| x == t) {
                return;
            }
            out.push(t.to_owned());
            if let Some(ix) = src.index(t) {
                for p in ix.inherits() {
                    walk(src, &p, out);
                }
            }
        }
        let mut out = Vec::new();
        walk(self.source, theme, &mut out);
        out.retain(|t| t != "freedesktop");
        out.push("freedesktop".to_owned());
        out
    }

    /// Finds `name` in `theme` (and its parents); the order is that of the spec pseudocode: per theme, profile, directory, name (full, then cut at the last `-`), extension.
    #[must_use]
    pub fn find(&self, name: &str, theme: &str) -> Lookup {
        if !safe(name) {
            return Lookup::NotFound;
        }
        let profiles = [self.profile.as_str(), "stereo", ""];
        for t in self.chain(theme).into_iter().filter(|t| safe(t)) {
            let Some(ix) = self.source.index(&t) else {
                continue;
            };
            for profile in profiles {
                for dir in ix.directories() {
                    if ix.dir_output_profile(&dir).unwrap_or_default() != profile {
                        continue;
                    }
                    for n in names(name) {
                        for ext in EXTENSIONS {
                            let rel = if dir == "." {
                                format!("{n}.{ext}")
                            } else {
                                format!("{dir}/{n}.{ext}")
                            };
                            if let Some(hit) = self.source.locate(&t, &rel) {
                                return if ext == "disabled" {
                                    Lookup::Disabled {
                                        origin: hit.origin,
                                        shadowed: hit.shadowed,
                                    }
                                } else {
                                    Lookup::Found {
                                        theme: t,
                                        path: hit.path,
                                        origin: hit.origin,
                                        shadowed: hit.shadowed,
                                    }
                                };
                            }
                        }
                    }
                }
            }
        }
        Lookup::NotFound
    }
}

/// `a-b-c`, `a-b`, `a`: the name cut at the last `-` until none is left.
fn names(name: &str) -> Vec<&str> {
    let mut v = vec![name];
    let mut cur = name;
    while let Some(i) = cur.rfind('-') {
        cur = &cur[..i];
        if !cur.is_empty() {
            v.push(cur);
        }
    }
    v
}

/// A name (sound or theme) is safe if it cannot leave its directory: not empty, no `/`, `\\`, `..`, no leading `.`.
fn safe(n: &str) -> bool {
    !n.is_empty() && !n.starts_with('.') && !n.contains(['/', '\\']) && !n.contains("..")
}

impl Lookup {
    /// The path of the found file; `None` for `Disabled` and `NotFound`.
    #[must_use]
    pub fn path(&self) -> Option<&std::path::Path> {
        match self {
            Lookup::Found { path, .. } => Some(path),
            _ => None,
        }
    }
}
