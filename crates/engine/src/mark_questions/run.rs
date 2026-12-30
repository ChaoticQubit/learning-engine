use std::time::Duration;

use contract::{BookId, HighlightId, JobId, QuestionId, Scope, Timestamp};
use feature_questions::Questions;
use gateway_store::{Claim, QuestionState, StoreError, Taken, Wanted, unless_lost};
use tokio::time::sleep;
use uuid::Uuid;

use super::held::{Halt, Held};
use super::job::{Input, kind, new_job, read};
use super::one::Written;
use super::writer::MarkWriter;
use crate::{EngineError, Ran};

/// How long after a failure, or after the model was gone, it is tried again.
const RETRY_MILLIS: i64 = 30 * 1000;
/// How often it is looked whether the learner is still being served.
const LEARNER_FIRST: Duration = Duration::from_millis(250);

impl MarkWriter {
    /// Takes the next book that waits and writes the questions of its marks.
    /// Without the model it is put off, so that this costs no attempt.
    pub async fn write_next(&self) -> Result<Ran, EngineError> {
        if self.is_held_back().await? {
            return Ok(Ran::Nothing);
        }
        let wanted = Wanted {
            events: false,
            kinds: vec![kind()],
        };
        let now = self.clock.now();
        let until = Held::claimed_until(now);
        match self.store.take(&wanted, now, until).await? {
            Some(taken) => Ok(self.run(taken).await?),
            None => Ok(Ran::Nothing),
        }
    }

    async fn run(&self, taken: Taken) -> Result<Ran, StoreError> {
        let claim = taken.claim;
        let Some((input, progress)) = read(&taken.job) else {
            return self
                .failed(claim, "the job cannot be read".to_owned())
                .await;
        };
        let mut held = Held {
            jobs: self.store.clone(),
            clock: self.clock.clone(),
            claim,
            scope: taken.job.scope,
            progress,
        };
        if !self.drafts.model_is_there().await {
            let why = "the model is not there".to_owned();
            return self.put_off(held, input, why).await;
        }
        let halt = match self.go_on(&mut held, input.book).await {
            Ok(()) => return self.finished(claim, Ran::Done).await,
            Err(halt) => halt,
        };
        match halt {
            Halt::Lost => Ok(Ran::Lost),
            Halt::Gone => self.finished(claim, Ran::Done).await,
            Halt::ModelGone(why) => self.put_off(held, input, why).await,
            Halt::Failed(why) => self.failed(claim, why).await,
        }
    }

    async fn go_on(&self, held: &mut Held, book: BookId) -> Result<(), Halt> {
        held.progress.note = None;
        held.save().await?;
        while let Some(mark) = held.progress.next() {
            self.learner_first(held).await?;
            let written = tokio::select! {
                written = self.one(&held.scope, book, mark) => written?,
                halt = held.keep() => return Err(halt),
            };
            match written {
                Written::Questions(made) => {
                    held.save().await?;
                    self.save_marked(&held.scope, book, mark, made).await?;
                    held.progress.settle();
                }
                Written::Without { why, repeats } => {
                    match self.tied(held, book, mark, &repeats).await? {
                        true => held.progress.settle(),
                        false => held.progress.none(mark, why),
                    }
                }
                Written::Skipped => held.progress.settle(),
            }
            held.save().await?;
        }
        Ok(())
    }

    /// Waits for as long as the learner asks for questions or has an answer
    /// ruled on.
    async fn learner_first(&self, held: &mut Held) -> Result<(), Halt> {
        let scope = held.scope;
        while self.drafts.is_asked(scope) || self.rulings.is_taken(scope) {
            held.progress.waiting = true;
            held.save().await?;
            sleep(LEARNER_FIRST).await;
        }
        held.progress.waiting = false;
        held.save().await
    }

    /// Saves the questions unless the mark was removed while they were written.
    async fn save_marked(
        &self,
        scope: &Scope,
        book: BookId,
        mark: HighlightId,
        made: Vec<contract::NewQuestion>,
    ) -> Result<(), Halt> {
        if self.waiting(scope, book, mark).await?.is_none() {
            return Ok(());
        }
        let questions = Questions::new(self.store.clone());
        let saved = questions.add_marked(scope, mark, made).await;
        saved.map_err(|why| Halt::Failed(EngineError::from(why).message))
    }

    /// Ties the mark, in its last try, to the first of `repeats` that is
    /// active and names no mark. Says whether it did.
    async fn tied(
        &self,
        held: &Held,
        book: BookId,
        mark: HighlightId,
        repeats: &[QuestionId],
    ) -> Result<bool, Halt> {
        if !held.progress.is_second_try() || repeats.is_empty() {
            return Ok(false);
        }
        held.save().await?;
        if self.waiting(&held.scope, book, mark).await?.is_none() {
            return Ok(false);
        }
        let questions = self.store.questions(&held.scope, book).await?;
        let active = |id: &QuestionId| {
            let mut found = questions.iter().filter(|one| one.id == *id);
            found.any(|one| one.state == QuestionState::Active)
        };
        for &id in repeats.iter().filter(|&id| active(id)) {
            if self.store.tie_mark(&held.scope, id, mark).await? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Ends the job and saves it anew for later, which counts no attempt.
    async fn put_off(&self, held: Held, input: Input, why: String) -> Result<Ran, StoreError> {
        let mut start = held.progress;
        start.note = Some(why);
        start.waiting = false;
        let next = Input {
            book: input.book,
            run: input.run + 1,
            start,
        };
        let id = JobId::from_uuid(Uuid::new_v4());
        self.held_back.keep(held.scope, next.book);
        let next = new_job(&next, id, self.later());
        let ending = self.store.finish(held.claim, &[next]).await;
        unless_lost(ending, Ran::Nothing, Ran::Lost)
    }

    fn later(&self) -> Timestamp {
        Timestamp::from_millis(self.clock.now().as_millis() + RETRY_MILLIS)
    }

    async fn finished(&self, claim: Claim, ran: Ran) -> Result<Ran, StoreError> {
        unless_lost(self.store.finish(claim, &[]).await, ran, Ran::Lost)
    }

    async fn failed(&self, claim: Claim, why: String) -> Result<Ran, StoreError> {
        let ending = self.store.fail(claim, &why, self.later()).await;
        unless_lost(ending, Ran::Failed(why), Ran::Lost)
    }
}
