use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use contract::{BookId, Scope};

use super::writer::MarkWriter;
use crate::EngineError;

/// The wish that was last put off because the model was gone.
#[derive(Clone, Default)]
pub(super) struct HeldBack(Arc<Mutex<Option<(Scope, BookId)>>>);

impl HeldBack {
    pub(super) fn keep(&self, scope: Scope, book: BookId) {
        *self.locked() = Some((scope, book));
    }

    fn locked(&self) -> MutexGuard<'_, Option<(Scope, BookId)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl MarkWriter {
    /// Whether a wish that was put off still waits for a model that is still
    /// not there. The model is asked only while such a wish waits.
    pub(super) async fn is_held_back(&self) -> Result<bool, EngineError> {
        let Some((scope, book)) = *self.held_back.locked() else {
            return Ok(false);
        };
        let latest = self.latest(&scope, book).await?;
        let waits = latest.is_some_and(|latest| latest.is_queued());
        if waits && !self.drafts.model_is_there().await {
            return Ok(true);
        }
        *self.held_back.locked() = None;
        Ok(false)
    }
}
