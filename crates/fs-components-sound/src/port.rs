//! Pattern: Port/Adapter - what the lookup needs from the theme files; the adapter (index.theme reader, file system) lives outside.

/// Pattern: Port - the parsed `index.theme` of one sound theme, as far as the lookup needs it.
pub trait ThemeIndex {
    /// Names of the parent themes (`Inherits`), in order; empty if none.
    fn inherits(&self) -> Vec<String>;
    /// Sub-directories of the theme (`Directories`), relative to the theme directory, in order.
    fn directories(&self) -> Vec<String>;
    /// `OutputProfile` of the section of `dir`; `None` if the section has none.
    fn dir_output_profile(&self, dir: &str) -> Option<String>;
}

/// Pattern: Port - where themes live: finds the `index.theme` of a theme and locates a file (all base directories are the adapter's business).
pub trait ThemeSource {
    /// The index of `theme` (first `index.theme` over the base directories), or `None` if there is no such theme.
    fn index(&self, theme: &str) -> Option<Box<dyn ThemeIndex>>;
    /// The file `rel` (relative to the theme directory, e.g. `stereo/window-new.oga`) of `theme`, as a full path, or `None` if no base directory has it.
    /// The adapter owns all base directories and their order (user directory before system directory), so the path points into the right one.
    fn locate(&self, theme: &str, rel: &str) -> Option<std::path::PathBuf>;
}
