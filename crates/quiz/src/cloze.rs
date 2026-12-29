use contract::{Ask, ClozeContent};
use serde::{Deserialize, Serialize};

use crate::answers::Answers;
use crate::error::QuizError;
use crate::format::{Format, Match, within_limit};

/// A text with one gap to fill, kept as what stands before and after the gap.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "ClozeContent")]
pub struct Cloze {
    #[serde(flatten)]
    pub(crate) content: ClozeContent,
}

impl Cloze {
    /// The first of `accepted` is the solution. `wrong` may be empty.
    pub fn new(
        before: String,
        after: String,
        accepted: Vec<String>,
        wrong: Vec<String>,
    ) -> Result<Self, QuizError> {
        Self::try_from(ClozeContent {
            before,
            after,
            accepted,
            wrong,
        })
    }

    fn answers(&self) -> Answers<'_> {
        Answers::new(&self.content.accepted, &self.content.wrong)
    }
}

impl Format for Cloze {
    fn ask(&self) -> Ask {
        Ask::Cloze {
            before: self.content.before.clone(),
            after: self.content.after.clone(),
        }
    }

    fn solution(&self) -> &str {
        self.answers().solution()
    }

    fn check(&self, reply: &str) -> Match {
        self.answers().check(reply, Match::Wrong)
    }
}

impl TryFrom<ClozeContent> for Cloze {
    type Error = QuizError;

    fn try_from(content: ClozeContent) -> Result<Self, QuizError> {
        within_limit("before", &content.before)?;
        within_limit("after", &content.after)?;
        if content.before.trim().is_empty() && content.after.trim().is_empty() {
            return Err(QuizError::NoContext);
        }
        let cloze = Self { content };
        cloze.answers().validate()?;
        Ok(cloze)
    }
}
