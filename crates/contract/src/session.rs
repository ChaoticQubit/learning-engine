use serde::{Deserialize, Serialize};

use crate::ask::{Ask, Help};
use crate::id::{AnswerId, BookId, QuestionId};
use crate::quote::Quote;
use crate::study::{Grade, Reading};
use crate::time::Timestamp;

/// One question to put to the learner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct StudyCard {
    pub question: QuestionId,
    pub book: Option<BookId>,
    pub ask: Ask,
}

/// The cards of one session.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudyCards {
    pub cards: Vec<StudyCard>,
    /// Due questions that have no card because their content cannot be read.
    pub left_out: u32,
}

/// What the learner replied. The screen makes `id`, so that sending the reply
/// twice counts once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct Reply {
    pub id: AnswerId,
    pub question: QuestionId,
    pub text: String,
    pub help: Help,
    pub taken_ms: u32,
}

/// Asks the model to rule on a saved reply, which the address names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JudgeRequest {
    pub question: QuestionId,
}

/// What the learner says when the app was unsure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct Judgement {
    pub id: AnswerId,
    pub question: QuestionId,
    /// The id of the [`Reply`] it is about. It is refused once another came.
    pub answer: AnswerId,
    pub knew: bool,
    pub taken_ms: u32,
}

/// How an answer went, what was right and where the source says so.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Verdict {
    pub grade: Grade,
    pub solution: String,
    pub quotes: Vec<Quote>,
    pub book: Option<BookId>,
    pub due: Option<Timestamp>,
    pub needs_rewrite: bool,
    /// What a model said, when it is the model that judged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading: Option<Reading>,
    /// The reply was right and given as a guess, which counts as forgotten.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub right_guess: bool,
}
