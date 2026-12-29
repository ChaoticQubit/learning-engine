use contract::{Ask, ChoiceContent};
use serde::{Deserialize, Serialize};
use text::{Closeness, Phrase};

use crate::error::QuizError;
use crate::format::{Format, Match, count_within, filled};

const OPTIONS: (usize, usize) = (2, 8);

/// A question answered by picking one of its options.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "ChoiceContent")]
pub struct Choice {
    #[serde(flatten)]
    pub(crate) content: ChoiceContent,
}

impl Choice {
    /// `right` is the index of the right option, counted from 0.
    pub fn new(prompt: String, options: Vec<String>, right: usize) -> Result<Self, QuizError> {
        Self::try_from(ChoiceContent {
            prompt,
            options,
            right,
        })
    }

    fn picked(&self, reply: &str) -> Option<usize> {
        let is_number = reply.bytes().all(|byte| byte.is_ascii_digit());
        let index = reply.parse().ok().filter(|_| is_number)?;
        (index < self.content.options.len()).then_some(index)
    }
}

impl Format for Choice {
    fn ask(&self) -> Ask {
        Ask::Choice {
            prompt: self.content.prompt.clone(),
            options: self.content.options.clone(),
        }
    }

    fn solution(&self) -> &str {
        &self.content.options[self.content.right]
    }

    fn admit(&self, reply: &str) -> Result<(), QuizError> {
        self.picked(reply).map(drop).ok_or(QuizError::NotAnOption)
    }

    fn check(&self, reply: &str) -> Match {
        if self.picked(reply) == Some(self.content.right) {
            Match::Right
        } else {
            Match::Wrong
        }
    }
}

fn holds_a_repeat(options: &[String]) -> bool {
    let phrases: Vec<Phrase> = options.iter().map(|option| Phrase::new(option)).collect();
    let mut rest = phrases.as_slice();
    while let Some((first, others)) = rest.split_first() {
        if others
            .iter()
            .any(|other| first.compare(other) == Closeness::Same)
        {
            return true;
        }
        rest = others;
    }
    false
}

impl TryFrom<ChoiceContent> for Choice {
    type Error = QuizError;

    fn try_from(content: ChoiceContent) -> Result<Self, QuizError> {
        filled("prompt", &content.prompt)?;
        count_within("options", content.options.len(), OPTIONS)?;
        for option in &content.options {
            filled("options", option)?;
        }
        if holds_a_repeat(&content.options) {
            return Err(QuizError::RepeatedOption);
        }
        if content.right >= content.options.len() {
            return Err(QuizError::RightOutOfRange);
        }
        Ok(Self { content })
    }
}
