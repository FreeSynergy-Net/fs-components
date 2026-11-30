//! Themes found by name in folders: the interface only (reader and folders follow).
//!
//! Pattern: Registry + Adapter, generic over the kind of resource ([`ThemeKind`]; no copy per kind) — [`ThemeRegistry`] is the registry (list names, load by name); a folder reader and the
//! test fake are adapters behind it, [`Layered`] puts a user source over a system source. Why: a theme is only CSS text
//! (no icons, no font), found by its name in the system folder (`/usr/share/freesynergy/themes/`) and the user's data
//! folder; the user's file wins. The text becomes a `Style` in a later step (Blinc's CSS parser, no parser of ours).

use std::collections::BTreeMap;

/// What a name stands for: one registry interface for every kind of resource (no copy per kind). Only `Style` and `IconSet` are
/// built; `Font`, `Motion` and `Sound` are known to the interface and are empty until something is installed.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ThemeKind {
    /// A style: tokens and effects as CSS variables.
    Style,
    /// An icon set, chosen by its name like a style.
    IconSet,
    /// A font (not a part of a style).
    Font,
    /// Animations (motion).
    Motion,
    /// Sounds.
    Sound,
}

impl ThemeKind {
    /// All kinds.
    pub const ALL: [ThemeKind; 5] = [
        Self::Style,
        Self::IconSet,
        Self::Font,
        Self::Motion,
        Self::Sound,
    ];

    /// The folder of this kind below a theme folder; the one place of this mapping (`""`: the root, where the style files lie).
    pub const fn folder(self) -> &'static str {
        match self {
            Self::Style => "",
            Self::IconSet => "icons",
            Self::Font => "fonts",
            Self::Motion => "motion",
            Self::Sound => "sound",
        }
    }
}

/// Which folder a theme came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// The system folder.
    System,
    /// The user's data folder; wins over the system folder.
    User,
}

/// One theme found: its name, where it came from, its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeFile {
    /// The name (file name without the ending).
    pub name: String,
    /// The folder it came from.
    pub origin: Origin,
    /// The CSS text, unparsed.
    pub text: String,
}

/// Why a theme could not be given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThemeError {
    /// No source has this name.
    NotFound(String),
    /// The source exists but could not be read.
    Unreadable(String),
}

/// Is this name a part of a theme of two appearances (`soft.light`, `soft.dark`)? Parts are loaded by their name but not listed.
pub(crate) fn is_part(name: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, end)| end == "light" || end == "dark")
}

/// Pattern: Registry + Adapter, one interface over the kind of resource (style, icon set, font, motion, sound) – something that lists theme names and loads one by name; folders, memory and layers are the adapters.
pub trait ThemeRegistry {
    /// All names of this kind, sorted, each once. A style of two appearances is listed once (`soft`); its parts `soft.light` and `soft.dark` are loaded by those names.
    fn names(&self, kind: ThemeKind) -> Vec<String>;

    /// The theme with this name.
    ///
    /// # Errors
    /// [`ThemeError::NotFound`] when no source has the name; [`ThemeError::Unreadable`] when reading failed.
    fn load(&self, kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError>;
}

/// A user source over a system source: the user's theme of the same name replaces the system's.
#[derive(Debug, Clone, Copy)]
pub struct Layered<S, U> {
    /// The system folder's source.
    pub system: S,
    /// The user folder's source.
    pub user: U,
}

/// A layer that may be missing: `None` has no themes (the user layer where the system has no data folder).
impl<R: ThemeRegistry> ThemeRegistry for Option<R> {
    fn names(&self, kind: ThemeKind) -> Vec<String> {
        self.as_ref().map_or_else(Vec::new, |r| r.names(kind))
    }

    fn load(&self, kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError> {
        self.as_ref().map_or_else(
            || Err(ThemeError::NotFound(name.to_owned())),
            |r| r.load(kind, name),
        )
    }
}

impl<S: ThemeRegistry, U: ThemeRegistry> ThemeRegistry for Layered<S, U> {
    fn names(&self, kind: ThemeKind) -> Vec<String> {
        let mut all = self.system.names(kind);
        all.extend(self.user.names(kind));
        all.sort();
        all.dedup();
        all
    }

    fn load(&self, kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError> {
        match self.user.load(kind, name) {
            Err(ThemeError::NotFound(_)) => self.system.load(kind, name),
            other => other,
        }
    }
}

/// A registry held in memory: the fake of the tests, and a source for built-in text.
#[derive(Debug, Clone, Default)]
pub struct MemoryRegistry {
    origin: Option<Origin>,
    items: BTreeMap<(ThemeKind, String), String>,
}

impl MemoryRegistry {
    /// An empty registry whose themes report this origin.
    pub fn new(origin: Origin) -> Self {
        Self {
            origin: Some(origin),
            items: BTreeMap::new(),
        }
    }

    /// Add a theme.
    #[must_use]
    pub fn with(mut self, kind: ThemeKind, name: &str, text: &str) -> Self {
        self.items.insert((kind, name.to_owned()), text.to_owned());
        self
    }
}

impl ThemeRegistry for MemoryRegistry {
    fn names(&self, kind: ThemeKind) -> Vec<String> {
        self.items
            .keys()
            .filter(|(k, n)| *k == kind && !is_part(n))
            .map(|(_, n)| n.clone())
            .collect()
    }

    fn load(&self, kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError> {
        self.items
            .get(&(kind, name.to_owned()))
            .map(|text| ThemeFile {
                name: name.to_owned(),
                origin: self.origin.unwrap_or(Origin::System),
                text: text.clone(),
            })
            .ok_or_else(|| ThemeError::NotFound(name.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layered() -> Layered<MemoryRegistry, MemoryRegistry> {
        Layered {
            system: MemoryRegistry::new(Origin::System)
                .with(ThemeKind::Style, "admin", "sys-admin")
                .with(ThemeKind::Style, "soft", "sys-soft")
                .with(ThemeKind::IconSet, "lines", "i"),
            user: MemoryRegistry::new(Origin::User)
                .with(ThemeKind::Style, "soft", "user-soft")
                .with(ThemeKind::Style, "mine", "user-mine"),
        }
    }

    #[test]
    fn names_are_sorted_unique_and_per_kind() {
        let r = layered();
        assert_eq!(r.names(ThemeKind::Style), ["admin", "mine", "soft"]);
        assert_eq!(r.names(ThemeKind::IconSet), ["lines"]);
    }

    #[test]
    fn user_wins_over_system() {
        let r = layered();
        let soft = r.load(ThemeKind::Style, "soft").unwrap();
        assert_eq!(
            (soft.origin, soft.text.as_str()),
            (Origin::User, "user-soft")
        );
        assert_eq!(
            r.load(ThemeKind::Style, "admin").unwrap().origin,
            Origin::System
        );
    }

    #[test]
    fn unknown_name_is_not_found() {
        assert_eq!(
            layered().load(ThemeKind::IconSet, "soft"),
            Err(ThemeError::NotFound("soft".into()))
        );
    }
}
