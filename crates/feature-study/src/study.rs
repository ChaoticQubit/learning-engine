use std::sync::Arc;

use contract::{Grade, Judgement, QuestionId, Reply, Round, Scope, StudyCards, Timestamp, Verdict};
use gateway_store::{Answer, Grader, Part, QuestionState, StudyStore};
use schedule::Schedule;

use crate::asked::Asked;
use crate::cards::cards_of;
use crate::error::{Refusal, StudyError};

const MOST_CARDS: u32 = 200;

/// Asks what is due and grades the answers. It reads no clock.
pub struct Study {
    pub(crate) store: Arc<dyn StudyStore>,
    pub(crate) schedule: Schedule,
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
        let round = self.round(scope, now, &[], limit).await?;
        Ok(StudyCards {
            cards: round.cards,
            left_out: round.left_out,
        })
    }

    /// At most `limit` questions of `chosen`, those that are due first and
    /// then the weakest. With nothing chosen only what is due comes.
    pub async fn round(
        &self,
        scope: &Scope,
        now: Timestamp,
        chosen: &[Part],
        limit: u32,
    ) -> Result<Round, StudyError> {
        if !(1..=MOST_CARDS).contains(&limit) {
            return Err(Refusal::Limit.into());
        }
        let mut wanted = limit;
        loop {
            let drawn = self.store.round(scope, chosen, now, wanted).await?;
            let is_all = drawn.questions.len() < wanted as usize;
            let mut found = cards_of(drawn.questions);
            if is_all || found.cards.len() >= limit as usize {
                found.cards.truncate(limit as usize);
                return Ok(Round {
                    cards: found.cards,
                    left_out: found.left_out,
                    total: drawn.total,
                    due: drawn.due,
                });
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
            reading: None,
        };
        self.settle(scope, asked, offered).await
    }

    /// What the learner says after an `Unsure` verdict, or to overrule an `Again`
    /// that the app gave. It then counts instead of that answer.
    pub async fn judge(
        &self,
        scope: &Scope,
        now: Timestamp,
        said: &Judgement,
    ) -> Result<Verdict, StudyError> {
        let asked = self.asked(scope, said.question).await?;
        if asked.position(said.id).is_none() {
            asked.may_be_judged(said.answer)?;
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
            reading: None,
        };
        self.settle(scope, asked, offered).await
    }

    pub(crate) async fn asked(&self, scope: &Scope, id: QuestionId) -> Result<Asked, StudyError> {
        let question = self.store.question(scope, id).await?;
        let question = question.ok_or(StudyError::NotFound)?;
        let answers = self.store.answers(scope, id).await?;
        Asked::new(question, answers)
    }

    /// Saves `offered` unless it is a repeat, and gives its verdict.
    pub(crate) async fn settle(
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
        self.place(scope, &asked, position, worn_out).await?;
        Ok(asked.verdict(position, recall))
    }

    /// Sets the question aside when its last answer wore it out, and takes it
    /// back when a judgement undid the answer that had done so. A repeat does
    /// the same, in case the first try could not.
    async fn place(
        &self,
        scope: &Scope,
        asked: &Asked,
        position: usize,
        worn_out: bool,
    ) -> Result<(), StudyError> {
        if position + 1 != asked.answers.len() {
            return Ok(());
        }
        let answer = &asked.answers[position];
        let forgot = answer.grade == Grade::Again || asked.is_unmatched_guess(position);
        let state = if worn_out && forgot && asked.is_active() {
            QuestionState::Suspended
        } else if !worn_out && self.overrules_the_wear(asked, position)? {
            QuestionState::Active
        } else {
            return Ok(());
        };
        let question = asked.question.id;
        self.store.set_state(scope, question, state).await?;
        Ok(())
    }

    /// Whether the learner spoke at `position` about a question that the answer
    /// before had worn out and so set aside.
    fn overrules_the_wear(&self, asked: &Asked, position: usize) -> Result<bool, StudyError> {
        let judged = asked.answers[position].grader == Grader::Learner;
        let Some(before) = position.checked_sub(1).filter(|_| judged) else {
            return Ok(false);
        };
        Ok(asked.is_suspended() && asked.wore_out_at(&self.schedule, before)?)
    }

    /// Adds `offered` to the log with the memory that follows from it, and
    /// returns its position. `Unsure` leaves the memory as it was.
    async fn record(
        &self,
        scope: &Scope,
        asked: &mut Asked,
        offered: Answer,
    ) -> Result<usize, StudyError> {
        if !asked.is_active() && !self.may_still_judge(asked, &offered)? {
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

    /// A judgement or a ruling is taken for a question that the last answer
    /// set aside.
    fn may_still_judge(&self, asked: &Asked, offered: &Answer) -> Result<bool, StudyError> {
        let last = asked.answers.len().checked_sub(1);
        let judges = offered.grader != Grader::Exact && asked.is_suspended();
        let Some(last) = last.filter(|_| judges) else {
            return Ok(false);
        };
        Ok(asked.wore_out_at(&self.schedule, last)?)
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
