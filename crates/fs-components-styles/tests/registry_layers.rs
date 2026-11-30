//! The layers: a user source next to a system source; the user's theme never replaces the system's of the same name in silence.
//!
//! Pattern: none (tests). Against the public API only.

use fs_components_styles::{
    Layered, MemoryRegistry, Origin, ThemeError, ThemeKind, ThemeRef, ThemeRegistry,
};

fn layered() -> Layered<MemoryRegistry, MemoryRegistry> {
    Layered {
        system: MemoryRegistry::new(Origin::System)
            .with(ThemeKind::Style, "admin", "sys-admin")
            .with(ThemeKind::Style, "soft", "sys-soft")
            .with(ThemeKind::IconSet, "lines", "i"),
        user: MemoryRegistry::new(Origin::User)
            .with(ThemeKind::Style, "soft", "user-soft")
            .with(ThemeKind::Style, "mine", "user-mine"),
    }
}

#[test]
fn names_are_sorted_unique_and_per_kind() {
    let r = layered();
    assert_eq!(r.names(ThemeKind::Style), ["admin", "mine", "soft"]);
    assert_eq!(r.names(ThemeKind::IconSet), ["lines"]);
}

#[test]
fn entries_list_a_name_of_two_sources_twice_with_its_origin() {
    let r = layered();
    assert_eq!(
        r.entries(ThemeKind::Style),
        [
            ThemeRef::of("admin", Origin::System),
            ThemeRef::of("mine", Origin::User),
            ThemeRef::of("soft", Origin::System),
            ThemeRef::of("soft", Origin::User),
        ]
    );
}

#[test]
fn without_a_source_the_system_answers_and_the_user_is_named() {
    let r = layered();
    let soft = r.load(ThemeKind::Style, "soft").unwrap();
    assert_eq!(
        (soft.origin, soft.text.as_str()),
        (Origin::System, "sys-soft")
    );
    let user = r
        .load_from(ThemeKind::Style, &ThemeRef::of("soft", Origin::User))
        .unwrap();
    assert_eq!(
        (user.origin, user.text.as_str()),
        (Origin::User, "user-soft")
    );
    // a name only the user has is found without a source
    assert_eq!(
        r.load(ThemeKind::Style, "mine").unwrap().origin,
        Origin::User
    );
    // a source that does not have the name does not borrow it from the other
    assert_eq!(
        r.load_from(ThemeKind::Style, &ThemeRef::of("admin", Origin::User)),
        Err(ThemeError::NotFound("admin".into()))
    );
    assert_eq!(
        r.load_from(ThemeKind::Style, &ThemeRef::any("mine"))
            .unwrap()
            .origin,
        Origin::User
    );
}

#[test]
fn a_missing_layer_has_no_themes_and_no_source() {
    let r = Layered {
        system: MemoryRegistry::new(Origin::System).with(ThemeKind::Style, "a", "x"),
        user: None::<MemoryRegistry>,
    };
    assert_eq!(
        r.entries(ThemeKind::Style),
        [ThemeRef::of("a", Origin::System)]
    );
    assert!(
        r.load_from(ThemeKind::Style, &ThemeRef::of("a", Origin::User))
            .is_err()
    );
    assert!(r.index(ThemeKind::Style, "a").is_err());
}

#[test]
fn unknown_name_is_not_found() {
    assert_eq!(
        layered().load(ThemeKind::IconSet, "soft"),
        Err(ThemeError::NotFound("soft".into()))
    );
}
