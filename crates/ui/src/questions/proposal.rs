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
    pub answer: String,
    /// The other options of a choice.
    pub wrong: Vec<String>,
    /// The words of the book this one question comes from.
    pub quoted: Vec<String>,
}

pub fn shown(proposed: &NewQuestion) -> Shown {
    let (question, answer, wrong) = match &proposed.content {
        Content::Typed(typed) => (
            typed.prompt.clone(),
            typed.accepted.first().cloned(),
            Vec::new(),
        ),
        Content::Cloze(cloze) => (
            format!("{}____{}", cloze.before, cloze.after),
            cloze.accepted.first().cloned(),
            Vec::new(),
        ),
        Content::Choice(choice) => {
            let others = choice.options.iter().enumerate();
            let others = others.filter(|(index, _)| *index != choice.right);
            (
                choice.prompt.clone(),
                choice.options.get(choice.right).cloned(),
                others.map(|(_, option)| option.clone()).collect(),
            )
        }
    };
    Shown {
        question,
        answer: answer.unwrap_or_default(),
        wrong,
        quoted: proposed
            .quotes
            .iter()
            .map(|quote| quote.text.clone())
            .collect(),
    }
}
