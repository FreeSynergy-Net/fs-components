//! The folders themes live in: the system folder and the user's data folder.
//!
//! Pattern: Adapter (a folder per set behind [`ThemeRegistry`]); [`default_registry`] puts the user's folder next to the
//! system's with [`Layered`]. Every set is a folder of its own: styles `<root>/styles/<n>/<n>.css` (+ `<n>.light.css`, `<n>.dark.css`,
//! `theme.toml`), icon sets `<root>/icons/<n>/index.theme`; the flat `<n>.css` is not read (a wrong layout is not hidden by a fallback).
//! The names of a folder are the sets that have their main file; the two parts are loaded by their full name (`soft.light`).

use std::fs;
use std::path::{Path, PathBuf};

use crate::theme_registry::{
    Layered, Origin, Resolution, ThemeError, ThemeFile, ThemeKind, ThemeRef, ThemeRegistry, is_part,
};
use crate::theme_stack::ThemeStack;

/// The system folder.
pub const SYSTEM_DIR: &str = "/usr/share/freesynergy/themes";

/// A folder of theme sets.
#[derive(Debug, Clone)]
pub struct FolderRegistry {
    root: PathBuf,
    origin: Origin,
}

impl FolderRegistry {
    /// The folder `root`, whose themes report `origin`.
    pub fn new(root: impl Into<PathBuf>, origin: Origin) -> Self {
        Self {
            root: root.into(),
            origin,
        }
    }

    /// The folder of this kind below the root (`ThemeKind::folder`: `styles/`, `icons/`, `fonts/`, `motion/`, `sound/`); a set is a folder in it.
    pub fn dir(&self, kind: ThemeKind) -> PathBuf {
        self.root.join(kind.folder())
    }

    /// The main file of a set (a part `soft.light` too): a CSS file `<name>.css` for the kinds that merge, `index.theme` for the others.
    fn main_file(kind: ThemeKind, name: &str) -> String {
        match kind.resolution() {
            Resolution::Merge => format!("{name}.css"),
            Resolution::FirstHit => kind.index_file().to_owned(),
        }
    }

    /// Is this name a part (`soft.light`) of a set that merges? Only those kinds have parts.
    fn is_part_of(kind: ThemeKind, name: &str) -> bool {
        kind.resolution() == Resolution::Merge && is_part(name)
    }

    /// The set a name belongs to: a part (`soft.light`) lies in the folder of its set (`soft`).
    fn set_of(kind: ThemeKind, name: &str) -> &str {
        match name.rsplit_once('.') {
            Some((set, _)) if Self::is_part_of(kind, name) => set,
            _ => name,
        }
    }

    fn read(&self, path: &Path, name: &str) -> Result<ThemeFile, ThemeError> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(ThemeFile {
                name: name.to_owned(),
                origin: self.origin,
                text,
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Err(ThemeError::NotFound(name.to_owned()))
            }
            Err(e) => Err(ThemeError::Unreadable(format!("{}: {e}", path.display()))),
        }
    }

    /// A comma or a blank in a name is told (a list of names cannot hold it); a path or a hidden name stays "not found".
    fn check(name: &str) -> Result<(), ThemeError> {
        if ThemeStack::is_valid_name(name) {
            return Ok(());
        }
        Err(if name.contains(|c: char| c == ',' || c.is_whitespace()) {
            ThemeError::Unreadable(format!("theme name {name:?} has a comma or a blank"))
        } else {
            ThemeError::NotFound(name.to_owned())
        })
    }
}

impl ThemeRegistry for FolderRegistry {
    fn names(&self, kind: ThemeKind) -> Vec<String> {
        let Ok(entries) = fs::read_dir(self.dir(kind)) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries
            .filter_map(Result::ok)
            .filter_map(|e| {
                let name = e.file_name().into_string().ok()?;
                let main = e.path().join(Self::main_file(kind, &name));
                (ThemeStack::is_valid_name(&name)
                    && !Self::is_part_of(kind, &name)
                    && main.is_file())
                .then_some(name)
            })
            .collect();
        names.sort();
        names
    }

    fn load(&self, kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError> {
        Self::check(name)?;
        let path = self
            .dir(kind)
            .join(Self::set_of(kind, name))
            .join(Self::main_file(kind, name));
        self.read(&path, name)
    }

    fn entries(&self, kind: ThemeKind) -> Vec<ThemeRef> {
        self.names(kind)
            .into_iter()
            .map(|n| ThemeRef::of(n, self.origin))
            .collect()
    }

    fn index(&self, kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError> {
        Self::check(name)?;
        let path = self.dir(kind).join(name).join(kind.index_file());
        self.read(&path, name)
    }
}

/// The user's folder: `<data dir>/freesynergy/themes` (`$XDG_DATA_HOME` on Linux), `None` where the system has no data dir.
pub fn user_dir() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("freesynergy").join("themes"))
}

/// The folders icon sets are searched in: ours (the user's, then the system's `icons/`); the caller adds the ones of the Icon Theme
/// Specification behind them.
pub fn icon_base_dirs() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = user_dir().map(|d| d.join("icons")).into_iter().collect();
    out.push(Path::new(SYSTEM_DIR).join("icons"));
    out
}

/// The registry of this machine: the user's folder over [`SYSTEM_DIR`]; where the system has no data dir there is no user layer.
pub fn default_registry() -> Layered<FolderRegistry, Option<FolderRegistry>> {
    registry_from(Path::new(SYSTEM_DIR), user_dir())
}

/// A system folder and, when there is one, a user folder (`None`: no user layer at all, never the working directory).
pub fn registry_from(
    system: &Path,
    user: Option<PathBuf>,
) -> Layered<FolderRegistry, Option<FolderRegistry>> {
    Layered {
        system: FolderRegistry::new(system, Origin::System),
        user: user.map(|u| FolderRegistry::new(u, Origin::User)),
    }
}

/// A system folder and a user folder as one registry (the user's wins).
pub fn registry_of(
    system: &Path,
    user: impl Into<PathBuf>,
) -> Layered<FolderRegistry, FolderRegistry> {
    Layered {
        system: FolderRegistry::new(system, Origin::System),
        user: FolderRegistry::new(user, Origin::User),
    }
}
