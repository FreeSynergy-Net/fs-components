//! `app.settings` is answered with data: groups, entries, defaults; empty is valid, an unknown key gives an empty list.

use fs_settings::{CatalogFile, ChoiceSource, Raw};
use fs_settings::{EntryKind, Owner, OwnerKind, SETTINGS_COMMAND, SettingsAnswer, SettingsView};

const FILE: &str = include_str!("data/answer_settings.toml");

struct Names;
impl ChoiceSource for Names {
    fn choices(&self, _from: &str) -> Option<Vec<String>> {
        Some(vec!["one".into(), "two".into()])
    }
}

fn answer() -> SettingsAnswer {
    let file = CatalogFile::parse(FILE, "fs-starter")
        .expect("the starter file parses")
        .fill(&Names)
        .expect("filled");
    SettingsAnswer::from_files(&[&file]).expect("gathers")
}

#[test]
fn the_command_is_app_settings() {
    assert_eq!(SETTINGS_COMMAND, "app.settings");
}

#[test]
fn every_group_comes_back_with_declarations_and_defaults() {
    let view = answer().answer(None);
    let ids: Vec<&str> = view.groups.iter().map(|g| g.id.as_str()).collect();
    assert_eq!(ids, ["ai", "look", "open", "system"]);
    let open = &view.groups[2];
    assert_eq!(open.label_key, "setting-group-open");
    let e = &open.entries[0];
    assert_eq!(e.key, "fs.open.when-open");
    assert_eq!(e.default, Raw::Str("ask".into()));
    assert!(matches!(&e.kind, EntryKind::Choice { choices } if choices.len() == 4));
    let ai = &view.groups[0].entries[0];
    assert_eq!(ai.default, Raw::Bool(false));
    assert!(ai.per_device && ai.human_only);
    assert_eq!(ai.label_key, "setting-label-fs-mcp-enabled");
    assert!(view.groups[1].entries.len() > 1);
}

#[test]
fn an_empty_catalog_is_an_empty_list_not_an_error() {
    assert_eq!(
        SettingsAnswer::default().answer(None),
        SettingsView::default()
    );
    let none =
        CatalogFile::parse("version = \"0.1\"\nsetting = []\n", "empty").expect("empty is valid");
    let got = SettingsAnswer::from_files(&[&none])
        .expect("ok")
        .answer(None);
    assert_eq!(got, SettingsView::default());
}

#[test]
fn a_setting_key_gives_only_that_entry() {
    let view = answer().answer(Some("fs.open.when-open"));
    assert_eq!(view.groups.len(), 1);
    assert_eq!(view.groups[0].id, "open");
    assert_eq!(view.groups[0].entries.len(), 1);
}

#[test]
fn a_group_id_gives_only_that_group() {
    let view = answer().answer(Some("look"));
    assert_eq!(view.groups.len(), 1);
    assert_eq!(view.groups[0].id, "look");
    assert!(view.groups[0].entries.len() > 1);
}

#[test]
fn an_unknown_key_is_an_empty_list() {
    assert_eq!(
        answer().answer(Some("fs.nothing.here")),
        SettingsView::default()
    );
}

fn owner(text: &str) -> Owner {
    let (prefix, name) = text.split_once('.').expect("prefix.name");
    let kind = *OwnerKind::ALL
        .iter()
        .find(|k| k.prefix() == prefix)
        .expect("a kind");
    Owner::new(kind, name).expect("a name")
}

#[test]
fn an_owner_gives_only_its_own_keys() {
    let view = answer().answer_for(Some(&owner("fs.look")), None);
    assert_eq!(view.groups.len(), 1);
    assert_eq!(view.groups[0].id, "look");
    assert!(
        view.groups[0]
            .entries
            .iter()
            .all(|e| e.key.starts_with("fs.look."))
    );
}

#[test]
fn a_foreign_owner_is_an_empty_list() {
    assert_eq!(
        answer().answer_for(Some(&owner("program.tasks")), None),
        SettingsView::default()
    );
    // `fs.lo` is a prefix of the text of `fs.look`, but no owner of it.
    assert_eq!(
        answer().answer_for(Some(&owner("fs.lo")), None),
        SettingsView::default()
    );
}

#[test]
fn no_owner_is_all_and_answer_is_answer_for_none() {
    let a = answer();
    assert_eq!(a.answer_for(None, None), a.answer(None));
    assert_eq!(a.answer_for(None, Some("look")), a.answer(Some("look")));
}

#[test]
fn the_key_narrows_inside_the_owner_and_not_across_owners() {
    let a = answer();
    let open = owner("fs.open");
    assert_eq!(
        a.answer_for(Some(&open), Some("fs.open.when-open")),
        a.answer(Some("fs.open.when-open"))
    );
    assert_eq!(
        a.answer_for(Some(&open), Some("fs.look.theme")),
        SettingsView::default()
    );
}
