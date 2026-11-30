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

/// Pattern: Port - where themes live: finds the `index.theme` of a theme and tells whether a file exists (all base directories are the adapter's business).
pub trait ThemeSource {
    /// The index of `theme` (first `index.theme` over the base directories), or `None` if there is no such theme.
    fn index(&self, theme: &str) -> Option<Box<dyn ThemeIndex>>;
    /// Whether `rel` (relative to the theme directory, e.g. `stereo/window-new.oga`) exists in any base directory.
    fn file_exists(&self, theme: &str, rel: &str) -> bool;
}
