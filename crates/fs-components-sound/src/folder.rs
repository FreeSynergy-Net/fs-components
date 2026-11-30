//! Pattern: Adapter - [`ThemeSource`] over directories of themes on disk; the `index.theme` is read by `fs_components_core::index_theme::IndexTheme`
//! (no parser of our own here).

use crate::{Located, Origin, ThemeIndex, ThemeSource};
use fs_components_core::index_theme::IndexTheme;
use std::path::{Path, PathBuf};

/// One base directory (it holds theme directories) with its origin.
#[derive(Clone, Debug)]
pub struct Base {
    /// The directory.
    pub dir: PathBuf,
    /// User or system.
    pub origin: Origin,
}

/// Pattern: Adapter - the sound themes found in a list of base directories, searched in the given order (first one wins; the user directory goes first).
#[derive(Clone, Debug)]
pub struct FolderSource {
    bases: Vec<Base>,
}

/// A parsed `index.theme` as a [`ThemeIndex`].
struct FolderIndex(IndexTheme);

impl ThemeIndex for FolderIndex {
    fn inherits(&self) -> Vec<String> {
        self.0.inherits().into_iter().map(str::to_owned).collect()
    }
    fn directories(&self) -> Vec<String> {
        self.0
            .directories()
            .into_iter()
            .map(str::to_owned)
            .collect()
    }
    fn dir_output_profile(&self, dir: &str) -> Option<String> {
        self.0.value(dir, "OutputProfile").map(str::to_owned)
    }
}

impl FolderSource {
    /// A source over `bases`, in this order.
    #[must_use]
    pub fn new(bases: Vec<Base>) -> Self {
        Self { bases }
    }

    /// The base directories of the Sound Theme Specification: `$XDG_DATA_HOME/sounds` (default `~/.local/share/sounds`, user), then
    /// `$XDG_DATA_DIRS/sounds` (default `/usr/local/share:/usr/share`, system).
    #[must_use]
    pub fn from_environment() -> Self {
        let mut bases = Vec::new();
        let home = std::env::var_os("HOME").map(PathBuf::from);
        if let Some(d) = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| home.map(|h| h.join(".local/share")))
        {
            bases.push(Base {
                dir: d.join("sounds"),
                origin: Origin::User,
            });
        }
        let dirs =
            std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
        bases.extend(dirs.split(':').filter(|d| !d.is_empty()).map(|d| Base {
            dir: Path::new(d).join("sounds"),
            origin: Origin::System,
        }));
        Self::new(bases)
    }
}

impl ThemeSource for FolderSource {
    fn index(&self, theme: &str) -> Option<Box<dyn ThemeIndex>> {
        let text = self
            .bases
            .iter()
            .find_map(|b| std::fs::read_to_string(b.dir.join(theme).join("index.theme")).ok())?;
        Some(Box::new(FolderIndex(IndexTheme::parse(&text).ok()?)))
    }

    fn locate(&self, theme: &str, rel: &str) -> Option<Located> {
        let mut hits = self
            .bases
            .iter()
            .map(|b| (b.dir.join(theme).join(rel), b.origin))
            .filter(|(p, _)| p.is_file());
        let (path, origin) = hits.next()?;
        Some(Located {
            path,
            origin,
            shadowed: hits.map(|(p, _)| p).collect(),
        })
    }
}
