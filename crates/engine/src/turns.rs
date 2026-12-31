use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use contract::Scope;
use tokio::sync::Notify;
use tokio::time::timeout;

/// Who is being served. A clone shares the list.
#[derive(Clone, Default)]
pub(crate) struct Turns(Arc<Served>);

#[derive(Default)]
struct Served {
    scopes: Mutex<HashSet<Scope>>,
    freed: Notify,
}

/// A turn lasts as long as this value, also when its request is left.
pub(crate) struct Turn {
    turns: Turns,
    scope: Scope,
}

impl Turns {
    /// Waits for at most `patience` for the turn of `scope` to be free, and
    /// gives `None` when it is still taken then.
    pub(crate) async fn take(&self, scope: Scope, patience: Duration) -> Option<Turn> {
        timeout(patience, self.next(scope)).await.ok()
    }

    pub(crate) fn is_taken(&self, scope: Scope) -> bool {
        self.served().contains(&scope)
    }

    async fn next(&self, scope: Scope) -> Turn {
        loop {
            let freed = self.0.freed.notified();
            if self.served().insert(scope) {
                return Turn {
                    turns: self.clone(),
                    scope,
                };
            }
            freed.await;
        }
    }

    fn served(&self) -> MutexGuard<'_, HashSet<Scope>> {
        let scopes = self.0.scopes.lock();
        scopes.unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.turns.served().remove(&self.scope);
        self.turns.0.freed.notify_waiters();
    }
}
