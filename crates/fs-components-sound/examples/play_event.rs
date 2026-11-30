//! Pattern: Facade (use) - plays one event: `play_event <sounds-dir> <theme> <sound-name>` (the sound name is looked up directly).
//! The path search below is only an example (one theme, stereo, no Inherits); real code uses `SoundLookup` with a `ThemeSource` adapter.
//! Placeholder lookup source until fs-components-core `index_theme.rs` lands: see tests/common/mod.rs for the shape of the adapter.
use fs_components_sound::SoundPlayer;
use std::path::PathBuf;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() != 4 {
        eprintln!("usage: play_event <sounds-dir> <theme> <sound-name>");
        return;
    }
    // Without the core reader the example takes the file by simple path probing in the named theme only.
    let file = ["oga", "ogg", "wav"]
        .iter()
        .map(|e| {
            PathBuf::from(&a[1])
                .join(&a[2])
                .join("stereo")
                .join(format!("{}.{e}", a[3]))
        })
        .find(|p| p.exists());
    let Some(file) = file else {
        return eprintln!("not found in {}/{}/stereo", a[1], a[2]);
    };
    match fs_components_sound::RodioPlayer::new().and_then(|p| p.play(&file, 0.5)) {
        Ok(()) => std::thread::sleep(std::time::Duration::from_secs(2)),
        Err(e) => eprintln!("{e}"),
    }
}
