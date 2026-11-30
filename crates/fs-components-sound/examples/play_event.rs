//! Pattern: Facade (use) - plays one sound: `play_event <sounds-dir> <theme> <sound-name>` (the sound name is looked up directly).
//! The lookup is the production one: `SoundLookup` over a `FolderSource` (`index.theme` read by `fs_components_core::index_theme`).
use fs_components_sound::{Base, FolderSource, Lookup, Origin, SoundLookup, SoundPlayer};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() != 4 {
        eprintln!("usage: play_event <sounds-dir> <theme> <sound-name>");
        return;
    }
    let source = FolderSource::new(vec![Base {
        dir: a[1].clone().into(),
        origin: Origin::User,
    }]);
    let file = match SoundLookup::new(&source, "stereo").find(&a[3], &a[2]) {
        Lookup::Found { path, .. } => path,
        Lookup::Disabled { .. } => return eprintln!("{}: switched off on purpose", a[3]),
        Lookup::NotFound => return eprintln!("{}: not found in {}/{}", a[3], a[1], a[2]),
    };
    match fs_components_sound::RodioPlayer::new().and_then(|p| p.play(&file, 0.5)) {
        Ok(()) => std::thread::sleep(std::time::Duration::from_secs(2)),
        Err(e) => eprintln!("{e}"),
    }
}
