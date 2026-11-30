//! Z0: the setting `fs.time.zone`: declared by the shell, checked by fs-types `TimeZoneName` (no own zone list). The system
//! layer is meant to bring the zone of the machine (not built yet, so it is `UTC` until the person chooses; the chain is
//! tested with a made-up system value); the person changes it. No module reads the setting yet.
//!
//! Pattern: Value object (`Value::Zone`) read through one checking function (`Kind::read`); the layers are the resolver's.
mod support;

use std::collections::BTreeMap;

use fs_settings::{
    Declaration, Declares, Instance, Kind, Layer, Raw, Snapshot, Sources, Value, ZONE, resolve,
};
use fs_types::BasicValue;
use fs_types::TimeZoneName;
use support::{key, name, shell, text};

fn decl() -> Declaration {
    shell()
        .declarations()
        .unwrap()
        .into_iter()
        .find(|d| d.key == key(ZONE))
        .unwrap()
}

fn zone(name: &str) -> Value {
    Value::Zone(TimeZoneName::parse(name).unwrap())
}

fn person(raw: Option<Raw>) -> Snapshot {
    let mut values = BTreeMap::new();
    if let Some(r) = raw {
        values.insert(key(ZONE), r);
    }
    Snapshot {
        values,
        problems: Vec::new(),
    }
}

fn walk(system: Option<&Raw>, person: &Snapshot) -> (Value, Layer, usize) {
    let none = Instance::default();
    let empty = person_empty();
    let (e, p) = resolve(
        &decl(),
        Sources {
            named: None,
            instance: &none,
            system,
            person,
            program: &empty,
        },
    );
    (e.value, e.from, p.len())
}

fn person_empty() -> Snapshot {
    person(None)
}

fn code(raw: &Raw) -> &'static str {
    name(&Kind::Zone.read(&key(ZONE), Layer::Person, raw).unwrap_err())
}

#[test]
fn the_shell_declares_the_zone_with_utc_as_default() {
    let d = decl();
    assert_eq!(d.kind, Kind::Zone);
    assert_eq!(d.default, zone("UTC"));
    assert_eq!(d.key.as_str(), "fs.time.zone");
    assert_eq!(d.label_key(), "setting-label-fs-time-zone");
    assert_eq!(d.about_key(), "setting-about-fs-time-zone");
}

#[test]
fn nothing_known_gives_utc_the_system_zone_comes_from_the_system_layer() {
    let (v, from, problems) = walk(None, &person_empty());
    assert_eq!((v, from, problems), (zone("UTC"), Layer::Default, 0));
    let berlin = Raw::Str("Europe/Berlin".to_owned());
    let (v, from, problems) = walk(Some(&berlin), &person_empty());
    assert_eq!(
        (v, from, problems),
        (zone("Europe/Berlin"), Layer::System, 0)
    );
}

#[test]
fn the_person_beats_the_system() {
    let berlin = Raw::Str("Europe/Berlin".to_owned());
    let tokyo = person(Some(Raw::Str("Asia/Tokyo".to_owned())));
    let (v, from, _) = walk(Some(&berlin), &tokyo);
    assert_eq!((v, from), (zone("Asia/Tokyo"), Layer::Person));
}

#[test]
fn a_bad_system_zone_falls_back_and_is_listed() {
    let bad = Raw::Str("Mars/Olympus".to_owned());
    let (v, from, problems) = walk(Some(&bad), &person_empty());
    assert_eq!((v, from, problems), (zone("UTC"), Layer::Default, 1));
}

/// fs-types trims white space (like its other basic types): the value kept is the clean name.
#[test]
fn white_space_around_a_name_is_dropped() {
    let v = Kind::Zone
        .read(
            &key(ZONE),
            Layer::Person,
            &Raw::Str(" Europe/Berlin\n".to_owned()),
        )
        .unwrap();
    assert_eq!(v, zone("Europe/Berlin"));
}

#[test]
fn a_zone_is_read_and_written_back_as_its_name() {
    let v = Kind::Zone
        .read(
            &key(ZONE),
            Layer::Person,
            &Raw::Str("America/New_York".to_owned()),
        )
        .unwrap();
    assert_eq!(v.to_raw(), Raw::Str("America/New_York".to_owned()));
    assert!(Kind::Zone.fits(&key(ZONE), &v));
}

/// The mutant "a zone accepts any string" must be red here.
#[test]
fn bad_names_are_refused_with_bad_zone() {
    for bad in ["Mars/Olympus", "", "europe/berlin", " /x", "../etc"] {
        assert_eq!(code(&Raw::Str(bad.to_owned())), "bad-zone", "{bad:?}");
    }
    assert_eq!(code(&Raw::Int(1)), "wrong-type");
    assert_eq!(code(&Raw::Bool(true)), "wrong-type");
    let e = Kind::Zone
        .read(
            &key(ZONE),
            Layer::Person,
            &Raw::Str("Mars/Olympus".to_owned()),
        )
        .unwrap_err();
    assert_eq!(text(&e, "key").as_deref(), Some("fs.time.zone"));
    assert_eq!(text(&e, "layer").as_deref(), Some("person"));
}
