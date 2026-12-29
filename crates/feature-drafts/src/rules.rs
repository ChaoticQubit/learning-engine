use crate::sift::Dropped;
use crate::words::{plain, within};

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

/// What a question may not say.
pub(crate) fn wording(question: &str) -> Result<(), Dropped> {
    let asked = question.split('?').next().unwrap_or(question);
    if POINTING.iter().any(|words| within(question, words)) {
        return Err(Dropped::PointsAtText);
    }
    let asked = plain(asked)
        .replace("certain that", "")
        .replace("certain of", "");
    let unnamed = UNNAMED.iter().any(|words| within(&asked, words));
    (!unnamed).then_some(()).ok_or(Dropped::Unnamed)
}

/// What gives away or blurs the right one among the options of a choice.
pub(crate) fn options(right: &str, wrong: &[String]) -> Result<(), Dropped> {
    let all: Vec<&str> = wrong.iter().map(String::as_str).chain([right]).collect();
    let overlap = |(at, one): (usize, &&str)| {
        let others = all[..at].iter();
        others
            .into_iter()
            .any(|other| within(one, other) || within(other, one))
    };
    if all.iter().enumerate().any(overlap) {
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
