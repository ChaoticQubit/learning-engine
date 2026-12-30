use std::collections::HashSet;

use contract::{ChoiceContent, ClozeContent, Content, TypedContent};
use quiz::{Quiz, QuizError};
use text::stands_in;

use crate::abbreviation::{is_abbreviation, short_form, spells_out};
use crate::form::{Form, SHORT_WORDS};
use crate::reply::{Proposed, Reply};
use crate::rules::{options, pointing, statements, wording};
use crate::words::plain;

const LEAST_PROOF_WORDS: usize = 3;
const GAP: &str = "___";
const STATEMENT: &str = "True or false? ";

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
    /// An answer too long to be typed into a gap word for word.
    LongGap,
    AnswerInQuestion,
    Refused(QuizError),
    Repeated,
    /// A word that leaves open what is meant.
    Unnamed,
    Options,
    RightIsLongest,
    /// An answer that is an abbreviation the question does not spell out.
    Abbreviation,
    SameStatements,
    /// A question to be answered yes or no: that is what true or false is for.
    YesOrNo,
}

/// A kept question with what the model showed for it.
pub(crate) struct Proven {
    pub(crate) content: Content,
    pub(crate) question: String,
    pub(crate) proof: String,
}

/// What a reply is judged against. `coin` says whether the true statement of a
/// true or false question is the one shown.
#[derive(Clone, Copy)]
pub struct Asked<'a> {
    pub passage: &'a str,
    pub forms: &'a [Form],
    pub coin: &'a dyn Fn() -> bool,
}

/// Each question of the reply `json`, kept or with the reason to drop it.
/// `None` when the reply is not of the asked shape.
pub fn sift(asked: Asked, json: &str) -> Option<Vec<Result<Content, Dropped>>> {
    let judged = judged(asked, json, &mut HashSet::new())?;
    let contents = judged
        .into_iter()
        .map(|one| one.map(|proven| proven.content));
    Some(contents.collect())
}

/// Like [`sift`], where `seen` holds the questions of earlier replies, so that
/// none of them is kept again.
pub(crate) fn judged(
    asked: Asked,
    json: &str,
    seen: &mut HashSet<String>,
) -> Option<Vec<Result<Proven, Dropped>>> {
    let reply: Reply = serde_json::from_str(json).ok()?;
    let judged = reply.questions.into_iter().map(|proposed| {
        let (question, proof) = (proposed.question.clone(), proposed.proof.clone());
        let asks = asks(&proposed);
        let content = judge(asked, proposed)?;
        if asks.iter().any(|one| seen.contains(one)) {
            return Err(Dropped::Repeated);
        }
        seen.extend(asks);
        Ok(Proven {
            content,
            question,
            proof,
        })
    });
    Some(judged.collect())
}

fn judge(asked: Asked, proposed: Proposed) -> Result<Content, Dropped> {
    if !asked.forms.contains(&proposed.kind) {
        return Err(Dropped::NotAsked);
    }
    proved(asked.passage, &proposed.proof)?;
    one_line(&proposed)?;
    worded(&proposed)?;
    let content = content(asked, proposed)?;
    Quiz::try_from(content.clone()).map_err(Dropped::Refused)?;
    Ok(content)
}

/// A statement may say "some": it claims no more than the book does.
fn worded(proposed: &Proposed) -> Result<(), Dropped> {
    let (question, answer) = (&proposed.question, &proposed.answer);
    match proposed.kind {
        Form::Truth => {
            pointing(question)?;
            pointing(answer)?;
            return statements(question, answer);
        }
        Form::Gap => pointing(question)?,
        Form::Choice | Form::Short | Form::Words => wording(question)?,
    }
    if yes_or_no(answer, &proposed.wrong) {
        return Err(Dropped::YesOrNo);
    }
    if stands_in(question, answer) {
        return Err(Dropped::AnswerInQuestion);
    }
    let typed = matches!(proposed.kind, Form::Gap | Form::Short);
    let hidden = typed && is_abbreviation(answer) && !spells_out(question, answer);
    (!hidden).then_some(()).ok_or(Dropped::Abbreviation)
}

/// `NO` in capitals can be a formula, unless a yes stands beside it.
fn yes_or_no(answer: &str, wrong: &[String]) -> bool {
    let yes = |text: &str| plain(text) == "yes";
    let formula = answer.trim() == "NO" && !wrong.iter().any(|one| yes(one));
    yes(answer) || (plain(answer) == "no" && !formula)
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

/// What may be shown of a question, as far as it makes it a repeat. Of a true
/// or false that is either statement.
fn asks(proposed: &Proposed) -> Vec<String> {
    let truth = proposed.kind == Form::Truth;
    let statement = truth.then_some(&proposed.answer);
    let shown = std::iter::once(&proposed.question).chain(statement);
    shown.map(|text| asked_as(text)).collect()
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

fn content(asked: Asked, proposed: Proposed) -> Result<Content, Dropped> {
    let Proposed {
        kind,
        question,
        answer,
        wrong,
        ..
    } = proposed;
    Ok(match kind {
        Form::Short | Form::Words => Content::Typed(TypedContent {
            prompt: question,
            accepted: accepted(asked.passage, answer),
            wrong: Vec::new(),
        }),
        Form::Gap => Content::Cloze(cloze(asked.passage, &question, answer)?),
        Form::Choice => {
            options(&answer, &wrong)?;
            Content::Choice(choice(question, answer, wrong))
        }
        Form::Truth => Content::Choice(truth((asked.coin)(), &question, &answer)),
    })
}

/// The answer, and its short form when the passage gives one.
fn accepted(passage: &str, answer: String) -> Vec<String> {
    let short = short_form(passage, &answer);
    std::iter::once(answer).chain(short).collect()
}

fn cloze(passage: &str, sentence: &str, answer: String) -> Result<ClozeContent, Dropped> {
    let (before, after) = sentence.split_once(GAP).ok_or(Dropped::NoGap)?;
    let after = after.trim_start_matches('_');
    if after.contains(GAP) {
        return Err(Dropped::NoGap);
    }
    if answer.split_whitespace().count() > SHORT_WORDS {
        return Err(Dropped::LongGap);
    }
    Ok(ClozeContent {
        before: before.into(),
        after: after.into(),
        accepted: accepted(passage, answer),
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

fn truth(holds: bool, falsely: &str, rightly: &str) -> ChoiceContent {
    let shown = if holds { rightly } else { falsely };
    ChoiceContent {
        prompt: format!("{STATEMENT}{}", shown.trim()),
        options: vec!["True".into(), "False".into()],
        right: usize::from(!holds),
    }
}
