//! The lock of the board state, and the way the program is asked without it.
//!
//! Pattern: Memento (optimistic copy, swap on success) + Proxy (the guard counts every change). The state lock is never held while the
//! program is asked (`columns`, `can_drop`, `locked`, `supports`, `generation`): a host that reads the board from inside those calls
//! does not hang (DESIGN.md, test `board_reentrant`).

use std::ops::{Deref, DerefMut};
use std::sync::MutexGuard;

use crate::bench::BoardBench;
use crate::state::BoardState;

/// The state lock; every `DerefMut` counts one change (`BoardState::rev`), which `BoardBench::with_source` checks.
pub(crate) struct StateGuard<'a>(MutexGuard<'a, BoardState>);

impl<'a> StateGuard<'a> {
    pub(crate) fn new(guard: MutexGuard<'a, BoardState>) -> Self {
        Self(guard)
    }
}

impl Deref for StateGuard<'_> {
    type Target = BoardState;
    fn deref(&self) -> &BoardState {
        &self.0
    }
}

impl DerefMut for StateGuard<'_> {
    fn deref_mut(&mut self) -> &mut BoardState {
        self.0.rev = self.0.rev.wrapping_add(1);
        &mut self.0
    }
}

impl BoardBench {
    /// Run `f` (which asks the program through the source: `columns`, `can_drop`, `locked`, `supports` ...) on a COPY of the state and
    /// put the copy in place, so the state lock is NEVER held while the program is asked: a host that reads the board from inside
    /// those calls (`snapshot`, `read`) no longer hangs. If someone changed the state meanwhile (`rev`), `f` runs again on the new
    /// state (it only reads the program, so a second run is harmless); after `TRIES` rounds it runs under the lock, as before.
    ///
    /// Pattern: Memento (optimistic copy, swap on success) - the copy is the working state, the lock only guards the swap.
    pub(crate) fn with_source<T>(&self, f: impl Fn(&mut BoardState) -> T) -> T {
        const TRIES: usize = 8;
        for _ in 0..TRIES {
            let (mut copy, rev) = {
                let g = self.lock();
                (g.clone(), g.rev)
            };
            let out = f(&mut copy);
            let mut g = self.lock();
            if g.rev == rev {
                copy.rev = rev.wrapping_add(1);
                *g = copy;
                return out;
            }
        }
        f(&mut self.lock())
    }
}
