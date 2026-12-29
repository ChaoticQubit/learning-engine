use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use contract::Scope;

/// Who is being served. A clone shares the list.
#[derive(Clone, Default)]
pub(crate) struct Turns(Arc<Mutex<HashSet<Scope>>>);

/// A turn lasts as long as this value, also when its request is left.
pub(crate) struct Turn {
    turns: Turns,
    scope: Scope,
}

impl Turns {
    /// `None` while `scope` has a turn already.
    pub(crate) fn take(&self, scope: Scope) -> Option<Turn> {
        self.served().insert(scope).then(|| Turn {
            turns: self.clone(),
            scope,
        })
    }

    fn served(&self) -> MutexGuard<'_, HashSet<Scope>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.turns.served().remove(&self.scope);
    }
}
