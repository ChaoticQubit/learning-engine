use std::collections::HashSet;

use contract::{ChoiceContent, ClozeContent, Content, QuestionKind, TypedContent, Wanted};
use quiz::{Quiz, QuizError};
use text::stands_in;

use crate::reply::{Proposed, Reply};

const LEAST_PROOF_WORDS: usize = 3;
const GAP: &str = "___";
const POINTING: [&str; 9] = [
    "provided text",
    "the passage",
    "this passage",
    "the text",
    "this text",
    "the author",
    "according to the page",
    "on the page",
    "this page",
];

/// Why a proposed question never reaches the learner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dropped {
    NotAsked,
    ProofTooShort,
    ProofMissing,
    /// A question or an answer with a line break: the model went on talking.
    NotOneLine,
    PointsAtText,
    NoGap,
    AnswerInQuestion,
    Refused(QuizError),
    Repeated,
}

/// A kept question with what the model showed for it.
pub(crate) struct Proven {
    pub(crate) content: Content,
    pub(crate) question: String,
    pub(crate) proof: String,
}

/// Each question of the reply `json`, kept or with the reason to drop it.
/// `None` when the reply is not of the asked shape.
pub fn sift(passage: &str, wanted: &Wanted, json: &str) -> Option<Vec<Result<Content, Dropped>>> {
    let judged = judged(passage, wanted, json, &mut HashSet::new())?;
    let contents = judged
        .into_iter()
        .map(|one| one.map(|proven| proven.content));
    Some(contents.collect())
}

/// Like [`sift`], where `asked` holds the questions of earlier replies, so
/// that none of them is kept again.
pub(crate) fn judged(
    passage: &str,
    wanted: &Wanted,
    json: &str,
    asked: &mut HashSet<String>,
) -> Option<Vec<Result<Proven, Dropped>>> {
    let reply: Reply = serde_json::from_str(json).ok()?;
    let judged = reply.questions.into_iter().map(|proposed| {
        let (question, proof) = (proposed.question.clone(), proposed.proof.clone());
        let content = judge(passage, wanted, proposed)?;
        if !asked.insert(asked_as(&question)) {
            return Err(Dropped::Repeated);
        }
        Ok(Proven {
            content,
            question,
            proof,
        })
    });
    Some(judged.collect())
}

fn judge(passage: &str, wanted: &Wanted, proposed: Proposed) -> Result<Content, Dropped> {
    if !wanted.kinds().contains(&proposed.kind) {
        return Err(Dropped::NotAsked);
    }
    proved(passage, &proposed.proof)?;
    one_line(&proposed)?;
    if points_at_the_text(&proposed.question) {
        return Err(Dropped::PointsAtText);
    }
    if stands_in(&proposed.question, &proposed.answer) {
        return Err(Dropped::AnswerInQuestion);
    }
    let content = content(proposed)?;
    Quiz::try_from(content.clone()).map_err(Dropped::Refused)?;
    Ok(content)
}

/// A proof of a word or two stands in any passage, so it proves nothing.
fn proved(passage: &str, proof: &str) -> Result<(), Dropped> {
    if proof.split_whitespace().count() < LEAST_PROOF_WORDS {
        return Err(Dropped::ProofTooShort);
    }
    let found = stands_in(passage, proof);
    found.then_some(()).ok_or(Dropped::ProofMissing)
}

fn one_line(proposed: &Proposed) -> Result<(), Dropped> {
    let shown = [&proposed.question, &proposed.answer];
    let mut shown = shown.into_iter().chain(&proposed.wrong);
    let broken = |text: &String| text.trim().contains(char::is_control);
    let whole = !shown.any(broken);
    whole.then_some(()).ok_or(Dropped::NotOneLine)
}

fn points_at_the_text(question: &str) -> bool {
    let question = format!(" {} ", plain(question));
    let holds = |words: &&str| question.contains(&format!(" {words} "));
    POINTING.iter().any(holds)
}

/// A question without its case, its spacing, the length of its gap and the
/// mark at its end. Signs within it stay, because they can make it another
/// question.
fn asked_as(question: &str) -> String {
    let words: Vec<&str> = question.split_whitespace().collect();
    let mut line = words.join(" ").to_lowercase();
    while line.contains("__") {
        line = line.replace("__", "_");
    }
    line.trim_end_matches(['?', '.', ' ']).to_owned()
}

/// The words of a text in small letters, one space between them.
fn plain(text: &str) -> String {
    let lowered = text.to_lowercase();
    let words = lowered.split(|letter: char| !letter.is_alphanumeric());
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    words.join(" ")
}

fn content(proposed: Proposed) -> Result<Content, Dropped> {
    let Proposed {
        kind,
        question,
        answer,
        wrong,
        ..
    } = proposed;
    Ok(match kind {
        QuestionKind::Typed => Content::Typed(TypedContent {
            prompt: question,
            accepted: vec![answer],
            wrong: Vec::new(),
        }),
        QuestionKind::Blank => Content::Cloze(cloze(&question, answer)?),
        QuestionKind::Choice => Content::Choice(choice(question, answer, wrong)),
    })
}

fn cloze(sentence: &str, answer: String) -> Result<ClozeContent, Dropped> {
    let (before, after) = sentence.split_once(GAP).ok_or(Dropped::NoGap)?;
    let after = after.trim_start_matches('_');
    if after.contains(GAP) {
        return Err(Dropped::NoGap);
    }
    Ok(ClozeContent {
        before: before.into(),
        after: after.into(),
        accepted: vec![answer],
        wrong: Vec::new(),
    })
}

/// The options stand in the order of their letters, which says nothing of
/// which one is right.
fn choice(prompt: String, answer: String, wrong: Vec<String>) -> ChoiceContent {
    let mut options = wrong;
    options.push(answer.clone());
    options.sort();
    let right = options.iter().position(|option| *option == answer);
    ChoiceContent {
        prompt,
        options,
        right: right.expect("the answer is one of the options"),
    }
}
