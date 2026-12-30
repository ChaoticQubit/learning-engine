use contract::{BookId, HighlightId, Mark, MarkState, Scope};
use gateway_store::StoreError;

use crate::capture::Capture;

/// What the learner does with the marks that were found.
impl Capture {
    /// The marks of a book in every state, in the order of its pages.
    pub async fn marks(&self, scope: &Scope, book: BookId) -> Result<Vec<Mark>, StoreError> {
        self.parts.marks.marks(scope, book).await
    }

    /// Keeps or removes one mark.
    pub async fn set_mark(
        &self,
        scope: &Scope,
        mark: HighlightId,
        state: MarkState,
    ) -> Result<(), StoreError> {
        self.parts.marks.set_mark_state(scope, mark, state).await
    }

    /// Keeps or removes every mark of a book that still waits. Those the learner
    /// decided on stay as they are.
    pub async fn set_waiting_marks(
        &self,
        scope: &Scope,
        book: BookId,
        state: MarkState,
    ) -> Result<(), StoreError> {
        let marks = self.marks(scope, book).await?;
        let waiting = marks.iter().filter(|mark| mark.state == MarkState::Waiting);
        for mark in waiting {
            self.set_mark(scope, mark.found.id, state).await?;
        }
        Ok(())
    }
}
