use contract::{Ask, TypedContent};
use serde::{Deserialize, Serialize};

use crate::answers::Answers;
use crate::error::QuizError;
use crate::format::{Format, Match, filled};

/// A question answered in the learner's own words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "TypedContent")]
pub struct Typed {
    #[serde(flatten)]
    pub(crate) content: TypedContent,
}

impl Typed {
    /// The first of `accepted` is the solution. `wrong` may be empty.
    pub fn new(
        prompt: String,
        accepted: Vec<String>,
        wrong: Vec<String>,
    ) -> Result<Self, QuizError> {
        Self::try_from(TypedContent {
            prompt,
            accepted,
            wrong,
        })
    }

    fn answers(&self) -> Answers<'_> {
        Answers::new(&self.content.accepted, &self.content.wrong)
    }
}

impl Format for Typed {
    fn ask(&self) -> Ask {
        Ask::Typed {
            prompt: self.content.prompt.clone(),
        }
    }

    fn solution(&self) -> &str {
        self.answers().solution()
    }

    fn check(&self, reply: &str) -> Match {
        self.answers().check(reply, Match::Unclear)
    }
}

impl TryFrom<TypedContent> for Typed {
    type Error = QuizError;

    fn try_from(content: TypedContent) -> Result<Self, QuizError> {
        filled("prompt", &content.prompt)?;
        let typed = Self { content };
        typed.answers().validate()?;
        Ok(typed)
    }
}
