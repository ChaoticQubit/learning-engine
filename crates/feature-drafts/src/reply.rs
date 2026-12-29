use serde::Deserialize;

use crate::form::Form;

/// The reply as the model is asked to write it.
#[derive(Deserialize)]
pub(crate) struct Reply {
    pub(crate) questions: Vec<Proposed>,
}

/// For a `Truth` the question is the false statement and the answer the true
/// one.
#[derive(Deserialize)]
pub(crate) struct Proposed {
    pub(crate) proof: String,
    pub(crate) kind: Form,
    pub(crate) question: String,
    pub(crate) answer: String,
    pub(crate) wrong: Vec<String>,
}
