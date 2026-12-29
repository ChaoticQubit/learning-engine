use std::fmt;

use gateway_store::StoreError;
use quiz::QuizError;
use schedule::ScheduleError;

/// Why a study call was refused. No message repeats a question or a reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StudyError {
    NotFound,
    Refused(Refusal),
    BadQuestion(QuizError),
    Storage(StoreError),
}

/// What made a call one that cannot be carried out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The number of cards asked for is not 1 to 200.
    Limit,
    NotActive,
    /// The last answer is neither `Unsure` nor one the learner may overrule.
    NotUnsure,
    /// Another answer to the question came after the one spoken of.
    NotLast,
    /// The id of the answer is already in use for something else.
    IdInUse,
    Reply(QuizError),
    /// No next review can be planned at this time.
    Schedule(ScheduleError),
}

impl fmt::Display for StudyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("not found"),
            Self::Refused(why) => why.fmt(f),
            Self::BadQuestion(why) => write!(f, "the question cannot be read: {why}"),
            Self::Storage(why) => why.fmt(f),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Limit => f.write_str("the number of cards is not 1 to 200"),
            Self::NotActive => f.write_str("the question is not being asked"),
            Self::NotUnsure => f.write_str("the last answer is not waiting for a judgement"),
            Self::NotLast => f.write_str("another answer to the question came after this one"),
            Self::IdInUse => f.write_str("the id of the answer is already in use"),
            Self::Reply(why) => why.fmt(f),
            Self::Schedule(why) => why.fmt(f),
        }
    }
}

impl std::error::Error for StudyError {}

impl From<Refusal> for StudyError {
    fn from(why: Refusal) -> Self {
        Self::Refused(why)
    }
}

impl From<StoreError> for StudyError {
    /// `Duplicate` can only be the id of an answer, the one thing saved here.
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::NotFound => Self::NotFound,
            StoreError::Duplicate => Refusal::IdInUse.into(),
            other => Self::Storage(other),
        }
    }
}

impl From<ScheduleError> for StudyError {
    fn from(error: ScheduleError) -> Self {
        Refusal::Schedule(error).into()
    }
}
