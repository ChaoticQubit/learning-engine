use std::fmt;

use gateway_store::StoreError;
use quiz::QuizError;

/// Why a call on questions did nothing or could not finish. No message holds
/// text of a question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuestionsError {
    NotFound,
    Refused(Refusal),
    BadContent(QuizError),
    Storage(StoreError),
}

/// The rule a call broke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    TooManyQuotes,
    BlankQuote,
    /// A rejected question stays rejected.
    Rejected,
    /// A replacement needs an id of its own.
    SameId,
    /// The id is in use for another question.
    IdInUse,
}

impl fmt::Display for QuestionsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("no such question"),
            Self::Refused(reason) => reason.fmt(f),
            Self::BadContent(error) => error.fmt(f),
            Self::Storage(error) => error.fmt(f),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooManyQuotes => "a question has at most 5 quotes",
            Self::BlankQuote => "a quote has no text",
            Self::Rejected => "a rejected question cannot be accepted",
            Self::SameId => "a replacement needs a new id",
            Self::IdInUse => "the id is in use for another question",
        })
    }
}

impl std::error::Error for QuestionsError {}

impl From<StoreError> for QuestionsError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::NotFound => Self::NotFound,
            StoreError::Duplicate => Self::Refused(Refusal::IdInUse),
            other => Self::Storage(other),
        }
    }
}

impl From<QuizError> for QuestionsError {
    fn from(error: QuizError) -> Self {
        Self::BadContent(error)
    }
}
