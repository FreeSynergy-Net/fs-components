//! An icon set chosen by its NAME, found the way a style is.
//!
//! Pattern: Adapter (a name of the theme registry to `IconTheme::open` and `set_icon_theme`). The registry
//! (`fs_components_styles::ThemeRegistry`, kind `IconSet`: system folder and the user's folder, the user's wins) says which sets exist;
//! the lookup of the files is the existing one of the Icon Theme Specification (`icon_theme.rs`). Nothing of it is new.

use std::path::PathBuf;

use fs_components_styles::{ThemeKind, ThemeRegistry};

use crate::icon_named::set_icon_theme;
use crate::icon_theme::IconTheme;

/// Why an icon set could not be chosen by its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IconSetError {
    /// No source of the registry has an icon set of this name.
    Unknown(String),
    /// The registry has it, but no folder of `bases` holds a readable theme of the name.
    NotInFolders(String),
}

/// The names of the icon sets the registry has, sorted.
pub fn icon_set_names(registry: &dyn ThemeRegistry) -> Vec<String> {
    registry.names(ThemeKind::IconSet)
}

/// Choose the icon set `name`: the registry says it exists, the folders of `bases` (ours first, then those of
/// `icon_theme::default_base_dirs`) hold it; icon names are looked up in it from now on (`icon_named`).
///
/// # Errors
/// [`IconSetError`] when the name is unknown or its folder cannot be read.
pub fn use_icon_set(
    registry: &dyn ThemeRegistry,
    bases: &[PathBuf],
    name: &str,
) -> Result<(), IconSetError> {
    registry
        .load(ThemeKind::IconSet, name)
        .map_err(|_| IconSetError::Unknown(name.to_owned()))?;
    let theme =
        IconTheme::open(bases, name).ok_or_else(|| IconSetError::NotInFolders(name.to_owned()))?;
    set_icon_theme(Some(theme));
    Ok(())
}
