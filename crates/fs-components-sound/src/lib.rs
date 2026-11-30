//! Event sounds of FreeSynergy: look a sound name up in sound themes and play it.
//!
//! Pattern: Facade - [`SoundEvents`] (event name -> sound name -> file -> player) over a Port/Adapter lookup ([`ThemeSource`]) and a Strategy player ([`SoundPlayer`]).
//!
//! The lookup follows the freedesktop Sound Theme Specification (`sound_lookup`, `file_formats`, `directory_layout`). Not implemented: the locale
//! axis (localized sounds) and the unthemed last fallback (files directly in the base directory); both are optional for UI sounds.
//! Deviations from the spec pseudocode (on purpose): `freedesktop` is searched after the whole parent chain (parents recursively, as the prose of
//! `file_formats` says), not before the parents; inside one theme the cut name (`a-b` of `a-b-c`) comes before the parent theme; names with `/`, `\\`,
//! `..` or a leading `.` are refused (`NotFound`); the base directory is not part of the loop: [`ThemeSource::locate`] answers per theme and file.
//! The `index.theme` reader is not here: it comes from `fs_components_core::index_theme` and is plugged in through [`ThemeIndex`].

mod events;
mod lookup;
mod player;
mod port;
#[cfg(feature = "rodio")]
mod rodio_player;

pub use events::SoundEvents;
pub use lookup::{Lookup, SoundLookup};
pub use player::{NullPlayer, SoundError, SoundPlayer};
pub use port::{ThemeIndex, ThemeSource};
#[cfg(feature = "rodio")]
pub use rodio_player::RodioPlayer;
