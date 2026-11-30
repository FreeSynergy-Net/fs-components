//! A theme is named by its name and the source it comes from: `soft`, `soft@system`, `soft@user`.
//!
//! Pattern: Value Object (name + optional origin), the key of a theme: two sources may hold the same name and both stay visible.
//! Deviation: none. `From<&str>` keeps a plain name working where only a name was known (the origin is then open).

use std::fmt;

use crate::theme_registry::Origin;

impl Origin {
    /// The word of this origin after the `@` of a [`ThemeRef`].
    pub const fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
        }
    }
}

/// The key of a theme: its name and, when known, where it comes from.
///
/// Without an origin the sources are asked in their order (the system's first); the user's theme of the same name is never
/// taken in silence, it is named with `@user`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ThemeRef {
    /// The name.
    pub name: String,
    /// The source, `None` when the list does not say.
    pub origin: Option<Origin>,
}

impl ThemeRef {
    /// A theme of this name from any source.
    pub fn any(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            origin: None,
        }
    }

    /// A theme of this name from this source.
    pub fn of(name: impl Into<String>, origin: Origin) -> Self {
        Self {
            name: name.into(),
            origin: Some(origin),
        }
    }

    /// Read `name`, `name@system` or `name@user`. Any other text is a name as it stands (a name with an `@` is refused later as a bad name).
    pub fn parse(text: &str) -> Self {
        for origin in [Origin::System, Origin::User] {
            if let Some(name) = text
                .strip_suffix(origin.key())
                .and_then(|t| t.strip_suffix('@'))
            {
                return Self::of(name, origin);
            }
        }
        Self::any(text)
    }

    /// The same source with another name (a part of the theme: `soft.light`).
    #[must_use]
    pub fn with_name(&self, name: String) -> Self {
        Self {
            name,
            origin: self.origin,
        }
    }
}

impl From<&str> for ThemeRef {
    fn from(text: &str) -> Self {
        Self::parse(text)
    }
}

impl From<String> for ThemeRef {
    fn from(text: String) -> Self {
        Self::parse(&text)
    }
}

impl fmt::Display for ThemeRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.origin {
            Some(o) => write!(f, "{}@{}", self.name, o.key()),
            None => f.write_str(&self.name),
        }
    }
}
