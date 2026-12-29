use text::{Closeness, Phrase};

use crate::error::QuizError;
use crate::format::{Match, count_within, within_limit};

const ACCEPTED: (usize, usize) = (1, 20);
const WRONG: (usize, usize) = (0, 20);

/// The accepted answers, the first being the solution, and the known wrong ones.
#[derive(Clone, Copy)]
pub(crate) struct Answers<'a> {
    accepted: &'a [String],
    wrong: &'a [String],
}

impl<'a> Answers<'a> {
    pub(crate) fn new(accepted: &'a [String], wrong: &'a [String]) -> Self {
        Self { accepted, wrong }
    }

    pub(crate) fn validate(self) -> Result<(), QuizError> {
        let right = cleaned("accepted", self.accepted, ACCEPTED)?;
        let known = cleaned("wrong", self.wrong, WRONG)?;
        let is_accepted = |wrong: &Phrase| closest(right.iter(), wrong) == Closeness::Same;
        if known.iter().any(is_accepted) {
            return Err(QuizError::WrongIsAccepted);
        }
        Ok(())
    }

    pub(crate) fn solution(self) -> &'a str {
        &self.accepted[0]
    }

    /// `different` is the judgement on a reply that is close to no answer. A slip
    /// in a known wrong answer is still wrong when no accepted one is near.
    pub(crate) fn check(self, reply: &str, different: Match) -> Match {
        let reply = Phrase::new(reply);
        let of = |texts: &[String]| {
            let phrases: Vec<Phrase> = texts.iter().map(|text| Phrase::new(text)).collect();
            closest(phrases.iter(), &reply)
        };
        match (of(self.accepted), of(self.wrong)) {
            _ if reply.is_empty() => Match::Wrong,
            (_, Closeness::Same) | (Closeness::Different, Closeness::Typo) => Match::Wrong,
            (Closeness::Different, Closeness::Different) => different,
            (right, wrong) if wrong <= right => Match::Unclear,
            (Closeness::Same | Closeness::Typo, _) => Match::Right,
            _ => Match::Unclear,
        }
    }
}

fn cleaned(
    field: &'static str,
    texts: &[String],
    count: (usize, usize),
) -> Result<Vec<Phrase>, QuizError> {
    count_within(field, texts.len(), count)?;
    let clean = |text: &String| {
        within_limit(field, text)?;
        let phrase = Phrase::new(text);
        if phrase.is_empty() {
            return Err(QuizError::NoWords(field));
        }
        Ok(phrase)
    };
    texts.iter().map(clean).collect()
}

fn closest<'a>(expected: impl Iterator<Item = &'a Phrase>, typed: &Phrase) -> Closeness {
    let found = expected.map(|expected| expected.compare(typed));
    found.min().unwrap_or(Closeness::Different)
}
