use contract::{AnswerId, Grade, Timestamp, Verdict};
use gateway_store::{Answer, Grader, Question, QuestionState};
use quiz::Quiz;
use schedule::{Recall, Review, Schedule, ScheduleError};

use crate::error::{Refusal, StudyError};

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

    pub(crate) fn is_suspended(&self) -> bool {
        self.question.state == QuestionState::Suspended
    }

    /// Whether the learner may now say how the reply `answer` went.
    pub(crate) fn may_be_judged(&self, answer: AnswerId) -> Result<(), Refusal> {
        if !self.waits_for_judgement() {
            return Err(Refusal::NotUnsure);
        }
        self.is_last_reply(answer)
            .then_some(())
            .ok_or(Refusal::NotLast)
    }

    /// Rows after a reply are judgements of it, until the next reply.
    pub(crate) fn is_last_reply(&self, answer: AnswerId) -> bool {
        let mut replies = self.answers.iter().rev();
        let last = replies.find(|one| one.grader == Grader::Exact);
        last.is_some_and(|last| last.id == answer)
    }

    /// Whether the learner may say how the last answer went: it is `Unsure`, or
    /// the app marked words of their own as `Again`, or a model ruled on it.
    fn waits_for_judgement(&self) -> bool {
        self.answers.last().is_some_and(|last| match last.grader {
            Grader::Learner => false,
            Grader::Model => true,
            Grader::Exact => match last.grade {
                Grade::Unsure => true,
                Grade::Again => self.holds_own_words(last),
                Grade::Good => false,
            },
        })
    }

    /// Whether the row at `position` is, or judges, a guess that the program
    /// could not match. Only help stores such a reply as `Again`, and the plan
    /// keeps counting that, whatever is said about it later.
    pub(crate) fn is_unmatched_guess(&self, position: usize) -> bool {
        let mut rows = self.answers[..=position].iter().rev();
        let reply = rows.find(|one| one.grader == Grader::Exact);
        reply
            .is_some_and(|reply| reply.grade == Grade::Again && self.quiz.cannot_tell(&reply.reply))
    }

    fn holds_own_words(&self, answer: &Answer) -> bool {
        !matches!(self.quiz, Quiz::Choice(_)) && !answer.reply.trim().is_empty()
    }

    /// Whether the app marked the answer at `position` as forgotten, and with
    /// that the question was worn out.
    pub(crate) fn wore_out_at(
        &self,
        schedule: &Schedule,
        position: usize,
    ) -> Result<bool, ScheduleError> {
        let answer = &self.answers[position];
        let marked = answer.grader != Grader::Learner && answer.grade == Grade::Again;
        let forgot = marked || self.is_unmatched_guess(position);
        let recall = self.recall(schedule, position)?;
        Ok(forgot && recall.is_some_and(|recall| recall.needs_rewrite()))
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

    /// What was remembered after the answer at `position`. An answer that the
    /// learner's judgement had by then taken the place of does not count, and
    /// neither does a judgement of an unmatched guess.
    pub(crate) fn recall(
        &self,
        schedule: &Schedule,
        position: usize,
    ) -> Result<Option<Recall>, ScheduleError> {
        let log = &self.answers[..=position];
        let is_judged = |index: usize| {
            let next = log.get(index + 1);
            next.is_some_and(|next| next.grader == Grader::Learner)
        };
        let stands = |(index, answer): &(usize, &Answer)| {
            if self.is_unmatched_guess(*index) {
                return answer.grader == Grader::Exact;
            }
            answer.grader == Grader::Learner || !is_judged(*index)
        };
        let review = |(_, answer): (usize, &Answer)| Review {
            grade: answer.grade,
            at: answer.at,
        };
        let reviews: Vec<Review> = log.iter().enumerate().filter(stands).map(review).collect();
        schedule.recall(&reviews)
    }

    /// Only help turns a reply that matched into `Again`, so the stored row
    /// tells a right guess by itself.
    fn was_right_guess(&self, answer: &Answer) -> bool {
        let marked = answer.grader == Grader::Exact && answer.grade == Grade::Again;
        marked && self.quiz.matches(&answer.reply)
    }

    /// The same for an answer whenever it is asked for: `recall` is that of
    /// its position, so later answers do not change it.
    pub(crate) fn verdict(&self, position: usize, recall: Option<Recall>) -> Verdict {
        let answer = &self.answers[position];
        let guess = self.is_unmatched_guess(position);
        let judged = guess && answer.grader != Grader::Exact;
        let grade = match guess {
            false => answer.grade,
            true if judged => Grade::Again,
            true => Grade::Unsure,
        };
        Verdict {
            grade,
            solution: self.quiz.solution().to_owned(),
            quotes: self.question.quotes.clone(),
            book: self.question.book,
            due: recall.map(|recall| recall.memory().due()),
            needs_rewrite: recall.is_some_and(|recall| recall.needs_rewrite()),
            reading: answer.reading.clone(),
            right_guess: self.was_right_guess(answer) || judged && answer.grade == Grade::Good,
        }
    }
}
