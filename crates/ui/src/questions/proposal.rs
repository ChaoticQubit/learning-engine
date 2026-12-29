use contract::{Content, NewQuestion};

/// One question a model proposed, and how far the learner got with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Proposal {
    pub question: NewQuestion,
    pub keeping: bool,
    pub kept: bool,
    /// Open in the form, to be kept in another wording.
    pub changing: bool,
    /// Why the last try to keep it did not work.
    pub failed: Option<String>,
}

impl Proposal {
    pub(crate) fn new(question: NewQuestion) -> Self {
        Self {
            question,
            keeping: false,
            kept: false,
            changing: false,
            failed: None,
        }
    }
}

/// A question as it is read before it is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub question: String,
    pub answer: Answer,
    /// The words of the book this one question comes from.
    pub quoted: Vec<String>,
}

/// How a question will be answered, with what is right.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Written(String),
    /// The options in the order they are asked in.
    Choice {
        options: Vec<String>,
        right: usize,
    },
}

pub fn shown(proposed: &NewQuestion) -> Shown {
    let written =
        |accepted: &[String]| Answer::Written(accepted.first().cloned().unwrap_or_default());
    let (question, answer) = match &proposed.content {
        Content::Typed(typed) => (typed.prompt.clone(), written(&typed.accepted)),
        Content::Cloze(cloze) => (
            format!("{}____{}", cloze.before, cloze.after),
            written(&cloze.accepted),
        ),
        Content::Choice(choice) => (
            choice.prompt.clone(),
            Answer::Choice {
                options: choice.options.clone(),
                right: choice.right,
            },
        ),
    };
    Shown {
        question,
        answer,
        quoted: proposed
            .quotes
            .iter()
            .map(|quote| quote.text.clone())
            .collect(),
    }
}
