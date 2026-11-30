//! The lane "without lane" is always there: a board whose cards all stand in a lane can still take a card out of its lane.
//!
//! Tests: input tests over the real layout. Mutant: the lane is drawn only when a card stands in no lane
//! (`a_card_can_be_taken_out_of_its_lane_on_a_board_where_every_card_has_one`). Pattern: none; tests of one element.
#![allow(clippy::pedantic)]

mod board_common;

use std::sync::{Arc, Mutex};

use board_common::{Spot, carry};
use fs_components_kanban::{
    Answer, BoardBench, BoardEvents, Card, Column, Labels, LaneHead, LanePlan, MemoryBoard,
    MoveRequest, NONE_KEY,
};

#[derive(Default)]
struct Recorder(Mutex<Vec<MoveRequest>>);

impl BoardEvents for Recorder {
    fn moved(&self, r: &MoveRequest) -> Answer {
        self.0.lock().unwrap().push(r.clone());
        Answer::Accepted
    }
}

fn card(key: &str, who: &str) -> Card {
    let mut c = Card::new(key, &format!("Card {key}"));
    c.assignees = vec![who.into()];
    c
}

#[test]
fn a_card_can_be_taken_out_of_its_lane_on_a_board_where_every_card_has_one() {
    let mut todo = Column::new("todo", "To do");
    todo.cards = vec![card("a", "ada"), card("b", "bob")];
    let board =
        MemoryBoard::new(vec![todo, Column::new("doing", "Doing")]).with_lanes(LanePlan::On {
            grouping: "assignee".into(),
            heads: vec![LaneHead::new("ada", "Ada"), LaneHead::new("bob", "Bob")],
        });
    let rec = Arc::new(Recorder::default());
    let bench = BoardBench::new(Arc::new(board), Labels::default())
        .events(rec.clone())
        .id("B");
    // Into the empty cell of the lane "without lane", in the other column.
    carry(
        &bench,
        "ada/a",
        &format!("B-lane-{NONE_KEY}-col-doing"),
        Spot::End,
    );
    let asked = rec.0.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "one move is asked");
    assert_eq!(asked[0].to, "doing");
    assert_eq!(asked[0].from_lane.as_deref(), Some("ada"));
    assert_eq!(asked[0].to_lane.as_deref(), Some(NONE_KEY));
}
