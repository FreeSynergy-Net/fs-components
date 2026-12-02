//! The block key `empty = "keep"` (contract 0.10.0): the block stays when it has no records; the real contract gives it to `calendar-grid`
//! only, a block without the key says nothing, a word other than `keep` is a problem with the key as parameter.
//!
//! Pattern: none (tests). Mutant: `read_layout` ignores `empty` -> `the_calendar_grid_keeps_its_place_when_empty` fails.
mod support;

use fs_components_catalog::{AcceptsCode, BlockCatalog, Empty};
use support::util::*;

const VOCAB: &str = "[contract]\nversion = \"0.10.0\"\n[vocabulary]\nstates = [\"default\"]\n";

fn read(extra: &str) -> Result<BlockCatalog, Vec<fs_types::coded::Coded<AcceptsCode>>> {
    BlockCatalog::read(
        VOCAB,
        &[("t.toml", &format!("[block.f]\naccepts = []\n{extra}\n"))],
    )
}

#[test]
fn the_calendar_grid_keeps_its_place_when_empty() {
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
    let c = BlockCatalog::read(&rd("contract.toml"), &refs).expect("the contract reads");
    assert_eq!(c.need("calendar-grid").unwrap().empty, Some(Empty::Keep));
    let others: Vec<&str> = c
        .iter()
        .filter(|b| b.empty.is_some())
        .map(|b| b.name.as_str())
        .collect();
    assert_eq!(
        others,
        ["calendar-grid"],
        "no other block says it: nothing else changes"
    );
}

#[test]
fn only_the_word_keep_is_read() {
    assert_eq!(
        read("empty = \"keep\"").unwrap().need("f").unwrap().empty,
        Some(Empty::Keep)
    );
    assert_eq!(read("").unwrap().need("f").unwrap().empty, None);
    for wrong in ["empty = \"drop\"", "empty = true", "empty = [\"keep\"]"] {
        assert_eq!(
            show(&read(wrong).expect_err(wrong)),
            ["LayoutInvalid[block=f,field=empty]"],
            "{wrong}"
        );
    }
}
