//! Pattern: Facade - event name -> sound name -> theme lookup -> player, with volume and an enabled switch.

use crate::{Lookup, SoundLookup, SoundPlayer, ThemeSource};
use std::{collections::HashMap, path::PathBuf};

/// Pattern: Facade - plays the sound of an event. The event -> sound table comes from the events contract (`sound` field).
pub struct SoundEvents<'a> {
    table: HashMap<String, String>,
    lookup: SoundLookup<'a>,
    player: &'a dyn SoundPlayer,
    theme: String,
    /// Switch (later fs.look.sound).
    pub enabled: bool,
    /// Volume 0.0..=1.0 (later fs.look.sound-volume).
    pub volume: f32,
}

impl<'a> SoundEvents<'a> {
    /// `table`: event name -> sound name; `theme`: current theme.
    pub fn new(
        table: HashMap<String, String>,
        source: &'a dyn ThemeSource,
        player: &'a dyn SoundPlayer,
        theme: &str,
    ) -> Self {
        Self {
            table,
            lookup: SoundLookup::new(source, "stereo"),
            player,
            theme: theme.to_owned(),
            enabled: true,
            volume: 1.0,
        }
    }

    /// The sound name of an event; an unknown fine event name falls back to its class (cut at the last `.`).
    #[must_use]
    pub fn sound_name(&self, event: &str) -> Option<&str> {
        let mut cur = event;
        loop {
            if let Some(s) = self.table.get(cur) {
                return Some(s);
            }
            cur = &cur[..cur.rfind('.')?];
        }
    }

    /// The lookup result for an event with its source (theme, origin, overridden files); `None` for an unknown event.
    #[must_use]
    pub fn resolve_hit(&self, event: &str) -> Option<Lookup> {
        let name = self.sound_name(event)?;
        Some(self.lookup.find(name, &self.theme))
    }

    /// The file for an event, or `None` (unknown event, silenced, or no sound).
    #[must_use]
    pub fn resolve(&self, event: &str) -> Option<PathBuf> {
        match self.resolve_hit(event)? {
            Lookup::Found { path, .. } => Some(path),
            _ => None,
        }
    }

    /// Plays the event if enabled and a sound is found; returns whether something was started. A player error counts as not played.
    #[must_use]
    pub fn play(&self, event: &str) -> bool {
        // NaN, negative, > 1 are clamped; NaN and <= 0 mean silence.
        let volume = self.volume.clamp(0.0, 1.0);
        if !self.enabled || volume.is_nan() || volume <= 0.0 {
            return false;
        }
        match self.resolve(event) {
            Some(file) => self.player.play(&file, volume).is_ok(),
            None => false,
        }
    }
}
