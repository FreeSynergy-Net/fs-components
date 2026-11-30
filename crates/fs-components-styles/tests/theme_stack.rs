//! P6: themes as a stack. The top wins, a part over a full theme, the default below what is not complete, every miss has a note.
//!
//! Pattern: none (tests). Against the public API only; fixtures: soft (`tests/themes/`), frost and bar (`tests/themes_stack/`, 1:1 from fs-themes).

mod stack_support;

use fs_components_styles::{
    Below, CssThemeError, Layered, MemoryRegistry, Origin, StackNote, ThemeKind, builtin_registry,
    registry_of,
};
use stack_support::{SOFT, full, read, registry};

#[test]
fn the_top_wins_and_a_full_theme_alone_has_no_note() {
    let admin = read(&full(), &["admin"]);
    assert!(admin.notes.is_empty(), "{:?}", admin.notes);
    assert_eq!(admin.layers, ["admin"]);
    let both = read(&full(), &["admin", "soft"]);
    assert_eq!(both.layers, ["admin", "soft"]);
    assert_eq!(both.style.name, "admin+soft");
    // soft's own numbers (corners 9, space 3) win over admin's (8, 4)
    assert_eq!(both.style.radii.control, 9.0);
    assert_eq!(both.style.spacing.xs, 3.0);
    assert_eq!(admin.style.radii.control, 8.0);
    assert_ne!(both.style.light, admin.style.light);
    assert!(
        both.notes
            .iter()
            .all(|n| !matches!(n, StackNote::DefaultBelow { .. }))
    );
}

#[test]
fn a_part_over_a_full_theme_changes_only_what_it_sets() {
    let admin = read(&full(), &["admin"]).style;
    let s = read(&full(), &["admin", "frost"]);
    assert_eq!(s.style.heights.control, 32.0);
    assert_ne!(admin.heights.control, 32.0);
    assert_eq!(s.style.heights.row, admin.heights.row);
    assert_eq!(s.style.spacing, admin.spacing);
    // the order matters: the second one on top
    let a = read(&full(), &["admin", "soft", "frost"]).style;
    let b = read(&full(), &["admin", "frost", "soft"]).style;
    assert_eq!(a.heights.control, 32.0);
    assert_ne!(b.heights.control, 32.0, "soft on top sets its own");
}

#[test]
fn an_empty_stack_and_an_incomplete_one_get_the_default_below_with_a_note() {
    let admin = read(&full(), &["admin"]);
    let empty = read(&full(), &[]);
    assert_eq!(empty.layers, ["admin"]);
    assert_eq!(empty.style.light, admin.style.light);
    assert_eq!(
        empty.notes,
        [StackNote::DefaultBelow {
            default: "admin",
            why: Below::Empty
        }]
    );
    let soft = read(&full(), &["soft"]);
    assert_eq!(soft.layers, ["admin", "soft"]);
    assert_eq!(
        soft.style.light,
        read(&full(), &["admin", "soft"]).style.light
    );
    match &soft.notes[..] {
        [
            StackNote::DefaultBelow {
                why: Below::Incomplete { theme, missing },
                ..
            },
        ] => {
            assert_eq!(theme, "soft");
            assert_ne!(missing.len(), 0);
            assert!(missing.windows(2).all(|w| w[0] < w[1]), "sorted, once each");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_name_nobody_has_is_skipped_with_not_found() {
    let s = read(&full(), &["admin", "nope", "soft"]);
    assert_eq!(s.layers, ["admin", "soft"]);
    assert_eq!(
        s.notes,
        [StackNote::NotFound {
            name: "nope".into()
        }]
    );
    let only = read(&full(), &["nope"]);
    assert_eq!(only.layers, ["admin"]);
    assert_eq!(only.notes.len(), 2, "not found, then the default below");
}

#[test]
fn a_broken_file_and_a_wrong_value_are_refused_and_the_rest_holds() {
    let broken = registry(&[("broken", ["a { color: ; ;;{{{ }", "", ""])]);
    let s = read(&broken, &["admin", "broken"]);
    assert_eq!(s.layers, ["admin"]);
    assert!(
        matches!(&s.notes[..], [StackNote::Refused { theme, error: CssThemeError::Parse(_) }] if theme == "broken")
    );
    let wrong = registry(&[("wrong", [":root { --space-1: wide; }", "", ""])]);
    let w = read(&wrong, &["admin", "wrong"]);
    assert_eq!(w.layers, ["admin"]);
    assert_eq!(w.style.spacing.xs, 4.0);
    assert!(matches!(
        &w.notes[..],
        [StackNote::Refused { theme, error: CssThemeError::Invalid { token, .. } }] if theme == "wrong" && token == "--space-1"
    ));
}

#[test]
fn unknown_tokens_are_told_once_per_theme() {
    let r = registry(&[
        (
            "odd",
            [
                ":root { --zz-b: 1; --zz-a: 2; }",
                ":root { --zz-a: 3; }",
                ":root { --zz-c: 3; }",
            ],
        ),
        ("odd2", [":root { --yy: 1; }", "", ""]),
    ]);
    let s = read(&r, &["admin", "odd", "odd2"]);
    assert_eq!(
        s.notes,
        [
            StackNote::UnknownTokens {
                theme: "odd".into(),
                tokens: vec!["--zz-a".into(), "--zz-b".into(), "--zz-c".into()]
            },
            StackNote::UnknownTokens {
                theme: "odd2".into(),
                tokens: vec!["--yy".into()]
            },
        ]
    );
    assert!(
        read(&full(), &["admin", "soft", "frost", "bar"])
            .notes
            .iter()
            .all(|n| !matches!(n, StackNote::UnknownTokens { .. }))
    );
}

#[test]
fn a_missing_light_or_dark_part_is_empty_not_an_error() {
    let r = MemoryRegistry::new(Origin::System).with(
        ThemeKind::Style,
        "tiny",
        ":root { --fs-height-control: 30px; }",
    );
    let layers = Layered {
        system: builtin_registry(),
        user: r,
    };
    let s = read(&layers, &["admin", "tiny"]);
    assert_eq!(s.notes, []);
    assert_eq!((s.light[1].as_str(), s.dark[1].as_str()), ("", ""));
    assert_eq!(s.style.heights.control, 30.0);
}

#[test]
fn the_parts_of_a_theme_come_from_one_layer() {
    let system = registry(&[("soft", SOFT)]);
    let user = MemoryRegistry::new(Origin::User).with(
        ThemeKind::Style,
        "soft",
        ":root { --space-1: 7px; }",
    );
    let layered = Layered { system, user };
    // without a source the system's soft is taken; the user's is named, and only its own parts (none) go with it
    let sys = read(&layered, &["admin", "soft"]);
    assert_eq!(
        sys.style.spacing.xs,
        read(&full(), &["admin", "soft"]).style.spacing.xs
    );
    let s = read(&layered, &["admin", "soft@user"]);
    assert_eq!(s.layers, ["admin", "soft@user"]);
    assert_eq!(s.common[1], ":root { --space-1: 7px; }");
    assert_eq!(
        (s.light[1].as_str(), s.dark[1].as_str()),
        ("", ""),
        "the system's soft.light is not mixed in the user's soft"
    );
    assert_eq!(s.style.spacing.xs, 7.0);
    assert_eq!(s.style.radii.control, 8.0);
}

#[test]
fn a_folder_theme_reads_like_a_memory_one() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/themes");
    let folder = registry_of(&dir, std::env::temp_dir().join("fs-no-user-themes-stack"));
    let layered = Layered {
        system: builtin_registry(),
        user: folder,
    };
    assert_eq!(
        read(&layered, &["admin", "soft"]).style,
        read(&full(), &["admin", "soft"]).style
    );
}

#[test]
fn a_part_in_another_folder_is_told_not_dropped_in_silence() {
    // The user puts only soft.light.css in their folder; the common part of soft is the system's.
    let user = MemoryRegistry::new(Origin::User).with(
        ThemeKind::Style,
        "soft.light",
        ":root { --background: #101010; }",
    );
    let layered = Layered {
        system: builtin_registry().with(ThemeKind::Style, "soft", SOFT[0]),
        user,
    };
    let s = read(&layered, &["admin", "soft"]);
    assert_eq!(
        s.notes,
        [StackNote::PartElsewhere {
            theme: "soft".into(),
            part: "light".into()
        }]
    );
    assert_eq!(s.light[1], "", "the part is not used");
}

#[test]
fn a_named_source_that_lacks_the_theme_is_told_and_another_source_word_is_a_bad_name() {
    let s = read(&full(), &["admin", "soft@user", "soft@other"]);
    assert_eq!(
        s.notes,
        [
            StackNote::NotFound {
                name: "soft@user".into()
            },
            StackNote::BadName {
                name: "soft@other".into()
            }
        ]
    );
    assert_eq!(s.layers, ["admin"]);
}
