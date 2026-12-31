use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use contract::{BookId, HighlightId, Memory, QuestionId, Scope, Timestamp};
use gateway_store::{
    Answer, Drawn, NewJob, Part, PlacedQuestion, Question, QuestionState, StoreError, StudyStore,
};
use testkit::MemoryStore;

/// A store whose next change of state fails, as if the database went away.
pub(crate) struct FailingStore {
    inner: Arc<MemoryStore>,
    fail: AtomicBool,
}

impl FailingStore {
    pub(crate) fn new(inner: Arc<MemoryStore>) -> Self {
        Self {
            inner,
            fail: AtomicBool::new(true),
        }
    }
}

pub(crate) fn gone() -> StoreError {
    StoreError::Unavailable("gone".into())
}

#[async_trait]
impl StudyStore for FailingStore {
    async fn add_questions(
        &self,
        scope: &Scope,
        questions: &[Question],
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        self.inner.add_questions(scope, questions, announce).await
    }

    async fn question(
        &self,
        scope: &Scope,
        id: QuestionId,
    ) -> Result<Option<Question>, StoreError> {
        self.inner.question(scope, id).await
    }

    async fn set_state(
        &self,
        scope: &Scope,
        id: QuestionId,
        state: QuestionState,
    ) -> Result<(), StoreError> {
        if self.fail.swap(false, Ordering::SeqCst) {
            return Err(gone());
        }
        self.inner.set_state(scope, id, state).await
    }

    async fn tie_mark(
        &self,
        scope: &Scope,
        question: QuestionId,
        mark: HighlightId,
    ) -> Result<bool, StoreError> {
        self.inner.tie_mark(scope, question, mark).await
    }

    async fn questions(&self, scope: &Scope, book: BookId) -> Result<Vec<Question>, StoreError> {
        self.inner.questions(scope, book).await
    }

    async fn question_places(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<Vec<PlacedQuestion>, StoreError> {
        self.inner.question_places(scope, book).await
    }

    async fn due(
        &self,
        scope: &Scope,
        now: Timestamp,
        limit: u32,
    ) -> Result<Vec<Question>, StoreError> {
        self.inner.due(scope, now, limit).await
    }

    async fn round(
        &self,
        scope: &Scope,
        chosen: &[Part],
        now: Timestamp,
        limit: u32,
    ) -> Result<Drawn, StoreError> {
        self.inner.round(scope, chosen, now, limit).await
    }

    async fn memory(
        &self,
        scope: &Scope,
        question: QuestionId,
    ) -> Result<Option<Memory>, StoreError> {
        self.inner.memory(scope, question).await
    }

    async fn record_answer(
        &self,
        scope: &Scope,
        answer: &Answer,
        memory: Option<Memory>,
    ) -> Result<(), StoreError> {
        self.inner.record_answer(scope, answer, memory).await
    }

    async fn answers(
        &self,
        scope: &Scope,
        question: QuestionId,
    ) -> Result<Vec<Answer>, StoreError> {
        self.inner.answers(scope, question).await
    }
}
