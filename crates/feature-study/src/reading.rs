use contract::{AnswerId, Ask, Grade, QuestionId, Reading, Scope, Timestamp, Verdict};
use gateway_store::{Answer, Grader};

use crate::asked::Asked;
use crate::error::{Refusal, StudyError};
use crate::study::Study;

/// What a model needs to rule on a reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnWords {
    pub question: String,
    pub solution: String,
    /// The words of the book that prove the solution; empty when there are none.
    pub sentence: String,
    pub reply: String,
}

/// Whether a model still has to be asked about a reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToRead {
    /// It has ruled already, and this is its verdict.
    Judged(Verdict),
    Ask(OwnWords),
}

/// A model's ruling on the reply `answer`, to be saved as the row `id`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ruled {
    pub question: QuestionId,
    pub answer: AnswerId,
    pub id: AnswerId,
    pub reading: Reading,
}

impl Study {
    /// Only the last reply, in own words and `Unsure` or an unmatched guess,
    /// is there to be ruled on.
    pub async fn to_read(
        &self,
        scope: &Scope,
        question: QuestionId,
        answer: AnswerId,
    ) -> Result<ToRead, StudyError> {
        let asked = self.asked(scope, question).await?;
        self.open_to_a_model(&asked, answer)
    }

    /// Saves the ruling, unless there is one already, which then stands.
    pub async fn rule(
        &self,
        scope: &Scope,
        now: Timestamp,
        ruled: Ruled,
    ) -> Result<Verdict, StudyError> {
        let asked = self.asked(scope, ruled.question).await?;
        if let ToRead::Judged(verdict) = self.open_to_a_model(&asked, ruled.answer)? {
            return Ok(verdict);
        }
        let offered = Answer {
            id: ruled.id,
            question: ruled.question,
            concept: None,
            reply: String::new(),
            grade: ruled.reading.ruling.grade(),
            grader: Grader::Model,
            taken_ms: 0,
            at: asked.time_of_next(now),
            reading: Some(ruled.reading),
        };
        self.settle(scope, asked, offered).await
    }

    fn open_to_a_model(&self, asked: &Asked, answer: AnswerId) -> Result<ToRead, StudyError> {
        let position = asked.position(answer).ok_or(StudyError::NotFound)?;
        let after = position + 1;
        let next = asked.answers.get(after).map(|next| next.grader);
        if next == Some(Grader::Model) {
            let recall = asked.recall(&self.schedule, after)?;
            return Ok(ToRead::Judged(asked.verdict(after, recall)));
        }
        if !asked.is_last_reply(answer) {
            return Err(Refusal::NotLast.into());
        }
        let reply = &asked.answers[position];
        let Ask::Typed { prompt } = asked.quiz.ask() else {
            return Err(Refusal::NotUnsure.into());
        };
        let guess = asked.is_unmatched_guess(position);
        if (reply.grade != Grade::Unsure && !guess) || next.is_some() {
            return Err(Refusal::NotUnsure.into());
        }
        let set_aside_by_it = guess && asked.wore_out_at(&self.schedule, position)?;
        if !asked.is_active() && !set_aside_by_it {
            return Err(Refusal::NotActive.into());
        }
        let quotes = asked.question.quotes.iter();
        let sentences: Vec<&str> = quotes.map(|quote| quote.text.as_str()).collect();
        Ok(ToRead::Ask(OwnWords {
            question: prompt,
            solution: asked.quiz.solution().to_owned(),
            sentence: sentences.join(" "),
            reply: reply.reply.clone(),
        }))
    }
}
