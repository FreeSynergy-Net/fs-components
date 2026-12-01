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

/// The handle of a listener: while it lives the listener is told; dropping it signs the listener off.
///
/// Pattern: Observer with a Subscription handle (RAII) – whoever listens keeps the handle as long as it wants to hear.
#[must_use = "dropping the subscription signs the listener off at once"]
pub struct Subscription(Option<Box<dyn FnOnce() + Send + Sync>>);

impl Subscription {
    /// A handle that runs `sign_off` once, when it is dropped.
    pub fn new(sign_off: impl FnOnce() + Send + Sync + 'static) -> Self {
        Self(Some(Box::new(sign_off)))
    }

    /// A handle that signs off nothing (for a scope that tells nobody).
    pub fn none() -> Self {
        Self(None)
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        if let Some(sign_off) = self.0.take() {
            sign_off();
        }
    }
}

impl Debug for Subscription {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Subscription").finish_non_exhaustive()
    }
}

/// Pattern: Observer (Port) – the choice of the reader for the page, per scope.
pub trait PageScope: Send + Sync + Debug {
    /// The IRI chosen in `scope`, `None` when nothing is chosen.
    fn chosen(&self, scope: &str) -> Option<String>;

    /// Choose `iri` in `scope` (`None` = clear the choice); every listener is told when the choice changed.
    fn choose(&self, scope: &str, iri: Option<&str>);

    /// Tell `listener` whenever a choice changes, until the returned [`Subscription`] is dropped. A listener is told outside every
    /// lock of the scope and may call the scope again.
    fn listen(&self, listener: ScopeListener) -> Subscription;
}

/// The null object: nothing is ever chosen, nothing is remembered, nobody is told.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoScope;

impl PageScope for NoScope {
    fn chosen(&self, _scope: &str) -> Option<String> {
        None
    }

    fn choose(&self, _scope: &str, _iri: Option<&str>) {}

    fn listen(&self, _listener: ScopeListener) -> Subscription {
        Subscription::none()
    }
}

/// The choices kept in memory; cheap to clone, clones share the choices.
#[derive(Clone, Default)]
pub struct MemoryScope {
    state: Arc<Mutex<MemoryState>>,
}

#[derive(Default)]
struct MemoryState {
    chosen: HashMap<String, String>,
    listeners: Vec<(u64, ScopeListener)>,
    next: u64,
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
            state
                .listeners
                .iter()
                .map(|(_, l)| Arc::clone(l))
                .collect::<Vec<_>>()
        };
        // told outside the lock: a listener may read the choice again
        for listener in listeners {
            listener(scope, iri);
        }
    }

    fn listen(&self, listener: ScopeListener) -> Subscription {
        let id = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.next += 1;
            let id = state.next;
            state.listeners.push((id, listener));
            id
        };
        // weak: the handle must not keep the scope alive
        let state = Arc::downgrade(&self.state);
        Subscription::new(move || {
            if let Some(state) = state.upgrade() {
                let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
                state.listeners.retain(|(at, _)| *at != id);
            }
        })
    }
}
