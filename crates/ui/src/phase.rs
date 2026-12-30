use contract::{Grade, QuestionId, Ruling, Timestamp, Verdict};

use crate::error::BackendError;
use crate::pending::Pending;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    Asking,
    Sending(Pending),
    Failed(Pending, BackendError),
    /// Waiting for the learner's own judgement.
    Unsure(Verdict),
    Shown(Verdict),
    Done,
}

/// How one card ended. `grade` is `None` for a card that does not count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub question: QuestionId,
    pub grade: Option<Grade>,
    /// The AI found part of the answer, which the plan counts as not known.
    pub partly: bool,
    /// The reply was right and given as a guess.
    pub guessed: bool,
    pub due: Option<Timestamp>,
}

impl Outcome {
    /// What `question` ended as; without a `verdict` it does not count.
    pub(crate) fn of(question: QuestionId, verdict: Option<&Verdict>) -> Self {
        let reading = verdict.and_then(|verdict| verdict.reading.as_ref());
        Self {
            question,
            grade: verdict.map(|verdict| verdict.grade),
            partly: reading.is_some_and(|reading| reading.ruling == Ruling::Partly),
            guessed: verdict.is_some_and(|verdict| verdict.right_guess),
            due: verdict.and_then(|verdict| verdict.due),
        }
    }
}
