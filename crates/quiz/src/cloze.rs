use contract::Ask;
use serde::{Deserialize, Serialize};

use crate::answers::Answers;
use crate::error::QuizError;
use crate::format::{Format, Match, within_limit};

/// A text with one gap to fill, kept as what stands before and after the gap.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "UncheckedCloze")]
pub struct Cloze {
    before: String,
    after: String,
    #[serde(flatten)]
    answers: Answers,
}

impl Cloze {
    /// The first of `accepted` is the solution. `wrong` may be empty.
    pub fn new(
        before: String,
        after: String,
        accepted: Vec<String>,
        wrong: Vec<String>,
    ) -> Result<Self, QuizError> {
        within_limit("before", &before)?;
        within_limit("after", &after)?;
        if before.trim().is_empty() && after.trim().is_empty() {
            return Err(QuizError::NoContext);
        }
        Ok(Self {
            before,
            after,
            answers: Answers::new(accepted, wrong)?,
        })
    }
}

impl Format for Cloze {
    fn ask(&self) -> Ask {
        Ask::Cloze {
            before: self.before.clone(),
            after: self.after.clone(),
        }
    }

    fn solution(&self) -> &str {
        self.answers.solution()
    }

    fn check(&self, reply: &str) -> Match {
        self.answers.check(reply, Match::Wrong)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct UncheckedCloze {
    before: String,
    after: String,
    accepted: Vec<String>,
    wrong: Vec<String>,
}

impl TryFrom<UncheckedCloze> for Cloze {
    type Error = QuizError;

    fn try_from(raw: UncheckedCloze) -> Result<Self, QuizError> {
        Self::new(raw.before, raw.after, raw.accepted, raw.wrong)
    }
}
