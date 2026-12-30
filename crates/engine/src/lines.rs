use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use contract::Scope;
use tokio::sync::{Mutex as Line, OwnedMutexGuard};

/// One line for each learner, in which one is served at a time and the others
/// wait. A clone shares the lines.
#[derive(Clone, Default)]
pub(crate) struct Lines(Arc<Mutex<HashMap<Scope, Arc<Line<()>>>>>);

impl Lines {
    /// The turn lasts as long as what is returned.
    pub(crate) async fn wait(&self, scope: Scope) -> OwnedMutexGuard<()> {
        let line = {
            let mut lines = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            lines.entry(scope).or_default().clone()
        };
        line.lock_owned().await
    }

    /// Whether somebody of `scope` is being served.
    pub(crate) fn is_taken(&self, scope: Scope) -> bool {
        let lines = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        lines
            .get(&scope)
            .is_some_and(|line| line.try_lock().is_err())
    }
}
