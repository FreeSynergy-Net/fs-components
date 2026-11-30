//! The folders themes live in: the system folder and the user's data folder.
//!
//! Pattern: Adapter (a folder of `<name>.css` files behind [`ThemeRegistry`]); [`default_registry`] puts the user's folder over the
//! system's with [`Layered`]. Styles are `<name>.css` (+ `.light.css`, `.dark.css`) in `<folder>/`, icon sets in `<folder>/icons/`.
//! The names of a folder are the files without `.light` and `.dark`; those two parts are loaded by their full name (`soft.light`).

use std::fs;
use std::path::{Path, PathBuf};

use crate::theme_registry::{
    Layered, Origin, ThemeError, ThemeFile, ThemeKind, ThemeRegistry, is_part,
};

/// The system folder.
pub const SYSTEM_DIR: &str = "/usr/share/freesynergy/themes";

/// A folder of theme files.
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

    /// The folder of this kind below the root (`ThemeKind::folder`: the styles' CSS files in the root, the others in `icons/`, `fonts/`, `motion/`, `sound/`).
    pub fn dir(&self, kind: ThemeKind) -> PathBuf {
        self.root.join(kind.folder())
    }
}

/// Is `name` a name that stays in its folder and in a list (no path, no hidden file, no comma, no blank)?
fn plain(name: &str) -> bool {
    crate::theme_stack::ThemeStack::is_valid_name(name)
}

impl FolderRegistry {
    /// Every kind but the style is a folder per resource with an `index.theme` (for icon sets that of the Icon Theme Specification;
    /// the content format of font, motion and sound is not fixed yet, the registry only gives the text).
    fn folder_names(&self, kind: ThemeKind) -> Vec<String> {
        let Ok(entries) = fs::read_dir(self.dir(kind)) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries
            .filter_map(Result::ok)
            .filter(|e| e.path().join("index.theme").is_file())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| plain(n))
            .collect();
        names.sort();
        names
    }
}

impl ThemeRegistry for FolderRegistry {
    fn names(&self, kind: ThemeKind) -> Vec<String> {
        if kind != ThemeKind::Style {
            return self.folder_names(kind);
        }
        let Ok(entries) = fs::read_dir(self.dir(kind)) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries
            .filter_map(Result::ok)
            .filter(|e| e.path().is_file())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter_map(|f| f.strip_suffix(".css").map(str::to_owned))
            .filter(|n| plain(n) && !is_part(n))
            .collect();
        names.sort();
        names.dedup();
        names
    }

    fn load(&self, kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError> {
        if !plain(name) {
            // A comma or a blank is told (a list of names cannot hold it); a path or a hidden name stays "not found".
            return Err(if name.contains(|c: char| c == ',' || c.is_whitespace()) {
                ThemeError::Unreadable(format!("theme name {name:?} has a comma or a blank"))
            } else {
                ThemeError::NotFound(name.to_owned())
            });
        }
        let path = match kind {
            ThemeKind::Style => self.dir(kind).join(format!("{name}.css")),
            _ => self.dir(kind).join(name).join("index.theme"),
        };
        match fs::read_to_string(&path) {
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
