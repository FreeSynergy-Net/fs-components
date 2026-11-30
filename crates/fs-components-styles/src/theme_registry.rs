//! Themes found by name in folders: the interface (reader and folders are adapters behind it).
//!
//! Pattern: Registry + Adapter, generic over the kind of resource ([`ThemeKind`]; no copy per kind) — [`ThemeRegistry`] is the registry (list names, load by name); a folder reader and the
//! test fake are adapters behind it, [`Layered`] puts a user source next to a system source. Why: a theme is only CSS text
//! (no icons, no font), found by its name in the system folder (`/usr/share/freesynergy/themes/`) and the user's data
//! folder. The user's theme never replaces the system's of the same name in silence: both are listed with their origin
//! ([`ThemeRef`]), the list of a setting says which one it means. The text becomes a `Style` in a later step (Blinc's CSS parser, no parser of ours).

use std::collections::BTreeMap;

pub use crate::theme_kind::{Resolution, ThemeKind};
pub use crate::theme_ref::ThemeRef;

/// Which folder a theme came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Origin {
    /// The system folder.
    System,
    /// The user's data folder.
    User,
}

/// One theme found: its name, where it came from, its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeFile {
    /// The name (the name of the set; for a part `soft.light`).
    pub name: String,
    /// The folder it came from.
    pub origin: Origin,
    /// The text, unparsed.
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

    /// The theme with this name. When several sources have it, the first source answers (the system's); the others are reached by [`load_from`](Self::load_from).
    ///
    /// # Errors
    /// [`ThemeError::NotFound`] when no source has the name; [`ThemeError::Unreadable`] when reading failed.
    fn load(&self, kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError>;

    /// Every theme of this kind with its origin: a name that two sources have is listed twice, once per source. Sorted by name, then origin.
    /// The default knows no origin (`None`) and lists [`names`](Self::names).
    fn entries(&self, kind: ThemeKind) -> Vec<ThemeRef> {
        self.names(kind).into_iter().map(ThemeRef::any).collect()
    }

    /// The theme of this key: with an origin only a theme of that source, without one the same as [`load`](Self::load).
    ///
    /// # Errors
    /// [`ThemeError::NotFound`] when the source has no such theme; otherwise as [`load`](Self::load).
    fn load_from(&self, kind: ThemeKind, key: &ThemeRef) -> Result<ThemeFile, ThemeError> {
        let file = self.load(kind, &key.name)?;
        match key.origin {
            Some(o) if o != file.origin => Err(ThemeError::NotFound(key.to_string())),
            _ => Ok(file),
        }
    }

    /// The index file of a set (`ThemeKind::index_file`: `theme.toml` or `index.theme`), as text, from the folder of the set only.
    /// The default has none.
    ///
    /// # Errors
    /// [`ThemeError::NotFound`] when the set has no index file (the default for every adapter that knows none).
    fn index(&self, _kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError> {
        Err(ThemeError::NotFound(name.to_owned()))
    }
}

/// A registry seen through a reference is the same registry (so a resolver can lay `Layered { system, user }` over registries it only borrows).
impl<R: ThemeRegistry + ?Sized> ThemeRegistry for &R {
    fn names(&self, kind: ThemeKind) -> Vec<String> {
        (**self).names(kind)
    }

    fn load(&self, kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError> {
        (**self).load(kind, name)
    }

    fn entries(&self, kind: ThemeKind) -> Vec<ThemeRef> {
        (**self).entries(kind)
    }

    fn load_from(&self, kind: ThemeKind, key: &ThemeRef) -> Result<ThemeFile, ThemeError> {
        (**self).load_from(kind, key)
    }

    fn index(&self, kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError> {
        (**self).index(kind, name)
    }
}

/// A user source next to a system source. A name that both have is listed twice (with its origin); asked without an origin the system's
/// answers, the user's is reached as `name@user`: the user's theme never replaces the system's in silence.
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

    fn entries(&self, kind: ThemeKind) -> Vec<ThemeRef> {
        self.as_ref().map_or_else(Vec::new, |r| r.entries(kind))
    }

    fn load_from(&self, kind: ThemeKind, key: &ThemeRef) -> Result<ThemeFile, ThemeError> {
        self.as_ref().map_or_else(
            || Err(ThemeError::NotFound(key.to_string())),
            |r| r.load_from(kind, key),
        )
    }

    fn index(&self, kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError> {
        self.as_ref().map_or_else(
            || Err(ThemeError::NotFound(name.to_owned())),
            |r| r.index(kind, name),
        )
    }
}

/// The first answer that is not "not found": the system's, else the user's.
fn first_source<T>(
    system: Result<T, ThemeError>,
    user: impl FnOnce() -> Result<T, ThemeError>,
) -> Result<T, ThemeError> {
    match system {
        Err(ThemeError::NotFound(_)) => user(),
        other => other,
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
        first_source(self.system.load(kind, name), || self.user.load(kind, name))
    }

    fn entries(&self, kind: ThemeKind) -> Vec<ThemeRef> {
        let mut all = self.system.entries(kind);
        all.extend(self.user.entries(kind));
        all.sort();
        all.dedup();
        all
    }

    fn load_from(&self, kind: ThemeKind, key: &ThemeRef) -> Result<ThemeFile, ThemeError> {
        match key.origin {
            None => self.load(kind, &key.name),
            Some(Origin::System) => self.system.load_from(kind, key),
            Some(Origin::User) => self.user.load_from(kind, key),
        }
    }

    fn index(&self, kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError> {
        first_source(self.system.index(kind, name), || {
            self.user.index(kind, name)
        })
    }
}

/// A registry held in memory: the fake of the tests, and a source for built-in text.
#[derive(Debug, Clone, Default)]
pub struct MemoryRegistry {
    origin: Option<Origin>,
    items: BTreeMap<(ThemeKind, String), String>,
    indexes: BTreeMap<(ThemeKind, String), String>,
}

impl MemoryRegistry {
    /// An empty registry whose themes report this origin.
    pub fn new(origin: Origin) -> Self {
        Self {
            origin: Some(origin),
            ..Self::default()
        }
    }

    /// Add a theme.
    #[must_use]
    pub fn with(mut self, kind: ThemeKind, name: &str, text: &str) -> Self {
        self.items.insert((kind, name.to_owned()), text.to_owned());
        self
    }

    /// Add the index file of a set (`theme.toml`, `index.theme`).
    #[must_use]
    pub fn with_index(mut self, kind: ThemeKind, name: &str, text: &str) -> Self {
        self.indexes
            .insert((kind, name.to_owned()), text.to_owned());
        self
    }

    fn origin(&self) -> Origin {
        self.origin.unwrap_or(Origin::System)
    }

    fn file(&self, name: &str, text: &str) -> ThemeFile {
        ThemeFile {
            name: name.to_owned(),
            origin: self.origin(),
            text: text.to_owned(),
        }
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
            .map(|text| self.file(name, text))
            .ok_or_else(|| ThemeError::NotFound(name.to_owned()))
    }

    fn entries(&self, kind: ThemeKind) -> Vec<ThemeRef> {
        let origin = self.origin();
        self.names(kind)
            .into_iter()
            .map(|n| ThemeRef::of(n, origin))
            .collect()
    }

    fn index(&self, kind: ThemeKind, name: &str) -> Result<ThemeFile, ThemeError> {
        self.indexes
            .get(&(kind, name.to_owned()))
            .map(|text| self.file(name, text))
            .ok_or_else(|| ThemeError::NotFound(name.to_owned()))
    }
}
