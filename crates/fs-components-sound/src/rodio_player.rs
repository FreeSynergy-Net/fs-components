//! Pattern: Strategy (concrete) - plays through rodio; vorbis, wav, flac.

use crate::player::{SoundError, SoundPlayer};
use std::{fs::File, io::BufReader, path::Path};

/// Pattern: Strategy - plays with rodio on the default output device; holds the device stream open for its lifetime.
pub struct RodioPlayer {
    sink: rodio::MixerDeviceSink,
}

impl RodioPlayer {
    /// Opens the default output device.
    ///
    /// # Errors
    ///
    /// Returns [`SoundError::Device`] if no default output device can be opened.
    pub fn new() -> Result<Self, SoundError> {
        let sink = rodio::DeviceSinkBuilder::open_default_sink()
            .map_err(|e| SoundError::Device(e.to_string()))?;
        Ok(Self { sink })
    }
}

impl SoundPlayer for RodioPlayer {
    fn play(&self, file: &Path, volume: f32) -> Result<(), SoundError> {
        let f =
            File::open(file).map_err(|e| SoundError::File(format!("{}: {e}", file.display())))?;
        let player = rodio::play(self.sink.mixer(), BufReader::new(f))
            .map_err(|e| SoundError::File(format!("{}: {e}", file.display())))?;
        player.set_volume(volume.clamp(0.0, 1.0));
        player.detach(); // plays on to the end without the handle
        Ok(())
    }
}
