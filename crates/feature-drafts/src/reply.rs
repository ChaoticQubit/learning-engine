use contract::QuestionKind;
use serde::Deserialize;

/// The reply as the model is asked to write it.
#[derive(Deserialize)]
pub(crate) struct Reply {
    pub(crate) questions: Vec<Proposed>,
}

#[derive(Deserialize)]
pub(crate) struct Proposed {
    pub(crate) proof: String,
    pub(crate) kind: QuestionKind,
    pub(crate) question: String,
    pub(crate) answer: String,
    pub(crate) wrong: Vec<String>,
}

pub(crate) fn word(kind: QuestionKind) -> &'static str {
    match kind {
        QuestionKind::Typed => "typed",
        QuestionKind::Blank => "blank",
        QuestionKind::Choice => "choice",
    }
}
