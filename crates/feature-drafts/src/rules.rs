use quiz::QuizError;

use crate::sift::Dropped;
use crate::words::{overlap, plain, within};

/// Words of a question that send the learner to the book.
const POINTING: [&str; 11] = [
    "provided text",
    "the passage",
    "this passage",
    "the text",
    "this text",
    "the author",
    "according to the page",
    "on the page",
    "this page",
    "mentioned",
    "described in",
];

/// Words of a question that leave open what is meant.
const UNNAMED: [&str; 8] = [
    "some",
    "certain",
    "various",
    "this",
    "these",
    "the approach",
    "the method",
    "the system",
];

/// A right option stands out when it is longer than the longest wrong one by
/// this share of it and by at least [`CLEARLY_LETTERS`].
const CLEARLY_SHARE: usize = 4;
const CLEARLY_LETTERS: usize = 8;

/// What neither a question nor a statement may say.
pub(crate) fn pointing(text: &str) -> Result<(), Dropped> {
    let points = POINTING.iter().any(|words| within(text, words));
    (!points).then_some(()).ok_or(Dropped::PointsAtText)
}

/// A false statement that says what the true one says.
pub(crate) fn statements(falsely: &str, rightly: &str) -> Result<(), Dropped> {
    let (falsely, rightly) = (plain(falsely), plain(rightly));
    for (field, said) in [("question", &falsely), ("answer", &rightly)] {
        if said.is_empty() {
            return Err(Dropped::Refused(QuizError::Blank(field)));
        }
    }
    (falsely != rightly)
        .then_some(())
        .ok_or(Dropped::SameStatements)
}

/// What a question may not say.
pub(crate) fn wording(question: &str) -> Result<(), Dropped> {
    let asked = question.split('?').next().unwrap_or(question);
    pointing(question)?;
    let asked = plain(asked)
        .replace("certain that", "")
        .replace("certain of", "");
    let unnamed = UNNAMED.iter().any(|words| within(&asked, words));
    (!unnamed).then_some(()).ok_or(Dropped::Unnamed)
}

/// What gives away or blurs the right one among the options of a choice.
pub(crate) fn options(right: &str, wrong: &[String]) -> Result<(), Dropped> {
    let all: Vec<&str> = wrong.iter().map(String::as_str).chain([right]).collect();
    let repeats = |(at, one): (usize, &&str)| all[..at].iter().any(|other| overlap(one, other));
    if all.iter().enumerate().any(repeats) {
        return Err(Dropped::Options);
    }
    let longest = wrong.iter().map(|one| one.chars().count()).max();
    let longest = longest.unwrap_or(0);
    let length = right.chars().count();
    let stands_out = length >= longest + CLEARLY_LETTERS
        && length > longest + longest / CLEARLY_SHARE
        && longest > 0;
    (!stands_out).then_some(()).ok_or(Dropped::RightIsLongest)
}
