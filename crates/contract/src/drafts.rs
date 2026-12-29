use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::ErrorBody;
use crate::question::NewQuestion;
use crate::quote::{CharRange, PageIndex};

const MOST: u8 = 5;

/// A kind of question a model can be asked for. `Blank` becomes a cloze.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QuestionKind {
    Typed,
    Blank,
    Choice,
}

/// Why a wish for questions was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WantedError {
    NoKind,
    Repeated,
    Count,
}

impl fmt::Display for WantedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoKind => "no kind of question is named",
            Self::Repeated => "a kind of question is named twice",
            Self::Count => "the number of questions is not 1 to 5",
        })
    }
}

impl std::error::Error for WantedError {}

/// Which kinds of question are wanted, and how many in all: 1 to 5.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "UncheckedWanted")]
pub struct Wanted {
    kinds: Vec<QuestionKind>,
    count: u8,
}

impl Wanted {
    pub fn new(kinds: Vec<QuestionKind>, count: u8) -> Result<Self, WantedError> {
        if kinds.is_empty() {
            return Err(WantedError::NoKind);
        }
        let repeated = |(at, kind): (usize, &QuestionKind)| kinds[..at].contains(kind);
        if kinds.iter().enumerate().any(repeated) {
            return Err(WantedError::Repeated);
        }
        if !(1..=MOST).contains(&count) {
            return Err(WantedError::Count);
        }
        Ok(Self { kinds, count })
    }

    pub fn kinds(&self) -> &[QuestionKind] {
        &self.kinds
    }

    pub fn count(&self) -> u8 {
        self.count
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UncheckedWanted {
    kinds: Vec<QuestionKind>,
    count: u8,
}

impl TryFrom<UncheckedWanted> for Wanted {
    type Error = WantedError;

    fn try_from(raw: UncheckedWanted) -> Result<Self, WantedError> {
        Self::new(raw.kinds, raw.count)
    }
}

/// The passage to ask about, as a page and a range of its text, and the wish.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DraftsRequest {
    pub page: PageIndex,
    pub range: CharRange,
    pub wanted: Wanted,
}

/// Proposed questions, none of them saved. Empty when no good one was found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftQuestions {
    pub questions: Vec<NewQuestion>,
}

/// One line of the answer to a wish whose questions are read as they come.
/// The last line is `End`, or `Error` when the writing stopped early.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DraftLine {
    Question(NewQuestion),
    End { made: u8 },
    Error(ErrorBody),
}

/// Whether a model is there to propose questions now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelState {
    pub ready: bool,
}
