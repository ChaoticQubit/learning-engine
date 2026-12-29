use std::sync::Arc;

use contract::{Grade, Judgement, QuestionId, Reply, Scope, StudyCards, Timestamp, Verdict};
use gateway_store::{Answer, Grader, QuestionState, StudyStore};
use schedule::Schedule;

use crate::asked::Asked;
use crate::cards::cards_of;
use crate::error::{Refusal, StudyError};

const MOST_CARDS: u32 = 200;

/// Asks what is due and grades the answers. It reads no clock.
pub struct Study {
    store: Arc<dyn StudyStore>,
    schedule: Schedule,
}

impl Study {
    pub fn new(store: Arc<dyn StudyStore>) -> Self {
        Self {
            store,
            schedule: Schedule::new(),
        }
    }

    /// At most `limit` due questions, in the order of the store. Those that
    /// cannot be read take no place, so they never block the ones after them.
    pub async fn cards(
        &self,
        scope: &Scope,
        now: Timestamp,
        limit: u32,
    ) -> Result<StudyCards, StudyError> {
        if !(1..=MOST_CARDS).contains(&limit) {
            return Err(Refusal::Limit.into());
        }
        let mut wanted = limit;
        loop {
            let due = self.store.due(scope, now, wanted).await?;
            let is_all = due.len() < wanted as usize;
            let mut found = cards_of(due);
            if is_all || found.cards.len() >= limit as usize {
                found.cards.truncate(limit as usize);
                return Ok(found);
            }
            wanted = limit.saturating_add(found.left_out);
        }
    }

    pub async fn answer(
        &self,
        scope: &Scope,
        now: Timestamp,
        reply: &Reply,
    ) -> Result<Verdict, StudyError> {
        let asked = self.asked(scope, reply.question).await?;
        let grade = asked.quiz.grade(&reply.text, reply.help);
        let offered = Answer {
            id: reply.id,
            question: reply.question,
            concept: None,
            reply: reply.text.clone(),
            grade: grade.map_err(Refusal::Reply)?,
            grader: Grader::Exact,
            taken_ms: reply.taken_ms,
            at: asked.time_of_next(now),
        };
        self.settle(scope, asked, offered).await
    }

    /// What the learner says after an `Unsure` verdict.
    pub async fn judge(
        &self,
        scope: &Scope,
        now: Timestamp,
        said: &Judgement,
    ) -> Result<Verdict, StudyError> {
        let asked = self.asked(scope, said.question).await?;
        if asked.position(said.id).is_none() && !asked.waits_for_judgement() {
            return Err(Refusal::NotUnsure.into());
        }
        let offered = Answer {
            id: said.id,
            question: said.question,
            concept: None,
            reply: String::new(),
            grade: if said.knew { Grade::Good } else { Grade::Again },
            grader: Grader::Learner,
            taken_ms: said.taken_ms,
            at: asked.time_of_next(now),
        };
        self.settle(scope, asked, offered).await
    }

    async fn asked(&self, scope: &Scope, id: QuestionId) -> Result<Asked, StudyError> {
        let question = self.store.question(scope, id).await?;
        let question = question.ok_or(StudyError::NotFound)?;
        let answers = self.store.answers(scope, id).await?;
        Asked::new(question, answers)
    }

    /// Saves `offered` unless it is a repeat, and gives its verdict.
    async fn settle(
        &self,
        scope: &Scope,
        mut asked: Asked,
        offered: Answer,
    ) -> Result<Verdict, StudyError> {
        let position = match asked.position(offered.id) {
            Some(position) => repeated(&asked.answers[position], offered).map(|()| position)?,
            None => self.record(scope, &mut asked, offered).await?,
        };
        let recall = asked.recall(&self.schedule, position)?;
        let worn_out = recall.is_some_and(|recall| recall.needs_rewrite());
        let forgotten = asked.answers[position].grade == Grade::Again;
        let is_last = position + 1 == asked.answers.len();
        if worn_out && forgotten && is_last && asked.is_active() {
            self.suspend(scope, asked.question.id).await?;
        }
        Ok(asked.verdict(position, recall))
    }

    /// Adds `offered` to the log with the memory that follows from it, and
    /// returns its position. `Unsure` leaves the memory as it was.
    async fn record(
        &self,
        scope: &Scope,
        asked: &mut Asked,
        offered: Answer,
    ) -> Result<usize, StudyError> {
        if !asked.is_active() {
            return Err(Refusal::NotActive.into());
        }
        let position = asked.answers.len();
        asked.answers.push(offered);
        let answer = &asked.answers[position];
        let recall = asked.recall(&self.schedule, position)?;
        let memory = recall.filter(|_| answer.grade != Grade::Unsure);
        let memory = memory.map(|recall| recall.memory());
        self.store.record_answer(scope, answer, memory).await?;
        Ok(position)
    }

    async fn suspend(&self, scope: &Scope, question: QuestionId) -> Result<(), StudyError> {
        let state = QuestionState::Suspended;
        self.store.set_state(scope, question, state).await?;
        Ok(())
    }
}

/// Refuses an id that comes back with other content. The time is not content.
fn repeated(stored: &Answer, offered: Answer) -> Result<(), Refusal> {
    let offered = Answer {
        at: stored.at,
        ..offered
    };
    if offered == *stored {
        Ok(())
    } else {
        Err(Refusal::IdInUse)
    }
}
