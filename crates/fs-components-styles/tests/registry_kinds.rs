//! 9-P1: the kinds know how they are found and combined; the registry has an index, a key with a source, and works through a reference.
//!
//! Pattern: none (tests). Against the public API only.

use fs_components_styles::{
    Layered, MemoryRegistry, Origin, Resolution, ThemeError, ThemeKind, ThemeRef, ThemeRegistry,
};

#[test]
fn every_kind_has_a_resolution_an_index_file_and_a_bottom() {
    let all: Vec<_> = ThemeKind::ALL
        .iter()
        .map(|k| (k.resolution(), k.index_file(), k.bottom()))
        .collect();
    assert_eq!(
        all,
        [
            (Resolution::Merge, "theme.toml", Some("admin")),
            (Resolution::FirstHit, "index.theme", Some("hicolor")),
            (Resolution::FirstHit, "index.theme", None),
            (Resolution::Merge, "theme.toml", None),
            (Resolution::FirstHit, "index.theme", Some("freedesktop")),
        ]
    );
}

#[test]
fn from_key_of_key_is_the_kind_for_all_and_a_stranger_is_none() {
    for kind in ThemeKind::ALL {
        assert_eq!(ThemeKind::from_key(kind.key()), Some(kind), "{kind:?}");
    }
    let keys: Vec<_> = ThemeKind::ALL.iter().map(|k| k.key()).collect();
    assert_eq!(keys, ["theme", "icon-set", "font", "motion", "sound"]);
    assert_eq!(ThemeKind::from_key("Theme"), None);
    assert_eq!(ThemeKind::from_key(""), None);
}

#[test]
fn the_default_index_is_not_found_and_a_memory_index_is_given_per_kind_and_name() {
    struct Bare;
    impl ThemeRegistry for Bare {
        fn names(&self, _: ThemeKind) -> Vec<String> {
            Vec::new()
        }
        fn load(
            &self,
            _: ThemeKind,
            name: &str,
        ) -> Result<fs_components_styles::ThemeFile, ThemeError> {
            Err(ThemeError::NotFound(name.into()))
        }
    }
    assert_eq!(
        Bare.index(ThemeKind::Style, "x"),
        Err(ThemeError::NotFound("x".into()))
    );
    assert_eq!(
        Bare.entries(ThemeKind::Style),
        Vec::<ThemeRef>::new(),
        "the default lists names"
    );

    let mem = MemoryRegistry::new(Origin::User)
        .with(ThemeKind::Style, "a", "css")
        .with_index(ThemeKind::Style, "a", "id = \"a\"");
    let index = mem.index(ThemeKind::Style, "a").unwrap();
    assert_eq!(
        (index.origin, index.text.as_str()),
        (Origin::User, "id = \"a\"")
    );
    assert!(mem.index(ThemeKind::Motion, "a").is_err());
    assert!(mem.index(ThemeKind::Style, "b").is_err());
}

#[test]
fn a_reference_to_a_registry_is_a_registry() {
    fn names_of(reg: impl ThemeRegistry) -> Vec<String> {
        reg.names(ThemeKind::Style)
    }
    let mem = MemoryRegistry::new(Origin::System)
        .with(ThemeKind::Style, "a", "css")
        .with_index(ThemeKind::Style, "a", "i");
    assert_eq!(names_of(&mem), ["a"]);
    // laid over a borrowed registry
    let layered = Layered {
        system: &mem,
        user: MemoryRegistry::new(Origin::User).with(ThemeKind::Style, "b", "css"),
    };
    assert_eq!(layered.names(ThemeKind::Style), ["a", "b"]);
    assert_eq!(layered.index(ThemeKind::Style, "a").unwrap().text, "i");
    let dynamic: &dyn ThemeRegistry = &mem;
    assert_eq!((&dynamic).load(ThemeKind::Style, "a").unwrap().text, "css");
}

#[test]
fn a_key_reads_name_and_source_and_a_plain_name_stays_a_name() {
    assert_eq!(ThemeRef::from("soft"), ThemeRef::any("soft"));
    assert_eq!(
        ThemeRef::from("soft@user"),
        ThemeRef::of("soft", Origin::User)
    );
    assert_eq!(
        ThemeRef::from("soft@system".to_owned()),
        ThemeRef::of("soft", Origin::System)
    );
    // another source word is not a source: the whole text stays the name (refused later as a bad name)
    assert_eq!(ThemeRef::from("soft@other"), ThemeRef::any("soft@other"));
    for text in ["soft", "soft@user", "a.b@system"] {
        assert_eq!(ThemeRef::parse(text).to_string(), text);
    }
}
