//! P6 (notes): the names of a stack, a bad name, and the notes as keys and values with their words from `Words`.
//!
//! Pattern: none (tests). Against the public API only.

mod stack_support;

use fs_components_styles::{
    CssThemeError, StackNote, ThemeKind, ThemeRegistry, ThemeStack, registry_of, theme_note,
};
use fs_components_words::{English, Words};
use stack_support::{full, read, registry};

#[test]
fn names_are_split_at_the_comma_only_and_a_bad_name_is_told() {
    assert_eq!(
        ThemeStack::parse("admin, frost,,soft ").names(),
        ["admin", "frost", "soft"]
    );
    assert_eq!(ThemeStack::parse("").names(), Vec::<String>::new());
    assert_eq!(
        ThemeStack::parse("admin")
            .over(&ThemeStack::parse("frost,bar"))
            .names(),
        ["admin", "frost", "bar"]
    );
    for bad in ["a,b", "a b", "a/b", ".hidden", ""] {
        assert!(!ThemeStack::is_valid_name(bad), "{bad:?}");
    }
    let s = read(&full(), &["admin", "a b", "x,y"]);
    assert_eq!(s.layers, ["admin"]);
    assert_eq!(
        s.notes,
        [
            StackNote::BadName { name: "a b".into() },
            StackNote::BadName { name: "x,y".into() }
        ]
    );
}

#[test]
fn a_folder_names_a_comma_in_a_name_instead_of_saying_nothing() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/themes");
    let folder = registry_of(&dir, std::env::temp_dir().join("fs-no-user-themes-stack"));
    assert!(matches!(
        folder.load(ThemeKind::Style, "a,b"),
        Err(fs_components_styles::ThemeError::Unreadable(_))
    ));
    assert!(matches!(
        folder.load(ThemeKind::Style, "a b"),
        Err(fs_components_styles::ThemeError::Unreadable(_))
    ));
    assert!(matches!(
        folder.load(ThemeKind::Style, "../x"),
        Err(fs_components_styles::ThemeError::NotFound(_))
    ));
}

#[test]
fn the_notes_are_keys_with_values_and_the_words_come_from_words() {
    let en = English::new(theme_note::ENGLISH);
    assert_eq!(en.validate(), []);
    let de = fs_components_words::Catalog::from_table(
        fs_components_words::EnglishPlural,
        theme_note::GERMAN,
    );
    assert_eq!(de.validate(), []);
    let note = StackNote::NotFound {
        name: "nope".into(),
    };
    assert_eq!(note.id(), "theme.stack.not-found");
    assert_eq!(note.say(&en).text(), "No theme named nope: skipped.");
    assert_eq!(
        note.say(&de).text(),
        "Kein Theme namens nope: übersprungen."
    );
    let unknown = StackNote::UnknownTokens {
        theme: "t".into(),
        tokens: vec!["--a".into(), "--b".into()],
    };
    assert_eq!(
        unknown.say(&en).text(),
        "Theme t sets 2 names nobody knows: --a, --b."
    );
    // every kind of note has a text in both languages
    let r = registry(&[("odd", [":root { --zz: 1; }", "", ""])]);
    for names in [&["soft"][..], &["nope"], &["a b"], &["odd"]] {
        for n in read(&r, names)
            .notes
            .iter()
            .chain(read(&full(), names).notes.iter())
        {
            assert!(n.say(&en).is_found() && n.say(&de).is_found(), "{n}");
        }
    }
    let elsewhere = StackNote::PartElsewhere {
        theme: "soft".into(),
        part: "light".into(),
    };
    assert!(elsewhere.say(&en).is_found() && elsewhere.say(&de).is_found());
    let refused = StackNote::Refused {
        theme: "x".into(),
        error: CssThemeError::Parse("p".into()),
    };
    assert!(refused.say(&en).is_found() && refused.say(&de).is_found());
    assert!(format!("{note}").starts_with("theme.stack.not-found name="));
    let _: &dyn Words = &en;
}
