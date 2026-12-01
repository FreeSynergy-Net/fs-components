//! What the reader chose for the page, per scope: the port [`PageScope`] and its null object [`NoScope`].
//!
//! Pattern: Observer (Port) with Null object – a block (`select`) reports the choice, the host keeps and distributes it; whoever needs
//! the choice (a source of cards, a `context-bound` parameter of a command dialog) reads it or listens. The key is the name of the
//! scope (`boards`, `calendars`), the value the IRI of the chosen record. [`NoScope`] chooses nothing and remembers nothing, so a
//! host without pages needs no special case. [`MemoryScope`] is the plain in-memory host (tests, pictures, small hosts).

use std::collections::HashMap;
use std::fmt::Debug;
use std::sync::{Arc, Mutex, PoisonError};

/// What a listener is told: the scope that changed and its new choice (`None` = nothing chosen any more).
pub type ScopeListener = Arc<dyn Fn(&str, Option<&str>) + Send + Sync>;

/// Pattern: Observer (Port) – the choice of the reader for the page, per scope.
pub trait PageScope: Send + Sync + Debug {
    /// The IRI chosen in `scope`, `None` when nothing is chosen.
    fn chosen(&self, scope: &str) -> Option<String>;

    /// Choose `iri` in `scope` (`None` = clear the choice); every listener is told when the choice changed.
    fn choose(&self, scope: &str, iri: Option<&str>);

    /// Tell `listener` whenever a choice changes.
    fn listen(&self, listener: ScopeListener);
}

/// The null object: nothing is ever chosen, nothing is remembered, nobody is told.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoScope;

impl PageScope for NoScope {
    fn chosen(&self, _scope: &str) -> Option<String> {
        None
    }

    fn choose(&self, _scope: &str, _iri: Option<&str>) {}

    fn listen(&self, _listener: ScopeListener) {}
}

/// The choices kept in memory; cheap to clone, clones share the choices.
#[derive(Clone, Default)]
pub struct MemoryScope {
    state: Arc<Mutex<MemoryState>>,
}

#[derive(Default)]
struct MemoryState {
    chosen: HashMap<String, String>,
    listeners: Vec<ScopeListener>,
}

impl Debug for MemoryScope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MemoryScope").finish_non_exhaustive()
    }
}

impl PageScope for MemoryScope {
    fn chosen(&self, scope: &str) -> Option<String> {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.chosen.get(scope).cloned()
    }

    fn choose(&self, scope: &str, iri: Option<&str>) {
        let listeners = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let before = state.chosen.get(scope).map(String::as_str);
            if before == iri {
                return;
            }
            match iri {
                Some(iri) => state.chosen.insert(scope.to_owned(), iri.to_owned()),
                None => state.chosen.remove(scope),
            };
            state.listeners.clone()
        };
        // told outside the lock: a listener may read the choice again
        for listener in listeners {
            listener(scope, iri);
        }
    }

    fn listen(&self, listener: ScopeListener) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .listeners
            .push(listener);
    }
}
