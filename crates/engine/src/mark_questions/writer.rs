use std::sync::Arc;

use contract::{BookId, JobId, MarkState, Scope};
use gateway_store::{Store, StoreError};
use uuid::Uuid;

use super::held_back::HeldBack;
use super::job::{Input, Progress, new_job};
use crate::lines::Lines;
use crate::{Clock, Drafts, EngineError};

/// Writes the questions of the kept marks of a book, one mark after another.
#[derive(Clone)]
pub struct MarkWriter {
    pub(super) store: Arc<dyn Store>,
    pub(super) clock: Arc<dyn Clock>,
    pub(super) drafts: Drafts,
    /// Who is having an answer ruled on.
    pub(super) rulings: Lines,
    pub(super) held_back: HeldBack,
}

impl MarkWriter {
    pub(crate) fn new(
        store: Arc<dyn Store>,
        clock: Arc<dyn Clock>,
        drafts: Drafts,
        rulings: Lines,
    ) -> Self {
        Self {
            store,
            clock,
            drafts,
            rulings,
            held_back: HeldBack::default(),
        }
    }

    /// Asks for questions for every kept mark of the book that has none. While
    /// such a wish waits or runs, another changes nothing.
    pub async fn start(&self, scope: &Scope, book: BookId) -> Result<(), EngineError> {
        self.drafts.has_model()?;
        let latest = self.latest(scope, book).await?;
        let run = latest.map_or(0, |latest| latest.input.run + 1);
        let start = Progress {
            marks: self.unasked(scope, book).await?,
            ..Progress::default()
        };
        let input = Input { book, run, start };
        let id = JobId::from_uuid(Uuid::new_v4());
        let job = new_job(&input, id, self.clock.now());
        self.store.add_jobs(scope, &[job]).await?;
        Ok(())
    }

    /// Ends the wish that waits or runs. What is written stays.
    pub async fn stop(&self, scope: &Scope, book: BookId) -> Result<(), EngineError> {
        self.known(scope, book).await?;
        match self.latest(scope, book).await? {
            Some(latest) => Ok(self.store.cancel(scope, latest.id).await?),
            None => Ok(()),
        }
    }

    pub(super) async fn known(&self, scope: &Scope, book: BookId) -> Result<(), EngineError> {
        let found = self.store.book(scope, book).await?;
        Ok(found.map(drop).ok_or(StoreError::NotFound)?)
    }

    /// The kept marks of the book that no question names, in page order.
    async fn unasked(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<Vec<contract::HighlightId>, EngineError> {
        let marks = self.store.marks(scope, book).await?;
        let questions = self.store.questions(scope, book).await?;
        let unnamed = marks.iter().filter(|mark| {
            let id = Some(mark.found.id);
            mark.state == MarkState::Kept && questions.iter().all(|one| one.mark != id)
        });
        Ok(unnamed.map(|mark| mark.found.id).collect())
    }
}
