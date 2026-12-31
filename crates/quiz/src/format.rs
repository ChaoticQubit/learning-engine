use contract::{Ask, Grade, Help};

use crate::error::QuizError;

const LONGEST_TEXT: usize = 2000;
/// An answer is compared word by word with every reply, so it is kept short.
const LONGEST_ANSWER: usize = 200;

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

    /// A blank reply is wrong without being looked at.
    fn found(&self, reply: &str) -> Result<Match, QuizError> {
        within_limit("reply", reply)?;
        if reply.trim().is_empty() {
            return Ok(Match::Wrong);
        }
        self.admit(reply)?;
        Ok(self.check(reply))
    }

    fn matches(&self, reply: &str) -> bool {
        self.found(reply).is_ok_and(|found| found == Match::Right)
    }

    /// Whether the program can say neither that `reply` is right nor wrong.
    fn cannot_tell(&self, reply: &str) -> bool {
        self.found(reply).is_ok_and(|found| found == Match::Unclear)
    }

    fn grade(&self, reply: &str, help: Help) -> Result<Grade, QuizError> {
        Ok(match (self.found(reply)?, help) {
            (Match::Unclear, Help::None) => Grade::Unsure,
            (Match::Right, Help::None) => Grade::Good,
            _ => Grade::Again,
        })
    }
}

pub(crate) fn within_limit(field: &'static str, text: &str) -> Result<(), QuizError> {
    no_longer_than(LONGEST_TEXT, field, text)
}

pub(crate) fn within_answer_limit(field: &'static str, text: &str) -> Result<(), QuizError> {
    no_longer_than(LONGEST_ANSWER, field, text)
}

fn no_longer_than(max: usize, field: &'static str, text: &str) -> Result<(), QuizError> {
    if text.chars().nth(max).is_some() {
        return Err(QuizError::TooLong(field, max));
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
