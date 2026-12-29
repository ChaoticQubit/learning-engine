use contract::{AnswerId, Grade, Timestamp, Verdict};
use gateway_store::{Answer, Question, QuestionState};
use quiz::Quiz;
use schedule::{Recall, Review, Schedule, ScheduleError};

use crate::error::StudyError;

/// One stored question and the answers it has had, oldest first.
pub(crate) struct Asked {
    pub(crate) question: Question,
    pub(crate) quiz: Quiz,
    pub(crate) answers: Vec<Answer>,
}

impl Asked {
    pub(crate) fn new(question: Question, answers: Vec<Answer>) -> Result<Self, StudyError> {
        let quiz = Quiz::read(&question.format, &question.content);
        Ok(Self {
            quiz: quiz.map_err(StudyError::BadQuestion)?,
            question,
            answers,
        })
    }

    pub(crate) fn position(&self, id: AnswerId) -> Option<usize> {
        self.answers.iter().position(|answer| answer.id == id)
    }

    pub(crate) fn is_active(&self) -> bool {
        self.question.state == QuestionState::Active
    }

    pub(crate) fn waits_for_judgement(&self) -> bool {
        let last = self.answers.last();
        last.is_some_and(|answer| answer.grade == Grade::Unsure)
    }

    /// `now`, or just after the last answer when the clock was set back. Equal
    /// times would leave the order of two answers to their ids.
    pub(crate) fn time_of_next(&self, now: Timestamp) -> Timestamp {
        let after_last = self.answers.last().map(|last| {
            let millis = last.at.as_millis().saturating_add(1);
            Timestamp::from_millis(millis)
        });
        after_last.map_or(now, |earliest| now.max(earliest))
    }

    /// What was remembered after the answer at `position`.
    pub(crate) fn recall(
        &self,
        schedule: &Schedule,
        position: usize,
    ) -> Result<Option<Recall>, ScheduleError> {
        let review = |answer: &Answer| Review {
            grade: answer.grade,
            at: answer.at,
        };
        let reviews: Vec<Review> = self.answers[..=position].iter().map(review).collect();
        schedule.recall(&reviews)
    }

    /// The same for an answer whenever it is asked for: `recall` is that of
    /// its position, so later answers do not change it.
    pub(crate) fn verdict(&self, position: usize, recall: Option<Recall>) -> Verdict {
        Verdict {
            grade: self.answers[position].grade,
            solution: self.quiz.solution().to_owned(),
            quotes: self.question.quotes.clone(),
            book: self.question.book,
            due: recall.map(|recall| recall.memory().due()),
            needs_rewrite: recall.is_some_and(|recall| recall.needs_rewrite()),
        }
    }
}
