use contract::Ask;
use serde::{Deserialize, Serialize};

use crate::answers::Answers;
use crate::error::QuizError;
use crate::format::{Format, Match, filled};

/// A question answered in the learner's own words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "UncheckedTyped")]
pub struct Typed {
    prompt: String,
    #[serde(flatten)]
    answers: Answers,
}

impl Typed {
    /// The first of `accepted` is the solution. `wrong` may be empty.
    pub fn new(
        prompt: String,
        accepted: Vec<String>,
        wrong: Vec<String>,
    ) -> Result<Self, QuizError> {
        filled("prompt", &prompt)?;
        Ok(Self {
            prompt,
            answers: Answers::new(accepted, wrong)?,
        })
    }
}

impl Format for Typed {
    fn ask(&self) -> Ask {
        Ask::Typed {
            prompt: self.prompt.clone(),
        }
    }

    fn solution(&self) -> &str {
        self.answers.solution()
    }

    fn check(&self, reply: &str) -> Match {
        self.answers.check(reply, Match::Unclear)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct UncheckedTyped {
    prompt: String,
    accepted: Vec<String>,
    wrong: Vec<String>,
}

impl TryFrom<UncheckedTyped> for Typed {
    type Error = QuizError;

    fn try_from(raw: UncheckedTyped) -> Result<Self, QuizError> {
        Self::new(raw.prompt, raw.accepted, raw.wrong)
    }
}
