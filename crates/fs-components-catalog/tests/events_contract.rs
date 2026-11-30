//! Reads `contract/events.toml` (the event names, a data contract) and checks its rules; `class_of` is the name-axis fallback.
//!
//! Pattern: Chain of Responsibility (fine name -> class) over a Registry; this file only tests.
use std::collections::BTreeSet;

const EVENTS: &str = include_str!("../../../contract/events.toml");
const PREFIX: &str = "x-freesynergy-";

/// Name-axis fallback: an unknown fine name falls back to its class (cut at the last `.`); a known name stays.
fn class_of<'a>(name: &'a str, known: &BTreeSet<&str>) -> &'a str {
    if known.contains(name) {
        return name.split('.').next().unwrap_or(name);
    }
    name.rsplit_once('.').map_or(name, |(head, _)| head)
}

#[test]
fn the_event_contract_follows_its_rules() {
    let doc: toml::Table = EVENTS.parse().expect("events.toml reads");
    let head = doc["contract"].as_table().expect("[contract]");
    assert_eq!(head["name"].as_str(), Some("events"));
    assert_eq!(head["fallback"].as_str(), Some("class"));
    let classes: Vec<&str> = head["classes"].as_array().expect("classes").iter().map(|c| c.as_str().unwrap()).collect();
    assert_eq!(classes.len(), 7);
    let events = doc["event"].as_table().expect("[event.*]");
    assert_eq!(events.len(), 20);
    let known: BTreeSet<&str> = events.keys().map(String::as_str).collect();
    assert_eq!(known.len(), events.len(), "names are unique");
    for (name, e) in events {
        assert!(name.chars().all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_' | '.' | '-')), "{name}");
        let class = e["class"].as_str().expect("class");
        assert!(classes.contains(&class), "{name}: class {class}");
        assert!(name == class || name.starts_with(&format!("{class}.")), "{name}: class is the prefix");
        assert!(!e["meaning"].as_str().expect("meaning").is_empty(), "{name}");
        assert!(e["reported-by"].is_array(), "{name}");
        let sound = e["sound"].as_str().expect("sound");
        if !e["standard"].as_bool().expect("standard") {
            assert!(sound.starts_with(PREFIX), "{name}: {sound}");
        }
    }
    for c in &classes {
        assert!(known.contains(c), "class {c} is itself an event");
    }
}

#[test]
fn an_unknown_fine_name_falls_back_to_its_class() {
    let known: BTreeSet<&str> = ["change", "change.select"].into();
    assert_eq!(class_of("change.foo", &known), "change");
    assert_eq!(class_of("change.select", &known), "change");
    assert_eq!(class_of("change", &known), "change");
}
