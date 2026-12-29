use contract::Grade;
use serde::Serialize;

use crate::error::QuizError;

pub(crate) const LONGEST_TEXT: usize = 2000;

/// What a screen may show before the answer. It never holds the solution, the
/// accepted answers or the known wrong ones.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "format", rename_all = "lowercase")]
pub enum Ask {
    Choice {
        prompt: String,
        options: Vec<String>,
    },
    Cloze {
        before: String,
        after: String,
    },
    Typed {
        prompt: String,
    },
}

/// Whether the learner had help with a reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Help {
    None,
    /// A hint was shown, or the learner said the reply was a guess.
    Used,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Match {
    Right,
    Wrong,
    Unclear,
}

pub(crate) trait Format {
    fn ask(&self) -> Ask;

    fn solution(&self) -> &str;

    /// Refuses a reply that only a broken client sends. It is not blank.
    fn admit(&self, _reply: &str) -> Result<(), QuizError> {
        Ok(())
    }

    fn check(&self, reply: &str) -> Match;

    fn grade(&self, reply: &str, help: Help) -> Result<Grade, QuizError> {
        within_limit("reply", reply)?;
        let found = if reply.trim().is_empty() {
            Match::Wrong
        } else {
            self.admit(reply)?;
            self.check(reply)
        };
        Ok(match (found, help) {
            (Match::Unclear, _) => Grade::Unsure,
            (Match::Right, Help::None) => Grade::Good,
            _ => Grade::Again,
        })
    }
}

pub(crate) fn within_limit(field: &'static str, text: &str) -> Result<(), QuizError> {
    if text.chars().nth(LONGEST_TEXT).is_some() {
        return Err(QuizError::TooLong(field));
    }
    Ok(())
}

pub(crate) fn filled(field: &'static str, text: &str) -> Result<(), QuizError> {
    within_limit(field, text)?;
    if text.trim().is_empty() {
        return Err(QuizError::Blank(field));
    }
    Ok(())
}

pub(crate) fn count_within(
    field: &'static str,
    found: usize,
    (min, max): (usize, usize),
) -> Result<(), QuizError> {
    if !(min..=max).contains(&found) {
        return Err(QuizError::Count { field, min, max });
    }
    Ok(())
}
