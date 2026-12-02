//! The real contract (0.10.0): the slot `activate` of `empty-state` takes up to four bindings (the actions of the empty state: the main
//! one first), `activate` of the other command frames stays at one.
//!
//! Pattern: none (tests). Mutant: `repeat = 4` taken from the slot -> `the_empty_state_takes_four_actions` fails.

use fs_components_catalog::BlockCatalog;

fn real() -> BlockCatalog {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../contract");
    let rd = |p: &str| std::fs::read_to_string(format!("{dir}/{p}")).unwrap();
    let files: Vec<(String, String)> = [
        "dialogs", "fields", "frames", "general", "programs", "widgets",
    ]
    .iter()
    .map(|n| (format!("{n}.toml"), rd(&format!("blocks/{n}.toml"))))
    .collect();
    let refs: Vec<(&str, &str)> = files
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    BlockCatalog::read(&rd("contract.toml"), &refs).expect("the contract reads")
}

#[test]
fn the_empty_state_takes_four_actions() {
    let c = real();
    let slot = c.need("empty-state").unwrap().slot("activate").unwrap();
    assert_eq!(slot.repeat, 4);
    assert_eq!(c.need("card").unwrap().slot("activate").unwrap().repeat, 1);
}
