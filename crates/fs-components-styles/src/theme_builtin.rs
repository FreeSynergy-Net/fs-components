//! The themes that come with the program, as the CSS files they are (no copy in Rust).
//!
//! Pattern: Adapter (`include_str!` text behind [`ThemeRegistry`], a [`MemoryRegistry`]). Why: a built-in theme is the same file a
//! package or the user would bring, so the reader has one path; the file is the one source of its values.

use crate::theme_registry::{MemoryRegistry, Origin, ThemeKind};

/// The built-in themes: the names and the three texts of each (`<name>`, `<name>.light`, `<name>.dark`).
pub fn builtin_registry() -> MemoryRegistry {
    let mut r = MemoryRegistry::new(Origin::System);
    for (name, common, light, dark) in [(
        "admin",
        include_str!("../themes/admin.css"),
        include_str!("../themes/admin.light.css"),
        include_str!("../themes/admin.dark.css"),
    )] {
        r = r
            .with(ThemeKind::Style, name, common)
            .with(ThemeKind::Style, &format!("{name}.light"), light)
            .with(ThemeKind::Style, &format!("{name}.dark"), dark);
    }
    r
}
