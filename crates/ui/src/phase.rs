use contract::{Grade, QuestionId, Timestamp, Verdict};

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
    pub due: Option<Timestamp>,
}
