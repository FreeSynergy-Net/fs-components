//! The `index.theme` reader: parents, directories, groups, keys, broken files.
//!
//! Pattern: none (tests). Against the public API only.

use fs_components_core::index_theme::IndexTheme;

fn parse(text: &str) -> IndexTheme {
    IndexTheme::parse(text).expect("valid")
}

#[test]
fn inherits_is_a_list_with_spaces_and_empty_parts_dropped() {
    let t = parse("[Icon Theme]\nName=A\nInherits = b ,c,, d\n");
    assert_eq!(t.inherits(), ["b", "c", "d"]);
    assert_eq!(parse("[Icon Theme]\nInherits=one\n").inherits(), ["one"]);
}

#[test]
fn inherits_missing_or_empty_is_the_empty_list() {
    assert_eq!(
        parse("[Icon Theme]\nName=A\n").inherits(),
        Vec::<&str>::new()
    );
    assert_eq!(
        parse("[Icon Theme]\nInherits=\n").inherits(),
        Vec::<&str>::new()
    );
    assert_eq!(
        parse("[Other]\nInherits=x\n").inherits(),
        Vec::<&str>::new()
    );
    assert_eq!(parse("").inherits(), Vec::<&str>::new());
}

#[test]
fn a_sound_theme_has_the_same_head() {
    let t = parse("[Sound Theme]\nName=S\nInherits=freedesktop\nDirectories=stereo\n");
    assert_eq!(t.inherits(), ["freedesktop"]);
    assert_eq!(t.directories(), ["stereo"]);
}

#[test]
fn directories_and_their_groups() {
    let t = parse(
        "[Icon Theme]\nDirectories=16x16/apps, scalable/apps\n\n[16x16/apps]\nSize=16\nType=Fixed\n\n[scalable/apps]\nSize=16\nMinSize=8\nMaxSize=512\nType=Scalable\n",
    );
    assert_eq!(t.directories(), ["16x16/apps", "scalable/apps"]);
    let g = t.group("scalable/apps").expect("group");
    assert_eq!(g.number("MaxSize"), Some(512));
    assert_eq!(g.value("Type"), Some("Scalable"));
    assert_eq!(t.value("16x16/apps", "Size"), Some("16"));
}

#[test]
fn unknown_groups_and_keys_are_none_not_errors() {
    let t = parse("[Icon Theme]\nName=A\n");
    assert!(t.group("nope").is_none());
    assert_eq!(t.value("Icon Theme", "Nope"), None);
    assert_eq!(t.value("nope", "Name"), None);
    assert_eq!(t.group("Icon Theme").unwrap().number("Name"), None);
    assert_eq!(t.directories(), Vec::<&str>::new());
}

#[test]
fn the_freesynergy_prefix_keys_are_readable() {
    let t = parse("[Sound Theme]\nx-freesynergy-saved=ding\nx-freesynergy-kind = soft \n");
    let head = t.head().expect("head");
    assert_eq!(head.value("x-freesynergy-saved"), Some("ding"));
    assert_eq!(head.value("x-freesynergy-kind"), Some("soft"));
}

#[test]
fn a_key_given_twice_gives_the_last_value() {
    let t = parse("[Icon Theme]\nName=a\nName=b\n");
    assert_eq!(t.value("Icon Theme", "Name"), Some("b"));
}

#[test]
fn a_broken_file_is_an_error_not_a_panic() {
    assert!(IndexTheme::parse("[Icon Theme\nName=A\n").is_err());
    assert!(IndexTheme::parse("[Icon Theme]\nthis is not a pair\n").is_err());
    let err = IndexTheme::parse("[").expect_err("broken");
    assert_ne!(err.to_string(), "");
}

#[test]
fn an_empty_group_is_an_error_of_the_parser() {
    // The specification allows it; the parser does not (upstream card). The behaviour is pinned here.
    assert!(IndexTheme::parse("[Icon Theme]\n").is_err());
    assert!(IndexTheme::parse("[Icon Theme]\nName=A\n\n[Empty]\n").is_err());
}

#[test]
fn a_line_without_equals_in_a_group_sticks_to_the_next_key() {
    // Known fault of the parser (upstream card): no error, and the next key is lost.
    let t = parse("[Icon Theme]\nName=A\ngarbage\nInherits=x\n");
    assert_eq!(t.value("Icon Theme", "Name"), Some("A"));
    assert_eq!(t.value("Icon Theme", "Inherits"), None);
}

#[test]
fn a_localized_key_does_not_mix_into_the_plain_key() {
    let t = parse("[Icon Theme]\nName=A\nName[de]=B\n");
    assert_eq!(t.value("Icon Theme", "Name"), Some("A"));
    assert_eq!(t.value("Icon Theme", "Name[de]"), Some("B"));
}

#[test]
fn crlf_lines_are_read() {
    let t = parse("[Icon Theme]\r\nName=A\r\nInherits=b, c\r\n");
    assert_eq!(t.value("Icon Theme", "Name"), Some("A"));
    assert_eq!(t.inherits(), ["b", "c"]);
}

#[test]
fn a_group_given_twice_is_one_group_and_the_last_value_wins() {
    let t = parse("[Icon Theme]\nName=a\nInherits=x\n\n[Icon Theme]\nName=b\n");
    assert_eq!(t.value("Icon Theme", "Name"), Some("b"));
    assert_eq!(t.inherits(), ["x"]);
}

#[test]
fn the_error_message_is_one_short_line() {
    let rest = "x".repeat(5000);
    let err = IndexTheme::parse(&format!("[Icon Theme\n{rest}")).expect_err("broken");
    assert!(!err.detail.contains('\n'));
    assert!(err.detail.chars().count() <= 80);
}
