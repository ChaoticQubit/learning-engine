use crate::question::{FEWEST_OPTIONS, Language, MOST_OPTIONS, Question, arranged, offered};

/// A frame on a page, in points from the top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

/// A label of a figure and where it stands. A label of several lines is one.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub text: String,
    pub frame: Frame,
}

/// The words that stand with a figure and could tell what a label says.
#[derive(Clone, Copy, Debug)]
pub struct Around<'a> {
    pub caption: &'a str,
    pub title: &'a str,
}

/// What a question about a label asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelKind {
    /// What stood where a label is covered.
    Covered,
}

/// The label that is covered, and the frame that covers it.
#[derive(Clone, Debug, PartialEq)]
pub struct LabelProof {
    pub label: String,
    pub frame: Frame,
}

pub type LabelQuestion = Question<LabelKind, LabelProof>;

/// The room that a cover leaves around the words of its label, in points.
const ROOM: f64 = 2.0;

/// Labels that could stand in the same place.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Number,
    Short,
    Bracketed,
    Words,
}

impl Sort {
    fn of(text: &str) -> Self {
        let letters = text.split(|one: char| !one.is_alphabetic());
        let spelled = letters.map(|run| run.chars().count()).max();
        let digits = text.chars().any(|one| one.is_ascii_digit());
        let capitals = !text.chars().any(|one| one.is_lowercase() || one == ' ');
        if digits && spelled.is_none_or(|longest| longest < 3) {
            Self::Number
        } else if text.starts_with('(') {
            Self::Bracketed
        } else if capitals && text.chars().count() <= 6 {
            Self::Short
        } else {
            Self::Words
        }
    }
}

/// The question about the label at `at`, with other labels of the figure as the
/// wrong options. None when the label can be told without the figure or from
/// another place in it, or when fewer than two others could stand there.
pub fn question(
    labels: &[Label],
    at: usize,
    around: Around,
    language: Language,
    seed: u64,
) -> Option<LabelQuestion> {
    let (options, frame) = choices(labels, at, around)?;
    let label = labels[at].text.clone();
    let wording = wording(language);
    let (options, right) = arranged(options, seed, &wording, |one| one);
    let question = LabelQuestion {
        kind: LabelKind::Covered,
        wording,
        options: options.into_iter().map(str::to_owned).collect(),
        right,
        proof: LabelProof { label, frame },
    };
    must_follow(labels, around, &question);
    Some(question)
}

/// Whether a question, maybe stored long ago, still follows from these labels:
/// its label stands where it did, may still be asked about and has the same
/// others beside it.
pub fn check(labels: &[Label], around: Around, question: &LabelQuestion) -> bool {
    let LabelProof { label, frame } = &question.proof;
    let at = labels
        .iter()
        .position(|one| one.text == *label && roomy(one.frame) == Some(*frame));
    let Some((mut held, _)) = at.and_then(|at| choices(labels, at, around)) else {
        return false;
    };
    let mut options: Vec<&str> = question.options.iter().map(String::as_str).collect();
    held.sort_unstable();
    options.sort_unstable();
    offered(&question.options, question.right)
        && options == held
        && question.options[question.right] == *label
        && Language::ALL
            .iter()
            .any(|&language| question.wording == wording(language))
}

/// Panics when [`check`] says no.
pub fn must_follow(labels: &[Label], around: Around, question: &LabelQuestion) {
    assert!(
        check(labels, around, question),
        "a question does not follow from the labels: {question:?}"
    );
}

fn wording(language: Language) -> String {
    match language {
        Language::English => "One label of this figure is covered. What stood there?".to_owned(),
    }
}

/// What a question about the label at `at` offers, that label first, and the
/// frame that covers it.
fn choices<'a>(labels: &'a [Label], at: usize, around: Around) -> Option<(Vec<&'a str>, Frame)> {
    let target = labels.get(at)?;
    let said: Vec<Vec<String>> = labels.iter().map(|one| words(&one.text)).collect();
    let frame = roomy(target.frame)?;
    if said[at].is_empty() || told(&said[at], around) || elsewhere(&said, at) {
        return None;
    }
    let mut options = vec![target.text.as_str()];
    options.extend(others(labels, &said, at));
    (options.len() >= FEWEST_OPTIONS).then_some((options, frame))
}

fn roomy(frame: Frame) -> Option<Frame> {
    let sides = [frame.left, frame.top, frame.right, frame.bottom];
    let sound = sides.iter().all(|side| side.is_finite());
    (sound && frame.left < frame.right && frame.top < frame.bottom).then_some(Frame {
        left: frame.left - ROOM,
        top: frame.top - ROOM,
        right: frame.right + ROOM,
        bottom: frame.bottom + ROOM,
    })
}

/// What a label says: its words in small letters, without a plural `s`.
fn words(text: &str) -> Vec<String> {
    let apart = |one: char| !(one.is_alphanumeric() || matches!(one, '+' | '#'));
    let words = text.split(apart).filter(|word| !word.is_empty());
    words.map(|word| single(word.to_lowercase())).collect()
}

fn single(mut word: String) -> String {
    if word.len() > 3 && word.ends_with('s') && !word.ends_with("ss") {
        word.pop();
    }
    word
}

fn told(label: &[String], around: Around) -> bool {
    let beside = words(&format!("{} {}", around.caption, around.title));
    label.iter().all(|word| beside.contains(word))
}

fn within(short: &[String], long: &[String]) -> bool {
    !short.is_empty() && long.windows(short.len()).any(|run| run == short)
}

/// Whether what the label at `at` says stands in another label too.
fn elsewhere(said: &[Vec<String>], at: usize) -> bool {
    let mut others = said.iter().enumerate().filter(|(other, _)| *other != at);
    others.any(|(_, other)| within(&said[at], other))
}

/// Up to three labels of the same sort and a similar length, the nearest in
/// length first. One that stands twice or shares all its words with the covered
/// label is not offered.
fn others<'a>(labels: &'a [Label], said: &[Vec<String>], at: usize) -> Vec<&'a str> {
    let length = |text: &str| text.chars().count();
    let covered = length(&labels[at].text);
    let sort = Sort::of(&labels[at].text);
    let mut fit: Vec<(usize, &str)> = (0..labels.len())
        .filter(|&other| !said[other].is_empty() && !elsewhere(said, other))
        .filter(|&other| other != at && !within(&said[other], &said[at]))
        .map(|other| labels[other].text.as_str())
        .filter(|text| Sort::of(text) == sort)
        .filter(|text| length(text).max(covered) <= 2 * length(text).min(covered))
        .map(|text| (length(text).abs_diff(covered), text))
        .collect();
    fit.sort_unstable();
    fit.truncate(MOST_OPTIONS - 1);
    fit.into_iter().map(|(_, text)| text).collect()
}
