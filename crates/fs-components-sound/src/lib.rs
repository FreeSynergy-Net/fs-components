//! Event sounds of FreeSynergy: look a sound name up in sound themes and play it.
//!
//! Pattern: Facade - [`SoundEvents`] (event name -> sound name -> file -> player) over a Port/Adapter lookup ([`ThemeSource`]) and a Strategy player ([`SoundPlayer`]).
//!
//! The lookup follows the freedesktop Sound Theme Specification (`sound_lookup`, `file_formats`, `directory_layout`). Not implemented: the locale
//! axis (localized sounds) and the unthemed last fallback (files directly in the base directory); both are optional for UI sounds.
//! Deviations from the spec pseudocode (on purpose): `freedesktop` is searched after the whole parent chain (parents recursively, as the prose of
//! `file_formats` says), not before the parents; inside one theme the cut name (`a-b` of `a-b-c`) comes before the parent theme; names with `/`, `\\`,
//! `..` or a leading `.` are refused (`NotFound`); the base directory is not part of the loop: [`ThemeSource::locate`] answers per theme and file.
//! The production adapter is [`FolderSource`]: it reads `index.theme` with `fs_components_core::index_theme::IndexTheme` and carries the origin of the base
//! directory (user or system) on every hit, so a user directory never overrides silently.

mod events;
mod folder;
mod lookup;
mod player;
mod port;
#[cfg(feature = "rodio")]
mod rodio_player;

pub use events::SoundEvents;
pub use folder::{Base, FolderSource};
pub use lookup::{Lookup, SoundLookup};
pub use player::{NullPlayer, SoundError, SoundPlayer};
pub use port::{Located, Origin, ThemeIndex, ThemeSource};
#[cfg(feature = "rodio")]
pub use rodio_player::RodioPlayer;
