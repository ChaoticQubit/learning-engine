use contract::Ask;
use serde::{Deserialize, Serialize};
use text::{Closeness, Phrase};

use crate::error::QuizError;
use crate::format::{Format, Match, count_within, filled};

const OPTIONS: (usize, usize) = (2, 8);

/// A question answered by picking one of its options.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "UncheckedChoice")]
pub struct Choice {
    prompt: String,
    options: Vec<String>,
    right: usize,
}

impl Choice {
    /// `right` is the index of the right option, counted from 0.
    pub fn new(prompt: String, options: Vec<String>, right: usize) -> Result<Self, QuizError> {
        filled("prompt", &prompt)?;
        count_within("options", options.len(), OPTIONS)?;
        for option in &options {
            filled("options", option)?;
        }
        if holds_a_repeat(&options) {
            return Err(QuizError::RepeatedOption);
        }
        if right >= options.len() {
            return Err(QuizError::RightOutOfRange);
        }
        Ok(Self {
            prompt,
            options,
            right,
        })
    }

    fn picked(&self, reply: &str) -> Option<usize> {
        let is_number = reply.bytes().all(|byte| byte.is_ascii_digit());
        let index = reply.parse().ok().filter(|_| is_number)?;
        (index < self.options.len()).then_some(index)
    }
}

impl Format for Choice {
    fn ask(&self) -> Ask {
        Ask::Choice {
            prompt: self.prompt.clone(),
            options: self.options.clone(),
        }
    }

    fn solution(&self) -> &str {
        &self.options[self.right]
    }

    fn admit(&self, reply: &str) -> Result<(), QuizError> {
        self.picked(reply).map(drop).ok_or(QuizError::NotAnOption)
    }

    fn check(&self, reply: &str) -> Match {
        if self.picked(reply) == Some(self.right) {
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct UncheckedChoice {
    prompt: String,
    options: Vec<String>,
    right: usize,
}

impl TryFrom<UncheckedChoice> for Choice {
    type Error = QuizError;

    fn try_from(raw: UncheckedChoice) -> Result<Self, QuizError> {
        Self::new(raw.prompt, raw.options, raw.right)
    }
}
