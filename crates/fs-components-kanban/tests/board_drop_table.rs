//! Where a card is put down by the pointer: the index and the neighbour the request names (top, middle, end, empty column, same column,
//! same place), and the empty room under a short column.
//!
//! Tests: input tests over the real layout (the card component carries, the places are measured, `index_at` counts). Mutants: `index_at`
//! counts the carried card itself (`the_table_of_drops`, same-column rows); an empty cell is no place
//! (`a_drop_into_the_empty_room_under_a_short_column_lands_in_that_column`). Pattern: none; tests of one element.
#![allow(clippy::pedantic)]

mod board_common;

use std::sync::{Arc, Mutex};

use board_common::{Rig, Spot, card_id, carry_in};
use fs_components_kanban::{
    Answer, BoardBench, BoardEvents, Card, Column, Labels, MemoryBoard, MoveRequest,
};

#[derive(Default)]
struct Recorder(Mutex<Vec<MoveRequest>>);

impl BoardEvents for Recorder {
    fn moved(&self, r: &MoveRequest) -> Answer {
        self.0.lock().unwrap().push(r.clone());
        Answer::Accepted
    }
}

fn column(key: &str, cards: &[&str]) -> Column {
    let mut c = Column::new(key, key);
    c.cards = cards
        .iter()
        .map(|k| Card::new(k, &k.to_uppercase()))
        .collect();
    c
}

fn board() -> MemoryBoard {
    MemoryBoard::new(vec![
        column("todo", &["a", "b", "c"]),
        column("doing", &["d"]),
        column("done", &[]),
    ])
}

fn rig(rec: &Arc<Recorder>) -> Rig {
    let bench = BoardBench::new(Arc::new(board()), Labels::default())
        .events(rec.clone())
        .id("B");
    Rig::new(bench, 1500.0, 900.0)
}

/// What the program was asked: `(to, index, after)`, or nothing.
fn asked(rec: &Recorder) -> Vec<(String, usize, Option<String>)> {
    rec.0
        .lock()
        .unwrap()
        .iter()
        .map(|r| (r.to.clone(), r.index, r.after.clone()))
        .collect()
}

/// A drop: the card, the cell, the spot, and what the program is asked (to, index, after) or nothing.
type Case = (
    &'static str,
    &'static str,
    Spot<'static>,
    Option<(&'static str, usize, Option<&'static str>)>,
);

#[test]
fn the_table_of_drops() {
    // (card, cell, spot, what the program is asked: to, index, after)
    let table: Vec<Case> = vec![
        // top of another column
        ("d", "B-col-todo", Spot::Top, Some(("todo", 0, None))),
        // in the middle of another column
        (
            "d",
            "B-col-todo",
            Spot::After("a"),
            Some(("todo", 1, Some("a"))),
        ),
        // at the end of another column
        ("a", "B-col-doing", Spot::End, Some(("doing", 1, Some("d")))),
        // into an empty column
        ("a", "B-col-done", Spot::End, Some(("done", 0, None))),
        // the same column: down, to the top, to the end
        (
            "a",
            "B-col-todo",
            Spot::After("b"),
            Some(("todo", 1, Some("b"))),
        ),
        ("c", "B-col-todo", Spot::Top, Some(("todo", 0, None))),
        ("a", "B-col-todo", Spot::End, Some(("todo", 2, Some("c")))),
        // the same place: nothing is asked
        ("b", "B-col-todo", Spot::After("a"), None),
    ];
    for (card, cell, spot, want) in table {
        let rec = Arc::new(Recorder::default());
        let mut rig = rig(&rec);
        carry_in(&mut rig, &card_id(card), cell, spot);
        let want: Vec<(String, usize, Option<String>)> = want
            .into_iter()
            .map(|(to, i, a)| (to.to_owned(), i, a.map(str::to_owned)))
            .collect();
        assert_eq!(asked(&rec), want, "{card} -> {cell}");
    }
}

/// The columns stand in one row of the grid: a column with few cards is as high as the row, so the room under its last card (down to the
/// bottom of the tallest column) is part of that column and takes the card.
#[test]
fn a_drop_into_the_empty_room_under_a_short_column_lands_in_that_column() {
    let rec = Arc::new(Recorder::default());
    let mut rig = rig(&rec);
    let (_, ty, _, th) = rig.bounds("B-col-todo");
    let (dx, dy, dw, dh) = rig.bounds("B-col-done");
    let low = ty + th - 3.0;
    assert!(
        dy + dh >= low,
        "the empty cell reaches down to the bottom of the row (cell bottom {}, row bottom {low})",
        dy + dh
    );
    rig.drag_to(&card_id("a"), (dx + dw / 2.0, low));
    assert_eq!(asked(&rec), [("done".to_owned(), 0, None)]);
}
