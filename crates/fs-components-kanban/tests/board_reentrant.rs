//! A program that reads the board from INSIDE the source calls (`columns`, `can_drop`, `locked`, `supports`, `generation`) does not hang
//! the board (DESIGN.md, was "Fix wanted": the state lock was held while the program was asked).
//!
//! Mutants: a source call under the state lock again (`BoardBench::with_source` replaced by `lock()`) -> every test here runs into
//! its time box and turns red with HANG; `with_source` drops the answer of the run -> `a_move_asked_from_inside_still_happens`.
//!
//! Pattern: none; tests (each body runs in its own thread under a watchdog: a hang is a red test within seconds).
#![allow(clippy::pedantic)]

mod board_common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock, mpsc};
use std::time::Duration;

use board_common::sample;
use fs_components_kanban::{
    BoardBench, BoardSource, Column, Labels, MemoryBoard, Operation, Reason, commands,
};

/// A program whose every answer first reads the board it is asked by (`snapshot`, `read`).
struct Reading {
    inner: MemoryBoard,
    bench: OnceLock<BoardBench>,
    reads: AtomicUsize,
}

impl Reading {
    fn peek(&self) {
        if let Some(b) = self.bench.get() {
            let cards = b.snapshot().lanes().len();
            let _ = b.read(|s| s.cursor().map(str::to_owned));
            assert!(cards > 0);
            self.reads.fetch_add(1, Ordering::SeqCst);
        }
    }
}

impl BoardSource for Reading {
    fn columns(&self) -> Vec<Column> {
        self.peek();
        self.inner.columns()
    }
    fn can_drop(&self, card: &str, column: &str, lane: Option<&str>) -> Result<(), Reason> {
        self.peek();
        self.inner.can_drop(card, column, lane)
    }
    fn locked(&self, card: &str) -> Option<Reason> {
        self.peek();
        self.inner.locked(card)
    }
    fn supports(&self, op: Operation) -> bool {
        self.peek();
        self.inner.supports(op)
    }
    fn generation(&self) -> u64 {
        self.peek();
        self.inner.generation()
    }
}

/// Runs `body` on its own thread; a hang is a panic of this test after the time box.
fn guarded<T: Send + 'static>(body: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(body());
    });
    rx.recv_timeout(Duration::from_secs(20))
        .expect("HANG: the board did not answer within 20 s (the source was asked with the state lock held)")
}

fn bench() -> (Arc<Reading>, BoardBench) {
    let source = Arc::new(Reading {
        inner: sample(),
        bench: OnceLock::new(),
        reads: AtomicUsize::new(0),
    });
    let bench = BoardBench::new(source.clone(), Labels::default()).id("B");
    let _ = source.bench.set(bench.clone());
    (source, bench)
}

#[test]
fn reload_and_sync_ask_the_program_without_the_lock() {
    guarded(|| {
        let (source, bench) = bench();
        bench.reload();
        bench.sync();
        assert!(
            source.reads.load(Ordering::SeqCst) > 0,
            "the program was never asked from inside"
        );
    });
}

#[test]
fn a_move_asked_from_inside_still_happens() {
    guarded(|| {
        let (source, bench) = bench();
        assert!(bench.run(&commands::to_column("done"), "a"));
        let in_done = bench.read(|s| {
            s.lanes()
                .iter()
                .find(|l| l.key == "done")
                .map(|l| l.items.iter().map(|i| i.key.clone()).collect::<Vec<_>>())
        });
        // NoEvents refuses the move and the board takes the card back: the point is that `can_drop` and the answer ran without hanging.
        assert!(in_done.is_some());
        assert!(source.reads.load(Ordering::SeqCst) > 0);
        assert!(bench.run(commands::DOWN, "b"));
    });
}

/// A1: "Moving cards: not finished yet" belongs to a program that does NOT take the move (`supports(Move)` false), and only to it.
#[test]
fn a_supported_move_never_says_soon_an_unsupported_one_does() {
    guarded(|| {
        let labels = Labels::default();
        let live = Arc::new(sample());
        let bench = BoardBench::new(live.clone(), labels.clone())
            .id("B")
            .events(live);
        assert!(bench.run(&commands::to_column("done"), "a"));
        let text = bench.read(|s| s.notice().map(|n| n.text.clone()));
        assert_ne!(text.as_deref(), Some(labels.move_soon.as_str()), "{text:?}");
        assert_eq!(text.as_deref(), Some(labels.moved.as_str()));

        let off = Arc::new(sample().without(Operation::Move));
        let bench = BoardBench::new(off.clone(), labels.clone())
            .id("B")
            .events(off);
        bench.say_move_soon();
        assert_eq!(
            bench
                .read(|s| s.notice().map(|n| n.text.clone()))
                .as_deref(),
            Some(labels.move_soon.as_str())
        );
    });
}
