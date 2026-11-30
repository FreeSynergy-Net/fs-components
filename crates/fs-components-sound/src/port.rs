//! Pattern: Port/Adapter - what the lookup needs from the theme files; the adapter (index.theme reader, file system) lives outside.

use std::path::PathBuf;

/// Pattern: Port - the parsed `index.theme` of one sound theme, as far as the lookup needs it.
pub trait ThemeIndex {
    /// Names of the parent themes (`Inherits`), in order; empty if none.
    fn inherits(&self) -> Vec<String>;
    /// Sub-directories of the theme (`Directories`), relative to the theme directory, in order.
    fn directories(&self) -> Vec<String>;
    /// `OutputProfile` of the section of `dir`; `None` if the section has none.
    fn dir_output_profile(&self, dir: &str) -> Option<String>;
}

/// Where a base directory comes from. A user directory wins over a system directory, but never silently: the hit says which one it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The user's own directory (e.g. `$XDG_DATA_HOME/sounds`).
    User,
    /// A system directory (e.g. `$XDG_DATA_DIRS/sounds`).
    System,
}

/// Pattern: Value Object - a located file with its source: the full path, the origin of the base directory it was found in, and the same file
/// in later base directories that it overrides (empty if it overrides nothing).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Located {
    /// The full path of the file.
    pub path: PathBuf,
    /// The origin of the base directory the file was found in.
    pub origin: Origin,
    /// The same file (same theme, same relative path) in later base directories; these are overridden by `path`.
    pub shadowed: Vec<PathBuf>,
}

/// Pattern: Port - where themes live: finds the `index.theme` of a theme and locates a file (all base directories are the adapter's business).
pub trait ThemeSource {
    /// The index of `theme` (first `index.theme` over the base directories), or `None` if there is no such theme.
    fn index(&self, theme: &str) -> Option<Box<dyn ThemeIndex>>;
    /// The file `rel` (relative to the theme directory, e.g. `stereo/window-new.oga`) of `theme`, with path and source, or `None` if no base directory has it.
    /// The adapter owns all base directories and their order (user directory before system directory), so the path points into the right one;
    /// a hit that overrides the same file of a later base directory lists it in [`Located::shadowed`].
    fn locate(&self, theme: &str, rel: &str) -> Option<Located>;
}
