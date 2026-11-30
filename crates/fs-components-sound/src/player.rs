//! Pattern: Strategy - how a sound is played out (real device, or a recorder for tests).

use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Why a sound could not be played.
#[derive(Debug)]
pub enum SoundError {
    /// No audio device or output stream.
    Device(String),
    /// File unreadable or not decodable.
    File(String),
}

impl std::fmt::Display for SoundError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SoundError::Device(m) => write!(f, "audio device: {m}"),
            SoundError::File(m) => write!(f, "sound file: {m}"),
        }
    }
}
impl std::error::Error for SoundError {}

/// Pattern: Strategy - plays one sound file at a volume (0.0 silent .. 1.0 full) and returns at once (no waiting for the end).
pub trait SoundPlayer {
    /// Starts `file` at `volume` (clamped to 0.0..=1.0).
    ///
    /// # Errors
    ///
    /// Returns a [`SoundError`] if the file cannot be opened or decoded, or no output device works.
    fn play(&self, file: &Path, volume: f32) -> Result<(), SoundError>;
}

/// Pattern: Null Object - plays nothing, remembers the calls (for tests).
#[derive(Default)]
pub struct NullPlayer {
    calls: Mutex<Vec<(PathBuf, f32)>>,
}

impl NullPlayer {
    /// The calls so far: file and volume, in order.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned (a test thread panicked while recording).
    pub fn calls(&self) -> Vec<(PathBuf, f32)> {
        self.calls.lock().expect("calls lock").clone()
    }
}

impl SoundPlayer for NullPlayer {
    fn play(&self, file: &Path, volume: f32) -> Result<(), SoundError> {
        self.calls
            .lock()
            .expect("calls lock")
            .push((file.to_owned(), volume.clamp(0.0, 1.0)));
        Ok(())
    }
}
