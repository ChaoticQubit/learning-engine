use async_trait::async_trait;
use contract::{BookId, HighlightId, Memory, QuestionId, Scope, Timestamp};
use gateway_store::{
    Answer, Drawn, NewJob, Part, PlacedQuestion, Question, QuestionState, StoreError, StudyStore,
};

use crate::{Fault, Faulty};

#[async_trait]
impl StudyStore for Faulty {
    async fn add_questions(
        &self,
        scope: &Scope,
        questions: &[Question],
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        let announce = self.announced(announce);
        self.real
            .add_questions(&self.scope(scope), questions, announce)
            .await
    }

    async fn question(
        &self,
        scope: &Scope,
        id: QuestionId,
    ) -> Result<Option<Question>, StoreError> {
        self.real.question(&self.scope(scope), id).await
    }

    async fn tie_mark(
        &self,
        scope: &Scope,
        question: QuestionId,
        mark: HighlightId,
    ) -> Result<bool, StoreError> {
        self.real.tie_mark(&self.scope(scope), question, mark).await
    }

    async fn questions(&self, scope: &Scope, book: BookId) -> Result<Vec<Question>, StoreError> {
        let questions = self.real.questions(&self.scope(scope), book).await?;
        Ok(self.listed(questions))
    }

    async fn question_places(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<Vec<PlacedQuestion>, StoreError> {
        self.real.question_places(&self.scope(scope), book).await
    }

    async fn set_state(
        &self,
        scope: &Scope,
        id: QuestionId,
        state: QuestionState,
    ) -> Result<(), StoreError> {
        self.real.set_state(&self.scope(scope), id, state).await
    }

    async fn due(
        &self,
        scope: &Scope,
        now: Timestamp,
        limit: u32,
    ) -> Result<Vec<Question>, StoreError> {
        let now = self.now(now);
        let due = self.real.due(&self.scope(scope), now, limit).await?;
        Ok(self.listed(due))
    }

    async fn round(
        &self,
        scope: &Scope,
        chosen: &[Part],
        now: Timestamp,
        limit: u32,
    ) -> Result<Drawn, StoreError> {
        let (scope, now) = (self.scope(scope), self.now(now));
        let drawn = self.real.round(&scope, chosen, now, limit).await?;
        Ok(Drawn {
            questions: self.listed(drawn.questions),
            ..drawn
        })
    }

    async fn memory(
        &self,
        scope: &Scope,
        question: QuestionId,
    ) -> Result<Option<Memory>, StoreError> {
        let memory = self.real.memory(&self.scope(scope), question).await?;
        Ok(self.shadow().memories.get(&question).copied().or(memory))
    }

    async fn record_answer(
        &self,
        scope: &Scope,
        answer: &Answer,
        memory: Option<Memory>,
    ) -> Result<(), StoreError> {
        self.real
            .record_answer(&self.scope(scope), answer, memory)
            .await?;
        let turned_back = memory.filter(|_| self.fault == Fault::MemoryTurnedBack);
        if let Some(memory) = turned_back {
            self.shadow().memories.insert(answer.question, memory);
        }
        Ok(())
    }

    async fn answers(
        &self,
        scope: &Scope,
        question: QuestionId,
    ) -> Result<Vec<Answer>, StoreError> {
        let answers = self.real.answers(&self.scope(scope), question).await?;
        Ok(self.listed(answers))
    }
}
