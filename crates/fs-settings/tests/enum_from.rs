//! P1 of "Aussehen in fs-settings": `enum-from = "resource:<art>"` and `ChoiceSource` (Pattern: Strategy). Counter-probe GA:
//! an unknown source never becomes "the default only"; an empty list does.
mod support;

use fs_settings::{Catalog, CatalogFile, ChoiceSource, Declares, Kind, Value};
use support::{name, text};

const FILE: &str = r#"version = "0.1"
[[setting]]
owner = "fs.look"
key = "fs.look.theme"
schema = { type = "string", default = "admin" }
group = "look"
enum-from = "resource:theme"

[[setting]]
owner = "fs.look"
key = "fs.look.font"
schema = { type = "string", default = "default" }
group = "look"
enum-from = "resource:font"

[[setting]]
owner = "fs.look"
key = "fs.look.color-scheme"
schema = { type = "string", enum = ["light", "dark"], default = "light" }
group = "look"
"#;

/// A source with two arts: `theme` has names (one is the default again), `font` has none.
struct Names;
impl ChoiceSource for Names {
    fn choices(&self, from: &str) -> Option<Vec<String>> {
        match from {
            "resource:theme" => Some(vec!["soft".into(), "admin".into(), "dark".into()]),
            "resource:font" => Some(Vec::new()),
            _ => None,
        }
    }
}

fn file(from: &str) -> String {
    FILE.replacen("resource:theme", from, 1)
}

fn keys_of(f: &CatalogFile, key: &str) -> Vec<String> {
    let list = f.declarations().unwrap();
    let d = list.iter().find(|d| d.key.as_str() == key).unwrap();
    match &d.kind {
        Kind::Choice { keys } => keys.clone(),
        k => panic!("{k:?}"),
    }
}

/// The default first, then the names, the default not twice; the default stays the default.
#[test]
fn fill_gives_the_default_first_and_the_names() {
    let f = CatalogFile::parse(FILE, "look.toml")
        .unwrap()
        .fill(&Names)
        .unwrap();
    assert_eq!(keys_of(&f, "fs.look.theme"), ["admin", "soft", "dark"]);
    let list = f.declarations().unwrap();
    assert_eq!(list[0].default, Value::Choice("admin".into()));
    assert_eq!(Catalog::of(list).unwrap().iter().count(), 3);
    assert_eq!(keys_of(&f, "fs.look.color-scheme"), ["light", "dark"]);
}

/// An empty list is not an error: the entry keeps only its default.
#[test]
fn an_empty_list_leaves_only_the_default() {
    let f = CatalogFile::parse(FILE, "look.toml")
        .unwrap()
        .fill(&Names)
        .unwrap();
    assert_eq!(keys_of(&f, "fs.look.font"), ["default"]);
}

/// GA: an unknown art, an unknown source: `catalog-invalid` with `cause` = `enum-from` and the key.
#[test]
fn ga_unknown_art_or_source_is_refused() {
    for from in ["resource:wallpaper", "installed:theme"] {
        let e = CatalogFile::parse(&file(from), "look.toml")
            .unwrap()
            .fill(&Names)
            .unwrap_err();
        assert_eq!(
            (
                name(&e),
                text(&e, "cause").as_deref(),
                text(&e, "key").as_deref()
            ),
            ("catalog-invalid", Some("enum-from"), Some("fs.look.theme")),
            "{from}"
        );
    }
}

/// GA: without `fill` the declarations are an error, not "the default only" (also through `gather`).
#[test]
fn ga_declarations_without_fill_is_refused() {
    let f = CatalogFile::parse(FILE, "look.toml").unwrap();
    let e = f.declarations().unwrap_err();
    assert_eq!(
        (
            name(&e),
            text(&e, "cause").as_deref(),
            text(&e, "key").as_deref()
        ),
        ("catalog-invalid", Some("enum-from"), Some("fs.look.font"))
    );
    let g = CatalogFile::gather(&[&f]).unwrap_err();
    assert_eq!(
        (
            name(&g),
            text(&g, "cause").as_deref(),
            text(&g, "key").as_deref()
        ),
        ("catalog-invalid", Some("enum-from"), Some("fs.look.font"))
    );
    assert!(CatalogFile::gather(&[&f.fill(&Names).unwrap()]).is_ok());
}

/// `enum` together with `enum-from` is `schema`; a text that is no `<source>:<name>` is `enum-from`.
#[test]
fn enum_with_enum_from_and_malformed_source() {
    let both = FILE.replacen(
        r#"{ type = "string", default = "admin" }"#,
        r#"{ type = "string", enum = ["admin"], default = "admin" }"#,
        1,
    );
    for (t, cause) in [
        (both, "schema"),
        (file("theme"), "enum-from"),
        (file("resource:"), "enum-from"),
    ] {
        let e = CatalogFile::parse(&t, "look.toml").unwrap_err();
        assert_eq!(
            (
                name(&e),
                text(&e, "cause").as_deref(),
                text(&e, "key").as_deref()
            ),
            ("catalog-invalid", Some(cause), Some("fs.look.theme"))
        );
    }
}

/// `enum-from` belongs to the choice kind only: a flag, a whole number, a text with a length and a language with an
/// `enum-from` are `catalog-invalid` (`cause` = `schema`, with the key) at parse time, never silently skipped by `fill`.
#[test]
fn enum_from_on_any_other_kind_is_refused_at_parse() {
    for (schema, label) in [
        (r#"{ type = "boolean", default = false }"#, "flag"),
        (
            r#"{ type = "integer", minimum = 0, maximum = 9, default = 1 }"#,
            "whole",
        ),
        (
            r#"{ type = "string", maxLength = 20, default = "admin" }"#,
            "text",
        ),
        (
            r#"{ type = "string", format = "bcp47", default = "en" }"#,
            "bcp47",
        ),
    ] {
        let t = FILE.replacen(r#"{ type = "string", default = "admin" }"#, schema, 1);
        let e = CatalogFile::parse(&t, "look.toml").unwrap_err();
        assert_eq!(
            (
                name(&e),
                text(&e, "cause").as_deref(),
                text(&e, "key").as_deref()
            ),
            ("catalog-invalid", Some("schema"), Some("fs.look.theme")),
            "{label}"
        );
    }
}

/// A name the source gives twice, or the default again, is in the list once; the default stays first.
#[test]
fn a_source_with_double_names_gives_each_once() {
    struct Twice;
    impl ChoiceSource for Twice {
        fn choices(&self, _: &str) -> Option<Vec<String>> {
            Some(vec![
                "a".into(),
                "x".into(),
                "x".into(),
                "admin".into(),
                "a".into(),
            ])
        }
    }
    let f = CatalogFile::parse(FILE, "look.toml")
        .unwrap()
        .fill(&Twice)
        .unwrap();
    assert_eq!(keys_of(&f, "fs.look.theme"), ["admin", "a", "x"]);
}
